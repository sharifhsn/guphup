use crate::{
    AppState,
    advertising::{
        SPONSORSHIP_FORMULA_VERSION, SponsorshipComponents, SponsorshipSignals,
        sponsorship_value_v1,
    },
    auth::UserId,
    error::{ApiError, ErrorBody, ErrorDetail},
    ranking::{QualityScore, QualitySignals, host_quality_v1},
};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use livekit_api::access_token::{AccessToken, VideoGrants};
use livekit_api::services::room::RemoveParticipantOptions;
use livekit_api::services::{ServerError, ServerErrorCode, ServiceError};
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{Postgres, Row, Transaction};
use time::{Duration, OffsetDateTime};
use utoipa::openapi::{
    Server,
    info::LicenseBuilder,
    security::{ApiKey, ApiKeyValue, SecurityScheme},
};
use utoipa::{Modify, OpenApi, ToSchema};
use uuid::Uuid;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Guphup Control Plane API",
        version = "0.1.0",
        description = "Versioned contract for Guphup call discovery, access, lifecycle, trust, and LiveKit grants. The committed security scheme is local development only."
    ),
    paths(
        discover_calls,
        get_call,
        create_call,
        start_call,
        create_invite,
        join_call,
        get_participation,
        confirm_presence,
        leave_call,
        end_call,
        rate_call,
        follow_host,
        unfollow_host,
        get_sponsorship_value,
        block_user,
        unblock_user,
        report_call,
        crate::webhooks::receive_livekit_webhook
    ),
    components(schemas(
        Call,
        CreateCall,
        Visibility,
        CallState,
        JoinRequest,
        JoinResponse,
        ParticipationStatus,
        ParticipantRole,
        CreateInvite,
        InviteResponse,
        RatingRequest,
        ReportRequest,
        ErrorBody,
        ErrorDetail,
        QualityScore
        ,SponsorshipComponents,
        SponsorshipValueEstimate
    )),
    modifiers(&ContractMetadata),
    security(("dev_user" = []))
)]
pub struct ApiDoc;

struct ContractMetadata;

impl Modify for ContractMetadata {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi.servers = Some(vec![Server::new("/")]);
        openapi.info.license = Some(
            LicenseBuilder::new()
                .name("Proprietary")
                .identifier(Some("LicenseRef-Proprietary"))
                .build(),
        );
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "dev_user",
                SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::with_description(
                    "X-Guphup-Dev-User",
                    "Local/test UUID identity only. Replace with production authentication before deployment.",
                ))),
            );
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Private,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CallState {
    Scheduled,
    Live,
    Ending,
    Ended,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantRole {
    Host,
    Cohost,
    Speaker,
    Listener,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Call {
    pub id: Uuid,
    pub host_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub visibility: Visibility,
    pub state: CallState,
    #[serde(with = "time::serde::rfc3339::option")]
    pub scheduled_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub started_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub ended_at: Option<OffsetDateTime>,
    pub participant_count: i64,
    pub ranking: QualityScore,
}
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCall {
    pub title: String,
    pub description: Option<String>,
    pub visibility: Visibility,
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub scheduled_at: Option<OffsetDateTime>,
    pub access_code: Option<String>,
}
#[derive(Debug, Deserialize, Default, ToSchema)]
pub struct JoinRequest {
    pub access_code: Option<String>,
    pub invite_token: Option<String>,
}
#[derive(Debug, Serialize, ToSchema)]
pub struct JoinResponse {
    pub livekit_url: String,
    pub token: String,
    pub room_name: String,
    pub participant_role: ParticipantRole,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}
#[derive(Debug, Serialize, ToSchema)]
pub struct ParticipationStatus {
    pub session_id: Uuid,
    pub active: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub joined_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub left_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub verified_at: Option<OffsetDateTime>,
    pub verification_method: Option<String>,
    pub reconnect_count: i32,
}
#[derive(Debug, Serialize, ToSchema)]
pub struct InviteResponse {
    pub invite_token: String,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateInvite {
    pub role: ParticipantRole,
}
#[derive(Debug, Deserialize, ToSchema)]
pub struct RatingRequest {
    pub rating: u8,
}
#[derive(Debug, Deserialize, ToSchema)]
pub struct ReportRequest {
    pub reason: String,
    pub details: Option<String>,
}
#[derive(Debug, Serialize, ToSchema)]
pub struct SponsorshipValueEstimate {
    pub host_id: Uuid,
    pub formula_version: &'static str,
    pub measurement_status: &'static str,
    pub billable: bool,
    pub currency: &'static str,
    pub verified_unique_listeners: i64,
    pub verified_listener_sessions: i64,
    pub average_retention: f64,
    pub repeat_listener_rate: f64,
    pub open_inventory_slots: i64,
    pub quality: QualityScore,
    pub components: SponsorshipComponents,
    pub disclaimer: &'static str,
}
#[derive(Debug, Deserialize)]
pub struct DiscoveryQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
}
fn default_limit() -> i64 {
    20
}

#[utoipa::path(get, path="/v1/calls", responses((status=200, body=[Call]), (status=401, body=ErrorBody)))]
/// Discover public calls and private calls already authorized for the caller.
pub async fn discover_calls(
    State(state): State<AppState>,
    Query(q): Query<DiscoveryQuery>,
    headers: HeaderMap,
) -> Result<Json<Vec<Call>>, ApiError> {
    let user = optional_user(&state, &headers)?.map(|user| user.0);
    let rows = sqlx::query(CALL_SELECT_DISCOVERY)
        .bind(user)
        .fetch_all(&state.pool)
        .await?;
    let mut calls: Vec<_> = rows.iter().map(call_from_row).collect::<Result<_, _>>()?;
    calls.sort_by(|a, b| {
        b.ranking
            .total
            .total_cmp(&a.ranking.total)
            .then_with(|| a.id.cmp(&b.id))
    });
    calls.truncate(q.limit.clamp(1, 100) as usize);
    Ok(Json(calls))
}

#[utoipa::path(get, path="/v1/calls/{id}", params(("id"=Uuid, Path)), responses((status=200, body=Call), (status=404, body=ErrorBody)))]
/// Fetch one call when its visibility and membership allow access.
pub async fn get_call(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<Call>, ApiError> {
    let row = call_row(&state, id)
        .await?
        .ok_or_else(|| ApiError::not_found("call"))?;
    let viewer = optional_user(&state, &headers)?;
    let host_id: Uuid = row.try_get("host_id")?;
    if let Some(viewer) = viewer
        && viewer.0 != host_id
        && blocked_relationship(&state, viewer.0, host_id).await?
    {
        return Err(ApiError::forbidden("blocked_relationship"));
    }
    if row.try_get::<String, _>("access")? != "public" {
        let user = viewer.ok_or_else(ApiError::unauthorized)?;
        let allowed: bool = sqlx::query_scalar("SELECT $1 = host_user_id OR EXISTS (SELECT 1 FROM call_memberships WHERE call_id=$2 AND user_id=$1) FROM calls WHERE id=$2").bind(user.0).bind(id).fetch_one(&state.pool).await?;
        if !allowed {
            return Err(ApiError::forbidden("private_call"));
        }
    }
    Ok(Json(call_from_row(&row)?))
}

#[utoipa::path(post, path="/v1/calls", request_body=CreateCall, responses((status=201, body=Call), (status=400, body=ErrorBody)))]
/// Create a scheduled call or an immediately live call.
pub async fn create_call(
    State(state): State<AppState>,
    user: UserId,
    Json(input): Json<CreateCall>,
) -> Result<(StatusCode, Json<Call>), ApiError> {
    if input.title.trim().is_empty() {
        return Err(ApiError::bad_request("invalid_title", "title is required"));
    }
    if input.visibility == Visibility::Private && input.access_code.is_none() {
        return Err(ApiError::bad_request(
            "access_code_required",
            "private calls require an access code",
        ));
    }
    if let Some(code) = input.access_code.as_deref()
        && !(6..=128).contains(&code.len())
    {
        return Err(ApiError::bad_request(
            "invalid_access_code",
            "access code must be between 6 and 128 characters",
        ));
    }
    let access_hash = input
        .access_code
        .as_deref()
        .map(hash_access_code)
        .transpose()?;
    let state_name = if input.scheduled_at.is_some() {
        "scheduled"
    } else {
        "live"
    };
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    sqlx::query("INSERT INTO calls(id,host_user_id,title,description,access,state,scheduled_for,started_at,livekit_room_name) VALUES($1,$2,$3,$4,$5::call_access,$6::call_state,$7,CASE WHEN $6::call_state='live' THEN now() END,$8)")
        .bind(id).bind(user.0).bind(input.title.trim()).bind(input.description).bind(enum_name(input.visibility)).bind(state_name).bind(input.scheduled_at).bind(room_name(id)).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO call_memberships(call_id,user_id,role) VALUES($1,$2,'host')")
        .bind(id)
        .bind(user.0)
        .execute(&mut *tx)
        .await?;
    if let Some(hash) = access_hash {
        sqlx::query("INSERT INTO call_access_credentials(call_id,code_hash,algorithm) VALUES($1,$2,'argon2id')").bind(id).bind(hash).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    let row = call_row(&state, id)
        .await?
        .ok_or_else(|| ApiError::not_found("call"))?;
    Ok((StatusCode::CREATED, Json(call_from_row(&row)?)))
}

#[utoipa::path(post, path="/v1/calls/{id}/start", responses((status=204), (status=409, body=ErrorBody)))]
/// Start a scheduled call as its host.
pub async fn start_call(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
) -> Result<StatusCode, ApiError> {
    transition(&state, id, user.0, "scheduled", "live", "started_at").await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path="/v1/calls/{id}/invites", request_body=CreateInvite, responses((status=201, body=InviteResponse), (status=400, body=ErrorBody)))]
/// Create an expiring one-use invite for a server-approved participant role.
pub async fn create_invite(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
    Json(input): Json<CreateInvite>,
) -> Result<(StatusCode, Json<InviteResponse>), ApiError> {
    require_host(&state, id, user.0).await?;
    if input.role == ParticipantRole::Host {
        return Err(ApiError::bad_request(
            "invalid_invite_role",
            "host invitations are not allowed",
        ));
    }
    let raw = Uuid::new_v4().to_string();
    let hash = token_hash(&raw);
    let expires_at = OffsetDateTime::now_utc() + Duration::days(7);
    sqlx::query("INSERT INTO call_invites(id,call_id,token_hash,expires_at,created_by_user_id,intended_role) VALUES($1,$2,$3,$4,$5,$6::call_member_role)").bind(Uuid::new_v4()).bind(id).bind(hash).bind(expires_at).bind(user.0).bind(role_name(input.role)).execute(&state.pool).await?;
    Ok((
        StatusCode::CREATED,
        Json(InviteResponse {
            invite_token: raw,
            expires_at,
        }),
    ))
}

#[utoipa::path(post, path="/v1/calls/{id}/join", request_body=JoinRequest, responses((status=200, body=JoinResponse), (status=409, body=ErrorBody), (status=429, body=ErrorBody)))]
/// Authorize call access and mint a short-lived, room-scoped LiveKit grant.
pub async fn join_call(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
    Json(input): Json<JoinRequest>,
) -> Result<Json<JoinResponse>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let row = sqlx::query("SELECT host_user_id,access::text access,state::text state,livekit_room_name FROM calls WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ApiError::not_found("call"))?;
    if row.try_get::<String, _>("state")? != "live" {
        return Err(ApiError::conflict("call_not_live", "call is not live"));
    }
    let host_id: Uuid = row.try_get("host_user_id")?;
    let mut role = if host_id == user.0 {
        ParticipantRole::Host
    } else {
        ParticipantRole::Listener
    };
    if host_id != user.0 {
        let blocked: bool = sqlx::query_scalar(BLOCKED_RELATIONSHIP_SQL)
            .bind(user.0)
            .bind(host_id)
            .fetch_one(&mut *tx)
            .await?;
        if blocked {
            return Err(ApiError::forbidden("blocked_relationship"));
        }
        let assigned: Option<String> = sqlx::query_scalar(
            "SELECT role::text FROM call_memberships WHERE call_id=$1 AND user_id=$2",
        )
        .bind(id)
        .bind(user.0)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(ref value) = assigned {
            role = parse_role(value)?;
        }
        if row.try_get::<String, _>("access")? != "public" && assigned.is_none() {
            role = match authorize_private(&mut tx, id, user.0, &input).await {
                Ok(role) => role,
                Err(error) => {
                    if error.is_access_denial() {
                        tx.commit().await?;
                    }
                    return Err(error);
                }
            };
        }
    }
    sqlx::query("INSERT INTO call_memberships(call_id,user_id,role) VALUES($1,$2,$3::call_member_role) ON CONFLICT(call_id,user_id) DO NOTHING").bind(id).bind(user.0).bind(role_name(role)).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO audience_sessions(idempotency_key,call_id,user_id) VALUES($1,$2,$3) ON CONFLICT DO NOTHING").bind(Uuid::new_v4()).bind(id).bind(user.0).execute(&mut *tx).await?;
    let room_name: String = row.try_get("livekit_room_name")?;
    const MEDIA_TOKEN_TTL_SECONDS: u64 = 300;
    let expires_at = OffsetDateTime::now_utc()
        + Duration::seconds(i64::try_from(MEDIA_TOKEN_TTL_SECONDS).expect("token TTL fits i64"));
    let grants = room_grants(role, &room_name);
    let token = AccessToken::with_api_key(
        &state.config.livekit_api_key,
        state.config.livekit_api_secret.expose_secret(),
    )
    .with_identity(&user.0.to_string())
    .with_grants(grants)
    .with_ttl(std::time::Duration::from_secs(MEDIA_TOKEN_TTL_SECONDS))
    .to_jwt()
    .map_err(ApiError::internal)?;
    tx.commit().await?;
    Ok(Json(JoinResponse {
        livekit_url: state.config.livekit_url.clone(),
        token,
        room_name,
        participant_role: role,
        expires_at,
    }))
}

#[utoipa::path(
    get,
    path="/v1/calls/{id}/participation",
    responses((status=200, body=ParticipationStatus), (status=404, body=ErrorBody))
)]
/// Return the caller's most recent durable audience session for a call.
pub async fn get_participation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
) -> Result<Json<ParticipationStatus>, ApiError> {
    let row = sqlx::query(
        "SELECT id,joined_at,left_at,verified_at,verification_method,reconnect_count FROM audience_sessions WHERE call_id=$1 AND user_id=$2 ORDER BY joined_at DESC LIMIT 1",
    )
    .bind(id)
    .bind(user.0)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::not_found("participation"))?;
    let left_at: Option<OffsetDateTime> = row.try_get("left_at")?;
    Ok(Json(ParticipationStatus {
        session_id: row.try_get("id")?,
        active: left_at.is_none(),
        joined_at: row.try_get("joined_at")?,
        left_at,
        verified_at: row.try_get("verified_at")?,
        verification_method: row.try_get("verification_method")?,
        reconnect_count: row.try_get("reconnect_count")?,
    }))
}

#[utoipa::path(post, path="/v1/calls/{id}/presence", responses((status=204), (status=409, body=ErrorBody)))]
/// Confirm an active participant against LiveKit before trusting its audience session.
pub async fn confirm_presence(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
) -> Result<StatusCode, ApiError> {
    let row = sqlx::query(
        "SELECT c.state::text state,c.livekit_room_name,m.role::text participant_role FROM calls c JOIN call_memberships m ON m.call_id=c.id AND m.user_id=$2 WHERE c.id=$1",
    )
        .bind(id)
        .bind(user.0)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("call"))?;
    if row.try_get::<String, _>("state")? != "live" {
        return Err(ApiError::conflict("call_not_live", "call is not live"));
    }
    let room_name: String = row.try_get("livekit_room_name")?;
    let participant = match state
        .livekit
        .room()
        .get_participant(&room_name, &user.0.to_string())
        .await
    {
        Ok(participant) => participant,
        Err(error) if service_not_found(&error) => {
            return Err(ApiError::conflict(
                "presence_not_confirmed",
                "LiveKit has not confirmed this participant",
            ));
        }
        Err(error) => return Err(livekit_unavailable(error, &room_name)),
    };
    let provider_room = match state
        .livekit
        .room()
        .list_rooms(vec![room_name.clone()])
        .await
    {
        Ok(rooms) => rooms.into_iter().find(|room| room.name == room_name),
        Err(error) => return Err(livekit_unavailable(error, &room_name)),
    }
    .ok_or_else(|| {
        ApiError::conflict(
            "presence_not_confirmed",
            "LiveKit has not confirmed this room generation",
        )
    })?;
    let role: String = row.try_get("participant_role")?;
    let permission = participant.permission.ok_or_else(|| {
        ApiError::conflict(
            "provider_permission_missing",
            "LiveKit did not return participant permissions",
        )
    })?;
    let permission_matches_role = if role == "listener" {
        permission.can_subscribe
            && !permission.can_publish
            && !permission.can_publish_data
            && permission.can_publish_sources.is_empty()
    } else {
        permission.can_subscribe
            && permission.can_publish
            && permission.can_publish_data
            && permission.can_publish_sources.len() == 1
    };
    if !permission_matches_role {
        return Err(ApiError::conflict(
            "provider_permission_mismatch",
            "LiveKit participant permissions do not match the server role",
        ));
    }
    let changed = sqlx::query("UPDATE audience_sessions SET livekit_participant_sid=$3,livekit_room_sid=$4,verified_at=COALESCE(verified_at,now()),verification_method=COALESCE(verification_method,'livekit_room_service') WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL")
        .bind(id)
        .bind(user.0)
        .bind(&participant.sid)
        .bind(&provider_room.sid)
        .execute(&state.pool)
        .await?
        .rows_affected();
    if changed == 0 {
        return Err(ApiError::not_found("participation"));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path="/v1/calls/{id}/leave", responses((status=204), (status=404, body=ErrorBody)))]
/// Close the caller's active audience session.
pub async fn leave_call(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
) -> Result<StatusCode, ApiError> {
    let n=sqlx::query("UPDATE audience_sessions SET left_at=now() WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL").bind(id).bind(user.0).execute(&state.pool).await?.rows_affected();
    if n == 0 {
        return Err(ApiError::not_found("participation"));
    }
    Ok(StatusCode::NO_CONTENT)
}
#[utoipa::path(post, path="/v1/calls/{id}/end", responses((status=204), (status=409, body=ErrorBody), (status=503, body=ErrorBody)))]
/// Delete the LiveKit room and persist host-authorized call completion.
pub async fn end_call(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
) -> Result<StatusCode, ApiError> {
    require_host(&state, id, user.0).await?;
    let mut tx = state.pool.begin().await?;
    let row =
        sqlx::query("SELECT state::text state,livekit_room_name FROM calls WHERE id=$1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| ApiError::not_found("call"))?;
    let already_ended = match row.try_get::<String, _>("state")?.as_str() {
        "live" => {
            sqlx::query("UPDATE calls SET state='ending' WHERE id=$1")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            sqlx::query(
                "UPDATE audience_sessions SET left_at=now() WHERE call_id=$1 AND left_at IS NULL",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
            false
        }
        "ending" => false,
        // Retrying an end is deliberately idempotent. Besides making mobile retries safe,
        // this lets a host clean up a room recreated by an unexpired self-hosted LiveKit
        // token. LiveKit Cloud rejects that replay through token revocation.
        "ended" => true,
        _ => {
            return Err(ApiError::conflict(
                "invalid_call_state",
                "call must be live or awaiting media cleanup",
            ));
        }
    };
    let room_name: String = row.try_get("livekit_room_name")?;
    let participant_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT user_id FROM call_memberships WHERE call_id=$1 UNION SELECT user_id FROM audience_sessions WHERE call_id=$1",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;

    close_livekit_room(&state, &room_name, &participant_ids).await?;
    if already_ended {
        return Ok(StatusCode::NO_CONTENT);
    }
    let changed =
        sqlx::query("UPDATE calls SET state='ended',ended_at=now() WHERE id=$1 AND state='ending'")
            .bind(id)
            .execute(&state.pool)
            .await?
            .rows_affected();
    if changed == 0 {
        return Err(ApiError::conflict(
            "invalid_call_state",
            "call is no longer awaiting media cleanup",
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}
#[utoipa::path(post, path="/v1/calls/{id}/ratings", request_body=RatingRequest, responses((status=204), (status=400, body=ErrorBody), (status=403, body=ErrorBody)))]
/// Store one eligible listener rating for a call.
pub async fn rate_call(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
    Json(body): Json<RatingRequest>,
) -> Result<StatusCode, ApiError> {
    if !(1..=5).contains(&body.rating) {
        return Err(ApiError::bad_request(
            "invalid_rating",
            "rating must be between 1 and 5",
        ));
    }
    let host_id: Option<Uuid> = sqlx::query_scalar("SELECT host_user_id FROM calls WHERE id=$1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let host_id = host_id.ok_or_else(|| ApiError::not_found("call"))?;
    if host_id == user.0 {
        return Err(ApiError::bad_request(
            "host_cannot_rate",
            "hosts cannot rate their own calls",
        ));
    }
    let participated: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM audience_sessions s JOIN calls c ON c.id=s.call_id JOIN call_memberships m ON m.call_id=s.call_id AND m.user_id=s.user_id AND m.role='listener' WHERE s.call_id=$1 AND s.user_id=$2 AND s.verified_at IS NOT NULL AND s.left_at IS NOT NULL AND c.state='ended')",
    )
    .bind(id)
    .bind(user.0)
    .fetch_one(&state.pool)
    .await?;
    if !participated {
        return Err(ApiError::forbidden("verified_participation_required"));
    }
    sqlx::query("INSERT INTO call_ratings(call_id,user_id,rating,would_return) VALUES($1,$2,$3,$3>=4) ON CONFLICT(call_id,user_id) DO UPDATE SET rating=$3,would_return=$3>=4").bind(id).bind(user.0).bind(body.rating as i16).execute(&state.pool).await?;
    Ok(StatusCode::NO_CONTENT)
}
#[utoipa::path(put, path="/v1/hosts/{id}/follow", responses((status=204), (status=400, body=ErrorBody), (status=404, body=ErrorBody)))]
/// Follow a user who has hosted at least one call.
pub async fn follow_host(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    u: UserId,
) -> Result<StatusCode, ApiError> {
    if id == u.0 {
        return Err(ApiError::bad_request(
            "self_follow",
            "cannot follow yourself",
        ));
    }
    if blocked_relationship(&s, u.0, id).await? {
        return Err(ApiError::forbidden("blocked_relationship"));
    }
    let is_host: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM calls WHERE host_user_id=$1)")
            .bind(id)
            .fetch_one(&s.pool)
            .await?;
    if !is_host {
        return Err(ApiError::not_found("host"));
    }
    sqlx::query("INSERT INTO follows(follower_user_id,followed_user_id) VALUES($1,$2) ON CONFLICT DO NOTHING").bind(u.0).bind(id).execute(&s.pool).await?;
    Ok(StatusCode::NO_CONTENT)
}
#[utoipa::path(delete, path="/v1/hosts/{id}/follow", responses((status=204), (status=401, body=ErrorBody)))]
/// Stop following a host.
pub async fn unfollow_host(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    u: UserId,
) -> Result<StatusCode, ApiError> {
    sqlx::query("DELETE FROM follows WHERE follower_user_id=$1 AND followed_user_id=$2")
        .bind(u.0)
        .bind(id)
        .execute(&s.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path="/v1/hosts/{id}/sponsorship-value", params(("id"=Uuid, Path)), responses((status=200, body=SponsorshipValueEstimate), (status=404, body=ErrorBody)))]
/// Estimate a host's sponsorship CPM from verified audience quality and loyalty.
pub async fn get_sponsorship_value(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    _user: UserId,
) -> Result<Json<SponsorshipValueEstimate>, ApiError> {
    let row = sqlx::query(SPONSORSHIP_VALUE_SELECT)
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("host"))?;
    let quality = host_quality_v1(QualitySignals {
        rating_sum: row.try_get("rating_sum")?,
        rating_count: row.try_get::<i64, _>("rating_count")? as u32,
        retention: row.try_get("retention")?,
        repeat_listeners: row.try_get("repeat_listener_rate")?,
        follows_earned: row.try_get::<i64, _>("follows_earned")? as u32,
        schedule_reliability: row.try_get("schedule_reliability")?,
        verified: row.try_get("verified")?,
        moderation_rate: row.try_get("moderation_rate")?,
        fraud_confidence: row.try_get("fraud_confidence")?,
    });
    let verified_unique_listeners: i64 = row.try_get("verified_unique_listeners")?;
    let components = sponsorship_value_v1(SponsorshipSignals {
        quality_score: quality.total,
        retention: quality.retention,
        repeat_listener_rate: quality.repeat_listeners,
        unique_verified_listeners: verified_unique_listeners.max(0) as u64,
        moderation_penalty: quality.moderation_penalty,
        fraud_penalty: quality.fraud_penalty,
    });
    Ok(Json(SponsorshipValueEstimate {
        host_id: id,
        formula_version: SPONSORSHIP_FORMULA_VERSION,
        measurement_status: "development_estimate",
        billable: false,
        currency: "USD",
        verified_unique_listeners,
        verified_listener_sessions: row.try_get("verified_listener_sessions")?,
        average_retention: quality.retention,
        repeat_listener_rate: quality.repeat_listeners,
        open_inventory_slots: row.try_get("open_inventory_slots")?,
        quality,
        components,
        disclaimer: "Audience-history estimate only; not an ad impression count, market price, offer, invoice, payout, or settlement.",
    }))
}

#[utoipa::path(put, path="/v1/users/{id}/block", params(("id"=Uuid, Path)), responses((status=204), (status=400, body=ErrorBody), (status=404, body=ErrorBody), (status=503, body=ErrorBody)))]
/// Block a user bidirectionally for discovery and call access.
pub async fn block_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
) -> Result<StatusCode, ApiError> {
    if id == user.0 {
        return Err(ApiError::bad_request("self_block", "cannot block yourself"));
    }
    let target_exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id=$1)")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    if !target_exists {
        return Err(ApiError::not_found("user"));
    }

    let mut tx = state.pool.begin().await?;
    let created = sqlx::query(
        "INSERT INTO user_blocks(blocker_user_id,blocked_user_id) VALUES($1,$2) ON CONFLICT DO NOTHING",
    )
    .bind(user.0)
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    sqlx::query(
        "DELETE FROM follows WHERE (follower_user_id=$1 AND followed_user_id=$2) OR (follower_user_id=$2 AND followed_user_id=$1)",
    )
    .bind(user.0)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    let affected = sqlx::query(
        "SELECT c.id call_id,c.livekit_room_name,CASE WHEN c.host_user_id=$1 THEN $2 ELSE $1 END participant_id FROM calls c WHERE c.state='live' AND ((c.host_user_id=$1 AND EXISTS(SELECT 1 FROM audience_sessions s WHERE s.call_id=c.id AND s.user_id=$2 AND s.left_at IS NULL)) OR (c.host_user_id=$2 AND EXISTS(SELECT 1 FROM audience_sessions s WHERE s.call_id=c.id AND s.user_id=$1 AND s.left_at IS NULL))) FOR UPDATE OF c",
    )
    .bind(user.0)
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let mut closed_sessions = 0_u64;
    for row in &affected {
        let call_id: Uuid = row.try_get("call_id")?;
        let participant_id: Uuid = row.try_get("participant_id")?;
        let room_name: String = row.try_get("livekit_room_name")?;
        sqlx::query(
            "INSERT INTO user_block_ejections(blocker_user_id,blocked_user_id,call_id,participant_user_id,room_name) VALUES($1,$2,$3,$4,$5) ON CONFLICT(blocker_user_id,blocked_user_id,call_id,participant_user_id) DO UPDATE SET room_name=EXCLUDED.room_name,completed_at=NULL,last_error=NULL",
        )
        .bind(user.0)
        .bind(id)
        .bind(call_id)
        .bind(participant_id)
        .bind(room_name)
        .execute(&mut *tx)
        .await?;
        closed_sessions += sqlx::query(
            "UPDATE audience_sessions SET left_at=now() WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL",
        )
        .bind(call_id)
        .bind(participant_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    }
    if created {
        sqlx::query(
            "INSERT INTO audit_events(actor_type,actor_user_id,action,subject_type,subject_id,metadata) VALUES('user',$1,'user.blocked','user',$2,$3)",
        )
        .bind(user.0)
        .bind(id)
        .bind(serde_json::json!({
            "closed_sessions": closed_sessions,
            "provider_ejections_queued": affected.len()
        }))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    let pending = sqlx::query(
        "SELECT call_id,room_name,participant_user_id FROM user_block_ejections WHERE blocker_user_id=$1 AND blocked_user_id=$2 AND completed_at IS NULL ORDER BY created_at,call_id",
    )
    .bind(user.0)
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let mut removal_failed = false;
    for row in pending {
        let call_id: Uuid = row.try_get("call_id")?;
        let room_name: String = row.try_get("room_name")?;
        let participant_id: Uuid = row.try_get("participant_user_id")?;
        match remove_livekit_participant(&state, &room_name, participant_id).await {
            Ok(()) => {
                sqlx::query(
                    "UPDATE user_block_ejections SET attempts=attempts+1,last_attempted_at=now(),completed_at=now(),last_error=NULL WHERE blocker_user_id=$1 AND blocked_user_id=$2 AND call_id=$3 AND participant_user_id=$4",
                )
                .bind(user.0)
                .bind(id)
                .bind(call_id)
                .bind(participant_id)
                .execute(&state.pool)
                .await?;
            }
            Err(error) => {
                removal_failed = true;
                sqlx::query(
                    "UPDATE user_block_ejections SET attempts=attempts+1,last_attempted_at=now(),last_error='livekit_unavailable' WHERE blocker_user_id=$1 AND blocked_user_id=$2 AND call_id=$3 AND participant_user_id=$4",
                )
                .bind(user.0)
                .bind(id)
                .bind(call_id)
                .bind(participant_id)
                .execute(&state.pool)
                .await?;
                tracing::warn!(
                    ?error,
                    %participant_id,
                    room_name,
                    "block persisted; LiveKit participant removal remains queued"
                );
            }
        }
    }
    if removal_failed {
        return Err(ApiError::service_unavailable(
            "block_ejection_pending",
            "the block is active but media removal is pending; retry shortly",
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path="/v1/users/{id}/block", params(("id"=Uuid, Path)), responses((status=204), (status=400, body=ErrorBody)))]
/// Remove the caller's block of another user.
pub async fn unblock_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    user: UserId,
) -> Result<StatusCode, ApiError> {
    if id == user.0 {
        return Err(ApiError::bad_request(
            "self_block",
            "cannot unblock yourself",
        ));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "DELETE FROM user_block_ejections WHERE blocker_user_id=$1 AND blocked_user_id=$2 AND completed_at IS NULL",
    )
    .bind(user.0)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    let deleted =
        sqlx::query("DELETE FROM user_blocks WHERE blocker_user_id=$1 AND blocked_user_id=$2")
            .bind(user.0)
            .bind(id)
            .execute(&mut *tx)
            .await?
            .rows_affected()
            == 1;
    if deleted {
        sqlx::query(
            "INSERT INTO audit_events(actor_type,actor_user_id,action,subject_type,subject_id) VALUES('user',$1,'user.unblocked','user',$2)",
        )
        .bind(user.0)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path="/v1/calls/{id}/reports", request_body=ReportRequest, responses((status=204), (status=400, body=ErrorBody)))]
/// Submit a trust-and-safety report about a call.
pub async fn report_call(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    u: UserId,
    Json(b): Json<ReportRequest>,
) -> Result<StatusCode, ApiError> {
    let reason = b.reason.trim();
    if !matches!(
        reason,
        "spam"
            | "harassment"
            | "hateful_content"
            | "sexual_content"
            | "dangerous_content"
            | "impersonation"
            | "inappropriate_content"
            | "other"
    ) {
        return Err(ApiError::bad_request(
            "invalid_reason",
            "reason is not an allowed report category",
        ));
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM calls WHERE id=$1)")
        .bind(id)
        .fetch_one(&s.pool)
        .await?;
    if !exists {
        return Err(ApiError::not_found("call"));
    }
    sqlx::query("INSERT INTO reports(id,call_id,reporter_user_id,category,details) VALUES($1,$2,$3,$4,$5) ON CONFLICT DO NOTHING")
    .bind(Uuid::new_v4())
    .bind(id)
    .bind(u.0)
    .bind(reason)
    .bind(b.details)
    .execute(&s.pool)
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn authorize_private(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    user: Uuid,
    input: &JoinRequest,
) -> Result<ParticipantRole, ApiError> {
    let locked_until: Option<OffsetDateTime> = sqlx::query_scalar(
        "SELECT locked_until FROM call_access_attempts WHERE call_id=$1 AND user_id=$2",
    )
    .bind(id)
    .bind(user)
    .fetch_optional(&mut **tx)
    .await?
    .flatten();
    if locked_until.is_some_and(|until| until > OffsetDateTime::now_utc()) {
        return Err(ApiError::too_many_requests(
            "call_access_locked",
            "too many failed access attempts; retry later",
        ));
    }
    if let Some(token) = input.invite_token.as_deref() {
        let role: Option<String> = sqlx::query_scalar("UPDATE call_invites SET use_count=use_count+1 WHERE call_id=$1 AND token_hash=$2 AND expires_at>now() AND revoked_at IS NULL AND use_count<max_uses RETURNING intended_role::text").bind(id).bind(token_hash(token)).fetch_optional(&mut **tx).await?;
        if let Some(role) = role {
            clear_access_attempts(tx, id, user).await?;
            return parse_role(&role);
        }
    }
    if let Some(code) = input.access_code.as_deref() {
        let hash: Option<String> =
            sqlx::query_scalar("SELECT code_hash FROM call_access_credentials WHERE call_id=$1")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?;
        if hash
            .as_deref()
            .is_some_and(|hash| verify_access_code(code, hash))
        {
            clear_access_attempts(tx, id, user).await?;
            return Ok(ParticipantRole::Listener);
        }
    }
    let locked_until: Option<OffsetDateTime> = sqlx::query_scalar(
        "INSERT INTO call_access_attempts(call_id,user_id,window_started_at,failed_attempts) VALUES($1,$2,now(),1) ON CONFLICT(call_id,user_id) DO UPDATE SET failed_attempts=CASE WHEN call_access_attempts.window_started_at<now()-interval '5 minutes' THEN 1 ELSE call_access_attempts.failed_attempts+1 END,window_started_at=CASE WHEN call_access_attempts.window_started_at<now()-interval '5 minutes' THEN now() ELSE call_access_attempts.window_started_at END,locked_until=CASE WHEN call_access_attempts.window_started_at>=now()-interval '5 minutes' AND call_access_attempts.failed_attempts+1>=5 THEN now()+interval '15 minutes' ELSE NULL END RETURNING locked_until",
    )
    .bind(id)
    .bind(user)
    .fetch_one(&mut **tx)
    .await?;
    if locked_until.is_some() {
        return Err(ApiError::too_many_requests(
            "call_access_locked",
            "too many failed access attempts; retry later",
        ));
    }
    Err(ApiError::forbidden("invalid_call_access"))
}

async fn clear_access_attempts(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    user: Uuid,
) -> Result<(), ApiError> {
    sqlx::query("DELETE FROM call_access_attempts WHERE call_id=$1 AND user_id=$2")
        .bind(id)
        .bind(user)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn close_livekit_room(
    s: &AppState,
    room_name: &str,
    participant_ids: &[Uuid],
) -> Result<(), ApiError> {
    // LiveKit defines this cutoff in Unix seconds. It is enforced by LiveKit Cloud;
    // self-hosted LiveKit disconnects the participant but cannot revoke a signed JWT.
    let revoke_token_ts = OffsetDateTime::now_utc().unix_timestamp();
    for participant_id in participant_ids {
        let result = s
            .livekit
            .room()
            .remove_participant_with_options(
                room_name,
                &participant_id.to_string(),
                RemoveParticipantOptions { revoke_token_ts },
            )
            .await;
        if let Err(error) = result
            && !service_not_found(&error)
        {
            return Err(livekit_unavailable(error, room_name));
        }
    }
    match s.livekit.room().delete_room(room_name).await {
        Ok(()) => Ok(()),
        Err(error) if service_not_found(&error) => Ok(()),
        Err(error) => Err(livekit_unavailable(error, room_name)),
    }
}

async fn remove_livekit_participant(
    state: &AppState,
    room_name: &str,
    participant_id: Uuid,
) -> Result<(), ApiError> {
    let revoke_token_ts = OffsetDateTime::now_utc().unix_timestamp();
    match state
        .livekit
        .room()
        .remove_participant_with_options(
            room_name,
            &participant_id.to_string(),
            RemoveParticipantOptions { revoke_token_ts },
        )
        .await
    {
        Ok(()) => Ok(()),
        Err(error) if service_not_found(&error) => Ok(()),
        Err(error) => Err(livekit_unavailable(error, room_name)),
    }
}

fn service_not_found(error: &ServiceError) -> bool {
    matches!(error, ServiceError::Twirp(ServerError::Twirp(code)) if code.code == ServerErrorCode::NOT_FOUND)
}

fn livekit_unavailable(error: ServiceError, room_name: &str) -> ApiError {
    tracing::error!(%error, room_name, "LiveKit room service request failed");
    ApiError::service_unavailable(
        "livekit_unavailable",
        "the media service is unavailable; retry shortly",
    )
}
async fn require_host(s: &AppState, id: Uuid, user: Uuid) -> Result<(), ApiError> {
    let ok: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM calls WHERE id=$1 AND host_user_id=$2)")
            .bind(id)
            .bind(user)
            .fetch_one(&s.pool)
            .await?;
    if ok {
        Ok(())
    } else {
        Err(ApiError::forbidden("host_required"))
    }
}
async fn blocked_relationship(s: &AppState, user: Uuid, other: Uuid) -> Result<bool, ApiError> {
    Ok(sqlx::query_scalar(BLOCKED_RELATIONSHIP_SQL)
        .bind(user)
        .bind(other)
        .fetch_one(&s.pool)
        .await?)
}
async fn transition(
    s: &AppState,
    id: Uuid,
    user: Uuid,
    from: &str,
    to: &str,
    time_col: &str,
) -> Result<(), ApiError> {
    require_host(s, id, user).await?;
    let n = match time_col {
        "started_at" => {
            sqlx::query("UPDATE calls SET state=$1::call_state,started_at=now() WHERE id=$2 AND state=$3::call_state")
                .bind(to)
                .bind(id)
                .bind(from)
                .execute(&s.pool)
                .await?
        }
        "ended_at" => {
            sqlx::query("UPDATE calls SET state=$1::call_state,ended_at=now() WHERE id=$2 AND state=$3::call_state")
                .bind(to)
                .bind(id)
                .bind(from)
                .execute(&s.pool)
                .await?
        }
        _ => return Err(ApiError::internal("invalid transition")),
    }
    .rows_affected();
    if n == 0 {
        Err(ApiError::conflict(
            "invalid_call_state",
            format!("call must be {from}"),
        ))
    } else {
        Ok(())
    }
}
async fn call_row(s: &AppState, id: Uuid) -> Result<Option<sqlx::postgres::PgRow>, ApiError> {
    Ok(sqlx::query(CALL_SELECT_ONE)
        .bind(id)
        .fetch_optional(&s.pool)
        .await?)
}
fn call_from_row(r: &sqlx::postgres::PgRow) -> Result<Call, ApiError> {
    let signals = QualitySignals {
        rating_sum: r.try_get("rating_sum")?,
        rating_count: r.try_get::<i64, _>("rating_count")? as u32,
        retention: r.try_get("retention")?,
        repeat_listeners: r.try_get("repeat_listeners")?,
        follows_earned: r.try_get::<i64, _>("follows_earned")? as u32,
        schedule_reliability: r.try_get("schedule_reliability")?,
        verified: r.try_get("verified")?,
        moderation_rate: r.try_get("moderation_rate")?,
        fraud_confidence: r.try_get("fraud_confidence")?,
    };
    Ok(Call {
        id: r.try_get("id")?,
        host_id: r.try_get("host_id")?,
        title: r.try_get("title")?,
        description: r.try_get("description")?,
        visibility: match r.try_get::<String, _>("access")?.as_str() {
            "public" => Visibility::Public,
            "private" | "invite_only" => Visibility::Private,
            _ => return Err(ApiError::internal("invalid access")),
        },
        state: match r.try_get::<String, _>("state")?.as_str() {
            "scheduled" => CallState::Scheduled,
            "live" => CallState::Live,
            "ending" => CallState::Ending,
            "ended" => CallState::Ended,
            _ => return Err(ApiError::internal("invalid state")),
        },
        scheduled_at: r.try_get("scheduled_at")?,
        started_at: r.try_get("started_at")?,
        ended_at: r.try_get("ended_at")?,
        participant_count: r.try_get("participant_count")?,
        ranking: host_quality_v1(signals),
    })
}
fn hash_access_code(code: &str) -> Result<String, ApiError> {
    use argon2::{PasswordHasher, password_hash::SaltString};
    let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes()).map_err(ApiError::internal)?;
    Argon2::default()
        .hash_password(code.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(ApiError::internal)
}
fn verify_access_code(code: &str, hash: &str) -> bool {
    PasswordHash::new(hash).ok().is_some_and(|h| {
        Argon2::default()
            .verify_password(code.as_bytes(), &h)
            .is_ok()
    })
}
fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
fn room_name(id: Uuid) -> String {
    format!("call-{id}")
}
fn room_grants(role: ParticipantRole, room: &str) -> VideoGrants {
    let can_publish = role != ParticipantRole::Listener;
    VideoGrants {
        room_join: true,
        room: room.to_owned(),
        can_subscribe: true,
        can_publish,
        can_publish_data: can_publish,
        can_publish_sources: if can_publish {
            vec!["microphone".to_owned()]
        } else {
            Vec::new()
        },
        ..Default::default()
    }
}
fn enum_name(v: Visibility) -> &'static str {
    match v {
        Visibility::Public => "public",
        Visibility::Private => "private",
    }
}
fn role_name(v: ParticipantRole) -> &'static str {
    match v {
        ParticipantRole::Host => "host",
        ParticipantRole::Cohost => "cohost",
        ParticipantRole::Speaker => "speaker",
        ParticipantRole::Listener => "listener",
    }
}
fn parse_role(v: &str) -> Result<ParticipantRole, ApiError> {
    match v {
        "host" => Ok(ParticipantRole::Host),
        "cohost" => Ok(ParticipantRole::Cohost),
        "speaker" => Ok(ParticipantRole::Speaker),
        "listener" => Ok(ParticipantRole::Listener),
        _ => Err(ApiError::internal("invalid participant role")),
    }
}
fn optional_user(state: &AppState, headers: &HeaderMap) -> Result<Option<UserId>, ApiError> {
    let Some(value) = headers.get("x-guphup-dev-user") else {
        return Ok(None);
    };
    if !state.config.dev_auth_enabled {
        return Err(ApiError::unauthorized());
    }
    let value = value.to_str().map_err(|_| {
        ApiError::bad_request("invalid_dev_user", "X-Guphup-Dev-User must be a UUID")
    })?;
    let id = Uuid::parse_str(value).map_err(|_| {
        ApiError::bad_request("invalid_dev_user", "X-Guphup-Dev-User must be a UUID")
    })?;
    Ok(Some(UserId(id)))
}

const CALL_SELECT_DISCOVERY: &str = r#"
SELECT c.id,c.host_user_id host_id,c.title,c.description,c.access::text access,c.state::text state,
 c.scheduled_for scheduled_at,c.started_at,c.ended_at,
 (SELECT count(*) FROM audience_sessions s WHERE s.call_id=c.id AND s.left_at IS NULL AND s.verified_at IS NOT NULL)::int8 participant_count,
 COALESCE((SELECT sum(r.rating)::float8 FROM call_ratings r JOIN calls rc ON rc.id=r.call_id WHERE rc.host_user_id=c.host_user_id),0)::float8 rating_sum,
 COALESCE((SELECT count(*) FROM call_ratings r JOIN calls rc ON rc.id=r.call_id WHERE rc.host_user_id=c.host_user_id),0)::int8 rating_count,
 COALESCE((SELECT avg(LEAST(GREATEST(EXTRACT(EPOCH FROM (COALESCE(s.left_at,now())-s.joined_at))/NULLIF(EXTRACT(EPOCH FROM (COALESCE(sc.ended_at,now())-sc.started_at)),0),0),1))::float8 FROM audience_sessions s JOIN calls sc ON sc.id=s.call_id WHERE sc.host_user_id=c.host_user_id AND sc.started_at IS NOT NULL AND s.user_id<>sc.host_user_id AND s.verified_at IS NOT NULL),0)::float8 retention,
 COALESCE((SELECT avg(CASE WHEN x.n>1 THEN 1.0 ELSE 0.0 END)::float8 FROM (SELECT s.user_id,count(DISTINCT s.call_id) n FROM audience_sessions s JOIN calls sc ON sc.id=s.call_id WHERE sc.host_user_id=c.host_user_id AND s.user_id<>sc.host_user_id AND s.verified_at IS NOT NULL GROUP BY s.user_id)x),0)::float8 repeat_listeners,
 (SELECT count(*) FROM follows f WHERE f.followed_user_id=c.host_user_id)::int8 follows_earned,
 COALESCE((SELECT avg(CASE WHEN hc.state IN ('live','ending','ended') THEN 1.0 ELSE 0.0 END)::float8 FROM calls hc WHERE hc.host_user_id=c.host_user_id AND hc.scheduled_for IS NOT NULL AND hc.scheduled_for<=now()),1)::float8 schedule_reliability,
 EXISTS(SELECT 1 FROM provider_identities p WHERE p.user_id=c.host_user_id) verified,
 COALESCE((SELECT count(*)::float8/NULLIF((SELECT count(*) FROM calls z WHERE z.host_user_id=c.host_user_id),0) FROM moderation_actions ma WHERE ma.subject_user_id=c.host_user_id AND ma.reversed_at IS NULL),0)::float8 moderation_rate,
 COALESCE((SELECT avg(s.fraud_score)::float8 FROM audience_sessions s JOIN calls sc ON sc.id=s.call_id WHERE sc.host_user_id=c.host_user_id AND s.verified_at IS NOT NULL),0)::float8 fraud_confidence
FROM calls c
WHERE ((
  c.state IN ('scheduled','live')
  AND (
    c.access='public'
    OR (
      $1::uuid IS NOT NULL
      AND (
        c.host_user_id=$1
        OR EXISTS(SELECT 1 FROM call_memberships m WHERE m.call_id=c.id AND m.user_id=$1)
      )
    )
  )
)
OR (c.state='ending' AND c.host_user_id=$1))
AND (
  $1::uuid IS NULL
  OR c.host_user_id=$1
  OR NOT EXISTS(
    SELECT 1 FROM user_blocks b
    WHERE (b.blocker_user_id=$1 AND b.blocked_user_id=c.host_user_id)
       OR (b.blocker_user_id=c.host_user_id AND b.blocked_user_id=$1)
  )
)"#;

const BLOCKED_RELATIONSHIP_SQL: &str = r#"
SELECT EXISTS(
  SELECT 1 FROM user_blocks
  WHERE (blocker_user_id=$1 AND blocked_user_id=$2)
     OR (blocker_user_id=$2 AND blocked_user_id=$1)
)"#;

const SPONSORSHIP_VALUE_SELECT: &str = r#"
SELECT
 COALESCE((SELECT sum(r.rating)::float8 FROM call_ratings r JOIN calls c ON c.id=r.call_id WHERE c.host_user_id=u.id),0)::float8 rating_sum,
 (SELECT count(*) FROM call_ratings r JOIN calls c ON c.id=r.call_id WHERE c.host_user_id=u.id)::int8 rating_count,
 COALESCE((SELECT avg(LEAST(GREATEST(EXTRACT(EPOCH FROM (LEAST(COALESCE(s.left_at,c.ended_at),c.ended_at)-GREATEST(s.joined_at,c.started_at)))/NULLIF(EXTRACT(EPOCH FROM (c.ended_at-c.started_at)),0),0),1))::float8 FROM audience_sessions s JOIN calls c ON c.id=s.call_id WHERE c.host_user_id=u.id AND c.started_at IS NOT NULL AND c.ended_at IS NOT NULL AND s.user_id<>u.id AND s.verified_at IS NOT NULL),0)::float8 retention,
 COALESCE((SELECT avg(CASE WHEN x.call_count>1 THEN 1.0 ELSE 0.0 END)::float8 FROM (SELECT s.user_id,count(DISTINCT s.call_id) call_count FROM audience_sessions s JOIN calls c ON c.id=s.call_id WHERE c.host_user_id=u.id AND s.user_id<>u.id AND s.verified_at IS NOT NULL GROUP BY s.user_id)x),0)::float8 repeat_listener_rate,
 (SELECT count(*) FROM follows f WHERE f.followed_user_id=u.id)::int8 follows_earned,
 COALESCE((SELECT avg(CASE WHEN c.state IN ('live','ending','ended') THEN 1.0 ELSE 0.0 END)::float8 FROM calls c WHERE c.host_user_id=u.id AND c.scheduled_for IS NOT NULL AND c.scheduled_for<=now()),1)::float8 schedule_reliability,
 EXISTS(SELECT 1 FROM provider_identities p WHERE p.user_id=u.id) verified,
 COALESCE((SELECT count(*)::float8/NULLIF((SELECT count(*) FROM calls c WHERE c.host_user_id=u.id),0) FROM moderation_actions ma WHERE ma.subject_user_id=u.id AND ma.reversed_at IS NULL),0)::float8 moderation_rate,
 COALESCE((SELECT avg(s.fraud_score)::float8 FROM audience_sessions s JOIN calls c ON c.id=s.call_id WHERE c.host_user_id=u.id AND s.user_id<>u.id AND s.verified_at IS NOT NULL),0)::float8 fraud_confidence,
 (SELECT count(DISTINCT s.user_id) FROM audience_sessions s JOIN calls c ON c.id=s.call_id WHERE c.host_user_id=u.id AND s.user_id<>u.id AND s.verified_at IS NOT NULL)::int8 verified_unique_listeners,
 (SELECT count(*) FROM audience_sessions s JOIN calls c ON c.id=s.call_id WHERE c.host_user_id=u.id AND s.user_id<>u.id AND s.verified_at IS NOT NULL)::int8 verified_listener_sessions,
 (SELECT count(*) FROM ad_inventory i JOIN calls c ON c.id=i.call_id WHERE c.host_user_id=u.id AND i.available_at>=now() AND NOT EXISTS(SELECT 1 FROM ad_reservations r WHERE r.inventory_id=i.id AND r.state IN ('held','confirmed')))::int8 open_inventory_slots
FROM users u
WHERE u.id=$1 AND EXISTS(SELECT 1 FROM calls c WHERE c.host_user_id=u.id)
"#;
const CALL_SELECT_ONE: &str = r#"
SELECT c.id,c.host_user_id host_id,c.title,c.description,c.access::text access,c.state::text state,
 c.scheduled_for scheduled_at,c.started_at,c.ended_at,
 (SELECT count(*) FROM audience_sessions s WHERE s.call_id=c.id AND s.left_at IS NULL AND s.verified_at IS NOT NULL)::int8 participant_count,
 COALESCE((SELECT sum(r.rating)::float8 FROM call_ratings r JOIN calls rc ON rc.id=r.call_id WHERE rc.host_user_id=c.host_user_id),0)::float8 rating_sum,
 COALESCE((SELECT count(*) FROM call_ratings r JOIN calls rc ON rc.id=r.call_id WHERE rc.host_user_id=c.host_user_id),0)::int8 rating_count,
 COALESCE((SELECT avg(LEAST(GREATEST(EXTRACT(EPOCH FROM (COALESCE(s.left_at,now())-s.joined_at))/NULLIF(EXTRACT(EPOCH FROM (COALESCE(sc.ended_at,now())-sc.started_at)),0),0),1))::float8 FROM audience_sessions s JOIN calls sc ON sc.id=s.call_id WHERE sc.host_user_id=c.host_user_id AND sc.started_at IS NOT NULL AND s.user_id<>sc.host_user_id AND s.verified_at IS NOT NULL),0)::float8 retention,
 COALESCE((SELECT avg(CASE WHEN x.n>1 THEN 1.0 ELSE 0.0 END)::float8 FROM (SELECT s.user_id,count(DISTINCT s.call_id) n FROM audience_sessions s JOIN calls sc ON sc.id=s.call_id WHERE sc.host_user_id=c.host_user_id AND s.user_id<>sc.host_user_id AND s.verified_at IS NOT NULL GROUP BY s.user_id)x),0)::float8 repeat_listeners,
 (SELECT count(*) FROM follows f WHERE f.followed_user_id=c.host_user_id)::int8 follows_earned,
 COALESCE((SELECT avg(CASE WHEN hc.state IN ('live','ending','ended') THEN 1.0 ELSE 0.0 END)::float8 FROM calls hc WHERE hc.host_user_id=c.host_user_id AND hc.scheduled_for IS NOT NULL AND hc.scheduled_for<=now()),1)::float8 schedule_reliability,
 EXISTS(SELECT 1 FROM provider_identities p WHERE p.user_id=c.host_user_id) verified,
 COALESCE((SELECT count(*)::float8/NULLIF((SELECT count(*) FROM calls z WHERE z.host_user_id=c.host_user_id),0) FROM moderation_actions ma WHERE ma.subject_user_id=c.host_user_id AND ma.reversed_at IS NULL),0)::float8 moderation_rate,
 COALESCE((SELECT avg(s.fraud_score)::float8 FROM audience_sessions s JOIN calls sc ON sc.id=s.call_id WHERE sc.host_user_id=c.host_user_id AND s.user_id<>sc.host_user_id AND s.verified_at IS NOT NULL),0)::float8 fraud_confidence
FROM calls c WHERE c.id=$1"#;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn access_codes_verify_without_plaintext_storage() {
        let h = hash_access_code("correct horse").unwrap();
        assert!(verify_access_code("correct horse", &h));
        assert!(!verify_access_code("wrong", &h));
        assert!(!h.contains("correct horse"));
    }
    #[test]
    fn listener_cannot_publish() {
        let grants = room_grants(ParticipantRole::Listener, "room");
        assert!(!grants.can_publish);
        assert!(!grants.can_publish_data);
        assert!(grants.can_publish_sources.is_empty());
    }
    #[test]
    fn host_can_publish_microphone_only() {
        let grants = room_grants(ParticipantRole::Host, "room");
        assert!(grants.can_publish);
        assert!(grants.can_publish_data);
        assert_eq!(grants.can_publish_sources, ["microphone"]);
    }
    #[test]
    fn lifecycle_states_are_distinct() {
        assert_ne!(CallState::Scheduled, CallState::Live);
        assert_ne!(CallState::Live, CallState::Ending);
        assert_ne!(CallState::Ending, CallState::Ended);
        assert_ne!(CallState::Live, CallState::Ended);
    }
    #[test]
    fn immediate_call_accepts_omitted_schedule_from_swift_encoder() {
        let call: CreateCall = serde_json::from_str(
            r#"{"title":"Now","visibility":"public","description":null,"access_code":null}"#,
        )
        .unwrap();
        assert_eq!(call.scheduled_at, None);
    }
}
