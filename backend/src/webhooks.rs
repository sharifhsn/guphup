use crate::{
    AppState,
    error::{ApiError, ErrorBody},
};
use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
};
use livekit_api::{access_token::TokenVerifier, webhooks::WebhookReceiver};
use secrecy::ExposeSecret;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

const MAX_WEBHOOK_BYTES: usize = 256 * 1024;

#[utoipa::path(
    post,
    path = "/v1/webhooks/livekit",
    security(()),
    request_body(content = String, content_type = "application/webhook+json"),
    responses(
        (status = 204, description = "Verified event reconciled or already processed"),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody)
    )
)]
/// Verify and idempotently reconcile a raw LiveKit provider webhook.
pub async fn receive_livekit_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    if body.len() > MAX_WEBHOOK_BYTES {
        return Err(ApiError::bad_request(
            "webhook_too_large",
            "webhook body exceeds 256 KiB",
        ));
    }
    let body = std::str::from_utf8(&body)
        .map_err(|_| ApiError::bad_request("invalid_webhook_body", "webhook body must be UTF-8"))?;
    let authorization = headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(ApiError::unauthorized)?;
    let token = authorization
        .strip_prefix("Bearer ")
        .or_else(|| authorization.strip_prefix("bearer "))
        .unwrap_or(authorization);
    let receiver = WebhookReceiver::new(TokenVerifier::with_api_key(
        &state.config.livekit_api_key,
        state.config.livekit_api_secret.expose_secret(),
    ));
    let event = receiver.receive(body, token).map_err(|error| {
        tracing::warn!(%error, "rejected LiveKit webhook");
        ApiError::unauthorized()
    })?;

    if event.id.is_empty() || event.id.chars().count() > 128 {
        return Err(ApiError::bad_request(
            "invalid_webhook_event_id",
            "LiveKit webhook event ID is missing or too long",
        ));
    }
    if event.event.is_empty() || event.event.chars().count() > 64 {
        return Err(ApiError::bad_request(
            "invalid_webhook_event_type",
            "LiveKit webhook event type is missing or too long",
        ));
    }
    let provider_created_at =
        OffsetDateTime::from_unix_timestamp(event.created_at).map_err(|_| {
            ApiError::bad_request(
                "invalid_webhook_timestamp",
                "LiveKit webhook timestamp is invalid",
            )
        })?;
    let room_name = event
        .room
        .as_ref()
        .map(|room| room.name.as_str())
        .filter(|name| !name.is_empty() && name.chars().count() <= 128)
        .map(str::to_owned);
    let participant_identity = event
        .participant
        .as_ref()
        .map(|participant| participant.identity.as_str())
        .filter(|identity| !identity.is_empty() && identity.chars().count() <= 256)
        .map(str::to_owned);
    let disconnect_reason = event
        .participant
        .as_ref()
        .map(|participant| participant.disconnect_reason);
    let room_sid = event
        .room
        .as_ref()
        .map(|room| room.sid.as_str())
        .filter(|sid| !sid.is_empty() && sid.chars().count() <= 256)
        .map(str::to_owned);
    let participant_sid = event
        .participant
        .as_ref()
        .map(|participant| participant.sid.as_str())
        .filter(|sid| !sid.is_empty() && sid.chars().count() <= 256)
        .map(str::to_owned);

    let mut tx = state.pool.begin().await?;
    let call_id: Option<Uuid> = if let Some(room_name) = room_name.as_deref() {
        sqlx::query_scalar("SELECT id FROM calls WHERE livekit_room_name=$1")
            .bind(room_name)
            .fetch_optional(&mut *tx)
            .await?
    } else {
        None
    };
    let participant_user_id: Option<Uuid> = if let Some(candidate) = participant_identity
        .as_deref()
        .and_then(|identity| Uuid::parse_str(identity).ok())
    {
        sqlx::query_scalar("SELECT id FROM users WHERE id=$1")
            .bind(candidate)
            .fetch_optional(&mut *tx)
            .await?
    } else {
        None
    };
    let metadata = json!({
        "room_sid": room_sid,
        "participant_sid": participant_sid,
    });
    let inserted: Option<String> = sqlx::query_scalar(
        "INSERT INTO livekit_webhook_events(event_id,event_type,call_id,room_name,participant_identity,participant_user_id,participant_sid,room_sid,disconnect_reason,provider_created_at,metadata) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) ON CONFLICT(event_id) DO NOTHING RETURNING event_id",
    )
    .bind(&event.id)
    .bind(&event.event)
    .bind(call_id)
    .bind(room_name.as_deref())
    .bind(participant_identity.as_deref())
    .bind(participant_user_id)
    .bind(participant_sid.as_deref())
    .bind(room_sid.as_deref())
    .bind(disconnect_reason)
    .bind(provider_created_at)
    .bind(metadata.clone())
    .fetch_optional(&mut *tx)
    .await?;
    if inserted.is_none() {
        tx.commit().await?;
        return Ok(StatusCode::NO_CONTENT);
    }

    if let Some(call_id) = call_id {
        match event.event.as_str() {
            "participant_joined" => {
                if let Some(user_id) = participant_user_id {
                    if let Some(participant_sid) = participant_sid.as_deref() {
                        let existing_session: Option<Uuid> = sqlx::query_scalar(
                            "SELECT id FROM audience_sessions WHERE call_id=$1 AND user_id=$2 AND livekit_participant_sid=$3",
                        )
                        .bind(call_id)
                        .bind(user_id)
                        .bind(participant_sid)
                        .fetch_optional(&mut *tx)
                        .await?;
                        let session_id: Option<Uuid> = if let Some(session_id) = existing_session {
                            sqlx::query_scalar(
                                "UPDATE audience_sessions SET livekit_room_sid=COALESCE(livekit_room_sid,$3),verified_at=COALESCE(verified_at,GREATEST(joined_at,$2)),verification_method=COALESCE(verification_method,'livekit_webhook') WHERE id=$1 RETURNING id",
                            )
                            .bind(session_id)
                            .bind(provider_created_at)
                            .bind(room_sid.as_deref())
                            .fetch_optional(&mut *tx)
                            .await?
                        } else {
                            sqlx::query_scalar(
                                "UPDATE audience_sessions SET livekit_participant_sid=$4,livekit_room_sid=COALESCE(livekit_room_sid,$5),verified_at=COALESCE(verified_at,GREATEST(joined_at,$3)),verification_method=COALESCE(verification_method,'livekit_webhook') WHERE id=(SELECT id FROM audience_sessions WHERE call_id=$1 AND user_id=$2 AND livekit_participant_sid IS NULL AND joined_at<=$3+interval '2 seconds' AND (left_at IS NULL OR left_at>=$3-interval '2 seconds') ORDER BY joined_at,id LIMIT 1) RETURNING id",
                            )
                            .bind(call_id)
                            .bind(user_id)
                            .bind(provider_created_at)
                            .bind(participant_sid)
                            .bind(room_sid.as_deref())
                            .fetch_optional(&mut *tx)
                            .await?
                        };
                        if let Some(session_id) = session_id {
                            let provider_left_at: Option<OffsetDateTime> = sqlx::query_scalar(
                                "SELECT max(provider_created_at) FROM livekit_webhook_events WHERE call_id=$1 AND participant_sid=$2 AND event_type IN ('participant_left','participant_connection_aborted') AND provider_created_at>=$3-interval '2 seconds' AND ($4::text IS NULL OR room_sid=$4)",
                            )
                            .bind(call_id)
                            .bind(participant_sid)
                            .bind(provider_created_at)
                            .bind(room_sid.as_deref())
                            .fetch_one(&mut *tx)
                            .await?;
                            if let Some(provider_left_at) = provider_left_at {
                                sqlx::query(
                                    "UPDATE audience_sessions SET left_at=COALESCE(left_at,GREATEST(joined_at,$2)) WHERE id=$1",
                                )
                                .bind(session_id)
                                .bind(provider_left_at)
                                .execute(&mut *tx)
                                .await?;
                            }
                        }
                    } else {
                        sqlx::query(
                            "UPDATE audience_sessions SET verified_at=COALESCE(verified_at,GREATEST(joined_at,$3)),verification_method=COALESCE(verification_method,'livekit_webhook') WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL AND joined_at<=$3+interval '2 seconds'",
                        )
                        .bind(call_id)
                        .bind(user_id)
                        .bind(provider_created_at)
                        .execute(&mut *tx)
                        .await?;
                    }
                }
            }
            "participant_left" | "participant_connection_aborted" => {
                if let Some(user_id) = participant_user_id {
                    if let Some(participant_sid) = participant_sid.as_deref() {
                        sqlx::query(
                            "UPDATE audience_sessions SET left_at=COALESCE(left_at,GREATEST(joined_at,$3)) WHERE call_id=$1 AND user_id=$2 AND livekit_participant_sid=$4 AND left_at IS NULL AND joined_at<=$3+interval '2 seconds' AND ($5::text IS NULL OR livekit_room_sid=$5)",
                        )
                        .bind(call_id)
                        .bind(user_id)
                        .bind(provider_created_at)
                        .bind(participant_sid)
                        .bind(room_sid.as_deref())
                        .execute(&mut *tx)
                        .await?;
                    } else if let Some(room_sid) = room_sid.as_deref() {
                        sqlx::query(
                            "UPDATE audience_sessions SET left_at=COALESCE(left_at,GREATEST(joined_at,$3)) WHERE call_id=$1 AND user_id=$2 AND livekit_room_sid=$4 AND left_at IS NULL AND joined_at<=$3+interval '2 seconds'",
                        )
                        .bind(call_id)
                        .bind(user_id)
                        .bind(provider_created_at)
                        .bind(room_sid)
                        .execute(&mut *tx)
                        .await?;
                    }
                }
            }
            "room_finished" => {
                if let Some(room_sid) = room_sid.as_deref() {
                    sqlx::query(
                        "UPDATE audience_sessions SET left_at=COALESCE(left_at,GREATEST(joined_at,$2)) WHERE call_id=$1 AND livekit_room_sid=$3 AND left_at IS NULL AND joined_at<=$2+interval '2 seconds'",
                    )
                    .bind(call_id)
                    .bind(provider_created_at)
                    .bind(room_sid)
                    .execute(&mut *tx)
                    .await?;
                }
            }
            _ => {}
        }
    }

    sqlx::query(
        "INSERT INTO audit_events(actor_type,action,subject_type,subject_id,metadata) VALUES('system',$1,'call',$2,$3)",
    )
    .bind(format!("livekit.{}", event.event))
    .bind(call_id)
    .bind(json!({
        "provider_event_id": event.id,
        "room_name": room_name,
        "participant_identity": participant_identity,
        "disconnect_reason": disconnect_reason,
        "provider_created_at": provider_created_at,
    }))
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE livekit_webhook_events SET processed_at=now() WHERE event_id=$1")
        .bind(&event.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    tracing::info!(event_id=%event.id, event_type=%event.event, ?call_id, "reconciled LiveKit webhook");
    Ok(StatusCode::NO_CONTENT)
}
