//! Spoiler marks across areas (FR-11.17, FR-15.12, moderation contract K6): a room moderator
//! marks over HTTP, every reader gets the spoiler tag, the author is notified, and the third
//! counted mark puts the author in the staff queue with the marked messages.

mod common;

use std::time::Duration;

use axum::http::StatusCode;
use common::{TestApp, User, expect, expect_error};
use kernel::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

/// A private room of `owner` that `members` join with invite codes; returns its id.
async fn room(app: &TestApp, owner: &User, members: &[&User]) -> String {
    let room = app
        .post(
            "/api/rooms",
            owner.bearer(),
            json!({"kind": "private", "name": "Friday Club"}),
        )
        .await;
    expect(&room, StatusCode::CREATED);
    let id = room.1["id"].as_str().unwrap().to_owned();
    for member in members {
        let invite = app
            .post(
                &format!("/api/rooms/{id}/invites"),
                owner.bearer(),
                json!({}),
            )
            .await;
        expect(&invite, StatusCode::CREATED);
        let joined = app
            .post(
                "/api/invites/join",
                member.bearer(),
                json!({"code": invite.1["code"]}),
            )
            .await;
        expect(&joined, StatusCode::OK);
    }
    id
}

/// Moves the mark on `message` `days` days back. The marks of one room count once a day
/// (SR-43), so a test that needs three counted marks in one room spreads them over days.
async fn age_mark(app: &TestApp, message: &str, days: i32) {
    sqlx::query(
        "UPDATE chat.spoiler_marks SET marked_at = marked_at - make_interval(days => $2)
          WHERE message_id = $1::uuid",
    )
    .bind(message)
    .bind(days)
    .execute(&app.db)
    .await
    .unwrap();
}

async fn appoint(app: &TestApp, owner: &User, room: &str, user: &User) {
    let answer = app
        .put(
            &format!("/api/rooms/{room}/members/{}/role", user.id),
            owner.bearer(),
            Some(json!({"role": "moderator"})),
        )
        .await;
    assert!(answer.0.is_success(), "{:?}", answer);
}

async fn say(app: &TestApp, author: &User, room: &str, text: &str) -> String {
    let sent = app
        .post(
            &format!("/api/rooms/{room}/messages"),
            author.bearer(),
            json!({"text": text}),
        )
        .await;
    expect(&sent, StatusCode::CREATED);
    sent.1["id"].as_str().unwrap().to_owned()
}

fn mark_uri(room: &str, message: &str) -> String {
    format!("/api/rooms/{room}/messages/{message}/spoiler-mark")
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_marked_message_is_hidden_for_every_reader_and_its_author_is_told(db: PgPool) {
    let app = TestApp::new(db);
    let (owner, member, author) = (
        app.user("owner").await,
        app.user("member").await,
        app.user("author").await,
    );
    api::jobs::notify_from_events(&app.state);
    let room = room(&app, &owner, &[&member, &author]).await;
    let message = say(&app, &author, &room, "The top keeps spinning.").await;

    expect_error(
        &app.put(&mark_uri(&room, &message), member.bearer(), None)
            .await,
        StatusCode::FORBIDDEN,
        "forbidden",
    );
    expect(
        &app.put(&mark_uri(&room, &message), owner.bearer(), None)
            .await,
        StatusCode::NO_CONTENT,
    );

    for reader in [&owner, &member, &author] {
        let history = app
            .get(&format!("/api/rooms/{room}/messages"), reader.bearer())
            .await;
        expect(&history, StatusCode::OK);
        let item = &history.1[0];
        assert_eq!(item["spoiler"], json!({"film": null}), "{item}");
        assert_eq!(item["spoiler_marked"], true, "{item}");
        assert_eq!(item["body"], "The top keeps spinning.", "{item}");
    }
    // The author cannot take the mark off.
    expect_error(
        &app.delete(&mark_uri(&room, &message), author.bearer())
            .await,
        StatusCode::FORBIDDEN,
        "forbidden",
    );

    let list = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let list = app.get("/api/notifications", author.bearer()).await;
            if list.1["items"]
                .as_array()
                .is_some_and(|items| !items.is_empty())
            {
                return list.1;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the notice arrives in time");
    let notice = &list["items"][0];
    assert_eq!(notice["kind"], "spoiler_marked", "{list}");
    assert_eq!(notice["target_kind"], "room", "{list}");
    assert_eq!(notice["target_id"], room.as_str(), "{list}");
    assert_eq!(
        notice["actor"],
        Value::Null,
        "the marker is not named: {list}"
    );
    assert_eq!(list["items"].as_array().unwrap().len(), 1);

    expect(
        &app.delete(&mark_uri(&room, &message), owner.bearer()).await,
        StatusCode::NO_CONTENT,
    );
    let history = app
        .get(&format!("/api/rooms/{room}/messages"), member.bearer())
        .await;
    assert_eq!(history.1[0].get("spoiler"), None, "{}", history.1);
    assert_eq!(history.1[0].get("spoiler_marked"), None, "{}", history.1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_third_counted_mark_reaches_the_staff_queue_with_the_marks(db: PgPool) {
    let app = TestApp::new(db);
    let (owner, ece, can, author) = (
        app.user("owner").await,
        app.user("ece").await,
        app.user("can").await,
        app.user("author").await,
    );
    let staff = app.user_with_role("staff", Role::Moderator).await;
    let room = room(&app, &owner, &[&ece, &can, &author]).await;
    appoint(&app, &owner, &room, &ece).await;
    appoint(&app, &owner, &room, &can).await;

    let mut messages = Vec::new();
    for (text, by, days) in [("one", &owner, 2), ("two", &ece, 1), ("three", &can, 0)] {
        let message = say(&app, &author, &room, text).await;
        expect(
            &app.put(&mark_uri(&room, &message), by.bearer(), None).await,
            StatusCode::NO_CONTENT,
        );
        age_mark(&app, &message, days).await;
        messages.push(message);
    }
    // The author deletes the first one: the queue still shows it.
    let deleted = app
        .delete(
            &format!("/api/rooms/{room}/messages/{}", messages[0]),
            author.bearer(),
        )
        .await;
    expect(&deleted, StatusCode::NO_CONTENT);

    let page = app
        .get("/api/moderation/queue?kind=user", staff.bearer())
        .await;
    expect(&page, StatusCode::OK);
    let items = page.1["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{}", page.1);
    assert_eq!(items[0]["target"]["id"], author.id.to_string());
    assert_eq!(items[0]["spoiler_mark_count"], 3);
    let id = items[0]["id"].as_str().unwrap();

    let detail = app
        .get(&format!("/api/moderation/queue/{id}"), staff.bearer())
        .await;
    expect(&detail, StatusCode::OK);
    let marks = detail.1["spoiler_marks"].as_array().unwrap();
    let shown: Vec<(&str, &str, &str)> = marks
        .iter()
        .map(|mark| {
            (
                mark["text"].as_str().unwrap(),
                mark["marked_by_name"].as_str().unwrap(),
                mark["room_name"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        vec![
            ("one", "owner", "Friday Club"),
            ("two", "ece", "Friday Club"),
            ("three", "can", "Friday Club"),
        ]
    );
    assert!(marks.iter().all(|mark| mark["marked_at"].is_string()));
}

#[test]
fn the_spoiler_mark_route_and_frame_are_in_the_contract() {
    let doc = api::openapi::document();
    assert!(
        doc.paths
            .paths
            .contains_key("/api/rooms/{room}/messages/{message}/spoiler-mark")
    );
    let schemas = &doc.components.as_ref().unwrap().schemas;
    assert!(schemas.contains_key("SpoilerMarkFrame"));
    assert!(schemas.contains_key("QueueSpoilerMark"));
}
