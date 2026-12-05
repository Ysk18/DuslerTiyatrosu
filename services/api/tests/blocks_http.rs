//! `/api/users/me/blocks` over HTTP (FR-02.6, FR-02.7, UC-02.3).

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
use kernel::UserId;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

/// The app, `ada`'s access token and her id.
async fn app_with_ada(db: PgPool) -> (Router, String, UserId) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, testing::test_config(), mailer.clone());
    let ada = testing::register_and_verify(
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
    (api::app(state), tokens.access_token, ada)
}

async fn send(app: &Router, method: &str, uri: &str, token: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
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
async fn block_routes_block_list_and_unblock(db: PgPool) {
    let baran = testing::user(&db).await;
    let (app, token, _) = app_with_ada(db).await;
    let path = format!("/api/users/me/blocks/{}", baran.0);

    let (status, _) = send(&app, "PUT", &path, &token).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&app, "PUT", &path, &token).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "blocking twice is fine");

    let (status, body) = send(&app, "GET", "/api/users/me/blocks?page=1", &token).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"][0]["id"], baran.0.to_string());
    assert!(body["items"][0]["username"].is_string());
    assert!(body["items"][0]["blocked_at"].is_string());
    assert_eq!(body["page"], 1);
    assert_eq!(body["has_more"], false);

    let (status, _) = send(&app, "DELETE", &path, &token).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, body) = send(&app, "GET", "/api/users/me/blocks", &token).await;
    assert_eq!(body["items"], Value::Array(vec![]));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn blocking_yourself_is_422_and_an_unknown_user_404(db: PgPool) {
    let (app, token, ada) = app_with_ada(db).await;

    let (status, body) = send(
        &app,
        "PUT",
        &format!("/api/users/me/blocks/{}", ada.0),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");

    let (status, body) = send(
        &app,
        "PUT",
        &format!("/api/users/me/blocks/{}", Uuid::now_v7()),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}

/// FR-02.5, FR-02.6: blocking a user who blocked me answers exactly what blocking anyone else
/// answers (`204`, no body), so the route never reveals a block; both directions are stored.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn blocking_the_blocker_looks_like_blocking_anyone(db: PgPool) {
    let baran = testing::user(&db).await;
    let cem = testing::user(&db).await;
    let (app, token, ada) = app_with_ada(db.clone()).await;
    testing::block(&db, baran, ada).await;

    let blocked_me = send(
        &app,
        "PUT",
        &format!("/api/users/me/blocks/{}", baran.0),
        &token,
    )
    .await;
    let anyone = send(
        &app,
        "PUT",
        &format!("/api/users/me/blocks/{}", cem.0),
        &token,
    )
    .await;
    assert_eq!(blocked_me, (StatusCode::NO_CONTENT, Value::Null));
    assert_eq!(blocked_me, anyone);
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM identity.blocks WHERE (blocker, blocked) IN (($1, $2), ($2, $1))",
    )
    .bind(ada.0)
    .bind(baran.0)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(rows, 2);
}

/// A user id that is not a UUID names no user: both routes answer `404`, and the contract lists
/// that answer for both, so the generated clients know it.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_user_id_that_is_not_a_uuid_is_404_and_documented(db: PgPool) {
    let (app, token, _) = app_with_ada(db).await;

    for method in ["PUT", "DELETE"] {
        let (status, body) = send(&app, method, "/api/users/me/blocks/not-a-uuid", &token).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method}");
        assert_eq!(body["error"]["code"], "not_found", "{method}");
    }

    let doc = serde_json::to_value(api::openapi::document()).unwrap();
    let route = &doc["paths"]["/api/users/me/blocks/{user_id}"];
    for method in ["put", "delete"] {
        assert!(
            route[method]["responses"]["404"].is_object(),
            "{method} lists no 404"
        );
    }
}
