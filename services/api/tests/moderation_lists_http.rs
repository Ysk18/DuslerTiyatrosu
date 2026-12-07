//! Word lists, blocked domains and flag-only mode over HTTP (W-MOD-06 to W-MOD-08; FR-15.1,
//! FR-15.2, FR-15.9; SEC-MOD-05, SEC-MOD-06). Design:
//! `docs/superpowers/specs/2026-12-06-moderation-word-lists-design.md`.

use std::{net::IpAddr, sync::Arc};

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{AppError, Role, UserId};
use moderation::{ContentKind, ContentRef};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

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
        let tokens = self
            .state
            .identity
            .login(LoginInput {
                email,
                password: PASSWORD.into(),
                user_agent: None,
                ip: IpAddr::from([10, 0, 0, 1]),
            })
            .await
            .unwrap();
        (id, tokens.access_token)
    }

    async fn call(
        &self,
        method: Method,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {token}"));
        let body = match body {
            Some(body) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        let response = self
            .app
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
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn staff_manage_a_word_list_and_new_reviews_meet_it(db: PgPool) {
    let app = TestApp::new(db);
    let (_, deniz) = app.user("deniz", Role::Moderator).await;
    let (ada, _) = app.user("ada", Role::User).await;

    let (status, added) = app
        .call(
            Method::POST,
            "/api/moderation/words",
            &deniz,
            Some(json!({"list": "en", "word": "free tickets", "action": "flag"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(added["word"], "free tickets");
    assert_eq!(added["action"], "flag");
    assert_eq!(added["added_by_name"], "deniz");
    let id = added["id"].as_str().unwrap().to_owned();

    let (status, body) = app
        .call(
            Method::POST,
            "/api/moderation/words",
            &deniz,
            Some(json!({"list": "en", "word": "Free Tickets", "action": "block"})),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "conflict");

    let (status, changed) = app
        .call(
            Method::PATCH,
            &format!("/api/moderation/words/{id}"),
            &deniz,
            Some(json!({"action": "block"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["action"], "block");

    let (status, list) = app
        .call(Method::GET, "/api/moderation/words?list=en", &deniz, None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["list"], "en");
    assert_eq!(list["entries"].as_array().unwrap().len(), 1);

    // New content meets the change at once.
    let review = || ContentRef {
        kind: ContentKind::Review,
        id: Uuid::now_v7(),
    };
    assert!(matches!(
        app.state
            .moderation
            .screen(ada, review(), "Free tickets inside")
            .await,
        Err(AppError::Validation(_))
    ));
    let (status, _) = app
        .call(
            Method::DELETE,
            &format!("/api/moderation/words/{id}"),
            &deniz,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, list) = app
        .call(Method::GET, "/api/moderation/words?list=en", &deniz, None)
        .await;
    assert_eq!(list["entries"], json!([]));
    app.state
        .moderation
        .screen(ada, review(), "Free tickets inside")
        .await
        .unwrap();
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_word_list_entry_and_a_list_name_are_checked(db: PgPool) {
    let app = TestApp::new(db);
    let (_, deniz) = app.user("deniz", Role::Moderator).await;

    let (status, body) = app
        .call(
            Method::POST,
            "/api/moderation/words",
            &deniz,
            Some(json!({"list": "en", "word": "one two three four five", "action": "flag"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");

    let (status, body) = app
        .call(Method::GET, "/api/moderation/words?list=de", &deniz, None)
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn staff_block_and_unblock_a_domain(db: PgPool) {
    let app = TestApp::new(db);
    let (_, deniz) = app.user("deniz", Role::Moderator).await;

    let (status, added) = app
        .call(
            Method::POST,
            "/api/moderation/domains",
            &deniz,
            Some(json!({"domain": "Tix-Free.example"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(added["domain"], "tix-free.example");
    assert!(
        app.state
            .moderation
            .check_link("https://www.tix-free.example")
            .is_err()
    );

    let (status, body) = app
        .call(
            Method::POST,
            "/api/moderation/domains",
            &deniz,
            Some(json!({"domain": "https://betking.example/promo"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["error"]["message"],
        "Enter a domain like example.com, without https:// or a path."
    );

    let (status, list) = app
        .call(Method::GET, "/api/moderation/domains", &deniz, None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["entries"][0]["domain"], "tix-free.example");

    let (status, _) = app
        .call(
            Method::DELETE,
            "/api/moderation/domains/tix-free.example",
            &deniz,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(
        app.state
            .moderation
            .check_link("https://www.tix-free.example")
            .is_ok()
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn only_an_admin_changes_flag_only_mode(db: PgPool) {
    let app = TestApp::new(db);
    let (_, deniz) = app.user("deniz", Role::Moderator).await;
    let (_, mia) = app.user("mia", Role::Admin).await;

    let (status, settings) = app
        .call(Method::GET, "/api/moderation/settings", &deniz, None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(settings["flag_only"], false);
    assert_eq!(settings["changed_by_name"], Value::Null);

    let (status, body) = app
        .call(
            Method::PUT,
            "/api/moderation/settings",
            &deniz,
            Some(json!({"flag_only": true})),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "forbidden");

    let (status, settings) = app
        .call(
            Method::PUT,
            "/api/moderation/settings",
            &mia,
            Some(json!({"flag_only": true})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(settings["flag_only"], true);
    assert_eq!(settings["changed_by_name"], "mia");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_user_gets_forbidden_on_every_list_route(db: PgPool) {
    // SEC-MOD-05: checked before the body or query is read.
    let app = TestApp::new(db);
    let (_, ada) = app.user("ada", Role::User).await;

    for (method, uri, body) in [
        (Method::GET, "/api/moderation/words?list=en", None),
        (Method::GET, "/api/moderation/words?list=xx", None),
        (
            Method::POST,
            "/api/moderation/words",
            Some(json!({"list": "en", "word": "casino", "action": "block"})),
        ),
        (
            Method::POST,
            "/api/moderation/words",
            Some(json!({"nonsense": 1})),
        ),
        (
            Method::PATCH,
            "/api/moderation/words/0195f0a0-0000-7000-8000-000000000000",
            Some(json!({"action": "flag"})),
        ),
        (
            Method::DELETE,
            "/api/moderation/words/0195f0a0-0000-7000-8000-000000000000",
            None,
        ),
        (Method::GET, "/api/moderation/domains", None),
        (
            Method::POST,
            "/api/moderation/domains",
            Some(json!({"domain": "tix-free.example"})),
        ),
        (
            Method::DELETE,
            "/api/moderation/domains/tix-free.example",
            None,
        ),
        (Method::GET, "/api/moderation/settings", None),
        (
            Method::PUT,
            "/api/moderation/settings",
            Some(json!({"flag_only": true})),
        ),
    ] {
        let (status, body) = app.call(method.clone(), uri, &ada, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");
        assert_eq!(body["error"]["code"], "forbidden", "{method} {uri}");
    }
}
