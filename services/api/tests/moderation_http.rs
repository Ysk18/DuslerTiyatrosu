//! Reports and the moderator queue over HTTP (FR-02.8, FR-15.5, FR-15.10; SEC-04, SEC-07,
//! SEC-MOD-01). Design: `docs/superpowers/specs/2026-11-19-moderation-queue-design.md`.

use std::{net::IpAddr, sync::Arc};

use api::AppState;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{Actor, AppError, Role, UserId};
use moderation::{ContentKind, ContentSnapshot, ContentSource};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

/// One message by `author`; anything else is not found.
struct OneMessage {
    id: Uuid,
    author: UserId,
}

#[async_trait]
impl ContentSource for OneMessage {
    async fn snapshot(&self, _viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        if id == self.id {
            Ok(ContentSnapshot {
                author: self.author,
                text: "buy followers here".into(),
            })
        } else {
            Err(AppError::NotFound)
        }
    }

    async fn remove(&self, _id: Uuid) -> Result<(), AppError> {
        Ok(())
    }
}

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

    /// A verified account with `role`; returns its id and an access token.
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

    async fn send(&self, request: Request<Body>) -> (StatusCode, Value) {
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, body)
    }

    async fn get(&self, uri: &str, token: Option<&str>) -> (StatusCode, Value) {
        let mut request = Request::get(uri);
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        self.send(request.body(Body::empty()).unwrap()).await
    }

    async fn report(&self, token: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::post("/api/reports")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send(request).await
    }

    /// Registers a message by `author` as the only `Message` content.
    fn message_by(&self, author: UserId) -> Uuid {
        let id = Uuid::now_v7();
        self.state
            .moderation
            .set_source(ContentKind::Message, Arc::new(OneMessage { id, author }));
        id
    }
}

fn spam(message: Uuid) -> Value {
    json!({"target": {"kind": "message", "id": message}, "reason": "spam"})
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_report_reaches_the_queue_and_only_staff_read_it(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, ada_token) = app.user("ada", Role::User).await;
    let (_, bob_token) = app.user("bob", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;
    let message = app.message_by(ada);

    let (status, body) = app.report(&bob_token, spam(message)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let (status, page) = app.get("/api/moderation/queue", Some(&moderator)).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let item = &page["items"][0];
    assert_eq!(item["target"], json!({"kind": "message", "id": message}));
    assert_eq!(item["author_name"], "ada");
    assert_eq!(item["report_count"], 1);
    assert_eq!(item["report_reasons"], json!(["spam"]));
    assert_eq!(page["next"], Value::Null);

    let uri = format!("/api/moderation/queue/{}", item["id"].as_str().unwrap());
    let (status, detail) = app.get(&uri, Some(&moderator)).await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["reports"][0]["reporter_name"], "bob");

    // The reported user can read neither the queue nor the reporter (FR-02.8).
    for path in ["/api/moderation/queue", uri.as_str()] {
        let (status, body) = app.get(path, Some(&ada_token)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}: {body}");
        assert_eq!(body["error"]["code"], "forbidden");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_queue_routes_follow_the_role_matrix(db: PgPool) {
    let app = TestApp::new(db);
    let (_, user) = app.user("ada", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;
    let (_, admin) = app.user("burak", Role::Admin).await;
    let unknown = format!("/api/moderation/queue/{}", Uuid::now_v7());

    for (token, queue, item) in [
        (None, StatusCode::UNAUTHORIZED, StatusCode::UNAUTHORIZED),
        (Some(&user), StatusCode::FORBIDDEN, StatusCode::FORBIDDEN),
        (Some(&moderator), StatusCode::OK, StatusCode::NOT_FOUND),
        (Some(&admin), StatusCode::OK, StatusCode::NOT_FOUND),
    ] {
        let token = token.map(String::as_str);
        let (status, body) = app.get("/api/moderation/queue", token).await;
        assert_eq!(status, queue, "queue as {token:?}: {body}");
        let (status, body) = app.get(&unknown, token).await;
        assert_eq!(status, item, "item as {token:?}: {body}");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_queue_filters_by_kind_and_refuses_unknown_ones(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, _) = app.user("ada", Role::User).await;
    let (_, bob) = app.user("bob", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;
    let message = app.message_by(ada);
    app.report(&bob, spam(message)).await;

    let (status, page) = app
        .get("/api/moderation/queue?kind=message", Some(&moderator))
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["items"].as_array().unwrap().len(), 1);

    let (_, page) = app
        .get("/api/moderation/queue?kind=review", Some(&moderator))
        .await;
    assert!(page["items"].as_array().unwrap().is_empty(), "{page}");

    for query in ["kind=Message", "kind=films", "after=not-an-id"] {
        let (status, body) = app
            .get(&format!("/api/moderation/queue?{query}"), Some(&moderator))
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{query}: {body}");
        assert_eq!(body["error"]["code"], "validation");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn report_errors_use_the_error_contract(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, ada_token) = app.user("ada", Role::User).await;
    let (_, bob) = app.user("bob", Role::User).await;
    let message = app.message_by(ada);

    let (status, body) = app.report(&bob, spam(Uuid::now_v7())).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");

    let (status, body) = app.report(&ada_token, spam(message)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    let (status, body) = app
        .report(&bob, json!({"target": {"kind": "message", "id": message}}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "validation");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn too_many_reports_answer_429(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, _) = app.user("ada", Role::User).await;
    let (_, bob) = app.user("bob", Role::User).await;
    let message = app.message_by(ada);

    for _ in 0..moderation::REPORTS_PER_HOUR {
        let (status, body) = app.report(&bob, spam(message)).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }
    let (status, body) = app.report(&bob, spam(message)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "rate_limited");
}

/// POSTs `body` (raw text, so a test can send a malformed one) with `token`.
async fn post_raw(
    app: &TestApp,
    uri: &str,
    token: Option<&str>,
    body: &str,
) -> (StatusCode, Value) {
    let mut request = Request::post(uri).header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    app.send(request.body(Body::from(body.to_owned())).unwrap())
        .await
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_decision_closes_the_item_once_and_only_staff_decide(db: PgPool) {
    // FR-15.6, FR-15.10; design D1, D7.
    let app = TestApp::new(db);
    let (ada, _) = app.user("ada", Role::User).await;
    let (_, bob) = app.user("bob", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;
    let (_, admin) = app.user("burak", Role::Admin).await;
    let message = app.message_by(ada);
    app.report(&bob, spam(message)).await;
    let (_, page) = app.get("/api/moderation/queue", Some(&moderator)).await;
    let uri = format!(
        "/api/moderation/queue/{}/decision",
        page["items"][0]["id"].as_str().unwrap()
    );
    let remove = r#"{"action": "remove", "reason": "spam", "details": "Ticket spam."}"#;

    let (status, body) = post_raw(&app, &uri, None, remove).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    // The role is checked before the body is read (SEC-04).
    let (status, body) = post_raw(&app, &uri, Some(&bob), "{not json").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) = post_raw(&app, &uri, Some(&moderator), r#"{"action": "remove"}"#).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    let (status, decision) = post_raw(&app, &uri, Some(&moderator), remove).await;
    assert_eq!(status, StatusCode::OK, "{decision}");
    assert_eq!(decision["action"], "remove");
    assert_eq!(decision["reason"], "spam");
    assert_eq!(decision["details"], "Ticket spam.");
    assert_eq!(decision["decided_by_name"], "deniz");

    let (status, body) = post_raw(&app, &uri, Some(&admin), r#"{"action": "dismiss"}"#).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "conflict");
    let (_, page) = app.get("/api/moderation/queue", Some(&moderator)).await;
    assert_eq!(page["items"], json!([]));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn suspending_from_the_queue_stops_the_authors_next_request(db: PgPool) {
    // FR-15.7, design section 4: identity holds the suspension (SEC-MOD-03).
    let app = TestApp::new(db);
    let (ada, ada_token) = app.user("ada", Role::User).await;
    let (_, bob) = app.user("bob", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;
    let message = app.message_by(ada);
    app.report(&bob, spam(message)).await;
    let (_, page) = app.get("/api/moderation/queue", Some(&moderator)).await;
    let uri = format!(
        "/api/moderation/queue/{}/decision",
        page["items"][0]["id"].as_str().unwrap()
    );

    let too_long = r#"{"action": "remove", "reason": "spam", "suspend_days": 31}"#;
    let (status, body) = post_raw(&app, &uri, Some(&moderator), too_long).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let week = r#"{"action": "remove", "reason": "spam", "suspend_days": 7}"#;
    let (status, decision) = post_raw(&app, &uri, Some(&moderator), week).await;
    assert_eq!(status, StatusCode::OK, "{decision}");
    assert!(decision["suspended_until"].is_string(), "{decision}");

    let (status, body) = app.get("/api/reports/mine", Some(&ada_token)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["error"]["code"], "account_suspended");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_history_routes_follow_the_role_matrix(db: PgPool) {
    // FR-15.8, FR-15.10; design section 6.
    let app = TestApp::new(db);
    let (ada, user) = app.user("ada", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;
    let (_, admin) = app.user("burak", Role::Admin).await;
    let message = app.message_by(ada);
    let user_history = format!("/api/moderation/users/{}/decisions", ada.0);
    let content_history = format!("/api/moderation/content/message/{message}/history");

    for (token, expected) in [
        (None, StatusCode::UNAUTHORIZED),
        (Some(&user), StatusCode::FORBIDDEN),
        (Some(&moderator), StatusCode::OK),
        (Some(&admin), StatusCode::OK),
    ] {
        let token = token.map(String::as_str);
        for uri in [&user_history, &content_history] {
            let (status, body) = app.get(uri, token).await;
            assert_eq!(status, expected, "{uri} as {token:?}: {body}");
        }
    }

    let unknown_user = format!("/api/moderation/users/{}/decisions", Uuid::now_v7());
    let (status, body) = app.get(&unknown_user, Some(&moderator)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let unknown_kind = format!("/api/moderation/content/poem/{message}/history");
    let (status, body) = app.get(&unknown_kind, Some(&moderator)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "validation");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn histories_show_the_decision_and_the_reporter_only_reviewed(db: PgPool) {
    // D7: staff see the decision; the reporter sees "reviewed" and nothing else.
    let app = TestApp::new(db);
    let (ada, _) = app.user("ada", Role::User).await;
    let (_, bob) = app.user("bob", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;
    let message = app.message_by(ada);
    app.report(&bob, spam(message)).await;
    let (_, page) = app.get("/api/moderation/queue", Some(&moderator)).await;
    let uri = format!(
        "/api/moderation/queue/{}/decision",
        page["items"][0]["id"].as_str().unwrap()
    );
    let remove = r#"{"action": "remove", "reason": "spam", "details": "Ticket spam."}"#;
    let (status, body) = post_raw(&app, &uri, Some(&moderator), remove).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, page) = app
        .get(
            &format!("/api/moderation/users/{}/decisions", ada.0),
            Some(&moderator),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["decisions"][0]["decision"]["action"], "remove");
    assert_eq!(page["decisions"][0]["target"]["id"], json!(message));
    assert_eq!(page["next"], Value::Null);

    let (status, history) = app
        .get(
            &format!("/api/moderation/content/message/{message}/history"),
            Some(&moderator),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{history}");
    assert_eq!(history[0]["decision"]["decided_by_name"], "deniz");

    let (status, mine) = app.get("/api/reports/mine", Some(&bob)).await;
    assert_eq!(status, StatusCode::OK, "{mine}");
    assert_eq!(mine["reports"][0]["status"], "reviewed");
    let text = mine.to_string();
    for hidden in ["deniz", "Ticket spam", "remove"] {
        assert!(!text.contains(hidden), "{hidden} leaked: {text}");
    }
    let (status, _) = app.get("/api/reports/mine", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// FR-02.8 for a user (`ContentKind::User`, K5): the report reaches the queue with the
/// profile's texts instead of failing with `Internal`; reporting oneself or an unknown user is
/// refused.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_reported_user_reaches_the_queue_with_their_profile(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, ada_token) = app.user("ada", Role::User).await;
    let (_, bob) = app.user("bob", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;
    app.state
        .profile
        .set_about(ada, Some("Ada"), Some("Buy followers."))
        .await
        .unwrap();
    let target = |id: Uuid| json!({"target": {"kind": "user", "id": id}, "reason": "spam"});

    let (status, body) = app.report(&bob, target(ada.0)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let (status, page) = app
        .get("/api/moderation/queue?kind=user", Some(&moderator))
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let item = &page["items"][0];
    assert_eq!(item["target"], json!({"kind": "user", "id": ada.0}));
    assert_eq!(item["author_name"], "ada");
    let uri = format!("/api/moderation/queue/{}", item["id"].as_str().unwrap());
    let (status, detail) = app.get(&uri, Some(&moderator)).await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert!(
        detail.to_string().contains("Buy followers."),
        "the profile's texts are kept with the report: {detail}"
    );

    let (status, body) = app.report(&ada_token, target(ada.0)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (status, body) = app.report(&bob, target(Uuid::now_v7())).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}

/// One request with a JSON body (or none) and a bearer token.
async fn call(
    app: &TestApp,
    method: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    let request = match body {
        Some(body) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    };
    app.send(request.unwrap()).await
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn removing_a_reported_review_and_profile_hides_them_in_profile(db: PgPool) {
    // #124 review: the first caller of profile's `remove`, end to end over HTTP (FR-15.6,
    // design D4). A review leaves the film page; a profile loses its display name, bio and
    // photo, and the account stays.
    const DUNE: i64 = 438_631;
    let app = TestApp::new(db);
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date)
         VALUES ($1, 'Dune', 'Dune', DATE '2021-09-15')",
    )
    .bind(DUNE)
    .execute(&app.state.db)
    .await
    .unwrap();
    let (ada, ada_token) = app.user("ada", Role::User).await;
    let (_, bob) = app.user("bob", Role::User).await;
    let (_, moderator) = app.user("deniz", Role::Moderator).await;

    let (status, entry) = call(
        &app,
        "POST",
        "/api/diary",
        &ada_token,
        Some(json!({"film_id": DUNE, "watched_on": "2026-11-20", "rating": 4.0})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{entry}");
    let review_uri = format!("/api/diary/{}/review", entry["id"].as_str().unwrap());
    let (status, body) = call(
        &app,
        "PUT",
        &review_uri,
        &ada_token,
        Some(json!({"text": "Spoiler: the sandworm wins.", "spoiler": false})),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let reviews_uri = format!("/api/films/{DUNE}/reviews");
    let (_, film) = app.get(&reviews_uri, None).await;
    let review = film["reviews"][0]["id"].as_str().unwrap().to_owned();
    app.state
        .profile
        .set_about(ada, Some("Ada"), Some("Buy followers."))
        .await
        .unwrap();
    let request = Request::put("/api/profiles/me/photo")
        .header(header::AUTHORIZATION, format!("Bearer {ada_token}"))
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(Body::from(profile::photo_samples::png(64, 64, "ada")))
        .unwrap();
    let (status, body) = app.send(request).await;
    assert!(status.is_success(), "{status} {body}");

    for target in [
        json!({"kind": "review", "id": review}),
        json!({"kind": "user", "id": ada.0}),
    ] {
        let (status, body) = app
            .report(&bob, json!({"target": target, "reason": "spam"}))
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }
    for kind in ["review", "user"] {
        let (_, page) = app
            .get(
                &format!("/api/moderation/queue?kind={kind}"),
                Some(&moderator),
            )
            .await;
        let uri = format!(
            "/api/moderation/queue/{}/decision",
            page["items"][0]["id"].as_str().unwrap()
        );
        let remove = r#"{"action": "remove", "reason": "spam"}"#;
        let (status, decision) = post_raw(&app, &uri, Some(&moderator), remove).await;
        assert_eq!(status, StatusCode::OK, "{kind}: {decision}");
    }

    let (status, film) = app.get(&reviews_uri, None).await;
    assert_eq!(status, StatusCode::OK, "{film}");
    assert_eq!(film["reviews"], json!([]), "{film}");
    let (status, lobby) = app.get("/api/profiles/ada", Some(&bob)).await;
    assert_eq!(status, StatusCode::OK, "the account stays: {lobby}");
    assert_eq!(lobby["display_name"], Value::Null, "{lobby}");
    assert_eq!(lobby["bio"], Value::Null, "{lobby}");
    assert_eq!(lobby["photo_version"], Value::Null, "{lobby}");
}

// BG-STAFF-03: source and reason filters (W-MOD-01)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn unknown_source_is_422_json(db: PgPool) {
    let app = TestApp::new(db);
    let (_, moderator) = app.user("deniz", Role::Moderator).await;

    for query in [
        "source=users",
        "source=Reports",
        "report_reason=rude",
        "filter_reason=spam",
    ] {
        let (status, body) = app
            .get(&format!("/api/moderation/queue?{query}"), Some(&moderator))
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{query}: {body}");
        assert_eq!(body["error"]["code"], "validation");
        assert!(
            body["error"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("`source`")),
            "{body}"
        );
    }
    let (status, body) = app
        .get(
            "/api/moderation/queue?source=spoiler_marks&report_reason=spam&filter_reason=flagged_word",
            Some(&moderator),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "positive control: {body}");
    assert_eq!(body["total"], 0);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn non_staff_gets_403_before_query_errors(db: PgPool) {
    let app = TestApp::new(db);
    let (_, user) = app.user("ada", Role::User).await;

    let (status, body) = app
        .get("/api/moderation/queue?source=users", Some(&user))
        .await;

    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["error"]["code"], "forbidden");
}
