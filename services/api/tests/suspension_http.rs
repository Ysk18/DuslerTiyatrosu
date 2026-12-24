//! A suspension takes effect on the next request (FR-02.2, FR-02.10): `IdentityService::suspend`
//! deletes no session, yet the suspended user's next API call answers
//! `403 account_suspended`. The suspend routes come with moderation (#124) and admin-api.

use std::net::IpAddr;
use std::sync::Arc;

use api::AppState;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{Actor, Role, SessionId};
use serde_json::Value;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_next_request_of_a_suspended_user_is_403(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), testing::test_config(), mailer.clone());
    let ada = testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    let token = state
        .identity
        .login(LoginInput {
            email: "ada@solaris.test".to_owned(),
            password: PASSWORD.to_owned(),
            user_agent: None,
            ip: IpAddr::from([10, 0, 0, 1]),
        })
        .await
        .unwrap()
        .access_token;
    let moderator = testing::user(&db).await;
    testing::set_role(&db, moderator, Role::Moderator).await;
    let moderator = Actor {
        id: moderator,
        role: Role::Moderator,
        session: SessionId(Uuid::now_v7()),
    };
    let identity = state.identity.clone();
    let app = api::app(state);
    let me = || {
        Request::get("/api/auth/me")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap()
    };
    assert_eq!(
        app.clone().oneshot(me()).await.unwrap().status(),
        StatusCode::OK
    );

    identity
        .suspend(
            &moderator,
            ada,
            "Spam.",
            Some(OffsetDateTime::now_utc() + Duration::days(7)),
        )
        .await
        .unwrap();

    let response = app.oneshot(me()).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["error"]["code"], "account_suspended");
}

// --- the suspension notice (BG-ID-04, W-AUTH-09, M-AUTH-08, UI-014; SEC-ID-29) -------------

const ORIGIN: &str = "http://localhost:8080";

/// The app with a suspended `ada` and the `__Host-solaris_refresh=…` pair of her web session.
async fn suspended_ada(db: PgPool) -> (axum::Router, String) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), testing::test_config(), mailer.clone());
    let ada = testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    let app = api::app(state);
    let login = Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::json!({"email": "ada@solaris.test", "password": PASSWORD}).to_string(),
        ))
        .unwrap();
    let response = app.clone().oneshot(login).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap().to_owned())
        .find(|cookie| cookie.starts_with("__Host-solaris_refresh="))
        .expect("a refresh cookie");
    let cookie = cookie.split(';').next().unwrap().to_owned();
    sqlx::query(
        "INSERT INTO identity.suspensions (id, user_id, reason, starts_at, ends_at)
         VALUES ($1, $2, 'Spam.', now() - interval '1 minute', now() + interval '7 days')",
    )
    .bind(Uuid::now_v7())
    .bind(ada.0)
    .execute(&db)
    .await
    .unwrap();
    (app, cookie)
}

async fn notice(
    app: &axum::Router,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut request = Request::post("/api/auth/suspension");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let request = match body {
        Some(body) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        headers,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn notice_body_is_json(db: PgPool) {
    let (app, _) = suspended_ada(db).await;
    let (status, _, body) = notice(
        &app,
        &[],
        Some(serde_json::json!({"email": "ada@solaris.test", "password": PASSWORD})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reason"], "Spam.");
    assert!(body["starts_at"].is_string());
    assert!(body["ends_at"].is_string());
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn cookie_proof_needs_site_origin(db: PgPool) {
    let (app, cookie) = suspended_ada(db).await;

    let (status, _, body) = notice(&app, &[("cookie", &cookie), ("origin", ORIGIN)], None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reason"], "Spam.");

    for origin in ["https://evil.example", ""] {
        let mut headers = vec![("cookie", cookie.as_str())];
        if !origin.is_empty() {
            headers.push(("origin", origin));
        }
        let (status, _, body) = notice(&app, &headers, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{origin}");
        assert_eq!(body["error"]["code"], "unauthorized");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn notice_route_never_sets_a_cookie(db: PgPool) {
    let (app, cookie) = suspended_ada(db).await;
    let (status, headers, _) = notice(&app, &[("cookie", &cookie), ("origin", ORIGIN)], None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get(header::SET_COOKIE).is_none());
    let (status, headers, _) = notice(
        &app,
        &[],
        Some(serde_json::json!({"email": "ada@solaris.test", "password": PASSWORD})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get(header::SET_COOKIE).is_none());
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_refresh_refused_for_suspension_keeps_the_cookie_for_the_notice(db: PgPool) {
    // The web's path: a refresh answers `account_suspended`, then the same cookie is the proof.
    let (app, cookie) = suspended_ada(db).await;
    let refresh = Request::post("/api/auth/refresh")
        .header("cookie", &cookie)
        .header("origin", ORIGIN)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(refresh).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(response.headers().get(header::SET_COOKIE).is_none());

    let (status, _, body) = notice(&app, &[("cookie", &cookie), ("origin", ORIGIN)], None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reason"], "Spam.");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn two_proofs_or_none_is_422(db: PgPool) {
    let (app, _) = suspended_ada(db).await;
    for body in [
        None,
        Some(serde_json::json!({})),
        Some(serde_json::json!({"email": "ada@solaris.test"})),
        Some(serde_json::json!({"refresh_token": "x", "google_id_token": "y"})),
        Some(
            serde_json::json!({"refresh_token": "x", "email": "ada@solaris.test", "password": PASSWORD}),
        ),
    ] {
        let (status, _, response) = notice(&app, &[], body.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body:?}");
        assert_eq!(response["error"]["code"], "validation");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
#[tracing_test::traced_test]
async fn notice_body_is_never_logged(db: PgPool) {
    let (app, _) = suspended_ada(db).await;
    let secret = "a wrong guess that must not be logged";
    let (status, _, _) = notice(
        &app,
        &[],
        Some(serde_json::json!({"email": "ada@solaris.test", "password": secret})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // The request itself is logged (method and path), so the capture works.
    assert!(logs_contain("/api/auth/suspension"));
    assert!(!logs_contain(secret));
    assert!(!logs_contain("ada@solaris.test"));
}
