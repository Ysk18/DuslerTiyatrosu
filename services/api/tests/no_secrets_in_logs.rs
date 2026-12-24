//! Passwords, tokens, links and codes never reach the logs (identity auth spec §17; SEC-80).

use std::sync::Arc;

use api::AppState;
use axum::{
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use identity::{mail::MemoryMailer, testing};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";
const NEW_PASSWORD: &str = "purple elephant dances quietly";
const RESET_PASSWORD: &str = "seven quiet lanterns drift north";
const ORIGIN: &str = "http://localhost:8080";

async fn call(app: &axum::Router, request: Request<Body>) -> (Value, Option<String>) {
    let response = app.clone().oneshot(request).await.unwrap();
    let cookie = response.headers().get(header::SET_COOKIE).map(|value| {
        value
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned()
    });
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (body, cookie)
}

fn post(uri: &str, body: Value) -> Request<Body> {
    Request::post(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[sqlx::test(migrator = "api::MIGRATOR")]
#[tracing_test::traced_test]
async fn secrets_never_reach_the_logs(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let app = api::app(AppState::new(db, testing::test_config(), mailer.clone()));
    let mut secrets = vec![
        PASSWORD.to_owned(),
        NEW_PASSWORD.to_owned(),
        RESET_PASSWORD.to_owned(),
    ];

    call(
        &app,
        post(
            "/api/auth/register",
            json!({"email": "ada@solaris.test", "username": "ada", "password": PASSWORD}),
        ),
    )
    .await;
    let link = testing::link_token(&mailer.last_to("ada@solaris.test").unwrap());
    secrets.push(link.clone());
    call(
        &app,
        post("/api/auth/verify-email/check", json!({"token": link})),
    )
    .await;
    call(
        &app,
        post(
            "/api/auth/verify-email",
            json!({"token": link, "password": PASSWORD}),
        ),
    )
    .await;

    let mut login = post(
        "/api/auth/login",
        json!({"email": "ada@solaris.test", "password": PASSWORD}),
    );
    login
        .headers_mut()
        .insert("x-client", "mobile".parse().unwrap());
    let (tokens, _) = call(&app, login).await;
    let access = tokens["access_token"].as_str().unwrap().to_owned();
    let refresh = tokens["refresh_token"].as_str().unwrap().to_owned();
    secrets.extend([access.clone(), refresh.clone()]);

    let mut refreshed = post("/api/auth/refresh", json!({"refresh_token": refresh}));
    refreshed
        .headers_mut()
        .insert("x-client", "mobile".parse().unwrap());
    let (tokens, _) = call(&app, refreshed).await;
    secrets.push(tokens["refresh_token"].as_str().unwrap().to_owned());
    // Reuse is logged (SEC-81), without the token.
    call(
        &app,
        post("/api/auth/refresh", json!({"refresh_token": refresh})),
    )
    .await;

    let bearer = |token: &str| format!("Bearer {token}");
    let mut web_login = post(
        "/api/auth/login",
        json!({"email": "ada@solaris.test", "password": PASSWORD}),
    );
    web_login
        .headers_mut()
        .insert("user-agent", "tests".parse().unwrap());
    let (web, cookie) = call(&app, web_login).await;
    let web_access = web["access_token"].as_str().unwrap().to_owned();
    secrets.push(web_access.clone());
    secrets.push(
        cookie
            .unwrap()
            .trim_start_matches("__Host-solaris_refresh=")
            .to_owned(),
    );

    let mut ticket = Request::post("/api/auth/ws-ticket")
        .body(Body::empty())
        .unwrap();
    ticket
        .headers_mut()
        .insert("authorization", bearer(&web_access).parse().unwrap());
    let (ticket, _) = call(&app, ticket).await;
    let ticket = ticket["ticket"].as_str().unwrap().to_owned();
    secrets.push(ticket.clone());
    // `/ws?ticket=…` carries the ticket in the URL: the request log must not record queries.
    call(
        &app,
        Request::get(format!("/ws?ticket={ticket}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    // Only the app's sessions issue hand-off codes; the first app session ended with the reuse.
    let mut app_login = post(
        "/api/auth/login",
        json!({"email": "ada@solaris.test", "password": PASSWORD}),
    );
    app_login
        .headers_mut()
        .insert("x-client", "mobile".parse().unwrap());
    let (app_tokens, _) = call(&app, app_login).await;
    let app_access = app_tokens["access_token"].as_str().unwrap().to_owned();
    secrets.extend([
        app_access.clone(),
        app_tokens["refresh_token"].as_str().unwrap().to_owned(),
    ]);
    let mut handoff = Request::post("/api/auth/web-handoff")
        .body(Body::empty())
        .unwrap();
    handoff
        .headers_mut()
        .insert("authorization", bearer(&app_access).parse().unwrap());
    let (code, _) = call(&app, handoff).await;
    let code = code["code"].as_str().unwrap().to_owned();
    secrets.push(code.clone());
    let mut redeem = post("/api/auth/web-handoff/redeem", json!({"code": code}));
    redeem
        .headers_mut()
        .insert("origin", ORIGIN.parse().unwrap());
    call(&app, redeem).await;

    let mut change = post(
        "/api/auth/password/change",
        json!({"current_password": PASSWORD, "new_password": NEW_PASSWORD}),
    );
    change
        .headers_mut()
        .insert("authorization", bearer(&web_access).parse().unwrap());
    call(&app, change).await;

    // Forgot / reset: the link's token and the new password stay out of the logs.
    call(
        &app,
        post(
            "/api/auth/password/forgot",
            json!({"email": "ada@solaris.test"}),
        ),
    )
    .await;
    let reset = mailer.last_to("ada@solaris.test").unwrap();
    assert_eq!(reset.template, "reset");
    let reset_token = testing::link_token(&reset);
    secrets.push(reset_token.clone());
    secrets.push(format!("reset-password#token={reset_token}"));
    call(
        &app,
        post(
            "/api/auth/password/reset",
            json!({"token": reset_token, "new_password": RESET_PASSWORD}),
        ),
    )
    .await;
    assert_eq!(
        mailer.last_to("ada@solaris.test").unwrap().template,
        "changed",
        "the reset went through"
    );

    assert!(
        logs_contain("refresh token reuse"),
        "the reuse warning is logged"
    );
    for secret in &secrets {
        assert!(
            !logs_contain(secret),
            "a secret reached the logs: {}…",
            &secret[..6]
        );
    }
    assert!(
        !logs_contain("ada@solaris.test"),
        "no e-mail addresses in the logs"
    );
}
