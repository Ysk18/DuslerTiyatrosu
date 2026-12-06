//! Passkey routes over HTTP (identity auth spec §9.2, §31): the shapes, both transports of a
//! login, and the error contract. `identity::testing::TestAuthenticator` plays the browser.

mod common;

use axum::{
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use common::*;
use http_body_util::BodyExt;
use identity::testing::TestAuthenticator;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

/// Adds a passkey of `auth` to the account of `token` over HTTP; returns the `PasskeyInfo`.
async fn add(app: &TestApp, token: &str, auth: &mut TestAuthenticator, name: Value) -> Answer {
    let start = app
        .post("/api/auth/passkeys/register/start", Some(token), json!({}))
        .await;
    expect(&start, StatusCode::OK);
    let credential = auth.register(&start.1["options"]);
    app.post(
        "/api/auth/passkeys/register/finish",
        Some(token),
        json!({ "challenge_id": start.1["challenge_id"], "credential": credential, "name": name }),
    )
    .await
}

/// Login start, the authenticator's answer and login finish, with `headers`.
async fn log_in(
    app: &TestApp,
    auth: &mut TestAuthenticator,
    headers: &[(&str, &str)],
) -> (StatusCode, HeaderMap, Value) {
    let (status, start) = app
        .post("/api/auth/passkeys/login/start", None, json!({}))
        .await;
    assert_eq!(status, StatusCode::OK, "{start}");
    let body = json!({
        "challenge_id": start["challenge_id"],
        "credential": auth.login(&start["options"]),
    });
    let mut request = Request::post("/api/auth/passkeys/login/finish")
        .header(header::CONTENT_TYPE, "application/json");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = app
        .app
        .clone()
        .oneshot(request.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, headers, serde_json::from_slice(&bytes).unwrap())
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn add_list_rename_remove_over_http(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let mut auth = TestAuthenticator::new();

    let added = add(&app, &ada.token, &mut auth, json!("Laptop")).await;
    expect(&added, StatusCode::CREATED);
    assert_eq!(added.1["name"], "Laptop");
    assert_eq!(added.1["provider"], Value::Null);
    assert_eq!(added.1["last_used_at"], Value::Null);
    let id = added.1["id"].as_str().unwrap().to_owned();

    let listed = app.get("/api/auth/passkeys", Some(&ada.token)).await;
    expect(&listed, StatusCode::OK);
    assert_eq!(listed.1.as_array().unwrap().len(), 1);
    assert_eq!(listed.1[0]["id"], id.as_str());
    let me = app.get("/api/auth/me", Some(&ada.token)).await;
    assert_eq!(me.1["passkey_count"], 1);

    let renamed = app
        .patch(
            &format!("/api/auth/passkeys/{id}"),
            Some(&ada.token),
            json!({ "name": "Desk" }),
        )
        .await;
    expect(&renamed, StatusCode::OK);
    assert_eq!(renamed.1["name"], "Desk");

    let removed = app
        .delete(&format!("/api/auth/passkeys/{id}"), Some(&ada.token))
        .await;
    expect(&removed, StatusCode::NO_CONTENT);
    let again = app
        .delete(&format!("/api/auth/passkeys/{id}"), Some(&ada.token))
        .await;
    expect_error(&again, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn login_over_http_sets_the_refresh_cookie(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let mut auth = TestAuthenticator::new();
    expect(
        &add(&app, &ada.token, &mut auth, Value::Null).await,
        StatusCode::CREATED,
    );

    let (status, headers, body) = log_in(&app, &mut auth, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["user"]["username"], "ada");
    assert!(body["access_token"].is_string());
    assert!(body.get("refresh_token").is_none_or(Value::is_null));
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    assert!(cookie.starts_with("solaris_refresh="), "{cookie}");
    assert!(cookie.contains("HttpOnly"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn mobile_login_gets_the_refresh_token_in_the_body(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let mut auth = TestAuthenticator::new();
    expect(
        &add(&app, &ada.token, &mut auth, Value::Null).await,
        StatusCode::CREATED,
    );
    let (status, headers, body) = log_in(&app, &mut auth, &[("x-client", "mobile")]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["refresh_token"].is_string());
    assert!(headers.get(header::SET_COOKIE).is_none());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn malformed_credentials_are_422(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let start = app
        .post(
            "/api/auth/passkeys/register/start",
            Some(&ada.token),
            json!({}),
        )
        .await;
    for credential in [json!("nope"), json!({}), json!({ "id": "x", "rawId": 7 })] {
        let finish = app
            .post(
                "/api/auth/passkeys/register/finish",
                Some(&ada.token),
                json!({ "challenge_id": start.1["challenge_id"], "credential": credential }),
            )
            .await;
        expect_error(&finish, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    }
    let login = app
        .post("/api/auth/passkeys/login/start", None, json!({}))
        .await;
    let finish = app
        .post(
            "/api/auth/passkeys/login/finish",
            None,
            json!({ "challenge_id": login.1["challenge_id"], "credential": {} }),
        )
        .await;
    expect_error(&finish, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let no_id = app
        .post(
            "/api/auth/passkeys/login/finish",
            None,
            json!({ "challenge_id": "nope", "credential": {} }),
        )
        .await;
    expect_error(&no_id, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let bad_name = app
        .patch(
            &format!("/api/auth/passkeys/{}", uuid::Uuid::now_v7()),
            Some(&ada.token),
            json!({ "name": "" }),
        )
        .await;
    expect_error(&bad_name, StatusCode::UNPROCESSABLE_ENTITY, "validation");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_login_is_401_in_the_error_contract(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let mut auth = TestAuthenticator::new();
    expect(
        &add(&app, &ada.token, &mut auth, Value::Null).await,
        StatusCode::CREATED,
    );
    // Another site's page asked for this passkey.
    auth.set_origin("https://solaris-login.example");
    let (status, _, body) = log_in(&app, &mut auth, &[]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert_eq!(body["error"]["code"], "unauthorized");
}
