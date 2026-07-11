use crate::{AppState, error::ApiError};
use axum::{extract::FromRequestParts, http::request::Parts};
use uuid::Uuid;

#[derive(Clone, Copy, Debug)]
pub struct UserId(pub Uuid);

impl FromRequestParts<AppState> for UserId {
    type Rejection = ApiError;
    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if !state.config.dev_auth_enabled {
            return Err(ApiError::unauthorized());
        }
        let value = parts
            .headers
            .get("x-guphup-dev-user")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(ApiError::unauthorized)?;
        Uuid::parse_str(value).map(UserId).map_err(|_| {
            ApiError::bad_request("invalid_dev_user", "X-Guphup-Dev-User must be a UUID")
        })
    }
}
