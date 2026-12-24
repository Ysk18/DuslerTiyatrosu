//! Movie Nights and Film Events over HTTP (screenings design section 12; FR-13.1–FR-13.5,
//! FR-14.1–FR-14.4; SEC-SCR-01, SEC-SCR-02). The rules themselves are tested in
//! `crates/screenings/tests/`; these tests check the routes, the bodies and the error contract.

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
use kernel::{RoomId, UserId};
use serde_json::{Value, json};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};
use tower::ServiceExt;
use uuid::Uuid;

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

    /// A verified account; returns its id and an access token.
    async fn user(&self, name: &str) -> (UserId, String) {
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
        (id, tokens.access_token)
    }

    async fn room(&self, owner: UserId, members: &[UserId]) -> RoomId {
        rooms::room(&self.state.chat, RoomKind::Private, owner, members).await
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
}

fn in_days(days: i64) -> String {
    (OffsetDateTime::now_utc() + Duration::days(days))
        .format(&Rfc3339)
        .unwrap()
}

fn assert_error(response: &(StatusCode, Value), status: StatusCode, code: &str) {
    assert_eq!(response.0, status, "{}", response.1);
    assert_eq!(response.1["error"]["code"], code, "{}", response.1);
    assert!(response.1["error"]["message"].is_string());
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_member_plans_a_night_adds_a_film_votes_and_reads_it(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;

    let (status, night) = app
        .call(
            Method::POST,
            "/api/movie-nights",
            &ada_token,
            Some(json!({
                "room": room,
                "title": "Friday",
                "starts_at": in_days(2),
                "voting_deadline": in_days(1),
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{night}");
    assert_eq!(night["state"], "voting");
    assert_eq!(night["created_by_name"], "ada");
    let id = night["id"].as_str().unwrap().to_owned();

    let joined = app
        .call(
            Method::PUT,
            &format!("/api/movie-nights/{id}/participation"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(joined.0, StatusCode::NO_CONTENT, "{}", joined.1);
    let added = app
        .call(
            Method::POST,
            &format!("/api/movie-nights/{id}/candidates"),
            &bob_token,
            Some(json!({ "film": MATRIX })),
        )
        .await;
    assert_eq!(added.0, StatusCode::NO_CONTENT, "{}", added.1);
    let voted = app
        .call(
            Method::PUT,
            &format!("/api/movie-nights/{id}/votes/{MATRIX}"),
            &bob_token,
            Some(json!({ "yes": true })),
        )
        .await;
    assert_eq!(voted.0, StatusCode::NO_CONTENT, "{}", voted.1);

    let (status, seen) = app
        .call(
            Method::GET,
            &format!("/api/movie-nights/{id}"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let matrix = seen["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["film"]["id"] == MATRIX)
        .unwrap();
    assert_eq!(matrix["source"], "added");
    assert_eq!(matrix["my_vote"], true);
    assert_eq!(seen["participant_count"], 2);

    let (status, list) = app
        .call(
            Method::GET,
            &format!("/api/rooms/{room}/movie-nights"),
            &ada_token,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        (&list["page"], &list["has_more"]),
        (&json!(1), &json!(false))
    );

    let (status, moved) = app
        .call(
            Method::PATCH,
            &format!("/api/movie-nights/{id}"),
            &ada_token,
            Some(json!({ "starts_at": in_days(3) })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["time_changed"], true);

    let left = app
        .call(
            Method::DELETE,
            &format!("/api/movie-nights/{id}/participation"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(left.0, StatusCode::NO_CONTENT, "{}", left.1);
    let (status, cancelled) = app
        .call(
            Method::POST,
            &format!("/api/movie-nights/{id}/cancel"),
            &ada_token,
            Some(json!({})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cancelled["cancelled"], "creator");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_member_creates_an_event_marks_a_ticket_and_sees_the_ticket_card(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;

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
                "ticket_url": "https://www.biletix.com/etkinlik/atlas",
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{event}");
    assert_eq!(event["going_count"], 1);
    assert_eq!(event["me"]["going"], true);
    let id = event["id"].as_str().unwrap().to_owned();

    for (method, path) in [(Method::PUT, "participation"), (Method::PUT, "ticket")] {
        let response = app
            .call(
                method,
                &format!("/api/film-events/{id}/{path}"),
                &bob_token,
                None,
            )
            .await;
        assert_eq!(response.0, StatusCode::NO_CONTENT, "{path}: {}", response.1);
    }
    let (status, cards) = app
        .call(Method::GET, "/api/film-events/tickets", &bob_token, None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cards[0]["id"], id.as_str());
    assert_eq!(cards[0]["me"]["has_ticket"], true);

    let unmarked = app
        .call(
            Method::DELETE,
            &format!("/api/film-events/{id}/ticket"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(unmarked.0, StatusCode::NO_CONTENT);
    let left = app
        .call(
            Method::DELETE,
            &format!("/api/film-events/{id}/participation"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(left.0, StatusCode::NO_CONTENT);

    let (status, changed) = app
        .call(
            Method::PATCH,
            &format!("/api/film-events/{id}"),
            &ada_token,
            Some(json!({
                "starts_at": in_days(4),
                "venue_name": "Kadıköy Sineması",
                "venue_address": "Kadıköy",
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    assert_eq!(changed["changed"], true);
    assert_eq!(changed["ticket_url"], Value::Null, "the form is sent whole");

    let (status, list) = app
        .call(
            Method::GET,
            &format!("/api/rooms/{room}/film-events"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        (&list["page"], &list["has_more"]),
        (&json!(1), &json!(false))
    );

    let (status, cancelled) = app
        .call(
            Method::POST,
            &format!("/api/film-events/{id}/cancel"),
            &ada_token,
            Some(json!({})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cancelled["cancelled"], "creator");
    let (_, event) = app
        .call(
            Method::GET,
            &format!("/api/film-events/{id}"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(event["cancelled"], "creator");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn errors_keep_the_error_contract(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (_, eve_token) = app.user("eve").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;
    let (_, night) = app
        .call(
            Method::POST,
            "/api/movie-nights",
            &ada_token,
            Some(json!({
                "room": room,
                "starts_at": in_days(2),
                "voting_deadline": in_days(1),
            })),
        )
        .await;
    let id = night["id"].as_str().unwrap().to_owned();

    // A non-member, an unknown night and an id that is not one all look the same (SEC-SCR-02).
    for uri in [
        format!("/api/movie-nights/{id}"),
        format!("/api/movie-nights/{}", Uuid::now_v7()),
        "/api/movie-nights/not-an-id".to_owned(),
        format!("/api/rooms/{room}/film-events"),
        "/api/rooms/not-an-id/movie-nights".to_owned(),
    ] {
        let token = if uri.contains("not-an-id") {
            &ada_token
        } else {
            &eve_token
        };
        let response = app.call(Method::GET, &uri, token, None).await;
        assert_error(&response, StatusCode::NOT_FOUND, "not_found");
    }

    // A room list page outside 1..=1000 is a validation error, not an empty list.
    for uri in [
        format!("/api/rooms/{room}/movie-nights?page=0"),
        format!("/api/rooms/{room}/film-events?page=1001"),
        format!("/api/rooms/{room}/movie-nights?page=first"),
    ] {
        let response = app.call(Method::GET, &uri, &ada_token, None).await;
        assert_error(&response, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    }

    // A member who is not a participant sees the night but cannot vote.
    let response = app
        .call(
            Method::PUT,
            &format!("/api/movie-nights/{id}/votes/{MATRIX}"),
            &bob_token,
            Some(json!({ "yes": true })),
        )
        .await;
    assert_error(&response, StatusCode::FORBIDDEN, "forbidden");
    let response = app
        .call(
            Method::PUT,
            &format!("/api/movie-nights/{id}/votes/not-a-film"),
            &ada_token,
            Some(json!({ "yes": true })),
        )
        .await;
    assert_error(&response, StatusCode::NOT_FOUND, "not_found");

    // Rules and malformed bodies are 422, with the same JSON shape.
    let response = app
        .call(
            Method::POST,
            "/api/movie-nights",
            &ada_token,
            Some(json!({
                "room": room,
                "starts_at": in_days(-1),
                "voting_deadline": in_days(-2),
            })),
        )
        .await;
    assert_error(&response, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let response = app
        .call(
            Method::POST,
            "/api/film-events",
            &ada_token,
            Some(json!({ "room": room, "film": MATRIX, "starts_at": "tomorrow" })),
        )
        .await;
    assert_error(&response, StatusCode::UNPROCESSABLE_ENTITY, "validation");

    // A cancelled night is a conflict.
    app.call(
        Method::POST,
        &format!("/api/movie-nights/{id}/cancel"),
        &ada_token,
        Some(json!({})),
    )
    .await;
    let response = app
        .call(
            Method::PUT,
            &format!("/api/movie-nights/{id}/participation"),
            &bob_token,
            None,
        )
        .await;
    assert_error(&response, StatusCode::CONFLICT, "conflict");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_creator_picks_the_film_of_a_night_without_a_yes_vote(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;
    let (status, night) = app
        .call(
            Method::POST,
            "/api/movie-nights",
            &ada_token,
            Some(json!({
                "room": room,
                "starts_at": in_days(2),
                "voting_deadline": in_days(1),
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{night}");
    let id = night["id"].as_str().unwrap().to_owned();
    let added = app
        .call(
            Method::POST,
            &format!("/api/movie-nights/{id}/candidates"),
            &ada_token,
            Some(json!({ "film": MATRIX })),
        )
        .await;
    assert_eq!(added.0, StatusCode::NO_CONTENT, "{}", added.1);
    let pick = format!("/api/movie-nights/{id}/pick");

    let early = app
        .call(
            Method::POST,
            &pick,
            &ada_token,
            Some(json!({ "film": MATRIX })),
        )
        .await;
    assert_error(&early, StatusCode::CONFLICT, "conflict");

    // The deadline passes without a "yes" vote.
    let deadline = OffsetDateTime::now_utc() + Duration::days(1) + Duration::minutes(1);
    app.state.screenings.run_due(deadline).await.unwrap();

    let not_creator = app
        .call(
            Method::POST,
            &pick,
            &bob_token,
            Some(json!({ "film": MATRIX })),
        )
        .await;
    assert_error(&not_creator, StatusCode::FORBIDDEN, "forbidden");
    let picked = app
        .call(
            Method::POST,
            &pick,
            &ada_token,
            Some(json!({ "film": MATRIX })),
        )
        .await;
    assert_eq!(picked.0, StatusCode::NO_CONTENT, "{}", picked.1);

    let (_, seen) = app
        .call(
            Method::GET,
            &format!("/api/movie-nights/{id}"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(seen["state"], "scheduled");
    assert_eq!(seen["winner"]["id"], MATRIX);
}

// BG-SCR-06: the cancel body carries the creator's note (W-NIGHT-01, M-NIGHT-08)

impl TestApp {
    /// A night `creator` plans in `room`; returns its id.
    async fn night(&self, creator_token: &str, room: RoomId) -> String {
        let (status, night) = self
            .call(
                Method::POST,
                "/api/movie-nights",
                creator_token,
                Some(json!({
                    "room": room,
                    "starts_at": in_days(2),
                    "voting_deadline": in_days(1),
                })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{night}");
        night["id"].as_str().unwrap().to_owned()
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn cancel_with_a_note(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, _) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;
    let id = app.night(&bob_token, room).await;

    let (status, cancelled) = app
        .call(
            Method::POST,
            &format!("/api/movie-nights/{id}/cancel"),
            &bob_token,
            Some(json!({ "note": "Half of us are sick, next week!" })),
        )
        .await;

    assert_eq!(status, StatusCode::OK, "{cancelled}");
    assert_eq!(cancelled["cancelled"], "creator");
    assert_eq!(cancelled["cancelled_by_name"], "bob");
    assert_eq!(cancelled["cancelled_by"]["username"], "bob");
    assert_eq!(cancelled["cancel_note"], "Half of us are sick, next week!");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_room_moderators_cancel_note_is_422(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;
    let id = app.night(&bob_token, room).await;

    // Ada owns the room but did not plan the night.
    let refused = app
        .call(
            Method::POST,
            &format!("/api/movie-nights/{id}/cancel"),
            &ada_token,
            Some(json!({ "note": "Not tonight" })),
        )
        .await;

    assert_error(&refused, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let (_, night) = app
        .call(
            Method::GET,
            &format!("/api/movie-nights/{id}"),
            &ada_token,
            None,
        )
        .await;
    assert_eq!(night["state"], "voting");
}

// BG-SCR-01, BG-SCR-02: my nights and events across my rooms (W-HOME-01, M-HOME-01, UI-010)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn my_nights_route_answers_a_page(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, _) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;
    let id = app.night(&bob_token, room).await;

    let (status, page) = app
        .call(Method::GET, "/api/movie-nights/mine", &bob_token, None)
        .await;

    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["page"], 1);
    assert_eq!(page["has_more"], false);
    assert_eq!(page["items"].as_array().map(Vec::len), Some(1), "{page}");
    assert_eq!(page["items"][0]["id"], id.as_str());
    assert_eq!(page["items"][0]["me"]["participant"], true);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn my_nights_refuses_page_0(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;

    for uri in [
        "/api/movie-nights/mine?page=0",
        "/api/film-events/mine?page=0",
    ] {
        let refused = app.call(Method::GET, uri, &token, None).await;
        assert_error(&refused, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn my_events_route_answers_a_page(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;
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
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{event}");

    let (status, page) = app
        .call(
            Method::GET,
            "/api/film-events/mine?page=1",
            &ada_token,
            None,
        )
        .await;
    let (_, not_going) = app
        .call(Method::GET, "/api/film-events/mine", &bob_token, None)
        .await;

    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(
        (page["page"].clone(), page["has_more"].clone()),
        (json!(1), json!(false))
    );
    assert_eq!(page["items"].as_array().map(Vec::len), Some(1), "{page}");
    assert_eq!(page["items"][0]["id"], event["id"]);
    assert_eq!(not_going["items"], json!([]), "Bob is not going");
}

impl TestApp {
    /// `token`'s user uploads a profile photo (FR-07.4); returns its version.
    async fn upload_photo(&self, token: &str) -> String {
        let request = Request::builder()
            .method(Method::PUT)
            .uri("/api/profiles/me/photo")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .body(Body::from(profile::photo_samples::png(300, 300, "photo")))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let saved: Value = serde_json::from_slice(&bytes).unwrap();
        saved["photo_version"].as_str().unwrap().to_owned()
    }

    async fn make_profile_private(&self, token: &str) {
        let (status, body) = self
            .call(
                Method::PATCH,
                "/api/users/me/privacy",
                token,
                Some(json!({"profile": "private"})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
}

/// The `photo_version` of each user in `people`, by username.
fn photos_of(people: &Value) -> Vec<(String, Value)> {
    people
        .as_array()
        .unwrap()
        .iter()
        .map(|user| {
            (
                user["username"].as_str().unwrap().to_owned(),
                user["photo_version"].clone(),
            )
        })
        .collect()
}

/// #483: a Movie Night names its creator and participants with the profile photo the viewer may
/// see (profile's lobby rule); a profile hidden from the viewer sends no photo version.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_night_shows_the_photos_the_viewer_may_see(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;
    let ada_photo = app.upload_photo(&ada_token).await;
    let bob_photo = app.upload_photo(&bob_token).await;
    let (status, night) = app
        .call(
            Method::POST,
            "/api/movie-nights",
            &ada_token,
            Some(json!({
                "room": room,
                "title": "Friday",
                "starts_at": in_days(2),
                "voting_deadline": in_days(1),
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{night}");
    let id = night["id"].as_str().unwrap().to_owned();
    let joined = app
        .call(
            Method::PUT,
            &format!("/api/movie-nights/{id}/participation"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(joined.0, StatusCode::NO_CONTENT, "{}", joined.1);
    let uri = format!("/api/movie-nights/{id}");

    let (status, seen) = app.call(Method::GET, &uri, &ada_token, None).await;
    assert_eq!(status, StatusCode::OK, "{seen}");
    let mut photos = photos_of(&seen["participants"]);
    photos.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        photos,
        vec![
            ("ada".to_owned(), json!(ada_photo)),
            ("bob".to_owned(), json!(bob_photo)),
        ]
    );
    let (_, seen) = app.call(Method::GET, &uri, &bob_token, None).await;
    assert_eq!(seen["created_by"]["photo_version"], json!(ada_photo));

    app.make_profile_private(&bob_token).await;
    let (_, seen) = app.call(Method::GET, &uri, &ada_token, None).await;
    let photos = photos_of(&seen["participants"]);
    assert!(
        photos.contains(&("bob".to_owned(), Value::Null)),
        "a private profile's photo is not sent: {photos:?}"
    );
    assert!(photos.contains(&("ada".to_owned(), json!(ada_photo))));

    // The creator stays named after a block (SR-45), but without the photo.
    let (status, body) = app
        .call(
            Method::PUT,
            &format!("/api/users/me/blocks/{}", ada.0),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (status, seen) = app.call(Method::GET, &uri, &bob_token, None).await;
    assert_eq!(status, StatusCode::OK, "{seen}");
    assert_eq!(seen["created_by"]["username"], json!("ada"));
    assert_eq!(
        seen["created_by"]["photo_version"],
        Value::Null,
        "a blocked creator's photo is not sent"
    );
}

/// #483: the same for the people going to a Film Event.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_event_shows_the_photos_the_viewer_may_see(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (bob, bob_token) = app.user("bob").await;
    let room = app.room(ada, &[bob]).await;
    let ada_photo = app.upload_photo(&ada_token).await;
    let bob_photo = app.upload_photo(&bob_token).await;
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
                "ticket_url": "https://www.biletix.com/etkinlik/atlas",
            })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{event}");
    let id = event["id"].as_str().unwrap().to_owned();
    let going = app
        .call(
            Method::PUT,
            &format!("/api/film-events/{id}/participation"),
            &bob_token,
            None,
        )
        .await;
    assert_eq!(going.0, StatusCode::NO_CONTENT, "{}", going.1);
    let uri = format!("/api/film-events/{id}");

    let (status, seen) = app.call(Method::GET, &uri, &ada_token, None).await;
    assert_eq!(status, StatusCode::OK, "{seen}");
    let mut photos = photos_of(&seen["going"]);
    photos.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        photos,
        vec![
            ("ada".to_owned(), json!(ada_photo)),
            ("bob".to_owned(), json!(bob_photo)),
        ]
    );

    app.make_profile_private(&bob_token).await;
    let (_, seen) = app.call(Method::GET, &uri, &ada_token, None).await;
    assert!(
        photos_of(&seen["going"]).contains(&("bob".to_owned(), Value::Null)),
        "a private profile's photo is not sent: {seen}"
    );
}
