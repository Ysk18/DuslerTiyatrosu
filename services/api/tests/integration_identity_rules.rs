//! Identity rules that the other areas must keep, beyond the F3–F5 tests of
//! `integration_account_deletion.rs` and `integration_block_privacy.rs` (WBS-17.3; plan
//! `docs/testing/integration-tests.md`; identity auth spec §6.1, §11.2, §25; `AccessPolicy`).
//!
//! - F4: staff browse the site like anyone and see hidden content only in the moderation tools
//!   (FR-02.4); a `private` profile level hides every section, the film-page reviews included
//!   (the stricter level applies); the diary and reviews sections hide each other's parts; an
//!   unverified account has no cinema; a block follows the account, not its username.
//! - F5: a suspended user's writes are refused and store nothing; once the suspension ends, the
//!   same token works again and the cinema, review and rating come back.
//! - F3: a refused deletion (wrong password, an Admin) keeps every area's data.

mod common;

use axum::http::{Method, StatusCode};
use common::{PASSWORD, TestApp, User, expect, expect_error};
use identity::{AccountType, ApplicationForm};
use kernel::{Actor, Role, SessionId, UserId};
use serde_json::{Value, json};
use sqlx::PgPool;

const DUNE: i64 = 438_631;
const ARRIVAL: i64 = 329_865;

async fn app(db: PgPool) -> TestApp {
    let app = TestApp::new(db);
    app.films(&[(DUNE, "Dune"), (ARRIVAL, "Arrival")]).await;
    app
}

/// A cinema with something in every section: a reviewed diary entry of Dune, Arrival on the
/// watchlist, a photo and a list. Returns `(review id, list id)`.
async fn fill_cinema(app: &TestApp, user: &User) -> (String, String) {
    let review = app
        .review(user, DUNE, &format!("{} liked it.", user.name))
        .await;
    let added = app
        .put(&format!("/api/watchlist/{ARRIVAL}"), user.bearer(), None)
        .await;
    expect(&added, StatusCode::NO_CONTENT);
    let photo = app
        .put_bytes(
            "/api/profiles/me/photo",
            user.bearer(),
            profile::photo_samples::png(64, 64, &user.name),
        )
        .await;
    assert!(photo.is_success(), "{photo}");
    let list = app.list(user, "Favourites", &[DUNE]).await;
    (review, list)
}

/// Every route that shows the cinema named `name`.
fn cinema_routes(name: &str, list: &str) -> Vec<String> {
    vec![
        format!("/api/profiles/{name}"),
        format!("/api/profiles/{name}/diary"),
        format!("/api/profiles/{name}/watchlist"),
        format!("/api/profiles/{name}/shelves"),
        format!("/api/profiles/{name}/lists"),
        format!("/api/profiles/{name}/stats?year=2026"),
        format!("/api/profiles/{name}/photo"),
        format!("/api/lists/{list}"),
    ]
}

async fn expect_all(app: &TestApp, routes: &[String], viewer: Option<&str>, status: StatusCode) {
    for uri in routes {
        let answer = app.get(uri, viewer).await;
        assert_eq!(answer.0, status, "GET {uri}: {}", answer.1);
        if status == StatusCode::NOT_FOUND {
            assert_eq!(answer.1["error"]["code"], "not_found", "{uri}");
        }
    }
}

/// `POST /api/reports` of the `kind` content with `id`.
async fn report(app: &TestApp, reporter: &User, kind: &str, id: &str) -> common::Answer {
    app.post(
        "/api/reports",
        reporter.bearer(),
        json!({"target": {"kind": kind, "id": id}, "reason": "spam"}),
    )
    .await
}

/// The open queue items of `kind`, as `staff` reads them.
async fn queue(app: &TestApp, staff: &User, kind: &str) -> Vec<Value> {
    let page = app
        .get(
            &format!("/api/moderation/queue?kind={kind}"),
            staff.bearer(),
        )
        .await;
    expect(&page, StatusCode::OK);
    page.1["items"].as_array().unwrap().clone()
}

/// `DELETE /api/auth/account` with `body`.
async fn delete_account(app: &TestApp, user: &User, body: Value) -> common::Answer {
    app.call(
        Method::DELETE,
        "/api/auth/account",
        user.bearer(),
        Some(body),
    )
    .await
}

/// Ends every suspension of `user` now, as the lift route of #148 or the end date would.
/// Setup only: the lift route is not on `develop` yet.
async fn end_suspension(db: &PgPool, user: UserId) {
    sqlx::query("UPDATE identity.suspensions SET lifted_at = now() WHERE user_id = $1")
        .bind(user.0)
        .execute(db)
        .await
        .unwrap();
}

// F4 -------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn staff_browse_like_anyone_and_see_hidden_content_only_in_the_queue(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let carl = app.user("carl").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;
    let erin = app.user_with_role("erin", Role::Admin).await;
    let (review, _) = fill_cinema(&app, &ada).await;
    let (_, carl_list) = fill_cinema(&app, &carl).await;
    let changed = app
        .patch(
            "/api/users/me/privacy",
            ada.bearer(),
            json!({"diary": "private", "reviews": "private"}),
        )
        .await;
    expect(&changed, StatusCode::OK);
    // Carl blocks the moderator: the block holds for staff too.
    app.block(&carl, &deniz).await;

    // Browsing the site, staff follow the same rules as anyone (spec §11.2 rule 2, FR-02.4).
    for staff in [&deniz, &erin] {
        for uri in ["/api/profiles/ada/diary", "/api/profiles/ada/shelves"] {
            let hidden = app.get(uri, staff.bearer()).await;
            expect_error(&hidden, StatusCode::NOT_FOUND, "not_found");
        }
        assert!(
            !app.reviewers(DUNE, staff.bearer())
                .await
                .contains(&"ada".to_owned()),
            "{}",
            staff.name
        );
    }
    expect_all(
        &app,
        &cinema_routes("carl", &carl_list),
        deniz.bearer(),
        StatusCode::NOT_FOUND,
    )
    .await;
    assert!(
        !app.reviewers(DUNE, deniz.bearer())
            .await
            .contains(&"carl".to_owned())
    );

    // In the tools they see it: a report of content hidden from them while browsing is taken
    // (spec §25), and the queue shows its text.
    let reported = report(&app, &deniz, "review", &review).await;
    expect(&reported, StatusCode::NO_CONTENT);
    let reported = report(&app, &deniz, "list", &carl_list).await;
    expect(&reported, StatusCode::NO_CONTENT);
    let reviews = queue(&app, &erin, "review").await;
    assert_eq!(reviews.len(), 1, "{reviews:?}");
    assert_eq!(reviews[0]["text"], "ada liked it.", "{reviews:?}");
    let lists = queue(&app, &erin, "list").await;
    assert_eq!(lists.len(), 1, "{lists:?}");
    assert_eq!(lists[0]["author_name"], "carl", "{lists:?}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_profile_hides_every_section_and_the_film_page_review(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let (_, list) = fill_cinema(&app, &ada).await;
    let routes = cinema_routes("ada", &list);

    // Only the profile level changes; every section stays `public`.
    let changed = app
        .patch(
            "/api/users/me/privacy",
            ada.bearer(),
            json!({"profile": "private"}),
        )
        .await;
    expect(&changed, StatusCode::OK);

    for viewer in [bob.bearer(), None] {
        expect_all(&app, &routes, viewer, StatusCode::NOT_FOUND).await;
        assert!(app.reviewers(DUNE, viewer).await.is_empty());
    }
    // Her rating still counts in the average (FR-08.7).
    let film = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    assert_eq!(film.1["rating_count"], 1, "{}", film.1);
    // She sees all of it.
    expect_all(&app, &routes, ada.bearer(), StatusCode::OK).await;
    assert_eq!(app.reviewers(DUNE, ada.bearer()).await, ["ada"]);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_diary_and_reviews_sections_hide_each_others_parts(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    fill_cinema(&app, &ada).await;

    // A visible diary with private reviews: the entry is there without its review.
    let changed = app
        .patch(
            "/api/users/me/privacy",
            ada.bearer(),
            json!({"reviews": "private"}),
        )
        .await;
    expect(&changed, StatusCode::OK);
    for viewer in [bob.bearer(), None] {
        let diary = app.get("/api/profiles/ada/diary", viewer).await;
        expect(&diary, StatusCode::OK);
        let entries = diary.1["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 1, "{}", diary.1);
        assert_eq!(entries[0]["review"], Value::Null, "{}", diary.1);
    }
    let own = app.get("/api/profiles/ada/diary", ada.bearer()).await;
    assert_eq!(own.1["entries"][0]["review"]["text"], "ada liked it.");

    // Visible reviews with a private diary: the film page shows the text without the viewing.
    let changed = app
        .patch(
            "/api/users/me/privacy",
            ada.bearer(),
            json!({"reviews": "public", "diary": "private"}),
        )
        .await;
    expect(&changed, StatusCode::OK);
    for viewer in [bob.bearer(), None] {
        let film = app.get(&format!("/api/films/{DUNE}/reviews"), viewer).await;
        expect(&film, StatusCode::OK);
        let review = &film.1["reviews"][0];
        assert_eq!(review["text"], "ada liked it.", "{}", film.1);
        assert_eq!(review["watched_on"], Value::Null, "{}", film.1);
        assert_eq!(review["rating"], Value::Null, "{}", film.1);
        assert_eq!(review["rewatch"], Value::Null, "{}", film.1);
    }
    let own = app
        .get(&format!("/api/films/{DUNE}/reviews"), ada.bearer())
        .await;
    assert_eq!(own.1["reviews"][0]["rating"], 4.0, "{}", own.1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_unverified_account_has_no_cinema_and_cannot_be_blocked_or_reported(db: PgPool) {
    let app = app(db).await;
    let bob = app.user("bob").await;
    let registered = app
        .post(
            "/api/auth/register",
            None,
            json!({"email": "carl@solaris.test", "username": "carl", "password": PASSWORD}),
        )
        .await;
    expect(&registered, StatusCode::ACCEPTED);
    let carl: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM identity.users WHERE username = 'carl'")
            .fetch_one(&app.db)
            .await
            .unwrap();

    for viewer in [bob.bearer(), None] {
        for uri in [
            "/api/profiles/carl",
            "/api/profiles/carl/diary",
            "/api/profiles/carl/photo",
        ] {
            let answer = app.get(uri, viewer).await;
            expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
        }
    }
    let blocked = app
        .put(&format!("/api/users/me/blocks/{carl}"), bob.bearer(), None)
        .await;
    expect_error(&blocked, StatusCode::NOT_FOUND, "not_found");
    let reported = report(&app, &bob, "user", &carl.to_string()).await;
    expect_error(&reported, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_block_follows_the_account_when_the_username_changes(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let (_, list) = fill_cinema(&app, &ada).await;
    app.block(&ada, &bob).await;

    let renamed = app
        .patch(
            "/api/users/me/username",
            ada.bearer(),
            json!({"username": "ada_l"}),
        )
        .await;
    expect(&renamed, StatusCode::OK);

    // The cinema moved with her; the old name leads nowhere (spec §6: no redirect).
    expect_all(&app, &cinema_routes("ada_l", &list), None, StatusCode::OK).await;
    let old = app.get("/api/profiles/ada", None).await;
    expect_error(&old, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(app.reviewers(DUNE, None).await, ["ada_l"]);
    // The block holds under the new name, both ways.
    expect_all(
        &app,
        &cinema_routes("ada_l", &list),
        bob.bearer(),
        StatusCode::NOT_FOUND,
    )
    .await;
    assert!(app.reviewers(DUNE, bob.bearer()).await.is_empty());

    // A new "ada" is someone else: Bob sees her empty cinema, nothing of the old one.
    // (`ada@solaris.test` is still the renamed account's address.)
    identity::testing::register_and_verify(
        &app.state.identity,
        &app.mailer,
        "new.ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    let lobby = app.get("/api/profiles/ada", bob.bearer()).await;
    expect(&lobby, StatusCode::OK);
    assert_eq!(lobby.1["photo_version"], Value::Null, "{}", lobby.1);
    let diary = app.get("/api/profiles/ada/diary", bob.bearer()).await;
    expect(&diary, StatusCode::OK);
    assert_eq!(diary.1["entries"], json!([]), "{}", diary.1);
}

// F5 -------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_suspended_user_writes_nothing_and_comes_back_when_the_suspension_ends(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let (_, list) = fill_cinema(&app, &ada).await;
    let routes = cinema_routes("ada", &list);

    identity::testing::suspend(&app.db, ada.id).await;

    // Every write of another area is refused at the door and stores nothing.
    let writes = [
        app.put(
            &format!("/api/ratings/{ARRIVAL}"),
            ada.bearer(),
            Some(json!({"stars": 5.0})),
        )
        .await,
        app.post("/api/lists", ada.bearer(), json!({"title": "New"}))
            .await,
        report(&app, &ada, "user", &bob.id.to_string()).await,
        app.put(
            &format!("/api/users/me/blocks/{}", bob.id),
            ada.bearer(),
            None,
        )
        .await,
    ];
    for answer in &writes {
        expect_error(answer, StatusCode::FORBIDDEN, "account_suspended");
    }
    let arrival = app
        .get(&format!("/api/films/{ARRIVAL}/reviews"), None)
        .await;
    assert_eq!(arrival.1["rating_count"], 0, "{}", arrival.1);
    let deniz = app.user_with_role("deniz", Role::Moderator).await;
    assert!(queue(&app, &deniz, "user").await.is_empty());
    expect_all(&app, &routes, bob.bearer(), StatusCode::NOT_FOUND).await;

    end_suspension(&app.db, ada.id).await;

    // The same token works again: no new login (spec §25), and everything is back.
    let me = app.get("/api/auth/me", ada.bearer()).await;
    expect(&me, StatusCode::OK);
    expect_all(&app, &routes, bob.bearer(), StatusCode::OK).await;
    assert_eq!(app.reviewers(DUNE, bob.bearer()).await, ["ada"]);
    let dune = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    assert_eq!(dune.1["rating_count"], 1, "{}", dune.1);
    // Her blocked list is as before: the refused block stored nothing.
    let blocks = app.get("/api/users/me/blocks", ada.bearer()).await;
    expect(&blocks, StatusCode::OK);
    assert_eq!(blocks.1["items"], json!([]), "{}", blocks.1);
}

// F3 -------------------------------------------------------------------------------------------

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_refused_deletion_keeps_every_areas_data(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let erin = app.user_with_role("erin", Role::Admin).await;
    let bob = app.user("bob").await;
    let (_, ada_list) = fill_cinema(&app, &ada).await;
    let (_, erin_list) = fill_cinema(&app, &erin).await;

    // A wrong password is a validation error (spec §6.1), and an Admin cannot leave.
    let wrong = delete_account(&app, &ada, json!({"password": "not her password"})).await;
    expect_error(&wrong, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let admin = delete_account(&app, &erin, json!({"password": PASSWORD})).await;
    expect_error(&admin, StatusCode::CONFLICT, "conflict");

    for (user, list) in [(&ada, &ada_list), (&erin, &erin_list)] {
        expect_all(
            &app,
            &cinema_routes(&user.name, list),
            bob.bearer(),
            StatusCode::OK,
        )
        .await;
        let me = app.get("/api/auth/me", user.bearer()).await;
        expect(&me, StatusCode::OK);
    }
    let mut reviewers = app.reviewers(DUNE, bob.bearer()).await;
    reviewers.sort();
    assert_eq!(reviewers, ["ada", "erin"]);
    let film = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    assert_eq!(film.1["rating_count"], 2, "{}", film.1);
}

/// SR-34 (#287, #407): a verified account keeps its username. The refusal is `403 forbidden`,
/// its own code, so clients never tell it from a taken name (`409 conflict`) by the message.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_verified_account_is_refused_a_rename_with_its_own_code(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    app.user("bob").await;
    let actor = |id, role| Actor {
        id,
        role,
        session: SessionId(uuid::Uuid::now_v7()),
    };
    let application = app
        .state
        .verification
        .apply(
            &actor(ada.id, Role::User),
            ApplicationForm {
                account_type: AccountType::FilmClub,
                description: "A film club that meets every Friday night.".into(),
                link: "https://example.org/club".into(),
            },
        )
        .await
        .unwrap();
    let admin = identity::testing::user(&app.state.db).await;
    identity::testing::set_role(&app.state.db, admin, Role::Admin).await;
    app.state
        .verification
        .approve(&actor(admin, Role::Admin), application.id)
        .await
        .unwrap();

    let renamed = app
        .patch(
            "/api/users/me/username",
            ada.bearer(),
            json!({"username": "ada_l"}),
        )
        .await;
    expect_error(&renamed, StatusCode::FORBIDDEN, "forbidden");
    // A taken name is still `409 conflict` for everyone else.
    let carl = app.user("carl").await;
    let taken = app
        .patch(
            "/api/users/me/username",
            carl.bearer(),
            json!({"username": "bob"}),
        )
        .await;
    expect_error(&taken, StatusCode::CONFLICT, "conflict");
}
