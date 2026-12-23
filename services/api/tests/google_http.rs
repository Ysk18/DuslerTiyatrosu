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
    mailer: Arc<MemoryMailer>,
}

impl TestApp {
    /// Google enabled for `testing::TEST_GOOGLE_CLIENT_ID`.
    fn new(db: PgPool) -> Self {
        let keys = GoogleTestKeys::new();
        let mailer = Arc::new(MemoryMailer::default());
        let mut state = AppState::new(db, testing::google_test_config(), mailer.clone());
        state.identity = state
            .identity
            .clone()
            .with_google_keys(Arc::new(keys.clone()));
        Self {
            app: api::app(state.clone()),
            state,
            keys,
            mailer,
        }
    }

    /// `GOOGLE_CLIENT_IDS` unset.
    fn without_google(db: PgPool) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db, testing::test_config(), mailer.clone());
        Self {
            app: api::app(state.clone()),
            state,
            keys: GoogleTestKeys::new(),
            mailer,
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
    let (status, headers, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.com")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["created"], json!(true));
    assert_eq!(body["token_type"], json!("Bearer"));
    assert_eq!(body["expires_in"], json!(900));
    // A neutral generated name, nothing of the e-mail (SR-28).
    let username = body["user"]["username"].as_str().unwrap();
    assert!(username.starts_with("cinema_"), "{username}");
    assert_eq!(body["user"]["has_password"], json!(false));
    assert_eq!(body["user"]["google_linked"], json!(true));
    assert_eq!(body["user"]["google_email"], json!("ece@gmail.com"));
    assert!(body.get("refresh_token").is_none());
    let cookie = headers
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .unwrap();
    assert!(cookie.starts_with("__Host-solaris_refresh="), "{cookie}");
    assert!(cookie.contains("HttpOnly"));

    let (status, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.com")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["created"], json!(false));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn mobile_gets_the_refresh_token_in_the_body(db: PgPool) {
    let app = TestApp::new(db);
    let (status, headers, body) = app
        .sign_in(&[("x-client", "mobile")], app.token(SUB, "ece@gmail.com"))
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
    let (_, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.com")).await;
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
    assert_eq!(me["google_email"], json!("ece@gmail.com"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn not_configured_is_404(db: PgPool) {
    let app = TestApp::without_google(db);
    let (status, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.com")).await;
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
    let (_, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.com")).await;
    let user = kernel::UserId(body["user"]["id"].as_str().unwrap().parse().unwrap());
    testing::suspend(&app.state.db, user).await;
    let (status, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.com")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(error_code(&body), "account_suspended");
}

async fn bearer_request(
    method: &str,
    uri: &str,
    access: &str,
    body: Option<Value>,
) -> Request<Body> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {access}"));
    match body {
        Some(body) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap(),
        None => request.body(Body::empty()).unwrap(),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn link_and_unlink_over_http(db: PgPool) {
    let app = TestApp::new(db);
    testing::register_and_verify(
        &app.state.identity,
        &app.mailer,
        "ada@solaris.test",
        "ada",
        "correct horse battery staple",
    )
    .await;
    let tokens = app
        .state
        .identity
        .login(identity::LoginInput {
            email: "ada@solaris.test".to_owned(),
            password: "correct horse battery staple".to_owned(),
            user_agent: None,
            ip: std::net::IpAddr::from([10, 0, 0, 9]),
        })
        .await
        .unwrap();
    let access = tokens.access_token.as_str();

    let id_token = google_token(&app.keys, "google-ada", "ada@gmail.test");
    // The password is gone from this route (ADR 0027): a body that still carries one is
    // refused, so no client sends a password where nothing checks it.
    let with_password =
        Some(json!({ "id_token": id_token, "password": "correct horse battery staple" }));
    let (status, _, body) = app
        .send(bearer_request("POST", "/api/auth/google/link", access, with_password).await)
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(error_code(&body), "validation");
    let (_, _, me) = app
        .send(bearer_request("GET", "/api/auth/me", access, None).await)
        .await;
    assert_eq!(me["google_linked"], json!(false));

    let link = Some(json!({ "id_token": id_token }));
    let (status, _, body) = app
        .send(bearer_request("POST", "/api/auth/google/link", access, link).await)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (_, _, me) = app
        .send(bearer_request("GET", "/api/auth/me", access, None).await)
        .await;
    assert_eq!(me["google_email"], json!("ada@gmail.test"));
    // The notice E-05 went to the account's address and names the Google one.
    let notice = app
        .mailer
        .last_to("ada@solaris.test")
        .expect("a notice mail");
    assert_eq!(notice.template, "google-linked");
    assert!(notice.text.contains("ada@gmail.test"));

    // A bad Google token is 422, never 401 (which would end the session in the clients).
    let bad = Some(json!({ "id_token": "x.y.z" }));
    let (status, _, body) = app
        .send(bearer_request("POST", "/api/auth/google/link", access, bad).await)
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(&body), "validation");

    let (status, _, _) = app
        .send(bearer_request("DELETE", "/api/auth/google/link", access, None).await)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, _, me) = app
        .send(bearer_request("GET", "/api/auth/me", access, None).await)
        .await;
    assert_eq!(me["google_linked"], json!(false));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_google_only_account_cannot_unlink_and_deletes_with_a_google_token(db: PgPool) {
    let app = TestApp::new(db);
    let (_, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.com")).await;
    let access = body["access_token"].as_str().unwrap().to_owned();

    let (status, _, body) = app
        .send(bearer_request("DELETE", "/api/auth/google/link", &access, None).await)
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(error_code(&body), "conflict");

    let (status, _, _) = app
        .send(
            bearer_request(
                "DELETE",
                "/api/auth/account",
                &access,
                Some(json!({ "username": "ece" })),
            )
            .await,
        )
        .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "the username is not enough"
    );

    let confirm = json!({ "google_id_token": google_token(&app.keys, SUB, "ece@gmail.com") });
    let (status, headers, _) = app
        .send(bearer_request("DELETE", "/api/auth/account", &access, Some(confirm)).await)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(headers.get(header::SET_COOKIE).is_some());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn linking_without_google_configured_is_404(db: PgPool) {
    let app = TestApp::without_google(db);
    testing::register_and_verify(
        &app.state.identity,
        &app.mailer,
        "ada@solaris.test",
        "ada",
        "correct horse battery staple",
    )
    .await;
    let actor_tokens = app
        .state
        .identity
        .login(identity::LoginInput {
            email: "ada@solaris.test".to_owned(),
            password: "correct horse battery staple".to_owned(),
            user_agent: None,
            ip: std::net::IpAddr::from([10, 0, 0, 9]),
        })
        .await
        .unwrap();
    let link = Some(json!({
        "id_token": google_token(&app.keys, "google-ada", "ada@gmail.test"),
    }));
    let (status, _, _) = app
        .send(
            bearer_request(
                "POST",
                "/api/auth/google/link",
                &actor_tokens.access_token,
                link,
            )
            .await,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// `POST /api/auth/web-handoff` with `access`.
async fn issue_handoff(app: &TestApp, access: &str) -> (StatusCode, Value) {
    let (status, _, body) = app
        .send(
            Request::post("/api/auth/web-handoff")
                .header(header::AUTHORIZATION, format!("Bearer {access}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    (status, body)
}

/// SEC-ID-05 with Google: a session the app opened with Google is an app session, so "Stats on
/// web" can issue a hand-off code from it, as after an e-mail login in the app.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_app_session_from_google_can_issue_a_web_handoff_code(db: PgPool) {
    let app = TestApp::new(db);
    let (status, _, body) = app
        .sign_in(&[("x-client", "mobile")], app.token(SUB, "ece@gmail.com"))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, code) = issue_handoff(&app, body["access_token"].as_str().unwrap()).await;
    assert_eq!(status, StatusCode::OK, "{code}");
    assert!(code["code"].as_str().is_some_and(|c| !c.is_empty()));
}

/// SEC-ID-05 with Google: a web session from Google cannot issue a hand-off code.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_web_session_from_google_cannot_issue_a_web_handoff_code(db: PgPool) {
    let app = TestApp::new(db);
    let (status, _, body) = app.sign_in(&[], app.token(SUB, "ece@gmail.com")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, answer) = issue_handoff(&app, body["access_token"].as_str().unwrap()).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
}
