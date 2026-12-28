use crate::{
    ApiError, ApiResult, Preview,
    domain::{Action, MoveMode, Trip, required},
    identity::{Identity, Keycloak},
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction, types::Json as DbJson};

#[derive(Clone)]
struct WorkspaceState {
    pool: PgPool,
    keycloak: Keycloak,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Preferences {
    last_move: Option<MoveMode>,
    consecutive_moves: u32,
    move_default: Option<MoveMode>,
}

impl Preferences {
    fn load(self, trip: &mut Trip) {
        trip.last_move = self.last_move;
        trip.consecutive_moves = self.consecutive_moves;
        trip.move_default = self.move_default;
    }

    fn take(trip: &mut Trip) -> Self {
        Self {
            last_move: trip.last_move.take(),
            consecutive_moves: std::mem::take(&mut trip.consecutive_moves),
            move_default: trip.move_default.take(),
        }
    }
}

pub async fn router(pool: PgPool, keycloak: Keycloak) -> Result<Router, sqlx::Error> {
    sqlx::raw_sql(include_str!("../data/workspaces.sql"))
        .execute(&pool)
        .await?;
    Ok(Router::new()
        .route("/workspaces", get(list_trips).post(create_trip))
        .route("/workspaces/{id}", get(trip))
        .route("/workspaces/{id}/actions", post(act))
        .route("/workspaces/{id}/move-preview", get(preview))
        .route("/workspaces/{id}/invitations", post(invite))
        .route("/workspaces/{id}/join", post(join))
        .with_state(WorkspaceState { pool, keycloak }))
}

#[derive(Serialize)]
struct TripSummary {
    id: i64,
    title: String,
}

async fn list_trips(State(state): State<WorkspaceState>, headers: HeaderMap) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    let trips = sqlx::query_as::<_, (i64, String)>(
        "SELECT t.id, t.data->>'title' AS title FROM workspaces t
         JOIN workspace_members m ON m.workspace_id = t.id WHERE m.subject = $1 ORDER BY t.id",
    )
    .bind(&identity.subject)
    .fetch_all(&state.pool)
    .await?;
    let mut invitations = vec![];
    if let Some(email) = state.keycloak.verified_email(&identity).await? {
        invitations = sqlx::query_as::<_, (i64, String)>(
            "SELECT t.id, t.data->>'title' AS title FROM workspaces t
             JOIN workspace_invitations i ON i.workspace_id = t.id
             WHERE i.email = $1 AND i.expires_at > now() AND NOT EXISTS
                 (SELECT 1 FROM workspace_members m WHERE m.workspace_id = t.id AND m.subject = $2)
             ORDER BY t.id",
        )
        .bind(email)
        .bind(&identity.subject)
        .fetch_all(&state.pool)
        .await?;
    }
    let summarize = |entries: Vec<(i64, String)>| {
        entries
            .into_iter()
            .map(|(id, title)| TripSummary { id, title })
            .collect::<Vec<_>>()
    };
    Ok(Json(
        json!({"trips":summarize(trips),"invitations":summarize(invitations)}),
    ))
}

#[derive(Deserialize)]
struct NewTrip {
    title: String,
    name: String,
}

async fn create_trip(
    State(state): State<WorkspaceState>,
    headers: HeaderMap,
    Json(input): Json<NewTrip>,
) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    let trip = Trip::new(input.title, input.name).map_err(ApiError::Invalid)?;
    let mut transaction = state.pool.begin().await?;
    let id: i64 = sqlx::query_scalar("INSERT INTO workspaces (data) VALUES ($1) RETURNING id")
        .bind(DbJson(trip))
        .fetch_one(&mut *transaction)
        .await?;
    insert_member(&mut transaction, id, &identity, 0).await?;
    transaction.commit().await?;
    Ok(Json(json!({"id":id})))
}

async fn insert_member(
    transaction: &mut Transaction<'_, Postgres>,
    id: i64,
    identity: &Identity,
    person: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO workspace_members (workspace_id, subject, person_id) VALUES ($1, $2, $3)",
    )
    .bind(id)
    .bind(&identity.subject)
    .bind(person)
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

type MemberTrip = (DbJson<Trip>, i32, DbJson<Preferences>);

async fn trip(
    State(state): State<WorkspaceState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    let (DbJson(mut trip), person, DbJson(preferences)) = sqlx::query_as::<_, MemberTrip>(
        "SELECT t.data, m.person_id, m.preferences FROM workspaces t
         JOIN workspace_members m ON m.workspace_id = t.id WHERE t.id = $1 AND m.subject = $2",
    )
    .bind(id)
    .bind(identity.subject)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(ApiError::NotFound)?;
    preferences.load(&mut trip);
    let mut view = trip.view();
    view["viewer"] = json!({"person_id":person, "creator":person == 0});
    Ok(Json(view))
}

async fn act(
    State(state): State<WorkspaceState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(action): Json<Action>,
) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    let mut transaction = state.pool.begin().await?;
    let (DbJson(mut trip), person, DbJson(preferences)) = sqlx::query_as::<_, MemberTrip>(
        "SELECT t.data, m.person_id, m.preferences FROM workspaces t
         JOIN workspace_members m ON m.workspace_id = t.id WHERE t.id = $1 AND m.subject = $2
         FOR UPDATE OF t, m",
    )
    .bind(id)
    .bind(&identity.subject)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ApiError::NotFound)?;
    preferences.load(&mut trip);
    trip.apply_as(action, person as usize)
        .map_err(ApiError::Invalid)?;
    let preferences = Preferences::take(&mut trip);
    save_trip(&mut transaction, id, &trip).await?;
    sqlx::query(
        "UPDATE workspace_members SET preferences = $3 WHERE workspace_id = $1 AND subject = $2",
    )
    .bind(id)
    .bind(identity.subject)
    .bind(DbJson(preferences))
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(Json(json!({"status":"ok"})))
}

async fn save_trip(
    transaction: &mut Transaction<'_, Postgres>,
    id: i64,
    trip: &Trip,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE workspaces SET data = $2 WHERE id = $1")
        .bind(id)
        .bind(DbJson(trip))
        .execute(&mut **transaction)
        .await?;
    Ok(())
}

async fn preview(
    State(state): State<WorkspaceState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Query(input): Query<Preview>,
) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    let DbJson(trip) = sqlx::query_scalar::<_, DbJson<Trip>>(
        "SELECT t.data FROM workspaces t JOIN workspace_members m ON m.workspace_id = t.id
         WHERE t.id = $1 AND m.subject = $2",
    )
    .bind(id)
    .bind(identity.subject)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(ApiError::NotFound)?;
    let changes = trip
        .preview(input.id, &input.time, input.mode)
        .map_err(ApiError::Invalid)?;
    Ok(Json(json!(changes)))
}

#[derive(Deserialize)]
struct Invitation {
    email: String,
}

async fn invite(
    State(state): State<WorkspaceState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(input): Json<Invitation>,
) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    let email = input.email.trim().to_lowercase();
    if email.chars().count() > 254
        || email.chars().any(char::is_whitespace)
        || !email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty() && domain.contains('.') && !domain.contains('@')
        })
    {
        return Err(ApiError::Invalid(
            "Enter the traveler's Keycloak email address.",
        ));
    }
    let result = sqlx::query(
        "INSERT INTO workspace_invitations (workspace_id, email)
         SELECT workspace_id, $3 FROM workspace_members WHERE workspace_id = $1 AND subject = $2 AND person_id = 0
         ON CONFLICT (workspace_id, email) DO UPDATE SET expires_at = now() + interval '7 days'",
    ).bind(id).bind(identity.subject).bind(email).execute(&state.pool).await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(Json(json!({"status":"ok"})))
}

#[derive(Deserialize)]
struct Join {
    name: String,
}

async fn join(
    State(state): State<WorkspaceState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(input): Json<Join>,
) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    let email = state
        .keycloak
        .verified_email(&identity)
        .await?
        .ok_or(ApiError::Invalid(
            "Verify your email with Keycloak to join the trip.",
        ))?;
    let name = required(input.name).map_err(ApiError::Invalid)?;
    let mut transaction = state.pool.begin().await?;
    let DbJson(mut trip) = sqlx::query_scalar::<_, DbJson<Trip>>(
        "SELECT t.data FROM workspaces t JOIN workspace_invitations i ON i.workspace_id = t.id
         WHERE t.id = $1 AND i.email = $2 AND i.expires_at > now() FOR UPDATE OF t, i",
    )
    .bind(id)
    .bind(&email)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(ApiError::NotFound)?;
    let existing = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM workspace_members WHERE workspace_id = $1 AND subject = $2)",
    )
    .bind(id)
    .bind(&identity.subject)
    .fetch_one(&mut *transaction)
    .await?;
    if existing {
        return Err(ApiError::Invalid("You already belong to this trip."));
    }
    let person = trip.add_account_holder(name).map_err(ApiError::Invalid)?;
    let person = i32::try_from(person)
        .map_err(|_| ApiError::Invalid("This trip has too many travelers."))?;
    save_trip(&mut transaction, id, &trip).await?;
    insert_member(&mut transaction, id, &identity, person).await?;
    sqlx::query("DELETE FROM workspace_invitations WHERE workspace_id = $1 AND email = $2")
        .bind(id)
        .bind(email)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Json(json!({"id":id})))
}
