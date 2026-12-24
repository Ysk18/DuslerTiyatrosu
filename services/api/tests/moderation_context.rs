//! The moderation tools through the real areas (BG-STAFF-04, BG-STAFF-05, BG-STAFF-06; W-MOD-01;
//! SEC-MOD-08, SEC-MOD-09): chat's message and room sources, profile's review source and profile
//! cards, identity's staff cards. The rules themselves are tested in
//! `crates/moderation/tests/queue.rs` with fakes.
//!
//! Until chat's BG-CHAT-16, profile's `ReviewSource::context` and `ProfileCardLookup`, and
//! identity's `staff_user_cards` land on `feat/backend-gaps`, the tests that need them are red.

use std::{net::IpAddr, sync::Arc};

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use chat::{NewMessage, RoomKind, testing as rooms};
use http_body_util::BodyExt;
use identity::{LoginInput, PrivacyLevel, Scope, mail::MemoryMailer, testing};
use kernel::{Actor, Role, RoomId, SessionId, UserId};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";
const DUNE: i64 = 438_631;

struct TestApp {
    app: Router,
    state: AppState,
    mailer: Arc<MemoryMailer>,
}

/// A logged-in account.
struct Person {
    id: UserId,
    token: String,
    actor: Actor,
}

impl TestApp {
    async fn new(db: PgPool) -> Self {
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title, release_date)
             VALUES ($1, 'Dune', 'Dune', DATE '2021-09-15')",
        )
        .bind(DUNE)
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

    async fn user(&self, name: &str, role: Role) -> Person {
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
        Person {
            id,
            token: tokens.access_token,
            actor: Actor {
                id,
                role,
                session: SessionId(Uuid::now_v7()),
            },
        }
    }

    async fn call(
        &self,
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

    /// `who` sends `text` to `room`; returns the message id.
    async fn say(&self, who: &Person, room: RoomId, text: &str) -> Uuid {
        self.state
            .chat
            .send(
                &who.actor,
                room,
                NewMessage {
                    text: text.into(),
                    spoiler: None,
                    reply_to: None,
                },
            )
            .await
            .unwrap()
            .id
            .0
    }

    async fn report(&self, reporter: &Person, kind: &str, id: Uuid) {
        let (status, body) = self
            .call(
                "POST",
                "/api/reports",
                &reporter.token,
                Some(json!({"target": {"kind": kind, "id": id}, "reason": "spam"})),
            )
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }

    /// The open queue row of `target`, as `staff` lists it.
    async fn row(&self, staff: &Person, target: Uuid) -> Value {
        let (status, page) = self
            .call("GET", "/api/moderation/queue", &staff.token, None)
            .await;
        assert_eq!(status, StatusCode::OK, "{page}");
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["target"]["id"] == target.to_string())
            .cloned()
            .unwrap_or_else(|| panic!("no row for {target}: {page}"))
    }

    /// The item panel of `target`'s open item.
    async fn detail(&self, staff: &Person, target: Uuid) -> Value {
        let row = self.row(staff, target).await;
        let uri = format!("/api/moderation/queue/{}", row["id"].as_str().unwrap());
        let (status, detail) = self.call("GET", &uri, &staff.token, None).await;
        assert_eq!(status, StatusCode::OK, "{detail}");
        detail
    }

    /// `who` logs Dune with a 3.5-star rating and a spoiler review; returns the diary entry and
    /// the review ids.
    async fn review(&self, who: &Person) -> (Uuid, Uuid) {
        let (status, entry) = self
            .call(
                "POST",
                "/api/diary",
                &who.token,
                Some(json!({"film_id": DUNE, "watched_on": "2026-11-20", "rating": 3.5})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{entry}");
        let entry: Uuid = entry["id"].as_str().unwrap().parse().unwrap();
        let (status, body) = self
            .call(
                "PUT",
                &format!("/api/diary/{entry}/review"),
                &who.token,
                Some(json!({"text": "The sandworm wins.", "spoiler": true})),
            )
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
        let (_, film) = self
            .call(
                "GET",
                &format!("/api/films/{DUNE}/reviews"),
                &who.token,
                None,
            )
            .await;
        let review = film["reviews"][0]["id"].as_str().unwrap().parse().unwrap();
        (entry, review)
    }
}

fn ids(around: &Value) -> Vec<String> {
    around
        .as_array()
        .unwrap_or_else(|| panic!("no messages: {around}"))
        .iter()
        .map(|message| message["id"].as_str().unwrap().to_owned())
        .collect()
}

/// Ada's public room with Bob, and eight messages, the fifth of which (index 4) Cem reports.
struct Room {
    app: TestApp,
    ada: Person,
    bob: Person,
    staff: Person,
    room: RoomId,
    messages: Vec<Uuid>,
}

impl Room {
    async fn new(db: PgPool) -> Self {
        let app = TestApp::new(db).await;
        let ada = app.user("ada", Role::User).await;
        let bob = app.user("bob", Role::User).await;
        let cem = app.user("cem", Role::User).await;
        let staff = app.user("deniz", Role::Moderator).await;
        let room = rooms::room(&app.state.chat, RoomKind::Public, ada.id, &[bob.id, cem.id]).await;
        let mut messages = Vec::new();
        for n in 0..8 {
            let who = if n % 2 == 0 { &ada } else { &bob };
            messages.push(app.say(who, room, &format!("message {n}")).await);
        }
        app.report(&cem, "message", messages[4]).await;
        Self {
            app,
            ada,
            bob,
            staff,
            room,
            messages,
        }
    }
}

// BG-STAFF-05: the item panel (SEC-MOD-08)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn open_message_item_has_three_around(db: PgPool) {
    let r = Room::new(db).await;

    let detail = r.app.detail(&r.staff, r.messages[4]).await;

    let context = &detail["context"];
    assert_eq!(context["room"]["id"], r.room.0.to_string(), "{detail}");
    assert_eq!(context["room"]["kind"], "public");
    assert_eq!(context["room"]["name"], "Test room");
    let window: Vec<String> = r.messages[1..8].iter().map(Uuid::to_string).collect();
    assert_eq!(
        ids(&context["around"]),
        window,
        "3 before, the target, 3 after"
    );
    assert_eq!(context["review"], Value::Null);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn conversation_message_item_has_only_the_target(db: PgPool) {
    // Decision 2: staff never read the neighbours in a private conversation.
    let app = TestApp::new(db).await;
    let ada = app.user("ada", Role::User).await;
    let bob = app.user("bob", Role::User).await;
    let staff = app.user("deniz", Role::Moderator).await;
    let conversation = rooms::conversation(&app.state.chat, ada.id, bob.id).await;
    let before = app.say(&ada, conversation, "a private hello").await;
    let target = app.say(&ada, conversation, "buy followers").await;
    let after = app.say(&bob, conversation, "a private answer").await;
    app.report(&bob, "message", target).await;

    let detail = app.detail(&staff, target).await;

    let context = &detail["context"];
    assert_eq!(context["room"]["kind"], "direct", "{detail}");
    assert_eq!(context["room"]["name"], Value::Null);
    assert_eq!(ids(&context["around"]), vec![target.to_string()]);
    let text = detail.to_string();
    for neighbour in [before, after] {
        assert!(!text.contains(&neighbour.to_string()), "{detail}");
    }
    assert!(!text.contains("a private hello") && !text.contains("a private answer"));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn closed_item_has_no_context(db: PgPool) {
    let r = Room::new(db).await;
    let detail = r.app.detail(&r.staff, r.messages[4]).await;
    assert_ne!(detail["context"], Value::Null, "positive control: open");
    let uri = format!(
        "/api/moderation/queue/{}",
        detail["item"]["id"].as_str().unwrap()
    );

    let (status, body) = r
        .app
        .call(
            "POST",
            &format!("{uri}/decision"),
            &r.staff.token,
            Some(json!({"action": "dismiss"})),
        )
        .await;
    assert!(status.is_success(), "{status} {body}");
    let (status, closed) = r.app.call("GET", &uri, &r.staff.token, None).await;

    assert_eq!(status, StatusCode::OK, "{closed}");
    assert_eq!(closed["context"], Value::Null);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn queue_list_items_carry_no_messages(db: PgPool) {
    let r = Room::new(db).await;

    let row = r.app.row(&r.staff, r.messages[4]).await;

    assert_eq!(
        row["room"]["id"],
        r.room.0.to_string(),
        "positive control: {row}"
    );
    assert!(
        row.get("context").is_none() && row.get("around").is_none(),
        "{row}"
    );
    let text = row.to_string();
    for n in [3, 5] {
        assert!(!text.contains(&format!("message {n}")), "{row}");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn user_role_gets_403_before_anything(db: PgPool) {
    let r = Room::new(db).await;
    let item = r.app.row(&r.staff, r.messages[4]).await["id"]
        .as_str()
        .unwrap()
        .to_owned();

    for uri in [
        format!("/api/moderation/queue/{item}"),
        format!("/api/moderation/queue/{}", Uuid::now_v7()),
        "/api/moderation/queue/not-an-id".to_owned(),
    ] {
        let (status, body) = r.app.call("GET", &uri, &r.bob.token, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}: {body}");
        assert_eq!(
            body,
            json!({"error": {"code": "forbidden", "message": "forbidden"}})
        );
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn context_names_authors_and_marks_the_target(db: PgPool) {
    let r = Room::new(db).await;

    let detail = r.app.detail(&r.staff, r.messages[4]).await;

    let around = detail["context"]["around"]
        .as_array()
        .unwrap_or_else(|| panic!("no context: {detail}"))
        .clone();
    assert_eq!(around.len(), 7);
    for (message, n) in around.iter().zip(1..8) {
        let (author, name) = if n % 2 == 0 {
            (&r.ada, "ada")
        } else {
            (&r.bob, "bob")
        };
        assert_eq!(message["author_id"], author.id.0.to_string());
        assert_eq!(message["author_name"], name);
        assert_eq!(message["text"], format!("message {n}"));
        assert_eq!(
            message["target"],
            n == 4,
            "only the reported one: {message}"
        );
        assert_eq!(
            (&message["deleted"], &message["removed"]),
            (&json!(false), &json!(false))
        );
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn review_item_has_film_and_rating(db: PgPool) {
    let app = TestApp::new(db).await;
    let ada = app.user("ada", Role::User).await;
    let bob = app.user("bob", Role::User).await;
    let staff = app.user("deniz", Role::Moderator).await;
    let (entry, review) = app.review(&ada).await;
    app.report(&bob, "review", review).await;

    let detail = app.detail(&staff, review).await;

    assert_eq!(
        detail["context"],
        json!({
            "room": null,
            "screening": null,
            "around": [],
            "review": {
                "diary_entry_id": entry,
                "film_id": DUNE,
                "film_title": "Dune",
                "release_year": 2021,
                "rating": 3.5,
                "spoiler": true,
                "watched_on": "2026-11-20",
            },
        }),
        "{detail}"
    );
}

// BG-STAFF-06: links on queue rows

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn message_rows_carry_room_and_kind(db: PgPool) {
    let r = Room::new(db).await;

    let row = r.app.row(&r.staff, r.messages[4]).await;

    assert_eq!(
        row["room"],
        json!({"id": r.room.0, "kind": "public", "name": "Test room"}),
        "{row}"
    );
    assert_eq!(row["diary_entry_id"], Value::Null);
    assert_eq!(row["author_username"], "ada");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn review_rows_carry_diary_entry(db: PgPool) {
    let app = TestApp::new(db).await;
    let ada = app.user("ada", Role::User).await;
    let bob = app.user("bob", Role::User).await;
    let staff = app.user("deniz", Role::Moderator).await;
    let (entry, review) = app.review(&ada).await;
    app.report(&bob, "review", review).await;

    let row = app.row(&staff, review).await;

    assert_eq!(row["diary_entry_id"], entry.to_string(), "{row}");
    assert_eq!(row["room"], Value::Null);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn deleted_content_rows_have_null_links(db: PgPool) {
    let app = TestApp::new(db).await;
    let ada = app.user("ada", Role::User).await;
    let bob = app.user("bob", Role::User).await;
    let staff = app.user("deniz", Role::Moderator).await;
    let (entry, review) = app.review(&ada).await;
    app.report(&bob, "review", review).await;
    let before = app.row(&staff, review).await;
    assert_eq!(
        before["diary_entry_id"],
        entry.to_string(),
        "positive control: {before}"
    );

    let (status, body) = app
        .call("DELETE", &format!("/api/diary/{entry}"), &ada.token, None)
        .await;
    assert!(status.is_success(), "{status} {body}");
    let after = app.row(&staff, review).await;

    assert_eq!(after["diary_entry_id"], Value::Null, "{after}");
    assert_eq!(after["text"], "The sandworm wins.", "the stored copy stays");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn author_username_is_current_after_rename(db: PgPool) {
    let r = Room::new(db).await;

    r.app
        .state
        .identity
        .change_username(&r.ada.actor, "ada_lovelace")
        .await
        .unwrap();
    let row = r.app.row(&r.staff, r.messages[4]).await;

    assert_eq!(row["author_username"], "ada_lovelace", "{row}");
    assert_eq!(row["author_name"], "ada", "the name kept with the report");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn rows_never_carry_message_texts_of_neighbours(db: PgPool) {
    let r = Room::new(db).await;

    let (status, page) = r
        .app
        .call("GET", "/api/moderation/queue", &r.staff.token, None)
        .await;

    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(
        page["items"][0]["room"]["kind"], "public",
        "positive control: {page}"
    );
    let text = page.to_string();
    for n in [0, 1, 2, 3, 5, 6, 7] {
        assert!(!text.contains(&format!("message {n}\"")), "{page}");
    }
    assert!(text.contains("message 4"), "the reported copy itself");
}

// BG-STAFF-04: the author card through the real wiring (SEC-MOD-09)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn item_detail_author_has_no_email(db: PgPool) {
    let r = Room::new(db).await;

    let detail = r.app.detail(&r.staff, r.messages[4]).await;

    let author = &detail["author"];
    assert_eq!(author["username"], "ada", "{detail}");
    assert_eq!(author["role"], "user");
    let text = detail.to_string();
    assert!(!text.contains("@solaris.test"), "no e-mail: {detail}");
    assert!(author.get("email").is_none());
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_authors_card_has_no_display_name(db: PgPool) {
    // Decision 7: no staff bypass; the profile card follows what this viewer may see.
    let r = Room::new(db).await;
    r.app
        .state
        .profile
        .set_about(r.ada.id, Some("Ada Lovelace"), None)
        .await
        .unwrap();
    let shown = r.app.detail(&r.staff, r.messages[4]).await;
    assert_eq!(
        shown["author"]["display_name"], "Ada Lovelace",
        "positive control: {shown}"
    );

    testing::set_privacy(
        &r.app.state.db,
        r.ada.id,
        Scope::Profile,
        PrivacyLevel::Private,
    )
    .await;
    let hidden = r.app.detail(&r.staff, r.messages[4]).await;

    assert_eq!(hidden["author"]["username"], "ada", "{hidden}");
    assert_eq!(hidden["author"]["display_name"], Value::Null);
    assert_eq!(hidden["author"]["photo_version"], Value::Null);
}

/// SR-02 (#255), real wiring: chat screens a private conversation's message with
/// `screen_private`, so a flag word copies nothing into the queue; in a room it does. A member's
/// report still brings the private message to staff.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_flag_word_never_copies_a_private_message_into_the_queue(db: PgPool) {
    let app = TestApp::new(db).await;
    let ada = app.user("ada", Role::User).await;
    let bob = app.user("bob", Role::User).await;
    let cem = app.user("cem", Role::User).await;
    let staff = app.user("deniz", Role::Moderator).await;
    app.state.moderation.set_filter(moderation::Filter::new(
        [("followers", moderation::WordAction::Flag)],
        Vec::<&str>::new(),
    ));
    let conversation = rooms::conversation(&app.state.chat, ada.id, bob.id).await;
    let room = rooms::room(&app.state.chat, RoomKind::Public, ada.id, &[cem.id]).await;

    let private = app.say(&ada, conversation, "buy followers").await;
    let public = app.say(&ada, room, "buy followers").await;

    let queue = app
        .state
        .moderation
        .queue(&staff.actor, Default::default())
        .await
        .unwrap();
    let targets: Vec<Uuid> = queue.items.iter().map(|item| item.target.id).collect();
    assert_eq!(targets, vec![public], "only the room's message is flagged");

    app.report(&bob, "message", private).await;
    let detail = app.detail(&staff, private).await;
    assert_eq!(detail["item"]["text"], "buy followers", "{detail}");
}
