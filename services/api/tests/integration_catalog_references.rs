//! F6 and F7: profile refers to catalogue films, and Coming Soon films flow into watchlists and
//! release events (WBS-17.3; plan `docs/testing/integration-tests.md`). A film outside the
//! catalogue is `404` in every profile route and nothing is stored; a film from the upcoming
//! list can be watchlisted, and its release day is announced on the shared bus.

mod common;

use axum::http::StatusCode;
use common::{TestApp, expect, expect_error};
use kernel::{DomainEvent, FilmId};
use serde_json::json;
use sqlx::PgPool;

const DUNE: i64 = 438_631;
/// A TMDB id the catalogue does not hold.
const MISSING: i64 = 999_999_999;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_film_outside_the_catalogue_is_not_found_everywhere_and_nothing_is_stored(db: PgPool) {
    let app = TestApp::new(db);
    app.films(&[(DUNE, "Dune")]).await;
    let ada = app.user("ada").await;
    let token = ada.bearer();
    let list = app.list(&ada, "Desert films", &[]).await;

    let writes = [
        app.put(
            &format!("/api/ratings/{MISSING}"),
            token,
            Some(json!({"stars": 4.0})),
        )
        .await,
        app.put(&format!("/api/watchlist/{MISSING}"), token, None)
            .await,
        app.post(
            "/api/diary",
            token,
            json!({"film_id": MISSING, "watched_on": "2026-11-20"}),
        )
        .await,
        app.post(
            &format!("/api/lists/{list}/films"),
            token,
            json!({"film_id": MISSING}),
        )
        .await,
        app.put(
            "/api/profiles/me/favorites",
            token,
            Some(json!({"films": [DUNE, MISSING]})),
        )
        .await,
    ];
    for (n, answer) in writes.iter().enumerate() {
        assert_eq!(answer.0, StatusCode::NOT_FOUND, "write {n}: {}", answer.1);
        assert_eq!(answer.1["error"]["code"], "not_found", "write {n}");
    }
    for uri in [
        format!("/api/films/{MISSING}"),
        format!("/api/films/{MISSING}/reviews"),
    ] {
        let answer = app.get(&uri, token).await;
        expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }
    // The caller's own state of a film is `404` only for a malformed id (contract); for an
    // unknown film it is simply empty.
    let state = app
        .get(&format!("/api/profiles/me/films/{MISSING}"), token)
        .await;
    expect(&state, StatusCode::OK);
    assert_eq!(
        state.1,
        json!({"on_watchlist": false, "rating": null, "logged": false, "viewings": 0, "last_watched": null, "last_entry_id": null, "lists": []})
    );

    // Nothing reached her cinema, not even the valid film of the refused favourites.
    for (uri, field) in [
        ("/api/profiles/ada/diary", "entries"),
        ("/api/profiles/ada/watchlist", "films"),
        ("/api/profiles/ada", "favorites"),
    ] {
        let answer = app.get(uri, None).await;
        expect(&answer, StatusCode::OK);
        assert_eq!(answer.1[field], json!([]), "{uri}: {}", answer.1);
    }
    let shown = app.get(&format!("/api/lists/{list}"), None).await;
    expect(&shown, StatusCode::OK);
    assert_eq!(shown.1["films"], json!([]), "{}", shown.1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_coming_soon_film_is_watchlisted_and_its_release_reminds_the_watcher(db: PgPool) {
    let app = TestApp::new(db);
    let ada = app.user("ada").await;
    let today = catalog::today_in_istanbul();
    let next_week = today.saturating_add(time::Duration::days(7));
    const UPCOMING: i64 = 1_100_001;
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date)
         VALUES ($1, 'Upcoming', 'Upcoming', $2)",
    )
    .bind(UPCOMING)
    .bind(next_week)
    .execute(&app.db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO catalog.upcoming_films (film_id, listed, added_by_sync, last_listed_on)
         VALUES ($1, true, true, $2)",
    )
    .bind(UPCOMING)
    .bind(today)
    .execute(&app.db)
    .await
    .unwrap();

    let coming = app.get("/api/releases/upcoming", None).await;
    expect(&coming, StatusCode::OK);
    assert_eq!(coming.1["films"][0]["id"], UPCOMING, "{}", coming.1);

    let added = app
        .put(&format!("/api/watchlist/{UPCOMING}"), ada.bearer(), None)
        .await;
    expect(&added, StatusCode::NO_CONTENT);
    let state = app
        .get(&format!("/api/profiles/me/films/{UPCOMING}"), ada.bearer())
        .await;
    expect(&state, StatusCode::OK);
    assert_eq!(state.1["on_watchlist"], true, "{}", state.1);
    let watchlist = app.get("/api/profiles/ada/watchlist", None).await;
    expect(&watchlist, StatusCode::OK);
    assert_eq!(watchlist.1["films"][0]["id"], UPCOMING, "{}", watchlist.1);

    // On its release day the catalogue job announces it for the reminders (FR-06.7, #105).
    let mut events = app.state.events.subscribe();
    app.state
        .catalog
        .publish_release_reminders(next_week)
        .await
        .unwrap();
    let event = events.try_recv().unwrap();
    assert!(matches!(
        event,
        DomainEvent::ReleaseUpcoming {
            film: FilmId(UPCOMING)
        }
    ));

    // The forwarder hands it to notification (jobs.rs), and ada is reminded with a link to the
    // film (#220); bob, who has not saved it, is not.
    let bob = app.user("bob").await;
    app.state.notification.handle_event(&event).await.unwrap();
    let notifications = app.get("/api/notifications", ada.bearer()).await;
    expect(&notifications, StatusCode::OK);
    let item = &notifications.1["items"][0];
    assert_eq!(item["kind"], "release_reminder", "{}", notifications.1);
    assert_eq!(
        item["text"], "Today in cinemas: Upcoming",
        "{}",
        notifications.1
    );
    assert_eq!(item["target_kind"], "film", "{}", notifications.1);
    assert_eq!(item["film"], UPCOMING, "{}", notifications.1);
    assert_eq!(notifications.1["unread"], 1, "{}", notifications.1);
    let others = app.get("/api/notifications", bob.bearer()).await;
    expect(&others, StatusCode::OK);
    assert_eq!(others.1["items"], json!([]), "{}", others.1);
}
