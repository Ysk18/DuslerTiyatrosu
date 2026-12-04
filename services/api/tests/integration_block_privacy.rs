//! F4 and F5: blocking, privacy levels and suspension hide content as `404` in every area that
//! shows it (WBS-17.3; plan `docs/testing/integration-tests.md`; `AccessPolicy`, #145). Hidden
//! things are `404`, never `403`.

mod common;

use axum::http::StatusCode;
use common::{TestApp, User, expect, expect_error};
use serde_json::json;
use sqlx::PgPool;

const DUNE: i64 = 438_631;
const ARRIVAL: i64 = 329_865;

async fn app(db: PgPool) -> TestApp {
    let app = TestApp::new(db);
    app.films(&[(DUNE, "Dune"), (ARRIVAL, "Arrival")]).await;
    app
}

/// A cinema with something in every section; returns its list id.
async fn fill_cinema(app: &TestApp, user: &User) -> String {
    app.review(user, DUNE, &format!("{} liked it.", user.name))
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
    app.list(user, "Favourites", &[DUNE]).await
}

/// Every route that shows `owner`'s cinema.
fn cinema_routes(owner: &User, list: &str) -> Vec<String> {
    let name = &owner.name;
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

async fn expect_all(app: &TestApp, routes: &[String], viewer: &User, status: StatusCode) {
    for uri in routes {
        let answer = app.get(uri, viewer.bearer()).await;
        assert_eq!(answer.0, status, "{} GET {uri}: {}", viewer.name, answer.1);
        if status == StatusCode::NOT_FOUND {
            assert_eq!(answer.1["error"]["code"], "not_found", "{uri}");
        }
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_block_hides_each_cinema_and_review_from_the_other_until_unblocked(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let ada_list = fill_cinema(&app, &ada).await;
    let bob_list = fill_cinema(&app, &bob).await;
    let ada_routes = cinema_routes(&ada, &ada_list);
    let bob_routes = cinema_routes(&bob, &bob_list);
    expect_all(&app, &ada_routes, &bob, StatusCode::OK).await;

    app.block(&ada, &bob).await;

    // Both ways: the blocked user and the blocker.
    expect_all(&app, &ada_routes, &bob, StatusCode::NOT_FOUND).await;
    expect_all(&app, &bob_routes, &ada, StatusCode::NOT_FOUND).await;
    assert_eq!(app.reviewers(DUNE, bob.bearer()).await, ["bob"]);
    assert_eq!(app.reviewers(DUNE, ada.bearer()).await, ["ada"]);
    // A guest and the owners themselves still see everything.
    let mut both = app.reviewers(DUNE, None).await;
    both.sort();
    assert_eq!(both, ["ada", "bob"]);
    expect_all(&app, &ada_routes, &ada, StatusCode::OK).await;

    app.unblock(&ada, &bob).await;

    expect_all(&app, &ada_routes, &bob, StatusCode::OK).await;
    expect_all(&app, &bob_routes, &ada, StatusCode::OK).await;
    assert_eq!(app.reviewers(DUNE, bob.bearer()).await.len(), 2);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_section_is_not_found_for_others_while_the_cinema_stays_open(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let list = fill_cinema(&app, &ada).await;

    let changed = app
        .patch(
            "/api/users/me/privacy",
            ada.bearer(),
            json!({"diary": "private", "reviews": "private", "lists": "private"}),
        )
        .await;
    expect(&changed, StatusCode::OK);

    for viewer in [bob.bearer(), None] {
        for uri in [
            "/api/profiles/ada/diary".to_owned(),
            "/api/profiles/ada/lists".to_owned(),
            format!("/api/lists/{list}"),
        ] {
            let answer = app.get(&uri, viewer).await;
            expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
        }
        for uri in ["/api/profiles/ada", "/api/profiles/ada/watchlist"] {
            let answer = app.get(uri, viewer).await;
            expect(&answer, StatusCode::OK);
        }
        assert!(app.reviewers(DUNE, viewer).await.is_empty());
    }
    // Every rating still counts in the film's average (FilmReviewsDto.average_rating).
    let film = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    assert_eq!(film.1["rating_count"], 1, "{}", film.1);

    // The owner sees all of it.
    for uri in [
        "/api/profiles/ada/diary".to_owned(),
        "/api/profiles/ada/lists".to_owned(),
        format!("/api/lists/{list}"),
    ] {
        let answer = app.get(&uri, ada.bearer()).await;
        expect(&answer, StatusCode::OK);
    }
    assert_eq!(app.reviewers(DUNE, ada.bearer()).await, ["ada"]);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_suspended_users_cinema_review_and_rating_disappear(db: PgPool) {
    let app = app(db).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let list = fill_cinema(&app, &ada).await;
    app.rate(&bob, DUNE, 2.0).await;

    identity::testing::suspend(&app.db, ada.id).await;

    expect_all(
        &app,
        &cinema_routes(&ada, &list),
        &bob,
        StatusCode::NOT_FOUND,
    )
    .await;
    let film = app
        .get(&format!("/api/films/{DUNE}/reviews"), bob.bearer())
        .await;
    expect(&film, StatusCode::OK);
    assert_eq!(film.1["reviews"], json!([]), "{}", film.1);
    assert_eq!(film.1["rating_count"], 1, "{}", film.1);
    assert_eq!(film.1["average_rating"], 2.0, "{}", film.1);
    // Her own next request is refused (SEC-05).
    let me = app.get("/api/auth/me", ada.bearer()).await;
    assert_eq!(me.0, StatusCode::FORBIDDEN, "{}", me.1);
}
