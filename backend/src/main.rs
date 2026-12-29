mod domain;
mod identity;
mod profile;
mod routes;
mod view_cache;
mod workspaces;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::Utc;
use domain::{Action, MoveMode, Trip};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions, types::Json as DbJson};
use view_cache::{ViewCache, ViewKey};

type ApiResult = Result<Json<Value>, ApiError>;

enum ApiError {
    Invalid(&'static str),
    Unauthorized,
    AccountDeleted,
    NotFound,
    IdentityUnavailable,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Invalid(message) => (StatusCode::UNPROCESSABLE_ENTITY, message),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "Sign in again to continue."),
            Self::AccountDeleted => (StatusCode::GONE, "Your Roadtripping account was deleted."),
            Self::NotFound => (StatusCode::NOT_FOUND, "This trip is unavailable."),
            Self::IdentityUnavailable => {
                tracing::warn!(kind = "identity", "Keycloak request failed");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "Sign-in service is temporarily unavailable.",
                )
            }
            Self::Database(error) => {
                let code = error.as_database_error().and_then(|error| error.code());
                tracing::warn!(
                    kind = "database",
                    code = code.as_deref(),
                    "Trip request failed"
                );
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "Trip storage is temporarily unavailable.",
                )
            }
        };
        (status, Json(json!({"error": message}))).into_response()
    }
}

#[derive(Clone)]
struct DemoState {
    pool: PgPool,
    cache: ViewCache,
}

async fn trip(State(state): State<DemoState>) -> Result<Response, ApiError> {
    let revision = sqlx::query_scalar::<_, i64>("SELECT revision FROM demo_trip WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;
    if let Some(response) = state.cache.get(ViewKey::Demo(revision), Utc::now()) {
        return Ok(response);
    }
    let (DbJson(trip), revision) = sqlx::query_as::<_, (DbJson<Trip>, i64)>(
        "SELECT data, revision FROM demo_trip WHERE id = 1",
    )
    .fetch_one(&state.pool)
    .await?;
    let now = Utc::now();
    let mut view = trip.view_at(now);
    view["travelers"] = json!(trip.traveler_profiles(None));
    Ok(state
        .cache
        .insert(ViewKey::Demo(revision), view, trip.next_start(now)))
}

fn photo_response(photo: Option<String>) -> Result<Response, ApiError> {
    let data = photo
        .and_then(|photo| STANDARD.decode(photo).ok())
        .ok_or(ApiError::NotFound)?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            (header::CACHE_CONTROL, "private, no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        data,
    )
        .into_response())
}

async fn demo_photo(
    State(state): State<DemoState>,
    Path(person): Path<u32>,
) -> Result<Response, ApiError> {
    let photo = sqlx::query_scalar::<_, Option<String>>(
        "SELECT data->'profiles'->$1->>'photo' FROM demo_trip WHERE id = 1",
    )
    .bind(person.to_string())
    .fetch_optional(&state.pool)
    .await?
    .flatten();
    photo_response(photo)
}

async fn act(State(state): State<DemoState>, Json(action): Json<Action>) -> ApiResult {
    let mut transaction = state.pool.begin().await?;
    let DbJson(mut trip) =
        sqlx::query_scalar::<_, DbJson<Trip>>("SELECT data FROM demo_trip WHERE id = 1 FOR UPDATE")
            .fetch_one(&mut *transaction)
            .await?;
    trip.apply(action).map_err(ApiError::Invalid)?;
    sqlx::query("UPDATE demo_trip SET data = $1, revision = revision + 1 WHERE id = 1")
        .bind(DbJson(&trip))
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Json(trip.view()))
}

#[derive(Deserialize)]
struct Preview {
    id: usize,
    time: String,
    mode: MoveMode,
}

async fn preview(State(state): State<DemoState>, Query(input): Query<Preview>) -> ApiResult {
    let DbJson(trip) =
        sqlx::query_scalar::<_, DbJson<Trip>>("SELECT data FROM demo_trip WHERE id = 1")
            .fetch_one(&state.pool)
            .await?;
    let changes = trip
        .preview(input.id, &input.time, input.mode)
        .map_err(ApiError::Invalid)?;
    Ok(Json(json!(changes)))
}

#[derive(Clone)]
struct HealthState {
    pool: PgPool,
    keycloak: Option<identity::Keycloak>,
}

async fn health(State(state): State<HealthState>) -> (StatusCode, Json<Value>) {
    let database = async {
        tokio::time::timeout(
            std::time::Duration::from_secs(4),
            sqlx::query("SELECT 1").execute(&state.pool),
        )
        .await
        .is_ok_and(|query| query.is_ok())
    };
    let identity = async {
        match state.keycloak {
            Some(keycloak) => keycloak.available().await,
            None => true,
        }
    };
    let (database, identity) = tokio::join!(database, identity);
    if database && identity {
        (StatusCode::OK, Json(json!({"status": "ok"})))
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"status": "unavailable"})),
        )
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt().json().init();
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&std::env::var("DATABASE_URL")?)
        .await?;
    let keycloak = identity::Keycloak::from_env()?;
    let cache = ViewCache::new();
    let app = match keycloak.clone() {
        Some(keycloak) => workspaces::router(pool.clone(), keycloak, cache).await?,
        None => {
            sqlx::query("CREATE TABLE IF NOT EXISTS demo_trip (id integer PRIMARY KEY CHECK (id = 1), data jsonb NOT NULL)")
                .execute(&pool).await?;
            sqlx::query("ALTER TABLE demo_trip ADD COLUMN IF NOT EXISTS revision bigint NOT NULL DEFAULT 0")
                .execute(&pool).await?;
            sqlx::query("INSERT INTO demo_trip (id, data) VALUES (1, $1) ON CONFLICT DO NOTHING")
                .bind(DbJson(domain::sample())).execute(&pool).await?;
            Router::new()
                .route("/trip", get(trip))
                .route("/trip/actions", post(act))
                .route("/trip/travelers/{person}/photo", get(demo_photo))
                .route("/trip/move-preview", get(preview))
                .with_state(DemoState { pool: pool.clone(), cache })
        }
    }.merge(Router::new().route("/health", get(health)).with_state(HealthState { pool, keycloak }));
    let port =
        std::env::var("ROADTRIPPING_API_PORT").map_or(Ok(4100), |port| port.parse::<u16>())?;
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).await?;
    tracing::info!(address = %listener.local_addr()?, "Roadtripping API listening");
    axum::serve(listener, app).await?;
    Ok(())
}
