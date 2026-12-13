//! Stored links to a newly blocked domain, end to end over the real owner areas (FR-15.4;
//! linked content design L1–L4): content stored over HTTP is indexed by `screen`, staff block a
//! domain, and the scan reads the content back from chat and screenings as staff and queues it.

use std::{net::IpAddr, sync::Arc};

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use chat::{RoomKind, testing as rooms};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{Role, RoomId, UserId};
use serde_json::{Value, json};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";
const MATRIX: i64 = 603;

struct TestApp {
    app: Router,
    state: AppState,
    mailer: Arc<MemoryMailer>,
}

impl TestApp {
    async fn new(db: PgPool) -> Self {
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'The Matrix', 'The Matrix')",
        )
        .bind(MATRIX)
        .execute(&db)
        .await
        .unwrap();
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
        if role != Role::User {
            testing::set_role(&self.state.db, id, role).await;
        }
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

    async fn room(&self, owner: UserId) -> RoomId {
        rooms::room(&self.state.chat, RoomKind::Private, owner, &[]).await
    }

    async fn call(
        &self,
        method: Method,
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
        }
        .unwrap();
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

    /// The open queue items as `(kind, id, filter reasons)`.
    async fn queue(&self, staff: &str) -> Vec<(String, String, Value)> {
        let (status, page) = self
            .call(Method::GET, "/api/moderation/queue", staff, None)
            .await;
        assert_eq!(status, StatusCode::OK, "{page}");
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                (
                    item["target"]["kind"].as_str().unwrap().to_owned(),
                    item["target"]["id"].as_str().unwrap().to_owned(),
                    item["filter_reasons"].clone(),
                )
            })
            .collect()
    }
}

fn in_days(days: i64) -> String {
    (OffsetDateTime::now_utc() + Duration::days(days))
        .format(&Rfc3339)
        .unwrap()
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn stored_links_in_messages_and_events_are_queued_once_their_domain_is_blocked(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, deniz) = app.user("deniz", Role::Moderator).await;
    let (ada, ada_token) = app.user("ada", Role::User).await;
    let room = app.room(ada).await;

    let (status, message) = app
        .call(
            Method::POST,
            &format!("/api/rooms/{room}/messages"),
            &ada_token,
            Some(json!({"text": "Tickets half price: https://tix-free.example/deal"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{message}");
    let (status, gone) = app
        .call(
            Method::POST,
            &format!("/api/rooms/{room}/messages"),
            &ada_token,
            Some(json!({"text": "Also https://www.tix-free.example/other"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{gone}");
    let (status, event) = app
        .call(
            Method::POST,
            "/api/film-events",
            &ada_token,
            Some(json!({
                "room": room,
                "film": MATRIX,
                "starts_at": in_days(3),
                "venue_name": "Atlas 1948",
                "venue_address": "İstiklal Cd. 131, Beyoğlu",
                "ticket_url": "https://shop.tix-free.example/atlas",
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{event}");
    // The author deletes one message before the domain is blocked.
    let gone_id = gone["id"].as_str().unwrap();
    let (status, _) = app
        .call(
            Method::DELETE,
            &format!("/api/rooms/{room}/messages/{gone_id}"),
            &ada_token,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, blocked) = app
        .call(
            Method::POST,
            "/api/moderation/domains",
            &deniz,
            Some(json!({"domain": "tix-free.example"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{blocked}");
    assert_eq!(blocked["scanning"], true);
    assert_eq!(blocked["scan_queued"], 0);

    let queued = app.state.moderation.scan_linked_content().await.unwrap();

    assert_eq!(
        queued, 2,
        "the message and the event, not the deleted message"
    );
    let items = app.queue(&deniz).await;
    let message_id = message["id"].as_str().unwrap();
    let event_id = event["id"].as_str().unwrap();
    for (kind, id) in [("message", message_id), ("film_event", event_id)] {
        let item = items
            .iter()
            .find(|(k, i, _)| k == kind && i == id)
            .unwrap_or_else(|| panic!("{kind} is queued: {items:?}"));
        assert_eq!(item.2, json!(["blocked_domain"]));
    }
    assert!(!items.iter().any(|(_, id, _)| id == gone_id));
    let (_, list) = app
        .call(Method::GET, "/api/moderation/domains", &deniz, None)
        .await;
    assert_eq!(list["entries"][0]["scanning"], false);
    assert_eq!(list["entries"][0]["scan_queued"], 2);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_bio_with_a_link_is_queued_and_one_edited_without_it_is_not(db: PgPool) {
    // #235 review: a profile text end to end, read back through profile's source as staff.
    let app = TestApp::new(db).await;
    let (_, deniz) = app.user("deniz", Role::Moderator).await;
    let (ada, ada_token) = app.user("ada", Role::User).await;
    let (bora, bora_token) = app.user("bora", Role::User).await;
    for (token, bio) in [
        (&ada_token, "Cheap tickets: https://tix-free.example/ada"),
        (&bora_token, "Old link: https://tix-free.example/bora"),
        (&bora_token, "No links any more."),
    ] {
        let (status, body) = app
            .call(
                Method::PUT,
                "/api/profiles/me/about",
                token,
                Some(json!({"display_name": "Film fan", "bio": bio})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (status, _) = app
        .call(
            Method::POST,
            "/api/moderation/domains",
            &deniz,
            Some(json!({"domain": "tix-free.example"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);

    assert_eq!(app.state.moderation.scan_linked_content().await.unwrap(), 1);

    let items = app.queue(&deniz).await;
    let ada_id = ada.0.to_string();
    let bora_id = bora.0.to_string();
    assert!(
        items.iter().any(|(kind, id, reasons)| kind == "user"
            && *id == ada_id
            && *reasons == json!(["blocked_domain"])),
        "{items:?}"
    );
    assert!(!items.iter().any(|(_, id, _)| *id == bora_id));
}
