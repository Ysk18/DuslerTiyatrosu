//! Notifications over HTTP and their event wiring (FR-12.1–FR-12.4; SEC-NOTIF-01). Design:
//! `docs/superpowers/specs/2026-11-28-notification-backend-design.md`.

use std::{sync::Arc, time::Duration};

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{mail::MemoryMailer, testing};
use kernel::{Actor, ActorResolver, DomainEvent};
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

    /// A verified account, logged in; returns the actor and its access token.
    async fn user(&self, name: &str) -> (Actor, String) {
        let email = format!("{name}@solaris.test");
        testing::register_and_verify(&self.state.identity, &self.mailer, &email, name, PASSWORD)
            .await;
        let tokens = self
            .state
            .identity
            .login(identity::LoginInput {
                email,
                password: PASSWORD.into(),
                user_agent: None,
                ip: std::net::IpAddr::from([10, 0, 0, 1]),
            })
            .await
            .unwrap();
        let actor = self
            .state
            .identity
            .resolve(&tokens.access_token)
            .await
            .unwrap();
        (actor, tokens.access_token)
    }

    async fn call(&self, method: &str, uri: &str, token: &str) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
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

    /// Uploads a profile photo for `token`'s user; returns its version.
    async fn upload_photo(&self, token: &str) -> String {
        let request = Request::builder()
            .method("PUT")
            .uri("/api/profiles/me/photo")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .body(Body::from(profile::photo_samples::png(64, 64, "")))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let saved: Value = serde_json::from_slice(&bytes).unwrap();
        saved["photo_version"].as_str().unwrap().to_owned()
    }

    /// Makes `token`'s profile private (FR-02.4).
    async fn make_private(&self, token: &str) {
        let request = Request::builder()
            .method("PATCH")
            .uri("/api/users/me/privacy")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({"profile": "private"}).to_string()))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        assert!(response.status().is_success(), "{}", response.status());
    }

    async fn requested(&self, requester: &Actor, target: &Actor) {
        self.state
            .notification
            .handle_event(&DomainEvent::MatchRequested {
                requester: requester.id,
                target: target.id,
            })
            .await
            .unwrap();
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_list_shows_every_field_and_the_unread_counter(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, _) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    app.requested(&ada, &bob).await;

    let (status, body) = app.call("GET", "/api/notifications", &bob_token).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["unread"], 1);
    let item = &body["items"][0];
    assert_eq!(item["kind"], "match_requested");
    assert_eq!(item["text"], "Match request from ada");
    assert_eq!(
        item["actor"],
        json!({
            "id": ada.id.0,
            "username": "ada",
            "verified": false,
            "account_type": null,
            "photo_version": null
        })
    );
    assert_eq!(item["target_kind"], "user");
    assert_eq!(item["target_id"], json!(ada.id.0));
    assert_eq!(item["room"], Value::Null);
    assert_eq!(item["count"], 1);
    assert_eq!(item["read"], false);
    assert!(item["time"].as_str().unwrap().ends_with('Z'));
    assert!(item["id"].is_string());
    assert_eq!(body["page"], 1);
    assert_eq!(body["has_more"], false);

    let (_, second) = app
        .call("GET", "/api/notifications?page=2", &bob_token)
        .await;
    assert_eq!(second["items"], json!([]));
    assert_eq!(second["page"], 2);
    let (_, count) = app
        .call("GET", "/api/notifications/unread", &bob_token)
        .await;
    assert_eq!(count, json!({ "unread": 1 }));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_wrong_page_is_a_validation_error(db: PgPool) {
    let app = TestApp::new(db);
    let (_, token) = app.user("ada").await;

    let (status, body) = app
        .call("GET", "/api/notifications?page=first", &token)
        .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");
    assert!(!body["error"]["message"].as_str().unwrap().contains("first"));

    // Pages start at 1, like every other list of the API.
    for page in ["0", "1001"] {
        let (status, body) = app
            .call("GET", &format!("/api/notifications?page={page}"), &token)
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "page {page}");
        assert_eq!(
            body["error"]["message"],
            "`page` is a whole number from 1 to 1000."
        );
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn opening_one_and_marking_all_read(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, _) = app.user("ada").await;
    let (cem, _) = app.user("cem").await;
    let (bob, bob_token) = app.user("bob").await;
    app.requested(&ada, &bob).await;
    app.requested(&cem, &bob).await;
    let (_, body) = app.call("GET", "/api/notifications", &bob_token).await;
    let newest = body["items"][0]["id"].as_str().unwrap().to_owned();

    let (status, _) = app
        .call(
            "POST",
            &format!("/api/notifications/{newest}/read"),
            &bob_token,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, count) = app
        .call("GET", "/api/notifications/unread", &bob_token)
        .await;
    assert_eq!(count["unread"], 1);

    let (status, _) = app
        .call("POST", "/api/notifications/read-all", &bob_token)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, count) = app
        .call("GET", "/api/notifications/unread", &bob_token)
        .await;
    assert_eq!(count["unread"], 0);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_unread_filter_leaves_out_read_notifications(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, _) = app.user("ada").await;
    let (cem, _) = app.user("cem").await;
    let (bob, bob_token) = app.user("bob").await;
    app.requested(&ada, &bob).await;
    app.requested(&cem, &bob).await;
    let (_, body) = app.call("GET", "/api/notifications", &bob_token).await;
    let newest = body["items"][0]["id"].as_str().unwrap().to_owned();
    app.call(
        "POST",
        &format!("/api/notifications/{newest}/read"),
        &bob_token,
    )
    .await;

    let (status, body) = app
        .call("GET", "/api/notifications?unread=true&page=1", &bob_token)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    assert_eq!(body["items"][0]["text"], "Match request from ada");
    assert_eq!(body["unread"], 1);

    let (_, all) = app
        .call("GET", "/api/notifications?unread=false", &bob_token)
        .await;
    assert_eq!(all["items"].as_array().unwrap().len(), 2);

    let (status, body) = app
        .call("GET", "/api/notifications?unread=yes", &bob_token)
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "validation");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn someone_elses_unknown_or_malformed_id_is_not_found(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    app.requested(&ada, &bob).await;
    let (_, body) = app.call("GET", "/api/notifications", &bob_token).await;
    let bobs = body["items"][0]["id"].as_str().unwrap().to_owned();

    for uri in [
        format!("/api/notifications/{bobs}/read"),
        format!("/api/notifications/{}/read", Uuid::now_v7()),
        "/api/notifications/not-an-id/read".to_owned(),
    ] {
        let (status, body) = app.call("POST", &uri, &ada_token).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["error"]["code"], "not_found");
    }
    let (_, count) = app
        .call("GET", "/api/notifications/unread", &bob_token)
        .await;
    assert_eq!(count["unread"], 1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn published_events_become_notifications(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, _) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    api::jobs::notify_from_events(&app.state);

    app.state.events.publish(DomainEvent::MatchApproved {
        a: bob.id,
        b: ada.id,
    });

    let unread = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let (_, count) = app
                .call("GET", "/api/notifications/unread", &bob_token)
                .await;
            if count["unread"] == 1 {
                return 1;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the notification arrives in time");
    assert_eq!(unread, 1);
}

/// Waits until `token`'s bell shows `expected` unread notifications (events are handled after
/// the publishing call returns).
async fn bell_reaches(app: &TestApp, token: &str, expected: i64) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let (_, count) = app.call("GET", "/api/notifications/unread", token).await;
            if count["unread"] == expected {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the bell never showed {expected}"));
}

/// Answering a match request, by Decline or by Accept, marks the target's "Match request from
/// …" notice read, so their bell drops (BG-SOC-05, #360). The requester learns nothing of a
/// decline (SEC-REC-03).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn answering_a_request_drops_the_bell_count(db: PgPool) {
    let app = TestApp::new(db);
    let (ada, ada_token) = app.user("ada").await;
    let (cem, _) = app.user("cem").await;
    let (bob, bob_token) = app.user("bob").await;
    api::jobs::notify_from_events(&app.state);

    app.state
        .recommender
        .request_match(&ada, bob.id)
        .await
        .unwrap();
    bell_reaches(&app, &bob_token, 1).await;
    app.state.recommender.decline(&bob, ada.id).await.unwrap();
    bell_reaches(&app, &bob_token, 0).await;
    let (_, ada_count) = app
        .call("GET", "/api/notifications/unread", &ada_token)
        .await;
    assert_eq!(
        ada_count["unread"], 0,
        "a decline tells the requester nothing"
    );

    app.state
        .recommender
        .request_match(&cem, bob.id)
        .await
        .unwrap();
    bell_reaches(&app, &bob_token, 1).await;
    app.state.recommender.approve(&bob, cem.id).await.unwrap();
    bell_reaches(&app, &bob_token, 0).await;
}

#[test]
fn every_notification_frame_is_in_the_contract() {
    let doc = api::openapi::document();
    let schemas = &doc.components.as_ref().unwrap().schemas;
    for frame in [
        "NotificationFrame",
        "NotificationReadFrame",
        "NotificationDeletedFrame",
    ] {
        assert!(schemas.contains_key(frame), "{frame} is missing");
    }
}

/// #485: a notification about a user carries the `photo_version` the reader may see, by
/// profile's lobby rule; `null` without a photo or for a profile hidden from the reader.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_notification_shows_the_actors_photo_only_when_the_reader_may_see_it(db: PgPool) {
    let app = TestApp::new(db);
    let (deniz, deniz_token) = app.user("deniz").await;
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let (cem, _) = app.user("cem").await;
    let ada_photo = app.upload_photo(&ada_token).await;
    app.upload_photo(&bob_token).await;
    app.make_private(&bob_token).await;
    for requester in [&ada, &bob, &cem] {
        app.requested(requester, &deniz).await;
    }

    let (status, page) = app.call("GET", "/api/notifications", &deniz_token).await;
    assert_eq!(status, StatusCode::OK);
    let photo_of = |name: &str| {
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["actor"]["username"] == name)
            .map(|item| item["actor"]["photo_version"].clone())
            .unwrap_or_else(|| panic!("no notification from {name}: {page}"))
    };
    assert_eq!(
        photo_of("ada"),
        json!(ada_photo),
        "a public profile's photo"
    );
    assert_eq!(
        photo_of("bob"),
        Value::Null,
        "a private profile's photo is not sent"
    );
    assert_eq!(photo_of("cem"), Value::Null, "no photo");
}
