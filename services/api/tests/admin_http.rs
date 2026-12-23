//! The admin API over HTTP (T-04): only Admins get through (FR-04.1, SEC-04), whatever a
//! non-admin sends; a new role applies from the user's next request (FR-04.3, SEC-02).

use std::net::IpAddr;
use std::sync::Arc;

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{Role, UserId};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use utoipa::openapi::path::HttpMethod;

const PASSWORD: &str = "correct horse battery staple";

/// The admin routes of this crate, so the role matrix cannot pass by finding none.
const ADMIN_ROUTES: &[(&str, &str)] = &[
    ("PUT", "/api/admin/users/{id}/role"),
    ("POST", "/api/admin/users/{id}/suspension"),
    ("DELETE", "/api/admin/users/{id}/suspension"),
    ("GET", "/api/admin/users"),
    ("GET", "/api/admin/users/{id}"),
    ("GET", "/api/admin/users/{id}/history"),
    ("GET", "/api/admin/statistics"),
];

/// The app and a way to make logged-in users.
struct Fixture {
    app: Router,
    state: AppState,
    mailer: Arc<MemoryMailer>,
}

impl Fixture {
    fn new(db: PgPool) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db, testing::test_config(), mailer.clone());
        Self {
            app: api::app(state.clone()),
            state,
            mailer,
        }
    }

    /// A verified account with `role` and the access token of a fresh login.
    async fn user(&self, name: &str, role: Role) -> (UserId, String) {
        let email = format!("{name}@solaris.test");
        let id = testing::register_and_verify(
            &self.state.identity,
            &self.mailer,
            &email,
            name,
            PASSWORD,
        )
        .await;
        testing::set_role(&self.state.db, id, role).await;
        let token = self
            .state
            .identity
            .login(LoginInput {
                email,
                password: PASSWORD.to_owned(),
                user_agent: None,
                ip: IpAddr::from([10, 0, 0, 1]),
            })
            .await
            .unwrap()
            .access_token;
        (id, token)
    }

    async fn send(&self, request: Request<Body>) -> (StatusCode, Value) {
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        (status, body)
    }
}

fn request(method: Method, uri: &str, token: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    }
}

fn method(method: &HttpMethod) -> Method {
    match method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Post => Method::POST,
        HttpMethod::Put => Method::PUT,
        HttpMethod::Patch => Method::PATCH,
        HttpMethod::Delete => Method::DELETE,
        HttpMethod::Head => Method::HEAD,
        HttpMethod::Options => Method::OPTIONS,
        HttpMethod::Trace => Method::TRACE,
    }
}

/// Every operation of the contract under `/api/admin`, with its method.
fn admin_operations() -> Vec<(Method, String)> {
    let doc = api::openapi::document();
    let mut operations = Vec::new();
    for (path, item) in &doc.paths.paths {
        if !path.starts_with("/api/admin/") {
            continue;
        }
        for (http_method, operation) in [
            (HttpMethod::Get, &item.get),
            (HttpMethod::Post, &item.post),
            (HttpMethod::Put, &item.put),
            (HttpMethod::Patch, &item.patch),
            (HttpMethod::Delete, &item.delete),
        ] {
            if operation.is_some() {
                operations.push((method(&http_method), path.clone()));
            }
        }
    }
    operations
}

/// FR-04.1, SEC-04: a guest gets `401`; a User and a Moderator get `403` on every admin route,
/// also with a path, query and body that do not parse: the role is checked before anything the
/// caller sends is read. FR-04.9: so no route gives a non-Admin the Admin role.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn every_admin_route_refuses_guests_users_and_moderators(db: PgPool) {
    let fx = Fixture::new(db);
    let (_, user) = fx.user("ada", Role::User).await;
    let (_, moderator) = fx.user("maud", Role::Moderator).await;

    let operations = admin_operations();
    for (method, path) in ADMIN_ROUTES {
        assert!(
            operations
                .iter()
                .any(|(m, p)| m.as_str() == *method && p == path),
            "{method} {path} is in the contract"
        );
    }

    for (method, path) in &operations {
        // A path parameter that is no id, a query that does not parse, a body that is no JSON.
        let uri = path
            .split('/')
            .map(|s| if s.starts_with('{') { "not-an-id" } else { s })
            .collect::<Vec<_>>()
            .join("/")
            + "?page=-1&per_page=x&q=";
        let garbage = || {
            Request::builder()
                .method(method.clone())
                .uri(&uri)
                .header(header::CONTENT_TYPE, "application/json")
        };
        let (status, _) = fx.send(garbage().body(Body::from("{")).unwrap()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "guest: {method} {path}");
        for (who, token) in [("user", &user), ("moderator", &moderator)] {
            let (status, body) = fx
                .send(
                    garbage()
                        .header(header::AUTHORIZATION, format!("Bearer {token}"))
                        .body(Body::from("{"))
                        .unwrap(),
                )
                .await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{who}: {method} {path}");
            assert_eq!(body["error"]["code"], "forbidden", "{who}: {method} {path}");
        }
    }
}

/// FR-04.3 acceptance, SEC-02: a promoted user uses moderator routes with the token they
/// already hold; a demoted one cannot.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_new_role_applies_from_the_next_request(db: PgPool) {
    let fx = Fixture::new(db);
    let (_, admin) = fx.user("boss", Role::Admin).await;
    let (ada, token) = fx.user("ada", Role::User).await;
    let queue = || request(Method::GET, "/api/moderation/queue", Some(&token), None);
    let set_role = |role: &str| {
        request(
            Method::PUT,
            &format!("/api/admin/users/{}/role", ada.0),
            Some(&admin),
            Some(json!({ "role": role, "password": PASSWORD })),
        )
    };

    assert_eq!(fx.send(queue()).await.0, StatusCode::FORBIDDEN);
    assert_eq!(
        fx.send(set_role("moderator")).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(fx.send(queue()).await.0, StatusCode::OK);
    assert_eq!(fx.send(set_role("user")).await.0, StatusCode::NO_CONTENT);
    assert_eq!(fx.send(queue()).await.0, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn role_changes_over_http(db: PgPool) {
    let fx = Fixture::new(db);
    let (boss, admin) = fx.user("boss", Role::Admin).await;
    let (ada, _) = fx.user("ada", Role::User).await;
    let put = |user: String, body: Value| {
        request(
            Method::PUT,
            &format!("/api/admin/users/{user}/role"),
            Some(&admin),
            Some(body),
        )
    };
    // The same role again: `204`, nothing changes.
    assert_eq!(
        fx.send(put(
            ada.0.to_string(),
            json!({ "role": "user", "password": PASSWORD })
        ))
        .await
        .0,
        StatusCode::NO_CONTENT
    );
    // Own role: `403`.
    let (status, body) = fx
        .send(put(
            boss.0.to_string(),
            json!({ "role": "user", "password": PASSWORD }),
        ))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "forbidden");
    // Unknown role, missing field: `422` in the error contract.
    for bad in [json!({ "role": "owner", "password": PASSWORD }), json!({})] {
        let (status, body) = fx.send(put(ada.0.to_string(), bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["error"]["code"], "validation");
    }
    // Unknown and malformed ids: `404`.
    for id in [uuid::Uuid::now_v7().to_string(), "nope".to_owned()] {
        let (status, body) = fx
            .send(put(
                id,
                json!({ "role": "moderator", "password": PASSWORD }),
            ))
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"]["code"], "not_found");
    }
}

/// FR-04.4 acceptance: a suspended user is refused from the next request; lifting restores
/// access; a past end, an empty reason, a missing `ends_at` and a second suspension are
/// refused, and a refused request suspends nobody. A lift needs a reason (W-ADMIN-06), which
/// the history returns.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn suspend_and_lift_over_http(db: PgPool) {
    let fx = Fixture::new(db);
    let (_, admin) = fx.user("boss", Role::Admin).await;
    let (ada, token) = fx.user("ada", Role::User).await;
    let uri = format!("/api/admin/users/{}/suspension", ada.0);
    let suspend = |body: Value| request(Method::POST, &uri, Some(&admin), Some(body));
    let lift_with = |body: Option<Value>| request(Method::DELETE, &uri, Some(&admin), body);
    let lift = || lift_with(Some(json!({ "reason": "Appeal accepted" })));
    let me = || request(Method::GET, "/api/auth/me", Some(&token), None);

    for bad in [
        json!({ "reason": "Spam.", "ends_at": "2020-01-01T00:00:00Z" }),
        json!({ "reason": "  ", "ends_at": null }),
        json!({ "ends_at": null }),
        // Leaving `ends_at` out must not suspend until lifted (spec section 29).
        json!({ "reason": "Spam." }),
    ] {
        let (status, body) = fx.send(suspend(bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["error"]["code"], "validation");
    }
    assert_eq!(fx.send(me()).await.0, StatusCode::OK);

    let (status, _) = fx
        .send(suspend(json!({ "reason": "Spam.", "ends_at": null })))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = fx.send(me()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "account_suspended");
    let (status, body) = fx
        .send(suspend(
            json!({ "reason": "Again.", "ends_at": "2999-01-01T00:00:00Z" }),
        ))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "conflict");

    // W-ADMIN-06: the lift needs a reason, like the suspension; a refused lift lifts nothing.
    for bad in [
        None,
        Some(json!({})),
        Some(json!({ "reason": " " })),
        Some(json!({ "reason": "a".repeat(1001) })),
    ] {
        let (status, body) = fx.send(lift_with(bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["error"]["code"], "validation");
    }
    assert_eq!(fx.send(me()).await.0, StatusCode::FORBIDDEN);

    assert_eq!(fx.send(lift()).await.0, StatusCode::NO_CONTENT);
    assert_eq!(fx.send(me()).await.0, StatusCode::OK);
    let (status, body) = fx
        .send(request(
            Method::GET,
            &format!("/api/admin/users/{}/history", ada.0),
            Some(&admin),
            None,
        ))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["entries"][0]["kind"], "suspension_lifted");
    assert_eq!(body["entries"][0]["reason"], "Appeal accepted");
    let (status, body) = fx.send(lift()).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "conflict");

    // With an end date in the future.
    let (status, _) = fx
        .send(suspend(
            json!({ "reason": "Spam.", "ends_at": "2999-01-01T00:00:00Z" }),
        ))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(fx.send(me()).await.0, StatusCode::FORBIDDEN);
}

/// FR-04.2 acceptance over HTTP: search, the status of each user, the user page.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn list_and_detail_over_http(db: PgPool) {
    let fx = Fixture::new(db);
    let (_, admin) = fx.user("boss", Role::Admin).await;
    let (ada, _) = fx.user("ada", Role::User).await;
    let get = |uri: &str| request(Method::GET, uri, Some(&admin), None);

    let (status, body) = fx.send(get("/api/admin/users?q=ADA&per_page=10")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    assert_eq!(body["page"], 1);
    assert_eq!(body["per_page"], 10);
    let user = &body["users"][0];
    assert_eq!(user["id"], ada.0.to_string());
    assert_eq!(user["username"], "ada");
    assert_eq!(user["email"], "ada@solaris.test");
    assert_eq!(user["role"], "user");
    assert_eq!(user["verified"], false);
    assert_eq!(user["suspension"], Value::Null);
    assert!(user["registered_at"].is_string());

    let (status, body) = fx
        .send(get("/api/admin/users?role=admin&status=active&sort=oldest"))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["users"][0]["username"], "boss");

    for bad in [
        "/api/admin/users?role=owner",
        "/api/admin/users?status=banned",
        "/api/admin/users?per_page=1000",
        "/api/admin/users?page=0",
        "/api/admin/users?verified=maybe",
    ] {
        let (status, body) = fx.send(get(bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
        assert_eq!(body["error"]["code"], "validation", "{bad}");
    }

    let (status, body) = fx.send(get(&format!("/api/admin/users/{}", ada.0))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["username"], "ada");
    assert_eq!(body["suspension"], Value::Null);
    for id in [uuid::Uuid::now_v7().to_string(), "nope".to_owned()] {
        let (status, body) = fx.send(get(&format!("/api/admin/users/{id}"))).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"]["code"], "not_found");
    }
}

/// FR-04.5 over HTTP: the role change made through the API is in the user's history.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn history_over_http(db: PgPool) {
    let fx = Fixture::new(db);
    let (boss, admin) = fx.user("boss", Role::Admin).await;
    let (ada, _) = fx.user("ada", Role::User).await;
    let (status, _) = fx
        .send(request(
            Method::PUT,
            &format!("/api/admin/users/{}/role", ada.0),
            Some(&admin),
            Some(json!({ "role": "moderator", "password": PASSWORD })),
        ))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let history = |uri: String| request(Method::GET, &uri, Some(&admin), None);
    let (status, body) = fx
        .send(history(format!("/api/admin/users/{}/history", ada.0)))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["page"], 1);
    assert_eq!(body["page_size"], 50);
    let entry = &body["entries"][0];
    assert_eq!(entry["kind"], "role_changed");
    assert_eq!(entry["old_role"], "user");
    assert_eq!(entry["new_role"], "moderator");
    assert_eq!(entry["by"]["id"], boss.0.to_string());
    assert_eq!(entry["by"]["name"], "boss");
    assert_eq!(entry["by"]["role"], "admin");
    assert!(entry["at"].is_string());

    let (status, _) = fx
        .send(history(format!(
            "/api/admin/users/{}/history?page=0",
            ada.0
        )))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = fx
        .send(history(format!(
            "/api/admin/users/{}/history",
            uuid::Uuid::now_v7()
        )))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// SR-08 (ADR 0037): an Admin's bearer token alone changes no role. Without the password, or
/// with a wrong one, the answer is deletion's `422` and nothing changes or is mailed; with it,
/// the role changes and every Admin and the user get the notice E-06.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_role_change_needs_the_admins_password_over_http(db: PgPool) {
    let fx = Fixture::new(db);
    let (_, admin) = fx.user("boss", Role::Admin).await;
    let (ada, _) = fx.user("ada", Role::User).await;
    let uri = format!("/api/admin/users/{}/role", ada.0);
    let put = |body: Value| request(Method::PUT, &uri, Some(&admin), Some(body));
    let role_of = || async {
        let (_, body) = fx
            .send(request(
                Method::GET,
                &format!("/api/admin/users/{}", ada.0),
                Some(&admin),
                None,
            ))
            .await;
        body["user"]["role"].clone()
    };
    let notices = || {
        fx.mailer
            .sent()
            .into_iter()
            .filter(|mail| mail.template == "role-changed")
            .count()
    };

    for body in [
        json!({ "role": "admin" }),
        json!({ "role": "admin", "password": "not the password" }),
        json!({ "role": "admin", "google_id_token": "not.a.token" }),
    ] {
        let (status, answer) = fx.send(put(body.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(answer["error"]["code"], "validation", "{body}");
        assert_eq!(answer["error"]["message"], "wrong password", "{body}");
    }
    assert_eq!(role_of().await, json!("user"));
    assert_eq!(notices(), 0);

    let (status, _) = fx
        .send(put(json!({ "role": "admin", "password": PASSWORD })))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(role_of().await, json!("admin"));
    assert_eq!(notices(), 2, "the deciding Admin and ada, now an Admin too");
}
