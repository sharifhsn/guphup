use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use base64::Engine;
use guphub_control_plane::{
    AppState, MIGRATOR,
    config::{Config, Environment},
    router,
};
use livekit_api::access_token::AccessToken;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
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
        request = request.header("X-Guphub-Dev-User", user.to_string());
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

async fn send_webhook(app: &Router, body: &str, authorization: &str) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/webhooks/livekit")
                .header("Content-Type", "application/webhook+json")
                .header("Authorization", authorization)
                .body(Body::from(body.to_owned()))
                .unwrap(),
        )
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

fn sign_webhook(body: &str) -> String {
    let digest = Sha256::digest(body.as_bytes());
    let encoded = base64::engine::general_purpose::STANDARD.encode(digest);
    AccessToken::with_api_key("test-key", "test-secret")
        .with_sha256(&encoded)
        .to_jwt()
        .unwrap()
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
        livekit_api_url: "http://127.0.0.1:1".into(),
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
    let room_name = joined["room_name"].as_str().unwrap().to_owned();
    let first_room_sid = format!("RM_{}", Uuid::new_v4().simple());
    let second_room_sid = format!("RM_{}", Uuid::new_v4().simple());
    let third_room_sid = format!("RM_{}", Uuid::new_v4().simple());
    let old_participant_sid = format!("PA_{}", Uuid::new_v4().simple());
    let joined_event_id = Uuid::new_v4().to_string();
    let joined_webhook = json!({
        "event": "participant_joined",
        "room": {"name": room_name, "sid": first_room_sid},
        "participant": {"identity": charlie.to_string(), "sid": old_participant_sid},
        "id": joined_event_id,
        "createdAt": time::OffsetDateTime::now_utc().unix_timestamp().to_string()
    })
    .to_string();
    let joined_authorization = sign_webhook(&joined_webhook);
    let (status, body) = send_webhook(&app, &joined_webhook, &joined_authorization).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (status, body) = send_webhook(&app, &joined_webhook, &joined_authorization).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let tampered_webhook = joined_webhook.replace(&joined_event_id, &Uuid::new_v4().to_string());
    let (status, _) = send_webhook(&app, &tampered_webhook, &joined_authorization).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (verification_method, stored_participant_sid, stored_room_sid): (
        String,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT verification_method,livekit_participant_sid,livekit_room_sid FROM audience_sessions WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .bind(charlie)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(verification_method, "livekit_webhook");
    assert_eq!(
        stored_participant_sid.as_deref(),
        Some(old_participant_sid.as_str())
    );
    assert_eq!(stored_room_sid.as_deref(), Some(first_room_sid.as_str()));
    let event_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM livekit_webhook_events WHERE event_id=$1")
            .bind(&joined_event_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(event_count, 1);

    sqlx::query("UPDATE audience_sessions SET verified_at=now(),verification_method='integration_test' WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL")
        .bind(Uuid::parse_str(call_id).unwrap())
        .bind(bob)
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
    let left_webhook = json!({
        "event": "participant_left",
        "room": {"name": room_name, "sid": first_room_sid},
        "participant": {"identity": charlie.to_string(), "sid": old_participant_sid, "disconnectReason": 1},
        "id": Uuid::new_v4().to_string(),
        "createdAt": time::OffsetDateTime::now_utc().unix_timestamp().to_string()
    })
    .to_string();
    let (status, body) = send_webhook(&app, &left_webhook, &sign_webhook(&left_webhook)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let charlie_closed: bool = sqlx::query_scalar(
        "SELECT left_at IS NOT NULL FROM audience_sessions WHERE call_id=$1 AND user_id=$2 ORDER BY joined_at DESC LIMIT 1",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .bind(charlie)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(charlie_closed);

    let (status, rejoined) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/join"),
        Some(charlie),
        Some(json!({"access_code":null,"invite_token":null})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{rejoined}");
    let delayed_old_left = json!({
        "event": "participant_left",
        "room": {"name": room_name, "sid": first_room_sid},
        "participant": {"identity": charlie.to_string(), "sid": old_participant_sid, "disconnectReason": 1},
        "id": Uuid::new_v4().to_string(),
        "createdAt": time::OffsetDateTime::now_utc().unix_timestamp().to_string()
    })
    .to_string();
    let (status, body) =
        send_webhook(&app, &delayed_old_left, &sign_webhook(&delayed_old_left)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let latest_still_active: bool = sqlx::query_scalar(
        "SELECT left_at IS NULL FROM audience_sessions WHERE call_id=$1 AND user_id=$2 ORDER BY joined_at DESC LIMIT 1",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .bind(charlie)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        latest_still_active,
        "a delayed old SID must not close the rejoin"
    );

    let new_participant_sid = format!("PA_{}", Uuid::new_v4().simple());
    let new_joined_at = time::OffsetDateTime::now_utc().unix_timestamp();
    let out_of_order_left = json!({
        "event": "participant_left",
        "room": {"name": room_name, "sid": second_room_sid},
        "participant": {"identity": charlie.to_string(), "sid": new_participant_sid, "disconnectReason": 1},
        "id": Uuid::new_v4().to_string(),
        "createdAt": (new_joined_at + 1).to_string()
    })
    .to_string();
    let (status, body) =
        send_webhook(&app, &out_of_order_left, &sign_webhook(&out_of_order_left)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let new_joined = json!({
        "event": "participant_joined",
        "room": {"name": room_name, "sid": second_room_sid},
        "participant": {"identity": charlie.to_string(), "sid": new_participant_sid},
        "id": Uuid::new_v4().to_string(),
        "createdAt": new_joined_at.to_string()
    })
    .to_string();
    let (status, body) = send_webhook(&app, &new_joined, &sign_webhook(&new_joined)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (latest_closed, latest_verified, latest_sid): (bool, bool, Option<String>) =
        sqlx::query_as(
            "SELECT left_at IS NOT NULL,verified_at IS NOT NULL,livekit_participant_sid FROM audience_sessions WHERE call_id=$1 AND user_id=$2 ORDER BY joined_at DESC LIMIT 1",
        )
        .bind(Uuid::parse_str(call_id).unwrap())
        .bind(charlie)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(
        latest_closed,
        "an early leave must reconcile after its join arrives"
    );
    assert!(latest_verified);
    assert_eq!(latest_sid.as_deref(), Some(new_participant_sid.as_str()));

    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{call_id}/join"),
        Some(charlie),
        Some(json!({"access_code":null,"invite_token":null})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let current_participant_sid = format!("PA_{}", Uuid::new_v4().simple());
    let current_joined = json!({
        "event": "participant_joined",
        "room": {"name": room_name, "sid": third_room_sid},
        "participant": {"identity": charlie.to_string(), "sid": current_participant_sid},
        "id": Uuid::new_v4().to_string(),
        "createdAt": time::OffsetDateTime::now_utc().unix_timestamp().to_string()
    })
    .to_string();
    let (status, body) = send_webhook(&app, &current_joined, &sign_webhook(&current_joined)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let room_finished_second =
        time::OffsetDateTime::from_unix_timestamp(time::OffsetDateTime::now_utc().unix_timestamp())
            .unwrap();
    sqlx::query(
        "UPDATE audience_sessions SET joined_at=$3 WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .bind(charlie)
    .bind(room_finished_second + time::Duration::seconds(1))
    .execute(&pool)
    .await
    .unwrap();
    let stale_room_finished = json!({
        "event": "room_finished",
        "room": {"name": room_name, "sid": second_room_sid},
        "id": Uuid::new_v4().to_string(),
        "createdAt": room_finished_second.unix_timestamp().to_string()
    })
    .to_string();
    let (status, body) = send_webhook(
        &app,
        &stale_room_finished,
        &sign_webhook(&stale_room_finished),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let active_after_stale_room_finish: bool = sqlx::query_scalar(
        "SELECT left_at IS NULL FROM audience_sessions WHERE call_id=$1 AND user_id=$2 ORDER BY joined_at DESC LIMIT 1",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .bind(charlie)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        active_after_stale_room_finish,
        "a delayed finish from an older room SID must not close a new generation at T+1"
    );
    sqlx::query(
        "UPDATE audience_sessions SET joined_at=$3 WHERE call_id=$1 AND user_id=$2 AND left_at IS NULL",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .bind(charlie)
    .bind(room_finished_second + time::Duration::milliseconds(500))
    .execute(&pool)
    .await
    .unwrap();
    let same_second_room_finished = json!({
        "event": "room_finished",
        "room": {"name": room_name, "sid": third_room_sid},
        "id": Uuid::new_v4().to_string(),
        "createdAt": room_finished_second.unix_timestamp().to_string()
    })
    .to_string();
    let (status, body) = send_webhook(
        &app,
        &same_second_room_finished,
        &sign_webhook(&same_second_room_finished),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let closed_after_same_second_room_finish: bool = sqlx::query_scalar(
        "SELECT left_at IS NOT NULL FROM audience_sessions WHERE call_id=$1 AND user_id=$2 ORDER BY joined_at DESC LIMIT 1",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .bind(charlie)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        closed_after_same_second_room_finish,
        "whole-second provider timestamps must close sessions joined later in the same second"
    );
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

    let inventory_id: Uuid = sqlx::query_scalar(
        "INSERT INTO ad_inventory(call_id,slot_key,available_at,duration_seconds) VALUES($1,'midroll-1',now()+interval '1 day',30) RETURNING id",
    )
    .bind(Uuid::parse_str(call_id).unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    let sponsorship_path = format!("/v1/hosts/{alice}/sponsorship-value");
    let (status, _) = send(&app, Method::GET, &sponsorship_path, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, sponsorship) = send(&app, Method::GET, &sponsorship_path, Some(bob), None).await;
    assert_eq!(status, StatusCode::OK, "{sponsorship}");
    assert_eq!(sponsorship["formula_version"], "sponsorship-value-v1");
    assert_eq!(sponsorship["measurement_status"], "development_estimate");
    assert_eq!(sponsorship["billable"], false);
    assert_eq!(sponsorship["currency"], "USD");
    assert_eq!(sponsorship["verified_unique_listeners"], 2);
    assert_eq!(sponsorship["verified_listener_sessions"], 4);
    assert_eq!(sponsorship["open_inventory_slots"], 1);
    assert!(
        sponsorship["components"]["estimated_cpm_minor"]
            .as_i64()
            .unwrap()
            > 0
    );
    assert!(
        sponsorship["disclaimer"]
            .as_str()
            .unwrap()
            .contains("not an ad impression count")
    );
    let (status, repeated_sponsorship) =
        send(&app, Method::GET, &sponsorship_path, Some(charlie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sponsorship, repeated_sponsorship);
    let campaign_id: Uuid = sqlx::query_scalar(
        "INSERT INTO ad_campaigns(advertiser_user_id,name,state,starts_at,ends_at,creative_uri) VALUES($1,'Expired hold proof','active',now()-interval '1 day',now()+interval '1 day','https://example.invalid/creative') RETURNING id",
    )
    .bind(bob)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO ad_reservations(inventory_id,campaign_id,state,held_until,created_at) VALUES($1,$2,'held',now()-interval '1 day',now()-interval '2 days')",
    )
    .bind(inventory_id)
    .bind(campaign_id)
    .execute(&pool)
    .await
    .unwrap();
    let (status, held_sponsorship) =
        send(&app, Method::GET, &sponsorship_path, Some(bob), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(held_sponsorship["open_inventory_slots"], 0);
    sqlx::query("DELETE FROM ad_reservations WHERE inventory_id=$1")
        .bind(inventory_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM ad_campaigns WHERE id=$1")
        .bind(campaign_id)
        .execute(&pool)
        .await
        .unwrap();
    let (status, _) = send(
        &app,
        Method::GET,
        &format!("/v1/hosts/{}/sponsorship-value", Uuid::new_v4()),
        Some(bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, public_call) = send(
        &app,
        Method::POST,
        "/v1/calls",
        Some(alice),
        Some(json!({
            "title": "Block enforcement call",
            "description": null,
            "visibility": "public",
            "scheduled_at": "2030-01-02T12:00:00Z",
            "access_code": null
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{public_call}");
    let public_call_id = public_call["id"].as_str().unwrap();
    let (status, discovery) = send(&app, Method::GET, "/v1/calls", Some(charlie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        discovery
            .as_array()
            .unwrap()
            .iter()
            .any(|call| call["id"] == public_call_id)
    );

    for _ in 0..2 {
        let (status, _) = send(
            &app,
            Method::PUT,
            &format!("/v1/users/{alice}/block"),
            Some(charlie),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let (status, discovery) = send(&app, Method::GET, "/v1/calls", Some(charlie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !discovery
            .as_array()
            .unwrap()
            .iter()
            .any(|call| call["id"] == public_call_id)
    );
    let (status, body) = send(
        &app,
        Method::GET,
        &format!("/v1/calls/{public_call_id}"),
        Some(charlie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, _) = send(
        &app,
        Method::PUT,
        &format!("/v1/hosts/{alice}/follow"),
        Some(charlie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    for _ in 0..2 {
        let (status, _) = send(
            &app,
            Method::DELETE,
            &format!("/v1/users/{alice}/block"),
            Some(charlie),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let (status, _) = send(
        &app,
        Method::GET,
        &format!("/v1/calls/{public_call_id}"),
        Some(charlie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send(
        &app,
        Method::PUT,
        &format!("/v1/users/{charlie}/block"),
        Some(alice),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{public_call_id}/start"),
        Some(alice),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{public_call_id}/join"),
        Some(charlie),
        Some(json!({"access_code":null,"invite_token":null})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        &app,
        Method::DELETE,
        &format!("/v1/users/{charlie}/block"),
        Some(alice),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, joined) = send(
        &app,
        Method::POST,
        &format!("/v1/calls/{public_call_id}/join"),
        Some(charlie),
        Some(json!({"access_code":null,"invite_token":null})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{joined}");

    for expected_attempts in 1..=2 {
        let (status, body) = send(
            &app,
            Method::PUT,
            &format!("/v1/users/{charlie}/block"),
            Some(alice),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert_eq!(body["error"]["code"], "block_ejection_pending");
        let attempts: i32 = sqlx::query_scalar(
            "SELECT attempts FROM user_block_ejections WHERE blocker_user_id=$1 AND blocked_user_id=$2 AND completed_at IS NULL",
        )
        .bind(alice)
        .bind(charlie)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(attempts, expected_attempts);
    }
    let blocked_and_closed: (bool, bool) = sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM user_blocks WHERE blocker_user_id=$1 AND blocked_user_id=$2),EXISTS(SELECT 1 FROM audience_sessions WHERE call_id=$3 AND user_id=$2 AND left_at IS NOT NULL)",
    )
    .bind(alice)
    .bind(charlie)
    .bind(Uuid::parse_str(public_call_id).unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(blocked_and_closed, (true, true));
    let (status, _) = send(
        &app,
        Method::DELETE,
        &format!("/v1/users/{charlie}/block"),
        Some(alice),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = send(
        &app,
        Method::PUT,
        &format!("/v1/users/{charlie}/block"),
        Some(charlie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = send(
        &app,
        Method::PUT,
        &format!("/v1/users/{}/block", Uuid::new_v4()),
        Some(charlie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let block_audit_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_events WHERE action IN ('user.blocked','user.unblocked') AND ((actor_user_id=$1 AND subject_id=$2) OR (actor_user_id=$2 AND subject_id=$1))",
    )
    .bind(alice)
    .bind(charlie)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(block_audit_count, 6);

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

    sqlx::query("DELETE FROM audit_events WHERE actor_user_id IN ($1,$2,$3) OR (subject_type='user' AND subject_id IN ($1,$2,$3)) OR (subject_type='call' AND subject_id IN (SELECT id FROM calls WHERE host_user_id=$1))")
        .bind(alice)
        .bind(bob)
        .bind(charlie)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM reports WHERE reporter_user_id IN ($1,$2,$3) OR reported_user_id IN ($1,$2,$3)")
        .bind(alice)
        .bind(bob)
        .bind(charlie)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM calls WHERE host_user_id=$1")
        .bind(alice)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM users WHERE id IN ($1,$2,$3)")
        .bind(alice)
        .bind(bob)
        .bind(charlie)
        .execute(&pool)
        .await
        .unwrap();
}
