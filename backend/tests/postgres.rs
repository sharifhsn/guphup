use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use guphup_control_plane::{
    AppState, MIGRATOR,
    config::{Config, Environment},
    router,
};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

async fn send(
    app: &Router,
    method: Method,
    path: &str,
    user: Option<Uuid>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(path);
    if let Some(user) = user {
        request = request.header("X-Guphup-Dev-User", user.to_string());
    }
    let body = if let Some(value) = body {
        request = request.header("Content-Type", "application/json");
        Body::from(value.to_string())
    } else {
        Body::empty()
    };
    let response = app
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1_000_000).await.unwrap();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, value)
}

#[tokio::test]
async fn migrations_and_private_api_flow_work_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("skipping PostgreSQL integration test: TEST_DATABASE_URL is unset");
        return;
    };
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("connect to TEST_DATABASE_URL");
    MIGRATOR
        .run(&pool)
        .await
        .expect("apply embedded migrations");

    let alice = Uuid::new_v4();
    let bob = Uuid::new_v4();
    let charlie = Uuid::new_v4();
    for (id, prefix) in [(alice, "a"), (bob, "b"), (charlie, "c")] {
        sqlx::query("INSERT INTO users(id,handle,display_name) VALUES($1,$2,$3)")
            .bind(id)
            .bind(format!("{prefix}_{}", &id.simple().to_string()[..12]))
            .bind(format!("Test {prefix}"))
            .execute(&pool)
            .await
            .unwrap();
    }

    let config = Config {
        bind: "127.0.0.1:0".parse().unwrap(),
        database_url: url.into(),
        public_base_url: "http://localhost".into(),
        livekit_url: "wss://livekit.invalid".into(),
        livekit_api_url: "wss://livekit.invalid".into(),
        livekit_api_key: "test-key".into(),
        livekit_api_secret: "test-secret".into(),
        environment: Environment::Test,
        dev_auth_enabled: true,
    };
    let app = router(AppState::new(pool.clone(), config));

    let (status, created) = send(
        &app,
        Method::POST,
        "/v1/calls",
        Some(alice),
        Some(json!({
            "title": "Private integration call",
            "description": null,
            "visibility": "private",
            "scheduled_at": "2030-01-01T12:00:00Z",
            "access_code": "correct-code"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let call_id = created["id"].as_str().unwrap();
    assert_eq!(created["state"], "scheduled");
    assert!(created["scheduled_at"].as_str().unwrap().contains('T'));

    let (status, discovery) = send(&app, Method::GET, "/v1/calls", Some(bob), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !discovery
            .as_array()
            .unwrap()
            .iter()
            .any(|call| call["id"] == call_id)
    );

    let (status, _) = send(
        &app,
        Method::GET,
        &format!("/v1/calls/{call_id}"),
        Some(bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/start"),
        Some(alice),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/join"),
        Some(bob),
        Some(json!({"access_code":"wrong","invite_token":null})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, invite) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/invites"),
        Some(alice),
        Some(json!({"role":"speaker"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{invite}");
    let invite_token = invite["invite_token"].as_str().unwrap();

    let (status, joined) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/join"),
        Some(bob),
        Some(json!({"access_code":null,"invite_token":invite_token})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    assert_eq!(joined["participant_role"], "speaker");
    assert!(!joined["token"].as_str().unwrap().is_empty());

    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/join"),
        Some(charlie),
        Some(json!({"access_code":null,"invite_token":invite_token})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, joined) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/join"),
        Some(charlie),
        Some(json!({"access_code":"correct-code","invite_token":null})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    assert_eq!(joined["participant_role"], "listener");

    sqlx::query("UPDATE audience_sessions SET verified_at=now(),verification_method='integration_test' WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL")
        .bind(Uuid::parse_str(call_id).unwrap())
        .bind(bob)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE audience_sessions SET verified_at=now(),verification_method='integration_test' WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL")
        .bind(Uuid::parse_str(call_id).unwrap())
        .bind(charlie)
        .execute(&pool)
        .await
        .unwrap();

    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/leave"),
        Some(bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/leave"),
        Some(charlie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    sqlx::query("UPDATE calls SET state='ended',ended_at=now() WHERE id=$1")
        .bind(Uuid::parse_str(call_id).unwrap())
        .execute(&pool)
        .await
        .unwrap();
    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/ratings"),
        Some(bob),
        Some(json!({"rating":5})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/ratings"),
        Some(charlie),
        Some(json!({"rating":5})),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    for _ in 0..2 {
        let (status, _) = send(
            &app,
            Method::POST,
            &format!("/v1/calls/{call_id}/reports"),
            Some(charlie),
            Some(json!({"reason":"spam","details":null})),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let report_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM reports WHERE call_id=$1 AND reporter_user_id=$2 AND category='spam'",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .bind(charlie)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(report_count, 1);

    let (status, locked_call) = send(
        &app,
        Method::POST,
        "/v1/calls",
        Some(alice),
        Some(json!({
            "title": "Rate-limited private call",
            "description": null,
            "visibility": "private",
            "scheduled_at": null,
            "access_code": "another-correct-code"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let locked_call_id = locked_call["id"].as_str().unwrap();
    for attempt in 1..=6 {
        let (status, _) = send(
            &app,
            Method::POST,
            &format!("/v1/calls/{locked_call_id}/join"),
            Some(charlie),
            Some(json!({"access_code":"wrong-code","invite_token":null})),
        )
        .await;
        let expected = if attempt < 5 {
            StatusCode::FORBIDDEN
        } else {
            StatusCode::TOO_MANY_REQUESTS
        };
        assert_eq!(status, expected, "attempt {attempt}");
    }

    let stored_hash: String =
        sqlx::query_scalar("SELECT code_hash FROM call_access_credentials WHERE call_id=$1")
            .bind(Uuid::parse_str(call_id).unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!stored_hash.contains("correct-code"));
    let invite_uses: i32 =
        sqlx::query_scalar("SELECT use_count FROM call_invites WHERE call_id=$1")
            .bind(Uuid::parse_str(call_id).unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(invite_uses, 1);
}
