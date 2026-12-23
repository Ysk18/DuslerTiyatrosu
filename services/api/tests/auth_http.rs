//! Auth routes over HTTP: transport, cookies, CSRF defences and error shapes (identity auth spec
//! §7.3, §9; SEC-13, SEC-41, SEC-100, SEC-101).

use std::sync::Arc;

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{mail::MemoryMailer, testing};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";
const ORIGIN: &str = "http://localhost:8080";

struct TestApp {
    app: Router,
    state: AppState,
    mailer: Arc<MemoryMailer>,
}

impl TestApp {
    fn new(db: PgPool) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db, testing::test_config(), mailer.clone());
        Self {
            app: api::app(state.clone()),
            state,
            mailer,
        }
    }

    async fn user(&self) {
        testing::register_and_verify(
            &self.state.identity,
            &self.mailer,
            "ada@solaris.test",
            "ada",
            PASSWORD,
        )
        .await;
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

    async fn post(
        &self,
        uri: &str,
        headers: &[(&str, &str)],
        body: Option<Value>,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut request = Request::post(uri);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let request = match body {
            Some(body) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        };
        self.send(request.unwrap()).await
    }

    async fn web_login(&self) -> (Value, String) {
        let (status, headers, body) = self
            .post(
                "/api/auth/login",
                &[],
                Some(json!({"email": "ada@solaris.test", "password": PASSWORD})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        (body, refresh_cookie(&headers).expect("a refresh cookie"))
    }
}

/// The `__Host-solaris_refresh=…` part of the Set-Cookie header, if any.
fn refresh_cookie(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap().to_owned())
        .find(|cookie| cookie.starts_with("__Host-solaris_refresh="))
}

/// The Set-Cookie that expires the cookie of the old name (`solaris_refresh`, `Path=/api/auth`,
/// before ADR 0034), if any.
fn old_cookie_cleared(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap())
        .any(|cookie| {
            cookie.starts_with("solaris_refresh=;")
                && cookie.contains("Path=/api/auth;")
                && cookie.contains("Max-Age=0")
        })
}

fn cookie_value(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap().to_owned()
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn web_login_sets_a_strict_http_only_host_cookie(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (body, cookie) = app.web_login().await;

    assert_eq!(body["token_type"], "Bearer");
    assert_eq!(body["expires_in"], 900);
    assert!(body["access_token"].as_str().unwrap().len() > 20);
    assert!(
        body.get("refresh_token").is_none(),
        "web clients never see the refresh token"
    );
    assert_eq!(body["user"]["username"], "ada");
    assert_eq!(body["user"]["role"], "user");
    for attribute in [
        "HttpOnly",
        "Secure",
        "SameSite=Strict",
        "Path=/;",
        "Max-Age=2592000",
    ] {
        assert!(
            cookie.contains(attribute),
            "{attribute} missing in {cookie}"
        );
    }
    // `__Host-` (SR-51): no `Domain`, so no other host under a shared parent domain (the free
    // `*.cloudapp.azure.com` name of staging) can set or shadow it.
    assert!(!cookie.contains("Domain"), "{cookie}");
}

/// A cookie that another host under the same registrable domain could plant (SR-51): the old
/// name, without the `__Host-` prefix. It is not read, so it signs nobody in.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_refresh_cookie_without_the_host_prefix_is_ignored(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (_, cookie) = app.web_login().await;
    let token = cookie_value(&cookie)
        .trim_start_matches("__Host-solaris_refresh=")
        .to_owned();
    let planted = format!("solaris_refresh={token}");
    let (status, headers, body) = app
        .post(
            "/api/auth/refresh",
            &[("cookie", &planted), ("origin", ORIGIN)],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert!(refresh_cookie(&headers).is_none());
}

/// With a planted cookie of the old name next to the real one, the real one is used, in either
/// order the browser sends them.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_host_cookie_is_used_next_to_a_planted_one(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (_, mut cookie) = app.web_login().await;
    for planted_first in [true, false] {
        let real = cookie_value(&cookie);
        let both = if planted_first {
            format!("solaris_refresh=planted; {real}")
        } else {
            format!("{real}; solaris_refresh=planted")
        };
        let (status, headers, body) = app
            .post(
                "/api/auth/refresh",
                &[("cookie", &both), ("origin", ORIGIN)],
                None,
            )
            .await;
        assert_eq!(
            status,
            StatusCode::OK,
            "planted first: {planted_first}, {body}"
        );
        assert_eq!(body["user"]["username"], "ada");
        // The refresh rotates the token: the next round sends the new cookie.
        cookie = refresh_cookie(&headers).expect("a rotated cookie");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn mobile_login_returns_the_refresh_token_in_the_body(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (status, headers, body) = app
        .post(
            "/api/auth/login",
            &[("x-client", "mobile")],
            Some(json!({"email": "ada@solaris.test", "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["refresh_token"].as_str().unwrap().len(), 43);
    assert!(refresh_cookie(&headers).is_none());

    let (status, _, refreshed) = app
        .post(
            "/api/auth/refresh",
            &[("x-client", "mobile")],
            Some(json!({"refresh_token": body["refresh_token"]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(refreshed["refresh_token"], body["refresh_token"]);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn cookie_refresh_with_no_body_answers_token_response(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (_, cookie) = app.web_login().await;
    let (status, headers, body) = app
        .post(
            "/api/auth/refresh",
            &[("cookie", &cookie_value(&cookie)), ("origin", ORIGIN)],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["user"]["role"], "user");
    assert!(body.get("refresh_token").is_none());
    let rotated = refresh_cookie(&headers).expect("a new cookie");
    assert_ne!(cookie_value(&rotated), cookie_value(&cookie));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn cookie_refresh_from_a_foreign_origin_is_unauthorized(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (_, cookie) = app.web_login().await;
    let (status, _, body) = app
        .post(
            "/api/auth/refresh",
            &[
                ("cookie", &cookie_value(&cookie)),
                ("origin", "https://evil.example"),
            ],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "unauthorized");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn cookie_refresh_without_origin_is_unauthorized(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (_, cookie) = app.web_login().await;
    let (status, _, _) = app
        .post(
            "/api/auth/refresh",
            &[("cookie", &cookie_value(&cookie))],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn refresh_without_any_token_is_unauthorized(db: PgPool) {
    let app = TestApp::new(db);
    let (status, _, _) = app
        .post("/api/auth/refresh", &[("origin", ORIGIN)], None)
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn logout_clears_the_cookie_and_ends_the_session(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (_, cookie) = app.web_login().await;
    let (status, headers, _) = app
        .post(
            "/api/auth/logout",
            &[("cookie", &cookie_value(&cookie)), ("origin", ORIGIN)],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cleared = refresh_cookie(&headers).expect("a clearing cookie");
    assert!(
        cleared.contains("Max-Age=0") && cleared.contains("Path=/;"),
        "{cleared}"
    );
    // A cookie of the old name from before ADR 0034 still holds a working token: logout expires
    // it too, so it does not wait out its 30 days in the browser.
    assert!(old_cookie_cleared(&headers), "{headers:?}");

    let (status, _, _) = app
        .post(
            "/api/auth/refresh",
            &[("cookie", &cookie_value(&cookie)), ("origin", ORIGIN)],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn logout_without_a_token_is_no_content(db: PgPool) {
    let app = TestApp::new(db);
    let (status, _, _) = app.post("/api/auth/logout", &[], None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn logout_all_needs_a_bearer_token(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (body, cookie) = app.web_login().await;
    let (status, _, _) = app.post("/api/auth/logout-all", &[], None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let bearer = format!("Bearer {}", body["access_token"].as_str().unwrap());
    let (status, _, _) = app
        .post("/api/auth/logout-all", &[("authorization", &bearer)], None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = app
        .post(
            "/api/auth/refresh",
            &[("cookie", &cookie_value(&cookie)), ("origin", ORIGIN)],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn errors_have_the_contract_codes(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (status, _, body) = app
        .post(
            "/api/auth/login",
            &[],
            Some(json!({"email": "ada@solaris.test", "password": "wrong horse battery staple"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "unauthorized");

    sqlx::query("UPDATE identity.users SET email_verified_at = NULL")
        .execute(&app.state.db)
        .await
        .unwrap();
    let (status, _, body) = app
        .post(
            "/api/auth/login",
            &[],
            Some(json!({"email": "ada@solaris.test", "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "email_not_verified");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn rate_limits_answer_429_with_retry_after_and_ignore_spoofed_ips(db: PgPool) {
    // No trusted proxy in the test config: X-Real-IP and X-Forwarded-For cannot pick the key.
    let app = TestApp::new(db);
    // 30 registrations an hour per IP (SR-07, ADR 0035).
    for n in 0..30 {
        let spoof = format!("203.0.113.{n}");
        let (status, _, body) = app
            .post(
                "/api/auth/register",
                &[("x-real-ip", &spoof), ("x-forwarded-for", &spoof)],
                Some(json!({"email": format!("u{n}@solaris.test"), "username": format!("user_{n}"), "password": PASSWORD})),
            )
            .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    }
    let (status, headers, body) = app
        .post(
            "/api/auth/register",
            &[("x-real-ip", "203.0.113.99")],
            Some(json!({"email": "u30@solaris.test", "username": "user_30", "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"]["code"], "rate_limited");
    let retry: u64 = headers["retry-after"].to_str().unwrap().parse().unwrap();
    assert!((1..=3600).contains(&retry));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn register_and_verify_over_http(db: PgPool) {
    let app = TestApp::new(db);
    let (status, _, _) = app
        .post(
            "/api/auth/register",
            &[],
            Some(json!({"email": "ada@solaris.test", "username": "ada", "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let token = testing::link_token(&app.mailer.last_to("ada@solaris.test").unwrap());
    let verify = json!({"token": token, "password": PASSWORD});
    let (status, _, _) = app
        .post("/api/auth/verify-email", &[], Some(verify.clone()))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = app.post("/api/auth/verify-email", &[], Some(verify)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = app
        .post(
            "/api/auth/verify-email/resend",
            &[],
            Some(json!({"email": "nobody@solaris.test"})),
        )
        .await;
    assert_eq!(status, StatusCode::ACCEPTED);
}

/// SR-04 (ADR 0037): verifying needs the link and the account's password. Without the password
/// the body is `422`, a wrong one `401`; both leave the account unverified and the link usable.
/// Opening the link (a scanner's `GET`) does nothing. The check answers the username and the
/// creation time without verifying.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn verify_needs_the_password_over_http(db: PgPool) {
    let app = TestApp::new(db.clone());
    let (status, _, _) = app
        .post(
            "/api/auth/register",
            &[],
            Some(json!({"email": "ada@solaris.test", "username": "ada", "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let token = testing::link_token(&app.mailer.last_to("ada@solaris.test").unwrap());
    let verified = || async {
        sqlx::query_scalar::<_, bool>(
            "SELECT email_verified_at IS NOT NULL FROM identity.users WHERE email = 'ada@solaris.test'",
        )
        .fetch_one(&db)
        .await
        .unwrap()
    };

    // A mail scanner opening the link, or a GET of the route, changes nothing.
    for uri in [
        format!("/api/auth/verify-email?token={token}"),
        "/api/auth/verify-email".to_owned(),
    ] {
        let (status, _, _) = app
            .send(Request::get(uri).body(Body::empty()).unwrap())
            .await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    }
    let (status, _, body) = app
        .post(
            "/api/auth/verify-email/check",
            &[],
            Some(json!({"token": token})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["username"], "ada");
    assert!(body["created_at"].is_string(), "{body}");
    assert_eq!(body.as_object().unwrap().len(), 2, "nothing else: {body}");
    assert!(!verified().await);

    let (status, _, body) = app
        .post("/api/auth/verify-email", &[], Some(json!({"token": token})))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (status, _, body) = app
        .post(
            "/api/auth/verify-email",
            &[],
            Some(json!({"token": token, "password": "not the password at all"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert_eq!(body["error"]["code"], "unauthorized");
    assert!(!verified().await);

    let (status, _, _) = app
        .post(
            "/api/auth/verify-email",
            &[],
            Some(json!({"token": token, "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(verified().await);
    let (status, _, _) = app
        .post(
            "/api/auth/verify-email/check",
            &[],
            Some(json!({"token": token})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn delete_account_clears_the_cookie(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (body, _) = app.web_login().await;
    let bearer = format!("Bearer {}", body["access_token"].as_str().unwrap());
    let request = Request::delete("/api/auth/account")
        .header("authorization", &bearer)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"password": PASSWORD}).to_string()))
        .unwrap();
    let (status, headers, _) = app.send(request).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(refresh_cookie(&headers).unwrap().contains("Max-Age=0"));
    assert!(old_cookie_cleared(&headers), "{headers:?}");
    let (status, _, _) = app
        .post(
            "/api/auth/login",
            &[],
            Some(json!({"email": "ada@solaris.test", "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn ws_ticket_route_issues_a_30_second_ticket(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (body, _) = app.web_login().await;
    let bearer = format!("Bearer {}", body["access_token"].as_str().unwrap());
    let (status, _, ticket) = app
        .post("/api/auth/ws-ticket", &[("authorization", &bearer)], None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ticket["expires_in"], 30);
    let actor = app
        .state
        .identity
        .redeem_ws_ticket(ticket["ticket"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(actor.id.0.to_string(), body["user"]["id"].as_str().unwrap());
}

async fn handoff_code(app: &TestApp) -> String {
    let (status, _, body) = app
        .post(
            "/api/auth/login",
            &[("x-client", "mobile")],
            Some(json!({"email": "ada@solaris.test", "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let bearer = format!("Bearer {}", body["access_token"].as_str().unwrap());
    let (status, _, code) = app
        .post("/api/auth/web-handoff", &[("authorization", &bearer)], None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(code["expires_in"], 60);
    code["code"].as_str().unwrap().to_owned()
}

/// SEC-ID-05: a web session (a stolen web access token) cannot issue a hand-off code; its `POST`
/// gets the same answer as a `POST` to a missing route.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_web_session_gets_the_answer_of_a_missing_route(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (tokens, _) = app.web_login().await;
    let bearer = format!("Bearer {}", tokens["access_token"].as_str().unwrap());
    let issue = app
        .post("/api/auth/web-handoff", &[("authorization", &bearer)], None)
        .await;
    let missing = app
        .post(
            "/api/auth/no-such-route",
            &[("authorization", &bearer)],
            None,
        )
        .await;
    assert_eq!(issue.0, StatusCode::NOT_FOUND, "{}", issue.2);
    assert_eq!((issue.0, &issue.2), (missing.0, &missing.2));
    assert_eq!(issue.2["error"]["code"], "not_found");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn redeem_sets_the_web_cookie(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let code = handoff_code(&app).await;
    let (status, headers, body) = app
        .post(
            "/api/auth/web-handoff/redeem",
            &[("origin", ORIGIN), ("x-client", "mobile")],
            Some(json!({"code": code})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["user"]["username"], "ada");
    assert!(
        body.get("refresh_token").is_none(),
        "always the web transport"
    );
    assert!(refresh_cookie(&headers).unwrap().contains("HttpOnly"));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn redeem_from_a_foreign_origin_is_unauthorized(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let code = handoff_code(&app).await;
    for headers in [vec![("origin", "https://evil.example")], vec![]] {
        let (status, _, _) = app
            .post(
                "/api/auth/web-handoff/redeem",
                &headers,
                Some(json!({"code": code})),
            )
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    // The refused attempts did not use the code up.
    let (status, _, _) = app
        .post(
            "/api/auth/web-handoff/redeem",
            &[("origin", ORIGIN)],
            Some(json!({"code": code})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

/// SR-09 (#262): a hand-off link cannot plant another account's session in a browser that is
/// logged in. The web sends its bearer with the redeem; a code of another user is refused and
/// the caller's session stays as it was.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn redeem_refuses_another_users_code_and_keeps_the_callers_session(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    testing::register_and_verify(
        &app.state.identity,
        &app.mailer,
        "grace@solaris.test",
        "grace",
        PASSWORD,
    )
    .await;
    let (status, headers, grace) = app
        .post(
            "/api/auth/login",
            &[],
            Some(json!({"email": "grace@solaris.test", "password": PASSWORD})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    let grace_bearer = format!("Bearer {}", grace["access_token"].as_str().unwrap());
    let grace_cookie = cookie_value(&refresh_cookie(&headers).unwrap());
    // Ada's code, as an attacker's page would hand it to Grace's browser.
    let code = handoff_code(&app).await;

    let (status, headers, body) = app
        .post(
            "/api/auth/web-handoff/redeem",
            &[("origin", ORIGIN), ("authorization", &grace_bearer)],
            Some(json!({"code": code})),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert_eq!(body["error"]["code"], "unauthorized");
    assert!(
        headers.get(header::SET_COOKIE).is_none(),
        "the browser's cookie is neither replaced nor cleared"
    );

    // Grace is still logged in, as herself.
    let (status, _, body) = app
        .post(
            "/api/auth/refresh",
            &[("cookie", &grace_cookie), ("origin", ORIGIN)],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["user"]["username"], "grace");
    // The refused code is used up: nobody can plant it afterwards.
    let (status, _, _) = app
        .post(
            "/api/auth/web-handoff/redeem",
            &[("origin", ORIGIN)],
            Some(json!({"code": code})),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// SR-09 (#262): the browser is already logged in as the code's user: the redeem succeeds
/// without a second session, and the browser keeps the one it has (a new access token for it,
/// no cookie: one success status per operation, `openapi.rs`).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn redeem_by_the_same_user_keeps_the_browsers_session(db: PgPool) {
    let app = TestApp::new(db.clone());
    app.user().await;
    let (tokens, cookie) = app.web_login().await;
    let bearer = format!("Bearer {}", tokens["access_token"].as_str().unwrap());
    let code = handoff_code(&app).await;
    let sessions = || async {
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM identity.sessions")
            .fetch_one(&db)
            .await
            .unwrap()
    };
    let before = sessions().await;

    let (status, headers, body) = app
        .post(
            "/api/auth/web-handoff/redeem",
            &[("origin", ORIGIN), ("authorization", &bearer)],
            Some(json!({"code": code})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(headers.get(header::SET_COOKIE).is_none());
    assert!(body.get("refresh_token").is_none());
    assert_eq!(body["user"]["username"], "ada");
    assert_eq!(sessions().await, before, "no second session");
    let me = Request::get("/api/auth/me")
        .header(
            "authorization",
            format!("Bearer {}", body["access_token"].as_str().unwrap()),
        )
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = app.send(me).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "the new access token is for the same session"
    );

    let (status, _, _) = app
        .post(
            "/api/auth/refresh",
            &[("cookie", &cookie_value(&cookie)), ("origin", ORIGIN)],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn malformed_bodies_answer_with_the_error_contract(db: PgPool) {
    let app = TestApp::new(db);
    let (status, _, body) = app
        .post(
            "/api/auth/login",
            &[],
            Some(json!({"email": "ada@solaris.test"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");

    let request = Request::post("/api/auth/register")
        .body(Body::from(
            r#"{"email":"a@b.test","username":"ada","password":"x"}"#,
        ))
        .unwrap();
    let (status, _, body) = app.send(request).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn forgot_and_reset_over_http(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    let (_, cookie) = app.web_login().await;

    for email in ["ada@solaris.test", "nobody@solaris.test"] {
        let (status, _, body) = app
            .post(
                "/api/auth/password/forgot",
                &[],
                Some(json!({"email": email})),
            )
            .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{email}");
        assert_eq!(body, Value::Null, "same empty body either way");
    }
    let token = testing::link_token(&app.mailer.last_to("ada@solaris.test").unwrap());

    let (status, _, body) = app
        .post(
            "/api/auth/password/reset",
            &[],
            Some(json!({"token": token, "new_password": "password123"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");

    let (status, _, body) = app
        .post(
            "/api/auth/password/reset",
            &[],
            Some(json!({"token": token, "new_password": "purple elephant dances quietly"})),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let (status, _, body) = app
        .post(
            "/api/auth/password/reset",
            &[],
            Some(json!({"token": token, "new_password": "purple elephant dances quietly"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");

    // The web session from before the reset is over.
    let (status, _, _) = app
        .post(
            "/api/auth/refresh",
            &[("cookie", &cookie_value(&cookie)), ("origin", ORIGIN)],
            None,
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn forgot_answers_422_only_for_a_malformed_email(db: PgPool) {
    let app = TestApp::new(db);
    let (status, _, body) = app
        .post(
            "/api/auth/password/forgot",
            &[],
            Some(json!({"email": "not-an-email"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn forgot_over_the_limit_still_answers_202(db: PgPool) {
    let app = TestApp::new(db);
    for _ in 0..12 {
        let (status, headers, _) = app
            .post(
                "/api/auth/password/forgot",
                &[],
                Some(json!({"email": "nobody@solaris.test"})),
            )
            .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        assert!(headers.get("retry-after").is_none());
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn forgot_over_the_ip_limit_answers_429_with_retry_after(db: PgPool) {
    // SR-07 (#260): the per-IP budget (30 an hour) is not silent; the per-e-mail one is.
    let app = TestApp::new(db);
    for n in 0..30 {
        let (status, _, body) = app
            .post(
                "/api/auth/password/forgot",
                &[],
                Some(json!({"email": format!("nobody{n}@solaris.test")})),
            )
            .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    }
    let (status, headers, body) = app
        .post(
            "/api/auth/password/forgot",
            &[],
            Some(json!({"email": "someone@solaris.test"})),
        )
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "rate_limited");
    assert!(headers.get("retry-after").is_some());
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn reset_attempts_answer_429_with_retry_after(db: PgPool) {
    let app = TestApp::new(db);
    let attempt = json!({"token": "nope", "new_password": "purple elephant dances quietly"});
    for _ in 0..30 {
        let (status, _, _) = app
            .post("/api/auth/password/reset", &[], Some(attempt.clone()))
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let (status, headers, body) = app
        .post("/api/auth/password/reset", &[], Some(attempt))
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"]["code"], "rate_limited");
    let retry: u64 = headers["retry-after"].to_str().unwrap().parse().unwrap();
    assert!((1..=60).contains(&retry), "{retry}");
}

/// CSRF on the staff tools (SEC-ID-25): staff routes, like every route but refresh and logout,
/// read only the `Authorization` header, which a foreign page cannot set. A moderator's refresh
/// cookie, which the browser would attach to a forged request, authenticates nothing there.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_refresh_cookie_alone_does_not_reach_a_staff_route(db: PgPool) {
    let app = TestApp::new(db.clone());
    let moderator = testing::register_and_verify(
        &app.state.identity,
        &app.mailer,
        "ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    testing::set_role(&db, moderator, kernel::Role::Moderator).await;
    let (tokens, cookie) = app.web_login().await;

    let queue = |auth: Option<(&'static str, String)>| {
        let mut request = Request::get("/api/moderation/queue")
            .header("origin", "https://evil.example")
            .header(header::COOKIE, cookie.clone());
        if let Some((name, value)) = auth {
            request = request.header(name, value);
        }
        request.body(Body::empty()).unwrap()
    };
    let (status, _, body) = app.send(queue(None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    // The same moderator with the bearer token reaches it, so the 401 is about the cookie.
    let bearer = format!("Bearer {}", tokens["access_token"].as_str().unwrap());
    let (status, _, body) = app.send(queue(Some(("authorization", bearer)))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

// --- password strength (BG-ID-02, W-AUTH-03, SEC-ID-27) ------------------------------------

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn password_strength_is_anonymous_and_json(db: PgPool) {
    let app = TestApp::new(db);

    let (status, _, body) = app
        .post(
            "/api/auth/password-strength",
            &[],
            Some(json!({"password": PASSWORD, "email": "ada@solaris.test", "username": "ada"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["ok"], true);
    assert!(body["score"].as_u64().unwrap() >= 3);
    assert_eq!(body["reason"], Value::Null);

    let (status, _, body) = app
        .post(
            "/api/auth/password-strength",
            &[],
            Some(json!({"password": "short"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["ok"], false);
    assert_eq!(body["reason"], "use at least 10 characters");

    let (status, _, body) = app
        .post(
            "/api/auth/password-strength",
            &[],
            Some(json!({"password": PASSWORD, "username": "a".repeat(31)})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
#[tracing_test::traced_test]
async fn password_strength_body_is_not_logged(db: PgPool) {
    let app = TestApp::new(db);
    let secret = "a quiet unlogged passphrase 41";
    let (status, _, _) = app
        .post(
            "/api/auth/password-strength",
            &[],
            Some(json!({"password": secret, "email": "hint@solaris.test"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    // The request itself is logged (method and path), so the capture works.
    assert!(logs_contain("/api/auth/password-strength"));
    assert!(!logs_contain(secret));
    assert!(!logs_contain("hint@solaris.test"));
}

// --- reset link check (BG-ID-03, W-AUTH-08, UI-060, SEC-ID-28) -----------------------------

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn reset_check_204_and_422_json(db: PgPool) {
    let app = TestApp::new(db);
    app.user().await;
    app.state
        .identity
        .forgot_password("ada@solaris.test", "198.51.100.1".parse().unwrap())
        .await
        .unwrap();
    let mail = app
        .mailer
        .sent()
        .into_iter()
        .rfind(|mail| mail.template == "reset")
        .expect("a reset mail");
    let token = testing::link_token(&mail);

    let (status, headers, body) = app
        .post(
            "/api/auth/password/reset/check",
            &[],
            Some(json!({"token": token})),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert!(headers.get(header::SET_COOKIE).is_none());

    let (status, _, body) = app
        .post(
            "/api/auth/password/reset/check",
            &[],
            Some(json!({"token": "nope"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");
    assert_eq!(body["error"]["message"], "invalid or expired link");
}
