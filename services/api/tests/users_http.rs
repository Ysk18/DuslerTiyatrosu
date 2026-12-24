//! `/api/users/me/*` over HTTP: the country setting (FR-05.10, #75; SEC-ID-13).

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

/// The app and the access token of a logged-in `ada`.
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

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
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

fn patch_country(token: Option<&str>, body: &str) -> Request<Body> {
    let mut request =
        Request::patch("/api/users/me/country").header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    request.body(Body::from(body.to_owned())).unwrap()
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn country_route_answers_me(db: PgPool) {
    let (app, token) = app_with_ada(db).await;

    let (status, body) = send(
        &app,
        patch_country(Some(&token), &json!({"country": "de"}).to_string()),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["country"], "DE");
    assert_eq!(
        body["username"], "ada",
        "the whole `Me`, as the username route"
    );
    let me = Request::get("/api/auth/me")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(&app, me).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["country"], "DE");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn country_route_needs_a_login(db: PgPool) {
    let (app, _) = app_with_ada(db).await;

    let (status, body) = send(&app, patch_country(None, r#"{"country":"DE"}"#)).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "unauthorized");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn country_route_answers_422_for_an_unknown_or_malformed_code(db: PgPool) {
    let (app, token) = app_with_ada(db).await;

    for body in [
        r#"{"country":"XX"}"#,
        r#"{"country":"BR"}"#,
        r#"{"country":"DEU"}"#,
        r#"{"country":7}"#,
        "{}",
    ] {
        let (status, answer) = send(&app, patch_country(Some(&token), body)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(answer["error"]["code"], "validation", "{body}");
    }
}

#[test]
fn the_contract_lists_the_country_route_and_me_country() {
    let doc = serde_json::to_value(api::openapi::document()).unwrap();
    let route = &doc["paths"]["/api/users/me/country"]["patch"];
    assert_eq!(route["security"], json!([{ "bearer": [] }]));
    assert_eq!(
        route["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/ChangeCountryRequest"
    );
    assert_eq!(
        route["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/Me"
    );
    for status in ["401", "422"] {
        assert!(route["responses"][status].is_object(), "{status}");
    }
    assert!(route["responses"]["429"].is_null(), "no rate limit");
    let me = &doc["components"]["schemas"]["Me"];
    assert!(
        me["required"]
            .as_array()
            .unwrap()
            .contains(&json!("country"))
    );
    assert_eq!(me["properties"]["country"]["type"], "string");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn me_has_password_changed_at(db: PgPool) {
    let (app, token) = app_with_ada(db).await;
    let me = Request::get("/api/auth/me")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(&app, me).await;
    assert_eq!(status, StatusCode::OK);
    let set_at = body["password_changed_at"]
        .as_str()
        .expect("set at registration");
    time::OffsetDateTime::parse(set_at, &time::format_description::well_known::Rfc3339)
        .expect("an RFC 3339 time");
}

// --- username availability (BG-ID-01, W-AUTH-03, SEC-ID-26) --------------------------------

fn username_check(query: &str) -> Request<Body> {
    Request::get(format!("/api/users/username-available{query}"))
        .body(Body::empty())
        .unwrap()
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn username_available_is_anonymous(db: PgPool) {
    let (app, _) = app_with_ada(db).await;

    let (status, body) = send(&app, username_check("?username=ADA")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"available": false, "reason": "taken"}));

    let (status, body) = send(&app, username_check("?username=grace")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"available": true, "reason": null}));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn missing_username_is_422_json(db: PgPool) {
    let (app, _) = app_with_ada(db).await;
    let (status, body) = send(&app, username_check("")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn rate_limited_check_has_retry_after(db: PgPool) {
    let (app, _) = app_with_ada(db).await;
    for _ in 0..60 {
        let (status, _) = send(&app, username_check("?username=a-b")).await;
        assert_eq!(status, StatusCode::OK);
    }
    let response = app
        .clone()
        .oneshot(username_check("?username=a-b"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(response.headers().contains_key(header::RETRY_AFTER));
}
