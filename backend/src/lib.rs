pub mod advertising;
pub mod api;
pub mod auth;
pub mod config;
pub mod error;
pub mod ranking;
pub mod webhooks;

use api::*;
use axum::{
    Json, Router,
    http::{HeaderName, StatusCode},
    routing::{get, post, put},
};
use config::Config;
use livekit_api::services::LiveKitApi;
use secrecy::ExposeSecret;
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use utoipa::OpenApi;
use webhooks::receive_livekit_webhook;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub livekit: Arc<LiveKitApi>,
    metrics: Arc<Metrics>,
}
#[derive(Default)]
struct Metrics {
    requests: AtomicU64,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config) -> Self {
        let livekit = LiveKitApi::with_api_key(
            &config.livekit_api_url,
            &config.livekit_api_key,
            config.livekit_api_secret.expose_secret(),
        );
        Self {
            pool,
            config: Arc::new(config),
            livekit: Arc::new(livekit),
            metrics: Arc::new(Metrics::default()),
        }
    }
    pub fn connect_lazy(config: Config) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(Duration::from_secs(5))
            .connect_lazy(config.database_url())?;
        Ok(Self::new(pool, config))
    }
}

pub fn router(state: AppState) -> Router {
    let request_id = HeaderName::from_static("x-request-id");
    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .route("/metrics", get(metrics))
        .route("/openapi.json", get(openapi))
        .route("/v1/webhooks/livekit", post(receive_livekit_webhook))
        .route("/v1/calls", get(discover_calls).post(create_call))
        .route("/v1/calls/{id}", get(get_call))
        .route("/v1/calls/{id}/start", post(start_call))
        .route("/v1/calls/{id}/invites", post(create_invite))
        .route("/v1/calls/{id}/join", post(join_call))
        .route("/v1/calls/{id}/participation", get(get_participation))
        .route("/v1/calls/{id}/presence", post(confirm_presence))
        .route("/v1/calls/{id}/leave", post(leave_call))
        .route("/v1/calls/{id}/end", post(end_call))
        .route("/v1/calls/{id}/ratings", post(rate_call))
        .route("/v1/calls/{id}/reports", post(report_call))
        .route(
            "/v1/hosts/{id}/follow",
            put(follow_host).delete(unfollow_host),
        )
        .route(
            "/v1/hosts/{id}/sponsorship-value",
            get(get_sponsorship_value),
        )
        .route("/v1/users/{id}/block", put(block_user).delete(unblock_user))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            count_requests,
        ))
        .layer(PropagateRequestIdLayer::new(request_id.clone()))
        .layer(SetRequestIdLayer::new(request_id, MakeRequestUuid))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn count_requests(
    axum::extract::State(state): axum::extract::State<AppState>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    state.metrics.requests.fetch_add(1, Ordering::Relaxed);
    next.run(request).await
}
async fn live() -> (StatusCode, Json<Value>) {
    (StatusCode::OK, Json(json!({"status":"ok"})))
}
async fn ready(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> (StatusCode, Json<Value>) {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
    {
        Ok(_) => (StatusCode::OK, Json(json!({"status":"ready"}))),
        Err(error) => {
            tracing::warn!(%error,"readiness check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"status":"not_ready"})),
            )
        }
    }
}
async fn metrics(axum::extract::State(state): axum::extract::State<AppState>) -> String {
    format!(
        "# TYPE guphup_http_requests_total counter\nguphup_http_requests_total {}\n",
        state.metrics.requests.load(Ordering::Relaxed)
    )
}
async fn openapi() -> Json<Value> {
    Json(serde_json::to_value(ApiDoc::openapi()).unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;
    #[tokio::test]
    async fn liveness_does_not_require_database() {
        let app = router(AppState::connect_lazy(Config::test()).unwrap());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health/live")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(&body[..], br#"{"status":"ok"}"#);
    }
    #[tokio::test]
    async fn openapi_is_available_without_database() {
        let app = router(AppState::connect_lazy(Config::test()).unwrap());
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
