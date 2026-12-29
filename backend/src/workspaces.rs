use crate::{
    ApiError, ApiResult, Preview,
    domain::{Action, MoveMode, Trip, required},
    identity::{Identity, Keycloak},
    photo_response,
    view_cache::{ViewCache, ViewKey},
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::HeaderMap,
    response::Response,
    routing::{get, post},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction, types::Json as DbJson};

#[derive(Clone)]
struct WorkspaceState {
    pool: PgPool,
    keycloak: Keycloak,
    cache: ViewCache,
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

pub async fn router(
    pool: PgPool,
    keycloak: Keycloak,
    cache: ViewCache,
) -> Result<Router, sqlx::Error> {
    sqlx::raw_sql(include_str!("../data/workspaces.sql"))
        .execute(&pool)
        .await?;
    purge_expired(&pool).await?;
    tokio::spawn(prune_on_interval(pool.clone()));
    Ok(Router::new()
        .route("/account/privacy", get(privacy_status))
        .route("/account/privacy/delete", post(delete_account))
        .route("/workspaces", get(list_trips).post(create_trip))
        .route("/workspaces/{id}", get(trip))
        .route("/workspaces/{id}/actions", post(act))
        .route("/workspaces/{id}/travelers/{person}/photo", get(photo))
        .route("/workspaces/{id}/move-preview", get(preview))
        .route("/workspaces/{id}/invitations", post(invite))
        .route("/workspaces/{id}/join", post(join))
        .with_state(WorkspaceState {
            pool,
            keycloak,
            cache,
        }))
}

#[derive(Serialize)]
struct TripSummary {
    id: i64,
    title: String,
}

async fn list_trips(State(state): State<WorkspaceState>, headers: HeaderMap) -> ApiResult {
    let identity = state.authenticate(&headers).await?;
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
    #[serde(default)]
    consent: bool,
}

async fn create_trip(
    State(state): State<WorkspaceState>,
    headers: HeaderMap,
    Json(input): Json<NewTrip>,
) -> ApiResult {
    let identity = state.authenticate(&headers).await?;
    let trip = Trip::new(input.title, input.name).map_err(ApiError::Invalid)?;
    let mut transaction = state.pool.begin().await?;
    record_consent(&mut transaction, &identity, input.consent).await?;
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
) -> Result<Response, ApiError> {
    let identity = state.authenticate(&headers).await?;
    let (person, revision) = sqlx::query_as::<_, (i32, i64)>(
        "SELECT m.person_id, t.revision FROM workspaces t
         JOIN workspace_members m ON m.workspace_id = t.id WHERE t.id = $1 AND m.subject = $2",
    )
    .bind(id)
    .bind(&identity.subject)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(ApiError::NotFound)?;
    if let Some(response) = state.cache.get(
        ViewKey::Workspace {
            id,
            person,
            revision,
        },
        Utc::now(),
    ) {
        return Ok(response);
    }

    // The document and its revision must come from the same snapshot on a cache miss.
    let (DbJson(mut trip), person, DbJson(preferences), revision) =
        sqlx::query_as::<_, (DbJson<Trip>, i32, DbJson<Preferences>, i64)>(
            "SELECT t.data, m.person_id, m.preferences, t.revision FROM workspaces t
             JOIN workspace_members m ON m.workspace_id = t.id WHERE t.id = $1 AND m.subject = $2",
        )
        .bind(id)
        .bind(identity.subject)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(ApiError::NotFound)?;
    preferences.load(&mut trip);
    let now = Utc::now();
    let mut view = trip.view_at(now);
    view["travelers"] = json!(trip.traveler_profiles(Some(person as usize)));
    view["viewer"] = json!({"person_id":person, "creator":person as usize == trip.owner});
    Ok(state.cache.insert(
        ViewKey::Workspace {
            id,
            person,
            revision,
        },
        view,
        trip.next_start(now),
    ))
}

async fn photo(
    State(state): State<WorkspaceState>,
    Path((id, person)): Path<(i64, u32)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let identity = state.authenticate(&headers).await?;
    let photo = sqlx::query_scalar::<_, Option<String>>(
        "SELECT t.data->'profiles'->$3->>'photo' FROM workspaces t
         JOIN workspace_members m ON m.workspace_id = t.id WHERE t.id = $1 AND m.subject = $2",
    )
    .bind(id)
    .bind(identity.subject)
    .bind(person.to_string())
    .fetch_optional(&state.pool)
    .await?
    .flatten();
    photo_response(photo)
}

async fn act(
    State(state): State<WorkspaceState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(action): Json<Action>,
) -> ApiResult {
    let identity = state.authenticate(&headers).await?;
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
    sqlx::query("UPDATE workspaces SET data = $2, revision = revision + 1 WHERE id = $1")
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
    let identity = state.authenticate(&headers).await?;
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
    let identity = state.authenticate(&headers).await?;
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
    let mut transaction = state.pool.begin().await?;
    let owner = sqlx::query_scalar::<_, i32>(
        "SELECT m.person_id FROM workspaces t JOIN workspace_members m ON m.workspace_id = t.id
         WHERE t.id = $1 AND m.subject = $2
         AND m.person_id = COALESCE((t.data->>'owner')::integer, 0) FOR UPDATE OF t",
    )
    .bind(id)
    .bind(identity.subject)
    .fetch_optional(&mut *transaction)
    .await?;
    if owner.is_none() {
        return Err(ApiError::NotFound);
    }
    sqlx::query(
        "INSERT INTO workspace_invitations (workspace_id, email) VALUES ($1, $2)
         ON CONFLICT (workspace_id, email) DO UPDATE SET expires_at = now() + interval '7 days'",
    )
    .bind(id)
    .bind(email)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(Json(json!({"status":"ok"})))
}

#[derive(Deserialize)]
struct Join {
    name: String,
    #[serde(default)]
    consent: bool,
}

async fn join(
    State(state): State<WorkspaceState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
    Json(input): Json<Join>,
) -> ApiResult {
    let identity = state.authenticate(&headers).await?;
    let email = state
        .keycloak
        .verified_email(&identity)
        .await?
        .ok_or(ApiError::Invalid(
            "Verify your email with Keycloak to join the trip.",
        ))?;
    let name = required(input.name).map_err(ApiError::Invalid)?;
    let mut transaction = state.pool.begin().await?;
    record_consent(&mut transaction, &identity, input.consent).await?;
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

impl WorkspaceState {
    async fn authenticate(&self, headers: &HeaderMap) -> Result<Identity, ApiError> {
        let identity = self.keycloak.authenticate(headers).await?;
        let deleted = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM workspace_accounts WHERE subject = $1 AND deleted_at IS NOT NULL)",
        ).bind(&identity.subject).fetch_one(&self.pool).await?;
        if deleted {
            return Err(ApiError::AccountDeleted);
        }
        Ok(identity)
    }
}

async fn record_consent(
    transaction: &mut Transaction<'_, Postgres>,
    identity: &Identity,
    consent: bool,
) -> Result<(), ApiError> {
    if !consent {
        return Err(ApiError::Invalid(
            "Accept the privacy notice to create or join a trip.",
        ));
    }
    let saved = sqlx::query(
        "INSERT INTO workspace_accounts (subject, notice_version, consented_at) VALUES ($1, 1, now())
         ON CONFLICT (subject) DO UPDATE SET notice_version = 1, consented_at = now()
         WHERE workspace_accounts.deleted_at IS NULL",
    ).bind(&identity.subject).execute(&mut **transaction).await?;
    if saved.rows_affected() == 0 {
        return Err(ApiError::AccountDeleted);
    }
    Ok(())
}

async fn privacy_status(State(state): State<WorkspaceState>, headers: HeaderMap) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    let account = sqlx::query_as::<_, (Option<i32>, bool)>(
        "SELECT notice_version, deleted_at IS NOT NULL FROM workspace_accounts WHERE subject = $1",
    )
    .bind(identity.subject)
    .fetch_optional(&state.pool)
    .await?;
    let (notice_version, deleted) = account.unwrap_or((None, false));
    Ok(Json(
        json!({"notice_version":notice_version, "deleted":deleted}),
    ))
}

#[derive(Deserialize)]
struct DeleteAccount {
    confirmed: bool,
}

async fn delete_account(
    State(state): State<WorkspaceState>,
    headers: HeaderMap,
    Json(input): Json<DeleteAccount>,
) -> ApiResult {
    let identity = state.keycloak.authenticate(&headers).await?;
    if !input.confirmed {
        return Err(ApiError::Invalid("Confirm account deletion."));
    }
    let email = state.keycloak.verified_email(&identity).await?;
    let mut transaction = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO workspace_accounts (subject, deleted_at) VALUES ($1, now())
         ON CONFLICT (subject) DO UPDATE SET deleted_at = COALESCE(workspace_accounts.deleted_at, now()),
            notice_version = NULL, consented_at = NULL",
    ).bind(&identity.subject).execute(&mut *transaction).await?;
    let trips = sqlx::query_as::<_, (i64, i32, DbJson<Trip>)>(
        "SELECT t.id, m.person_id, t.data FROM workspaces t
         JOIN workspace_members m ON m.workspace_id = t.id
         WHERE m.subject = $1 ORDER BY t.id FOR UPDATE OF t",
    )
    .bind(&identity.subject)
    .fetch_all(&mut *transaction)
    .await?;
    for (id, person, DbJson(mut trip)) in trips {
        if trip.remove_account_holder(person as usize) {
            save_trip(&mut transaction, id, &trip).await?;
        } else {
            sqlx::query("DELETE FROM workspaces WHERE id = $1")
                .bind(id)
                .execute(&mut *transaction)
                .await?;
        }
    }
    sqlx::query("DELETE FROM workspace_members WHERE subject = $1")
        .bind(&identity.subject)
        .execute(&mut *transaction)
        .await?;
    if let Some(email) = email {
        sqlx::query("DELETE FROM workspace_invitations WHERE email = $1")
            .bind(email)
            .execute(&mut *transaction)
            .await?;
    }
    transaction.commit().await?;
    Ok(Json(json!({"status":"deleted"})))
}

async fn purge_expired(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM workspace_accounts WHERE deleted_at < now() - interval '30 days'")
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM workspace_invitations WHERE expires_at <= now()")
        .execute(pool)
        .await?;
    Ok(())
}

async fn prune_on_interval(pool: PgPool) {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
        if purge_expired(&pool).await.is_err() {
            tracing::warn!(
                kind = "privacy",
                "Expired account records could not be purged"
            );
        }
    }
}
