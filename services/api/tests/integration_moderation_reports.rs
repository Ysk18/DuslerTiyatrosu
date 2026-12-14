//! F2: profile content reaches moderation (WBS-17.3; plan `docs/testing/integration-tests.md`).
//! Reviews, lists and profile texts written over HTTP are reported over HTTP and reach the staff
//! queue with their text; content the reporter cannot see cannot be reported; texts the filter
//! refuses are never stored; texts the filter flags are stored, shown and queued without a report.

mod common;

use axum::http::StatusCode;
use common::{TestApp, User, expect, expect_error};
use kernel::Role;
use moderation::{Filter, WordAction};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const DUNE: i64 = 438_631;

async fn app(db: PgPool) -> TestApp {
    let app = TestApp::new(db);
    app.films(&[(DUNE, "Dune")]).await;
    app
}

async fn report(
    app: &TestApp,
    reporter: &User,
    kind: &str,
    id: &str,
    reason: &str,
) -> (StatusCode, Value) {
    app.post(
        "/api/reports",
        reporter.bearer(),
        json!({"target": {"kind": kind, "id": id}, "reason": reason}),
    )
    .await
}

/// The open queue items of `kind`, as a moderator reads them.
async fn queue(app: &TestApp, moderator: &User, kind: &str) -> Vec<Value> {
    let page = app
        .get(
            &format!("/api/moderation/queue?kind={kind}"),
            moderator.bearer(),
        )
        .await;
    expect(&page, StatusCode::OK);
    page.1["items"].as_array().unwrap().clone()
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn reviews_lists_and_profiles_reported_over_http_reach_the_queue_with_their_text(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;

    let review = app
        .review(&ada, DUNE, "The sandworm scene ends it all.")
        .await;
    let list = app.list(&ada, "Desert films", &[DUNE]).await;
    let about = app
        .put(
            "/api/profiles/me/about",
            ada.bearer(),
            Some(json!({"display_name": "Ada L.", "bio": "Sci-fi only."})),
        )
        .await;
    expect(&about, StatusCode::OK);

    for (kind, id, reason) in [
        ("review", review.as_str(), "spoiler"),
        ("list", list.as_str(), "spam"),
        ("user", &ada.id.to_string(), "harassment"),
    ] {
        let answer = report(&app, &bob, kind, id, reason).await;
        expect(&answer, StatusCode::NO_CONTENT);
    }

    let reviews = queue(&app, &deniz, "review").await;
    assert_eq!(reviews.len(), 1, "{reviews:?}");
    assert_eq!(
        reviews[0]["target"],
        json!({"kind": "review", "id": review})
    );
    assert_eq!(reviews[0]["text"], "The sandworm scene ends it all.");
    assert_eq!(reviews[0]["author_id"], ada.id.to_string());
    assert_eq!(reviews[0]["author_name"], "ada");
    assert_eq!(reviews[0]["report_reasons"], json!(["spoiler"]));

    let lists = queue(&app, &deniz, "list").await;
    assert_eq!(lists.len(), 1, "{lists:?}");
    assert!(
        lists[0]["text"].as_str().unwrap().contains("Desert films"),
        "{lists:?}"
    );

    let users = queue(&app, &deniz, "user").await;
    assert_eq!(users.len(), 1, "{users:?}");
    let text = users[0]["text"].as_str().unwrap();
    assert!(
        text.contains("Ada L.") && text.contains("Sci-fi only."),
        "{text}"
    );

    // The reporter, an ordinary user, cannot read the queue.
    let refused = app.get("/api/moderation/queue", bob.bearer()).await;
    assert_eq!(refused.0, StatusCode::FORBIDDEN, "{}", refused.1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn content_the_reporter_cannot_see_is_not_found_and_reaches_no_queue(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;
    let review = app.review(&ada, DUNE, "Quiet and huge.").await;
    let list = app.list(&ada, "Desert films", &[DUNE]).await;

    // Ids that do not exist.
    let unknown = Uuid::now_v7().to_string();
    for kind in ["review", "list", "user"] {
        let answer = report(&app, &bob, kind, &unknown, "spam").await;
        expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }

    // A private review.
    let private = app
        .patch(
            "/api/users/me/privacy",
            ada.bearer(),
            json!({"reviews": "private"}),
        )
        .await;
    expect(&private, StatusCode::OK);
    let answer = report(&app, &bob, "review", &review, "spoiler").await;
    expect_error(&answer, StatusCode::NOT_FOUND, "not_found");

    // Everything of a user who blocked the reporter.
    app.block(&ada, &bob).await;
    for (kind, id) in [("list", list.as_str()), ("user", &ada.id.to_string())] {
        let answer = report(&app, &bob, kind, id, "spam").await;
        expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }

    for kind in ["review", "list", "user"] {
        assert!(queue(&app, &deniz, kind).await.is_empty(), "{kind}");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn texts_the_filter_refuses_are_422_and_store_nothing(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    // The moderation filter refuses links that are not https (FR-15.1).
    let refused = "join http://site.example";

    let entry = app.log_film(&ada, DUNE, None).await;
    let review = app
        .put(
            &format!("/api/diary/{entry}/review"),
            ada.bearer(),
            Some(json!({"text": refused})),
        )
        .await;
    expect_error(&review, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let list = app
        .post("/api/lists", ada.bearer(), json!({"title": refused}))
        .await;
    expect_error(&list, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let about = app
        .put(
            "/api/profiles/me/about",
            ada.bearer(),
            Some(json!({"display_name": "Ada", "bio": refused})),
        )
        .await;
    expect_error(&about, StatusCode::UNPROCESSABLE_ENTITY, "validation");

    assert!(app.reviewers(DUNE, bob.bearer()).await.is_empty());
    let lists = app.get("/api/profiles/ada/lists", bob.bearer()).await;
    expect(&lists, StatusCode::OK);
    assert_eq!(lists.1["lists"], json!([]), "{}", lists.1);
    let lobby = app.get("/api/profiles/ada", bob.bearer()).await;
    expect(&lobby, StatusCode::OK);
    assert_eq!(lobby.1["bio"], Value::Null, "{}", lobby.1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn texts_the_filter_flags_are_stored_shown_and_queued_without_a_report(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;
    // Setup: the app has no word list yet (FR-15.2), so the test gives the filter one word that
    // it flags, not blocks (FR-15.5).
    app.state.moderation.set_filter(Filter::new(
        [("supheli", WordAction::Flag)],
        Vec::<&str>::new(),
    ));
    let text = "A supheli ending.";

    let entry = app.log_film(&ada, DUNE, Some(4.0)).await;
    let review = app
        .put(
            &format!("/api/diary/{entry}/review"),
            ada.bearer(),
            Some(json!({"text": text, "spoiler": false})),
        )
        .await;
    expect(&review, StatusCode::NO_CONTENT);

    // Stored and visible on the film page, to others too.
    let film = app
        .get(&format!("/api/films/{DUNE}/reviews"), bob.bearer())
        .await;
    expect(&film, StatusCode::OK);
    assert_eq!(film.1["reviews"][0]["username"], "ada", "{}", film.1);
    assert_eq!(film.1["reviews"][0]["text"], text, "{}", film.1);

    // In the queue as a filter flag, with no report behind it.
    let reviews = queue(&app, &deniz, "review").await;
    assert_eq!(reviews.len(), 1, "{reviews:?}");
    assert_eq!(reviews[0]["target"]["id"], film.1["reviews"][0]["id"]);
    assert_eq!(reviews[0]["text"], text, "{reviews:?}");
    assert_eq!(reviews[0]["filter_reasons"], json!(["flagged_word"]));
    assert_eq!(reviews[0]["report_reasons"], json!([]));
    assert_eq!(reviews[0]["report_count"], 0);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_reporters_hear_that_their_report_was_reviewed(db: PgPool) {
    // Moderation publishes `ReportsReviewed`, `jobs::notify_from_events` hands it to
    // notification (FR-15.8, FR-12.1; moderation decisions design, section 5).
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let cem = app.user("cem").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;
    api::jobs::notify_from_events(&app.state);
    let review = app.review(&ada, DUNE, "Buy cheap tickets here!").await;
    for reporter in [&bob, &cem] {
        let answer = report(&app, reporter, "review", &review, "spam").await;
        expect(&answer, StatusCode::NO_CONTENT);
    }
    let item = queue(&app, &deniz, "review").await[0]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    let decided = app
        .post(
            &format!("/api/moderation/queue/{item}/decision"),
            deniz.bearer(),
            json!({"action": "dismiss"}),
        )
        .await;
    expect(&decided, StatusCode::OK);

    for reporter in [&bob, &cem] {
        let list = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            loop {
                let list = app.get("/api/notifications", reporter.bearer()).await;
                if list.1["items"]
                    .as_array()
                    .is_some_and(|items| !items.is_empty())
                {
                    return list.1;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("the notice arrives in time");
        let notice = &list["items"][0];
        assert_eq!(notice["kind"], "report_reviewed", "{list}");
        assert_eq!(notice["target_kind"], "report", "{list}");
        assert_eq!(notice["target_id"], item.as_str(), "{list}");
        assert_eq!(notice["actor"], Value::Null, "{list}");
    }
    // The author and the moderator hear nothing of it.
    for other in [&ada, &deniz] {
        let unread = app.get("/api/notifications/unread", other.bearer()).await;
        assert_eq!(unread.1["unread"], 0, "{}", unread.1);
    }
}
