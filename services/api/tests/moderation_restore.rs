//! SR-19 (#272), real wiring: a staff member's report follows the browsing rules, and an Admin
//! undoes a removal (`POST /api/moderation/decisions/{id}/restore`), so a removal is never the
//! last word of one Moderator.

mod common;

use axum::http::StatusCode;
use common::{TestApp, User, expect, expect_error};
use kernel::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

const DUNE: i64 = 438_631;

async fn app(db: PgPool) -> TestApp {
    let app = TestApp::new(db);
    app.films(&[(DUNE, "Dune")]).await;
    app
}

async fn report(app: &TestApp, reporter: &User, kind: &str, id: &str) -> (StatusCode, Value) {
    app.post(
        "/api/reports",
        reporter.bearer(),
        json!({"target": {"kind": kind, "id": id}, "reason": "harassment"}),
    )
    .await
}

/// The open item of `kind`, as `staff` reads the queue.
async fn item(app: &TestApp, staff: &User, kind: &str) -> String {
    let page = app
        .get(
            &format!("/api/moderation/queue?kind={kind}"),
            staff.bearer(),
        )
        .await;
    expect(&page, StatusCode::OK);
    page.1["items"][0]["id"].as_str().unwrap().to_owned()
}

async fn remove(app: &TestApp, staff: &User, item: &str) -> String {
    let decision = app
        .post(
            &format!("/api/moderation/queue/{item}/decision"),
            staff.bearer(),
            json!({"action": "remove", "reason": "harassment"}),
        )
        .await;
    expect(&decision, StatusCode::OK);
    decision.1["id"].as_str().unwrap().to_owned()
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_staff_members_report_follows_the_browsing_rules(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let cem = app.user("cem").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;

    // Ada blocks Deniz; Cem makes the profile private. In the tools staff see both, but a report
    // is a user's act: Deniz cannot file one about what Deniz could not see browsing.
    app.block(&ada, &deniz).await;
    let private = app
        .patch(
            "/api/users/me/privacy",
            cem.bearer(),
            json!({"profile": "private"}),
        )
        .await;
    expect(&private, StatusCode::OK);
    for user in [&ada, &cem] {
        let answer = report(&app, &deniz, "user", &user.id.to_string()).await;
        expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }

    let bob = app.user("bob").await;
    let answer = report(&app, &deniz, "user", &bob.id.to_string()).await;
    expect(&answer, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_admin_restores_a_removed_review_and_profile(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;
    let ilker = app.user_with_role("ilker", Role::Admin).await;
    let review = app
        .review(&ada, DUNE, "The sandworm scene ends it all.")
        .await;
    let about = app
        .put(
            "/api/profiles/me/about",
            ada.bearer(),
            Some(json!({"display_name": "Ada L.", "bio": "Sci-fi only."})),
        )
        .await;
    expect(&about, StatusCode::OK);
    let photo = app
        .put_bytes(
            "/api/profiles/me/photo",
            ada.bearer(),
            profile::photo_samples::png(64, 64, "ada"),
        )
        .await;
    assert!(photo.is_success(), "{photo}");

    let answer = report(&app, &bob, "review", &review).await;
    expect(&answer, StatusCode::NO_CONTENT);
    let review_item = item(&app, &deniz, "review").await;
    let review_removal = remove(&app, &deniz, &review_item).await;
    let answer = report(&app, &bob, "user", &ada.id.to_string()).await;
    expect(&answer, StatusCode::NO_CONTENT);
    let user_item = item(&app, &deniz, "user").await;
    let user_removal = remove(&app, &deniz, &user_item).await;

    assert!(app.reviewers(DUNE, bob.bearer()).await.is_empty());
    let lobby = app.get("/api/profiles/ada", bob.bearer()).await;
    assert_eq!(lobby.1["display_name"], Value::Null, "{}", lobby.1);
    assert_eq!(lobby.1["photo_version"], Value::Null, "{}", lobby.1);

    // A Moderator cannot undo it; an Admin can, once.
    for removal in [&review_removal, &user_removal] {
        let uri = format!("/api/moderation/decisions/{removal}/restore");
        let refused = app.post(&uri, deniz.bearer(), json!({})).await;
        expect_error(&refused, StatusCode::FORBIDDEN, "forbidden");
        let restored = app.post(&uri, ilker.bearer(), json!({})).await;
        expect(&restored, StatusCode::OK);
        assert_eq!(restored.1["restored_by_name"], "ilker", "{}", restored.1);
        let again = app.post(&uri, ilker.bearer(), json!({})).await;
        expect_error(&again, StatusCode::CONFLICT, "conflict");
    }

    assert_eq!(app.reviewers(DUNE, bob.bearer()).await, vec!["ada"]);
    let lobby = app.get("/api/profiles/ada", bob.bearer()).await;
    assert_eq!(lobby.1["display_name"], "Ada L.", "{}", lobby.1);
    assert_eq!(lobby.1["bio"], "Sci-fi only.", "{}", lobby.1);
    assert!(lobby.1["photo_version"].is_string(), "{}", lobby.1);
}
