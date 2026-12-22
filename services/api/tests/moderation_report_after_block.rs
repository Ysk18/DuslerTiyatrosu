//! SR-20 (#273), real wiring: reporting a user does not depend on what the reported user
//! controls. Someone who has met them (a private conversation, a shared room, a match or a match
//! request) may report them after a block, either way, or while their profile is private; staff
//! get the username, never the hidden profile. Someone who was never shown them still gets
//! `404`, so ids cannot be probed.

mod common;

use axum::http::StatusCode;
use chat::{RoomKind, testing as rooms};
use common::{TestApp, User, expect, expect_error};
use kernel::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn report(app: &TestApp, reporter: &User, target: &User) -> (StatusCode, Value) {
    app.post(
        "/api/reports",
        reporter.bearer(),
        json!({"target": {"kind": "user", "id": target.id.to_string()}, "reason": "harassment"}),
    )
    .await
}

async fn private_profile(app: &TestApp, user: &User) {
    let changed = app
        .patch(
            "/api/users/me/privacy",
            user.bearer(),
            json!({"profile": "private"}),
        )
        .await;
    expect(&changed, StatusCode::OK);
}

async fn set_bio(app: &TestApp, user: &User, bio: &str) {
    let about = app
        .put(
            "/api/profiles/me/about",
            user.bearer(),
            Some(json!({"display_name": "Hidden Name", "bio": bio})),
        )
        .await;
    expect(&about, StatusCode::OK);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_harasser_who_blocks_the_victim_can_still_be_reported(db: PgPool) {
    let app = TestApp::new(db);
    let harry = app.user("harry").await;
    let vera = app.user("vera").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;
    set_bio(&app, &harry, "secret bio").await;
    rooms::conversation(&app.state.chat, harry.id, vera.id).await;
    app.block(&harry, &vera).await;

    let answer = report(&app, &vera, &harry).await;
    expect(&answer, StatusCode::NO_CONTENT);

    let page = app
        .get("/api/moderation/queue?kind=user", deniz.bearer())
        .await;
    expect(&page, StatusCode::OK);
    let item = &page.1["items"][0];
    assert_eq!(item["author_id"], harry.id.to_string(), "{}", page.1);
    let text = item["text"].as_str().unwrap();
    assert!(text.contains("@harry"), "{text}");
    assert!(
        !text.contains("secret bio") && !text.contains("Hidden Name"),
        "{text}"
    );
    let mine = app.get("/api/reports/mine", vera.bearer()).await;
    let shown = mine.1.to_string();
    assert!(!shown.contains("secret bio"), "{shown}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_victim_who_blocked_first_can_still_report(db: PgPool) {
    let app = TestApp::new(db);
    let harry = app.user("harry").await;
    let vera = app.user("vera").await;
    rooms::conversation(&app.state.chat, harry.id, vera.id).await;
    app.block(&vera, &harry).await;

    let answer = report(&app, &vera, &harry).await;
    expect(&answer, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_profile_is_reported_by_a_room_member_or_a_match(db: PgPool) {
    let app = TestApp::new(db.clone());
    let harry = app.user("harry").await;
    let vera = app.user("vera").await;
    let mona = app.user("mona").await;
    private_profile(&app, &harry).await;
    rooms::room(&app.state.chat, RoomKind::Public, harry.id, &[vera.id]).await;
    let (low, high) = if harry.id.0 < mona.id.0 {
        (harry.id.0, mona.id.0)
    } else {
        (mona.id.0, harry.id.0)
    };
    sqlx::query("INSERT INTO recommender.matches (user_a, user_b) VALUES ($1, $2)")
        .bind(low)
        .bind(high)
        .execute(&db)
        .await
        .unwrap();

    for reporter in [&vera, &mona] {
        let answer = report(&app, reporter, &harry).await;
        expect(&answer, StatusCode::NO_CONTENT);
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_user_never_shown_stays_not_found(db: PgPool) {
    let app = TestApp::new(db);
    let harry = app.user("harry").await;
    let blocker = app.user("blocker").await;
    let stranger = app.user("stranger").await;
    private_profile(&app, &harry).await;
    app.block(&blocker, &stranger).await;

    for target in [&harry, &blocker] {
        let answer = report(&app, &stranger, target).await;
        expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }
}
