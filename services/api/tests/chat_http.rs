//! The chat routes over HTTP (FR-11.1–FR-11.11, FR-11.14, FR-11.16; SEC-CHAT-01–04). Design:
//! `docs/superpowers/specs/2026-11-16-chat-backend-design.md`, D12–D15. The rules themselves
//! are tested in `crates/chat/tests`; these check the routes, the answers' shape and the error
//! contract.

use std::{collections::HashMap, net::IpAddr, sync::Arc};

use api::AppState;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use chat::ChatPhotos;
use http_body_util::BodyExt;
use identity::{AccountType, ApplicationForm, LoginInput, mail::MemoryMailer, testing};
use kernel::{Actor, AppError, Role, SessionId, UserId};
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

struct Account {
    id: UserId,
    token: String,
}

impl TestApp {
    fn new(db: PgPool) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db, testing::test_config(), mailer.clone());
        Self::from_state(state, mailer)
    }

    /// An app whose `state` a test changed, such as another photo port of chat.
    fn from_state(state: AppState, mailer: Arc<MemoryMailer>) -> Self {
        Self {
            app: api::app(state.clone()),
            state,
            mailer,
        }
    }

    async fn user(&self, name: &str) -> Account {
        let email = format!("{name}@solaris.test");
        let id = testing::register_and_verify(
            &self.state.identity,
            &self.mailer,
            &email,
            name,
            PASSWORD,
        )
        .await;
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
        Account {
            id,
            token: tokens.access_token,
        }
    }

    /// Gives `who` the blue tick: an application that an Admin approves (T-03).
    async fn verify(&self, who: &Account) {
        let actor = |id| Actor {
            id,
            role: Role::User,
            session: SessionId(Uuid::now_v7()),
        };
        let application = self
            .state
            .verification
            .apply(
                &actor(who.id),
                ApplicationForm {
                    account_type: AccountType::FilmClub,
                    description: "A film club that meets every Friday night.".into(),
                    link: "https://example.org/club".into(),
                },
            )
            .await
            .unwrap();
        let admin = identity::testing::user(&self.state.db).await;
        testing::set_role(&self.state.db, admin, Role::Admin).await;
        let admin = Actor {
            role: Role::Admin,
            ..actor(admin)
        };
        self.state
            .verification
            .approve(&admin, application.id)
            .await
            .unwrap();
    }

    async fn call(
        &self,
        method: Method,
        uri: &str,
        who: &Account,
        body: Option<Value>,
    ) -> (StatusCode, HeaderMap, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {}", who.token));
        let request = match body {
            Some(body) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        };
        let response = self.app.clone().oneshot(request.unwrap()).await.unwrap();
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

    async fn get(&self, uri: &str, who: &Account) -> (StatusCode, Value) {
        let (status, _, body) = self.call(Method::GET, uri, who, None).await;
        (status, body)
    }

    async fn post(&self, uri: &str, who: &Account, body: Value) -> (StatusCode, Value) {
        let (status, _, body) = self.call(Method::POST, uri, who, Some(body)).await;
        (status, body)
    }

    async fn delete(&self, uri: &str, who: &Account) -> StatusCode {
        self.call(Method::DELETE, uri, who, None).await.0
    }

    /// A private room of `owner`; returns its id.
    async fn private_room(&self, owner: &Account, name: &str) -> String {
        let (status, room) = self
            .post(
                "/api/rooms",
                owner,
                json!({"kind": "private", "name": name}),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{room}");
        room["id"].as_str().unwrap().to_owned()
    }

    /// `member` joins `owner`'s private room with a fresh invite code.
    async fn invite(&self, owner: &Account, room: &str, member: &Account) {
        let (status, invite) = self
            .post(&format!("/api/rooms/{room}/invites"), owner, json!({}))
            .await;
        assert_eq!(status, StatusCode::CREATED, "{invite}");
        let (status, joined) = self
            .post("/api/invites/join", member, json!({"code": invite["code"]}))
            .await;
        assert_eq!(status, StatusCode::OK, "{joined}");
    }
}

impl TestApp {
    /// `who` uploads a profile photo (FR-07.4); returns its version.
    async fn upload_photo(&self, who: &Account) -> String {
        let request = Request::builder()
            .method(Method::PUT)
            .uri("/api/profiles/me/photo")
            .header(header::AUTHORIZATION, format!("Bearer {}", who.token))
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .body(Body::from(profile::photo_samples::png(300, 300, "photo")))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let saved: Value = serde_json::from_slice(&bytes).unwrap();
        saved["photo_version"].as_str().unwrap().to_owned()
    }

    /// The `photo_version` of every member of `room`, by username, as `who` sees them.
    async fn member_photos(&self, room: &str, who: &Account) -> HashMap<String, Value> {
        let (status, members) = self.get(&format!("/api/rooms/{room}/members"), who).await;
        assert_eq!(status, StatusCode::OK, "{members}");
        members
            .as_array()
            .unwrap()
            .iter()
            .map(|member| {
                let user = &member["user"];
                let name = user["username"].as_str().unwrap().to_owned();
                (name, user["photo_version"].clone())
            })
            .collect()
    }

    /// Makes `a` and `b` a match: `a` asks and `b` approves (FR-09.4).
    async fn matched(&self, a: &Account, b: &Account) {
        let actor = |id| Actor {
            id,
            role: Role::User,
            session: SessionId(Uuid::now_v7()),
        };
        self.state
            .recommender
            .request_match(&actor(a.id), b.id)
            .await
            .unwrap();
        self.state
            .recommender
            .approve(&actor(b.id), a.id)
            .await
            .unwrap();
    }
}

fn user_json(account: &Account, name: &str, verified: bool) -> Value {
    json!({"id": account.id, "username": name, "verified": verified, "photo_version": null})
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_verified_user_opens_a_public_room_that_others_find_and_join(db: PgPool) {
    let app = TestApp::new(db);
    let (club, bora) = (app.user("kadraj").await, app.user("bora").await);
    app.verify(&club).await;

    let (status, room) = app
        .post(
            "/api/rooms",
            &club,
            json!({"kind": "public", "name": "Kadraj Screenings", "description": "Fridays"}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{room}");
    assert_eq!(room["kind"], "public");
    assert_eq!(room["role"], "owner");
    assert_eq!(room["members"], 1);
    let id = room["id"].as_str().unwrap();

    let (status, listed) = app.get("/api/rooms/public?search=kadraj", &bora).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    assert_eq!(listed[0]["id"], id);
    assert_eq!(listed[0]["owner"], user_json(&club, "kadraj", true));

    let (status, joined) = app
        .post(&format!("/api/rooms/{id}/join"), &bora, json!({}))
        .await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    assert_eq!(
        joined,
        json!({"room": id, "kind": "public", "role": "member"})
    );

    let (status, members) = app.get(&format!("/api/rooms/{id}/members"), &bora).await;
    assert_eq!(status, StatusCode::OK, "{members}");
    let rows: Vec<Value> = members
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            assert!(row["joined_at"].is_string(), "{row}");
            json!({"user": row["user"], "role": row["role"]})
        })
        .collect();
    assert_eq!(
        rows,
        [
            json!({"user": user_json(&club, "kadraj", true), "role": "owner"}),
            json!({"user": user_json(&bora, "bora", false), "role": "member"}),
        ]
    );
}

/// A shared link to a public room opens for anyone (UI-032).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_room_preview_shows_what_discover_shows(db: PgPool) {
    let app = TestApp::new(db);
    let (club, ada) = (app.user("club").await, app.user("ada").await);
    app.verify(&club).await;
    let (status, room) = app
        .post(
            "/api/rooms",
            &club,
            json!({"kind": "public", "name": "Kadraj", "description": "Open to everyone"}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{room}");
    let id = room["id"].as_str().unwrap();

    let (status, preview) = app.get(&format!("/api/rooms/{id}/preview"), &ada).await;

    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["owner"], user_json(&club, "club", true));
    let (_, listed) = app.get("/api/rooms/public", &ada).await;
    assert_eq!(listed, json!([preview]));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_room_preview_is_not_found(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let room = app.private_room(&ada, "Film night").await;

    let (status, body) = app.get(&format!("/api/rooms/{room}/preview"), &ada).await;

    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "not_found");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_unverified_user_cannot_open_a_public_room(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;

    let (status, body) = app
        .post(
            "/api/rooms",
            &ada,
            json!({"kind": "public", "name": "Open room"}),
        )
        .await;

    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["error"]["code"], "forbidden");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn members_send_read_and_delete_messages(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, bora) = (app.user("ada").await, app.user("bora").await);
    let room = app.private_room(&ada, "Film night").await;
    app.invite(&ada, &room, &bora).await;
    let messages = format!("/api/rooms/{room}/messages");

    let (status, sent) = app
        .post(
            &messages,
            &bora,
            json!({"text": "The ending!", "spoiler": {"film": null}}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{sent}");
    assert_eq!(sent["author"], user_json(&bora, "bora", false));
    assert_eq!(sent["kind"], "text");
    assert_eq!(sent["body"], "The ending!");
    assert_eq!(sent["spoiler"], json!({"film": null}));

    let (status, mine) = app.get("/api/rooms/mine", &ada).await;
    assert_eq!(status, StatusCode::OK, "{mine}");
    assert_eq!(mine[0]["id"], room.as_str());
    assert_eq!(mine[0]["unread"], 1);
    assert_eq!(mine[0]["other"], Value::Null);

    let (status, _) = app
        .post(&format!("/api/rooms/{room}/read"), &ada, json!({}))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(app.get("/api/rooms/mine", &ada).await.1[0]["unread"], 0);

    let (status, history) = app.get(&messages, &ada).await;
    assert_eq!(status, StatusCode::OK, "{history}");
    assert_eq!(history.as_array().unwrap().len(), 1);
    assert_eq!(history[0]["id"], sent["id"]);

    let id = sent["id"].as_str().unwrap();
    assert_eq!(
        app.delete(&format!("{messages}/{id}"), &ada).await,
        StatusCode::NO_CONTENT,
        "the owner deletes a member's message"
    );
    let (_, history) = app.get(&format!("{messages}?before={id}"), &ada).await;
    assert_eq!(history, json!([]));
    let (_, history) = app.get(&messages, &bora).await;
    assert_eq!(history[0]["kind"], "deleted");
    assert_eq!(history[0].get("body"), None, "the text is gone");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn owners_manage_members_roles_removals_and_codes(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, bora, cem) = (
        app.user("ada").await,
        app.user("bora").await,
        app.user("cem").await,
    );
    let room = app.private_room(&ada, "Film night").await;
    app.invite(&ada, &room, &bora).await;
    app.invite(&ada, &room, &cem).await;

    let (status, _, body) = app
        .call(
            Method::PUT,
            &format!("/api/rooms/{room}/members/{}/role", bora.id),
            &ada,
            Some(json!({"role": "moderator"})),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let status = app
        .delete(&format!("/api/rooms/{room}/members/{}", cem.id), &bora)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "a room moderator removes");
    let (status, removed) = app
        .get(&format!("/api/rooms/{room}/removals?page=0"), &ada)
        .await;
    assert_eq!(status, StatusCode::OK, "{removed}");
    assert_eq!(removed.as_array().unwrap().len(), 1, "{removed}");
    assert_eq!(removed[0]["user"], user_json(&cem, "cem", false));
    assert!(removed[0]["removed_at"].is_string(), "{removed}");
    assert_eq!(
        app.get(&format!("/api/rooms/{room}"), &cem).await.0,
        StatusCode::NOT_FOUND
    );

    let status = app
        .delete(&format!("/api/rooms/{room}/removals/{}", cem.id), &ada)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        app.get(&format!("/api/rooms/{room}/removals"), &ada)
            .await
            .1,
        json!([])
    );

    let (_, invite) = app
        .post(&format!("/api/rooms/{room}/invites"), &ada, json!({}))
        .await;
    let code = invite["code"].as_str().unwrap();
    let (status, codes) = app.get(&format!("/api/rooms/{room}/invites"), &bora).await;
    assert_eq!(status, StatusCode::OK, "{codes}");
    assert_eq!(codes[0]["code"], code);
    let status = app
        .delete(&format!("/api/rooms/{room}/invites/{code}"), &ada)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = app
        .post("/api/invites/join", &cem, json!({"code": code}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["message"], "Invalid invite code.");

    let (status, _, edited) = app
        .call(
            Method::PATCH,
            &format!("/api/rooms/{room}"),
            &ada,
            Some(json!({"name": "Friday night", "description": "Bring snacks"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{edited}");
    assert_eq!(edited["name"], "Friday night");

    let (status, _) = app
        .post(&format!("/api/rooms/{room}/leave"), &ada, json!({}))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, room) = app.get(&format!("/api/rooms/{room}"), &bora).await;
    assert_eq!(
        room["role"], "owner",
        "the room moderator takes over (FR-11.7)"
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_removed_users_list_names_the_remover(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, cem) = (app.user("ada").await, app.user("cem").await);
    let room = app.private_room(&ada, "Film night").await;
    app.invite(&ada, &room, &cem).await;
    let member = format!("/api/rooms/{room}/members/{}", cem.id);
    assert_eq!(app.delete(&member, &ada).await, StatusCode::NO_CONTENT);

    let (status, removed) = app.get(&format!("/api/rooms/{room}/removals"), &ada).await;

    assert_eq!(status, StatusCode::OK, "{removed}");
    assert_eq!(removed[0]["user"], user_json(&cem, "cem", false));
    assert_eq!(removed[0]["removed_by"], user_json(&ada, "ada", false));
    assert_eq!(removed[0]["removed_by_name"], "ada");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_room_does_not_exist_for_a_non_member(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, eve) = (app.user("ada").await, app.user("eve").await);
    let room = app.private_room(&ada, "Film night").await;

    for uri in [
        format!("/api/rooms/{room}"),
        format!("/api/rooms/{room}/members"),
        format!("/api/rooms/{room}/messages"),
    ] {
        let (status, body) = app.get(&uri, &eve).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {body}");
        assert_eq!(body["error"]["code"], "not_found");
    }
    let (status, _) = app
        .post(
            &format!("/api/rooms/{room}/messages"),
            &eve,
            json!({"text": "hi"}),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn malformed_ids_and_queries_answer_in_the_error_contract(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let room = app.private_room(&ada, "Film night").await;

    // A malformed id is a room or message that does not exist (design D14).
    for uri in [
        "/api/rooms/not-a-room".to_owned(),
        format!("/api/rooms/{room}/members/not-a-user"),
        format!("/api/rooms/{room}/messages/42"),
    ] {
        let method = if uri.ends_with("not-a-room") {
            Method::GET
        } else {
            Method::DELETE
        };
        let (status, _, body) = app.call(method, &uri, &ada, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {body}");
        assert_eq!(body["error"]["code"], "not_found", "{uri}");
    }

    // A wrong query value is a validation error that does not quote the value.
    for uri in [
        format!("/api/rooms/{room}/messages?before=yesterday"),
        "/api/rooms/public?page=-1".to_owned(),
        format!("/api/rooms/{room}/removals?page=first"),
    ] {
        let (status, body) = app.get(&uri, &ada).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}: {body}");
        assert_eq!(body["error"]["code"], "validation", "{uri}");
        let message = body["error"]["message"].as_str().unwrap();
        for value in ["yesterday", "-1", "first"] {
            assert!(!message.contains(value), "{uri}: {message}");
        }
    }

    // A wrong body is the usual JSON body error (ADR 0022).
    let (status, body) = app
        .post(
            "/api/rooms",
            &ada,
            json!({"kind": "lounge", "name": "Room"}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn ten_wrong_codes_answer_429_with_retry_after(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    for _ in 0..10 {
        let (status, _) = app
            .post("/api/invites/join", &ada, json!({"code": "WRONGCOD"}))
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    let (status, headers, body) = app
        .call(
            Method::POST,
            "/api/invites/join",
            &ada,
            Some(json!({"code": "WRONGCOD"})),
        )
        .await;

    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "rate_limited");
    assert!(headers.contains_key(header::RETRY_AFTER));
}

#[test]
fn every_chat_frame_is_in_the_contract() {
    let doc = api::openapi::document();
    let schemas = &doc.components.as_ref().unwrap().schemas;
    for frame in [
        "MessageView",
        "MessageGoneFrame",
        "SpoilerMarkFrame",
        "MemberLeftFrame",
        "RoomClosedFrame",
    ] {
        assert!(schemas.contains_key(frame), "{frame} is missing");
    }
}

#[test]
fn every_chat_route_is_in_the_contract() {
    let doc = api::openapi::document();
    let paths: Vec<&str> = doc.paths.paths.keys().map(String::as_str).collect();
    for path in [
        "/api/rooms",
        "/api/rooms/mine",
        "/api/rooms/public",
        "/api/rooms/{room}",
        "/api/rooms/{room}/join",
        "/api/rooms/{room}/leave",
        "/api/rooms/{room}/read",
        "/api/rooms/{room}/members",
        "/api/rooms/{room}/members/{user}",
        "/api/rooms/{room}/members/{user}/role",
        "/api/rooms/{room}/removals",
        "/api/rooms/{room}/removals/{user}",
        "/api/rooms/{room}/invites",
        "/api/rooms/{room}/invites/{code}",
        "/api/rooms/{room}/earlier-invites",
        "/api/rooms/{room}/preview",
        "/api/rooms/{room}/mute",
        "/api/invites/join",
        "/api/rooms/{room}/messages",
        "/api/rooms/{room}/messages/{message}",
        "/api/rooms/{room}/messages/{message}/spoiler-mark",
        "/api/conversations",
    ] {
        assert!(paths.contains(&path), "{path} is missing: {paths:?}");
    }
}

/// UI-036: the row shows who wrote what last; a spoiler shows no text.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_room_list_shows_the_last_message_but_no_spoiler_text(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let room = app.private_room(&ada, "Film night").await;
    let messages = format!("/api/rooms/{room}/messages");
    let (_, mine) = app.get("/api/rooms/mine", &ada).await;
    assert_eq!(mine[0]["last_message"], Value::Null, "an empty room");

    let (_, sent) = app
        .post(
            &messages,
            &ada,
            json!({"text": "Doors at nine\nBring snacks"}),
        )
        .await;
    let (_, mine) = app.get("/api/rooms/mine", &ada).await;
    assert_eq!(
        mine[0]["last_message"],
        json!({
            "id": sent["id"],
            "author": user_json(&ada, "ada", false),
            "created_at": sent["created_at"],
            "kind": "text",
            "preview": "Doors at nine Bring snacks",
        })
    );

    let spoiler = json!({"text": "He was dead all along", "spoiler": {"film": null}});
    app.post(&messages, &ada, spoiler).await;
    let (_, mine) = app.get("/api/rooms/mine", &ada).await;
    let last = &mine[0]["last_message"];
    assert_eq!(last["spoiler"], json!({"film": null}));
    assert!(!last.to_string().contains("dead"), "{last}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn mute_and_unmute_a_room(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, deniz) = (app.user("ada").await, app.user("deniz").await);
    let room = app.private_room(&ada, "Film night").await;
    let mute = format!("/api/rooms/{room}/mute");

    for (method, muted) in [(Method::PUT, true), (Method::DELETE, false)] {
        let (status, _, body) = app.call(method.clone(), &mute, &ada, None).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
        let (_, details) = app.get(&format!("/api/rooms/{room}"), &ada).await;
        assert_eq!(details["muted"], muted);
        let (_, mine) = app.get("/api/rooms/mine", &ada).await;
        assert_eq!(mine[0]["muted"], muted);
        let (status, _, _) = app.call(method, &mute, &deniz, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "not a member");
    }
}

// Private conversations (FR-11.12)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn matched_users_open_their_conversation_from_either_side(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, deniz) = (app.user("ada").await, app.user("deniz").await);
    app.matched(&ada, &deniz).await;

    let (status, opened) = app
        .post("/api/conversations", &ada, json!({"user_id": deniz.id}))
        .await;
    assert_eq!(status, StatusCode::OK, "{opened}");
    assert_eq!(opened["kind"], "direct");
    assert_eq!(opened["role"], "member");
    assert_eq!(opened["created"], true);
    let room = opened["room"].as_str().unwrap().to_owned();

    let (status, again) = app
        .post("/api/conversations", &deniz, json!({"user_id": ada.id}))
        .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["room"], room.as_str());
    assert_eq!(again["created"], false);

    let (status, mine) = app.get("/api/rooms/mine", &deniz).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mine[0]["id"], room.as_str());
    assert_eq!(mine[0]["other"], user_json(&ada, "ada", false));
}

/// UI-091: a message read in the chat is not new in the bell either.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn opening_a_conversation_clears_its_message_notice(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, deniz) = (app.user("ada").await, app.user("deniz").await);
    app.matched(&ada, &deniz).await;
    let (_, opened) = app
        .post("/api/conversations", &deniz, json!({"user_id": ada.id}))
        .await;
    let room = opened["room"].as_str().unwrap();
    let mut events = app.state.events.subscribe();
    let messages = format!("/api/rooms/{room}/messages");
    let (status, sent) = app.post(&messages, &deniz, json!({"text": "hi"})).await;
    assert_eq!(status, StatusCode::CREATED, "{sent}");
    // What the API's background job does with every event.
    while let Ok(event) = events.try_recv() {
        app.state.notification.handle_event(&event).await.unwrap();
    }
    let (_, unread) = app.get("/api/notifications/unread", &ada).await;
    assert_eq!(unread["unread"], 1, "{unread}");

    let read = format!("/api/rooms/{room}/read");
    let (status, body) = app.post(&read, &ada, json!({})).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let (_, unread) = app.get("/api/notifications/unread", &ada).await;
    assert_eq!(unread["unread"], 0, "{unread}");
}

/// The membership check comes before notification is called (SEC-NOTIF-01): someone outside the
/// conversation gets `404`, and the reader's notice stays unread.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn reading_someone_elses_conversation_leaves_its_notice_unread(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, deniz, cem) = (
        app.user("ada").await,
        app.user("deniz").await,
        app.user("cem").await,
    );
    app.matched(&ada, &deniz).await;
    let (_, opened) = app
        .post("/api/conversations", &deniz, json!({"user_id": ada.id}))
        .await;
    let room = opened["room"].as_str().unwrap();
    let mut events = app.state.events.subscribe();
    let (status, sent) = app
        .post(
            &format!("/api/rooms/{room}/messages"),
            &deniz,
            json!({"text": "hi"}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{sent}");
    while let Ok(event) = events.try_recv() {
        app.state.notification.handle_event(&event).await.unwrap();
    }

    let (status, body) = app
        .post(&format!("/api/rooms/{room}/read"), &cem, json!({}))
        .await;

    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "not_found");
    let (_, unread) = app.get("/api/notifications/unread", &ada).await;
    assert_eq!(unread["unread"], 1, "{unread}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_conversation_needs_a_match_and_another_user(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, deniz) = (app.user("ada").await, app.user("deniz").await);

    for user_id in [json!(deniz.id), json!(Uuid::now_v7())] {
        let (status, body) = app
            .post("/api/conversations", &ada, json!({ "user_id": user_id }))
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_eq!(body["error"]["code"], "not_found");
    }
    let (status, body) = app
        .post("/api/conversations", &ada, json!({"user_id": ada.id}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "validation");
    let (status, body) = app
        .post("/api/conversations", &ada, json!({"user_id": "not-a-uuid"}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "validation");
}

// Replies (BG-CHAT-11, SEC-CHAT-11)

/// A room of `ada` with `deniz` and `bob`, where deniz answered bob's "Friday at nine?".
struct Quoted {
    app: TestApp,
    ada: Account,
    bob: Account,
    /// `/api/rooms/{room}/messages`
    messages: String,
    /// The id of bob's message.
    question: String,
}

impl Quoted {
    async fn new(db: PgPool, spoiler: Value) -> Self {
        let app = TestApp::new(db);
        let ada = app.user("ada").await;
        let (bob, deniz) = (app.user("bob").await, app.user("deniz").await);
        let room = app.private_room(&ada, "Film night").await;
        app.invite(&ada, &room, &bob).await;
        app.invite(&ada, &room, &deniz).await;
        let messages = format!("/api/rooms/{room}/messages");
        let asked = json!({"text": "Friday\nat nine?", "spoiler": spoiler});
        let (status, asked) = app.post(&messages, &bob, asked).await;
        assert_eq!(status, StatusCode::CREATED, "{asked}");
        assert_eq!(asked.get("reply_to"), None, "a plain message has no quote");
        let question = asked["id"].as_str().unwrap().to_owned();
        let answer = json!({"text": "Works for me", "reply_to": question});
        let (status, answer) = app.post(&messages, &deniz, answer).await;
        assert_eq!(status, StatusCode::CREATED, "{answer}");
        Self {
            app,
            ada,
            bob,
            messages,
            question,
        }
    }

    /// The quote of deniz's answer, the newest message, as ada reads it.
    async fn quote(&self) -> Value {
        let (status, history) = self.app.get(&self.messages, &self.ada).await;
        assert_eq!(status, StatusCode::OK, "{history}");
        assert_eq!(history[0]["body"], "Works for me");
        history[0]["reply_to"].clone()
    }

    /// What is left of a quote the reader may not see.
    fn without_content(&self, state: &str) -> Value {
        json!({"id": self.question, "state": state, "author": null})
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_reply_is_sent_and_read_back_with_its_quote(db: PgPool) {
    let quoted = Quoted::new(db, Value::Null).await;

    assert_eq!(
        quoted.quote().await,
        json!({
            "id": quoted.question,
            "state": "text",
            "author": user_json(&quoted.bob, "bob", false),
            "preview": "Friday at nine?",
        })
    );

    let unknown = json!({"text": "Hm", "reply_to": Uuid::now_v7()});
    let (app, messages) = (&quoted.app, &quoted.messages);
    let (status, body) = app.post(messages, &quoted.ada, unknown).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["message"], "You can't reply to this message.");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_quoted_spoiler_has_no_preview(db: PgPool) {
    let quoted = Quoted::new(db, json!({"film": null})).await;

    assert_eq!(
        quoted.quote().await,
        json!({
            "id": quoted.question,
            "state": "text",
            "author": user_json(&quoted.bob, "bob", false),
            "spoiler": true,
        })
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_deleted_quote_reads_deleted(db: PgPool) {
    let quoted = Quoted::new(db, Value::Null).await;
    let message = format!("{}/{}", quoted.messages, quoted.question);
    let status = quoted.app.delete(&message, &quoted.bob).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    assert_eq!(quoted.quote().await, quoted.without_content("deleted"));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_removed_quote_reads_unavailable(db: PgPool) {
    let quoted = Quoted::new(db, Value::Null).await;
    let source = chat::MessageSource::new(&quoted.app.state.chat);
    let id = quoted.question.parse().unwrap();
    moderation::ContentSource::remove(&source, id)
        .await
        .unwrap();

    assert_eq!(quoted.quote().await, quoted.without_content("unavailable"));
}

/// ada and bob are blocked with each other: deniz's answer stays, bob's words do not.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_blocked_readers_history_shows_the_quote_unavailable(db: PgPool) {
    let quoted = Quoted::new(db, Value::Null).await;
    let blocked = format!("/api/users/me/blocks/{}", quoted.bob.id);
    let (app, ada) = (&quoted.app, &quoted.ada);
    let (status, _, body) = app.call(Method::PUT, &blocked, ada, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    assert_eq!(quoted.quote().await, quoted.without_content("unavailable"));
}

// Profile photos on names (BG-CHAT-01, SEC-CHAT-10)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn names_carry_the_photo_version_the_port_gives(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, deniz) = (app.user("ada").await, app.user("deniz").await);
    let room = app.private_room(&ada, "Film night").await;
    app.invite(&ada, &room, &deniz).await;
    let version = app.upload_photo(&ada).await;

    let photos = app.member_photos(&room, &deniz).await;

    assert_eq!(photos["ada"], version.as_str());
    assert_eq!(photos["deniz"], Value::Null, "deniz has no photo");
}

/// Profile's privacy rule decides per reader: a block hides the photo, not the member row.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn member_rows_show_a_public_photo_and_hide_a_blocked_users_photo(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, deniz) = (app.user("ada").await, app.user("deniz").await);
    let room = app.private_room(&ada, "Film night").await;
    app.invite(&ada, &room, &deniz).await;
    let version = app.upload_photo(&ada).await;
    assert_eq!(
        app.member_photos(&room, &deniz).await["ada"],
        version.as_str()
    );

    let blocked = format!("/api/users/me/blocks/{}", deniz.id);
    let (status, _, body) = app.call(Method::PUT, &blocked, &ada, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    assert_eq!(app.member_photos(&room, &deniz).await["ada"], Value::Null);
    assert_eq!(
        app.member_photos(&room, &ada).await["ada"],
        version.as_str(),
        "one's own photo stays"
    );
}

struct FailingPhotos;

#[async_trait]
impl ChatPhotos for FailingPhotos {
    async fn photo_versions(
        &self,
        _viewer: Option<&Actor>,
        _users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        Err(AppError::internal("the photos cannot be read"))
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_failing_photo_port_leaves_the_photos_out(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let mut state = AppState::new(db, testing::test_config(), mailer.clone());
    state.chat = state.chat.clone().with_photos(Arc::new(FailingPhotos));
    let app = TestApp::from_state(state, mailer);
    let (ada, deniz) = (app.user("ada").await, app.user("deniz").await);
    let room = app.private_room(&ada, "Film night").await;
    app.invite(&ada, &room, &deniz).await;
    app.upload_photo(&ada).await;

    let photos = app.member_photos(&room, &deniz).await;

    assert_eq!(photos.len(), 2, "the list still answers");
    assert!(photos.values().all(Value::is_null), "{photos:?}");
}

/// SEC-CHAT-16 end to end: blocking over HTTP makes the blocked side's open shared room read
/// again (the `chat.room_changed` of a join or a rename), and that read no longer has the
/// blocker's messages. Nothing names the block.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_block_makes_the_blocked_sides_open_room_read_again(db: PgPool) {
    let app = TestApp::new(db);
    api::jobs::reread_blocked_rooms(&app.state);
    let (ada, bob, cem) = (
        app.user("ada").await,
        app.user("bob").await,
        app.user("cem").await,
    );
    let room = app.private_room(&cem, "Film club").await;
    app.invite(&cem, &room, &ada).await;
    app.invite(&cem, &room, &bob).await;
    let (status, _) = app
        .post(
            &format!("/api/rooms/{room}/messages"),
            &ada,
            json!({"text": "The ending is a dream"}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let mut phone = app
        .state
        .realtime
        .connect(bob.id, SessionId(Uuid::now_v7()));

    let (status, _, _) = app
        .call(
            Method::PUT,
            &format!("/api/users/me/blocks/{}", bob.id.0),
            &ada,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let frame = tokio::time::timeout(std::time::Duration::from_secs(5), phone.recv())
        .await
        .expect("a frame within 5 s")
        .expect("the connection is open");
    let realtime::Outgoing::Frame(frame) = frame else {
        panic!("the connection was closed");
    };
    assert_eq!(frame.kind, "chat.room_changed");
    assert_eq!(frame.data, json!({ "room": room }));
    let (status, history) = app.get(&format!("/api/rooms/{room}/messages"), &bob).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !history.to_string().contains("The ending is a dream"),
        "{history}"
    );
}
