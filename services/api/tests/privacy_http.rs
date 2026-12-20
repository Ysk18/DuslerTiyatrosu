//! `/api/users/me/privacy` over HTTP (FR-02.3, FR-02.12, UC-02.1).

use std::net::IpAddr;
use std::sync::Arc;

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";

async fn app_with_ada(db: PgPool) -> (Router, String) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, testing::test_config(), mailer.clone());
    testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    let tokens = state
        .identity
        .login(LoginInput {
            email: "ada@solaris.test".to_owned(),
            password: PASSWORD.to_owned(),
            user_agent: None,
            ip: IpAddr::from([10, 0, 0, 1]),
        })
        .await
        .unwrap();
    (api::app(state), tokens.access_token)
}

async fn send(app: &Router, method: &str, token: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri("/api/users/me/privacy")
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    let body = match body {
        Some(body) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };
    let response = app
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, body)
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn privacy_routes_read_and_change_settings(db: PgPool) {
    let (app, token) = app_with_ada(db).await;

    let (status, body) = send(&app, "GET", &token, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "profile": "public", "diary": "public", "reviews": "public", "lists": "public",
            "watchlist": "public", "stats": "public", "use_ratings_for_twins": true
        })
    );

    let (status, body) = send(
        &app,
        "PATCH",
        &token,
        Some(json!({"diary": "matches_only", "use_ratings_for_twins": false})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["diary"], "matches_only");
    assert_eq!(body["profile"], "public");
    assert_eq!(body["use_ratings_for_twins"], false);

    let (_, body) = send(&app, "GET", &token, None).await;
    assert_eq!(body["diary"], "matches_only");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_unknown_level_is_422_and_changes_nothing(db: PgPool) {
    let (app, token) = app_with_ada(db).await;

    let (status, body) = send(
        &app,
        "PATCH",
        &token,
        Some(json!({"profile": "private", "diary": "friends"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");

    let (_, body) = send(&app, "GET", &token, None).await;
    assert_eq!(body["profile"], "public");
}

// --- preview my cinema (BG-ID-06, W-PRIVACY-01, UI-015) ------------------------------------

async fn preview(app: &Router, token: &str, query: &str) -> (StatusCode, Value) {
    let request = Request::get(format!("/api/users/me/privacy/preview{query}"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn unknown_viewer_is_422_json(db: PgPool) {
    let (app, token) = app_with_ada(db).await;
    for query in ["", "?viewer=admin"] {
        let (status, body) = preview(&app, &token, query).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{query}");
        assert_eq!(body["error"]["code"], "validation");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn preview_answers_the_stored_levels(db: PgPool) {
    let (app, token) = app_with_ada(db).await;
    let (status, _) = send(
        &app,
        "PATCH",
        &token,
        Some(json!({"diary": "matches_only"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = preview(&app, &token, "?viewer=logged_in").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["viewer"], "logged_in");
    assert_eq!(body["profile"], true);
    assert_eq!(body["diary"], false);
    let (_, body) = preview(&app, &token, "?viewer=match").await;
    assert_eq!(body["diary"], true);
}
