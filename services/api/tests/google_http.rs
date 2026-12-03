//! Google routes over HTTP (identity auth spec §8.3, §9): the answer with `created`, the two
//! transports, the disabled state and the error shapes. Tokens are signed with a key made in
//! the test (`identity::testing::GoogleTestKeys`); nothing calls Google.

use std::sync::Arc;

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{
    mail::MemoryMailer,
    testing::{self, GoogleTestKeys, google_token},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const SUB: &str = "110169484474386276334";

struct TestApp {
    app: Router,
    state: AppState,
    keys: GoogleTestKeys,
}

impl TestApp {
    /// Google enabled for `testing::TEST_GOOGLE_CLIENT_ID`.
    fn new(db: PgPool) -> Self {
        let keys = GoogleTestKeys::new();
        let mut state = AppState::new(
            db,
            testing::google_test_config(),
            Arc::new(MemoryMailer::default()),
        );
        state.identity = state
            .identity
            .clone()
            .with_google_keys(Arc::new(keys.clone()));
        Self {
            app: api::app(state.clone()),
            state,
            keys,
        }
    }

    /// `GOOGLE_CLIENT_IDS` unset.
    fn without_google(db: PgPool) -> Self {
        let state = AppState::new(
            db,
            testing::test_config(),
            Arc::new(MemoryMailer::default()),
        );
        Self {
            app: api::app(state.clone()),
            state,
            keys: GoogleTestKeys::new(),
        }
    }

    async fn send(&self, request: Request<Body>) -> (StatusCode, HeaderMap, Value) {
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, headers, body)
    }

    async fn sign_in(
        &self,
        headers: &[(&str, &str)],
        body: Value,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut request =
            Request::post("/api/auth/google").header(header::CONTENT_TYPE, "application/json");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        self.send(request.body(Body::from(body.to_string())).unwrap())
            .await
    }

    fn token(&self, subject: &str, email: &str) -> Value {
        json!({ "id_token": google_token(&self.keys, subject, email) })
    }
}

fn error_code(body: &Value) -> &str {
    body["error"]["code"].as_str().unwrap_or_default()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn created_is_in_the_answer_and_the_web_gets_the_cookie(db: PgPool) {
    let app = TestApp::new(db);
    let (status, headers, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.test")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["created"], json!(true));
    assert_eq!(body["token_type"], json!("Bearer"));
    assert_eq!(body["expires_in"], json!(900));
    assert_eq!(body["user"]["username"], json!("ece"));
    assert_eq!(body["user"]["has_password"], json!(false));
    assert_eq!(body["user"]["google_linked"], json!(true));
    assert_eq!(body["user"]["google_email"], json!("ece@gmail.test"));
    assert!(body.get("refresh_token").is_none());
    let cookie = headers
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .unwrap();
    assert!(cookie.starts_with("solaris_refresh="), "{cookie}");
    assert!(cookie.contains("HttpOnly"));

    let (status, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.test")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["created"], json!(false));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn mobile_gets_the_refresh_token_in_the_body(db: PgPool) {
    let app = TestApp::new(db);
    let (status, headers, body) = app
        .sign_in(&[("x-client", "mobile")], app.token(SUB, "ece@gmail.test"))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body["refresh_token"]
            .as_str()
            .is_some_and(|t| !t.is_empty())
    );
    assert!(headers.get(header::SET_COOKIE).is_none());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn me_shows_the_linked_google_account(db: PgPool) {
    let app = TestApp::new(db);
    let (_, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.test")).await;
    let access = body["access_token"].as_str().unwrap();
    let (status, _, me) = app
        .send(
            Request::get("/api/auth/me")
                .header(header::AUTHORIZATION, format!("Bearer {access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["google_linked"], json!(true));
    assert_eq!(me["google_email"], json!("ece@gmail.test"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn not_configured_is_404(db: PgPool) {
    let app = TestApp::without_google(db);
    let (status, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.test")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(error_code(&body), "not_found");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_invalid_token_is_401_and_a_missing_one_422(db: PgPool) {
    let app = TestApp::new(db);
    let (status, _, body) = app.sign_in(&[], json!({ "id_token": "x.y.z" })).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(&body), "unauthorized");
    let (status, _, body) = app.sign_in(&[], json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(&body), "validation");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_account_is_403(db: PgPool) {
    let app = TestApp::new(db);
    let (_, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.test")).await;
    let user = kernel::UserId(body["user"]["id"].as_str().unwrap().parse().unwrap());
    testing::suspend(&app.state.db, user).await;
    let (status, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.test")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(error_code(&body), "account_suspended");
}
