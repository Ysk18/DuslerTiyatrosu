//! F1: ratings and diary logs feed the recommender (WBS-17.3; plan
//! `docs/testing/integration-tests.md`). A rating over HTTP publishes `RatingLogged` on the
//! shared bus; the recommender reads the ratings back through profile and answers "For you" and
//! "also liked" from them.

mod common;

use axum::http::StatusCode;
use common::{TestApp, expect, ids};
use kernel::{DomainEvent, FilmId};
use serde_json::json;
use sqlx::PgPool;
use tokio::sync::broadcast::Receiver;

/// Films 1-6 are one taste, 7-12 the other (12 = the recommender's `MIN_RATINGS` + 2).
const FILMS: i64 = 12;

/// The `RatingLogged` events waiting on `events`, as (user, film).
fn ratings_logged(events: &mut Receiver<DomainEvent>) -> Vec<(kernel::UserId, FilmId)> {
    let mut logged = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let DomainEvent::RatingLogged { user, film } = event {
            logged.push((user, film));
        }
    }
    logged
}

/// Hands every waiting event to the recommender, as `jobs.rs` does in the server.
async fn forward(app: &TestApp, events: &mut Receiver<DomainEvent>) {
    while let Ok(event) = events.try_recv() {
        app.state.recommender.handle_event(&event).await.unwrap();
    }
}

async fn catalogue(app: &TestApp) {
    let titles: Vec<String> = (1..=FILMS).map(|f| format!("Film {f}")).collect();
    let films: Vec<(i64, &str)> = (1..=FILMS).zip(titles.iter().map(String::as_str)).collect();
    app.films(&films).await;
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn ratings_and_diary_logs_over_http_publish_rating_logged(db: PgPool) {
    let app = TestApp::new(db);
    catalogue(&app).await;
    let ada = app.user("ada").await;
    let mut events = app.state.events.subscribe();

    app.rate(&ada, 1, 4.5).await;
    assert_eq!(ratings_logged(&mut events), [(ada.id, FilmId(1))]);

    app.log_film(&ada, 2, Some(3.0)).await;
    assert_eq!(ratings_logged(&mut events), [(ada.id, FilmId(2))]);

    let removed = app.delete("/api/ratings/1", ada.bearer()).await;
    expect(&removed, StatusCode::NO_CONTENT);
    assert_eq!(ratings_logged(&mut events), [(ada.id, FilmId(1))]);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_recommender_learns_from_ratings_logged_over_http(db: PgPool) {
    let app = TestApp::new(db);
    catalogue(&app).await;
    // Four users love films 1-6 and three love films 7-12 (a film is "also liked" only with
    // at least three fans, `MIN_FILM_RATERS`); each rates every film.
    let mut users = Vec::new();
    for (name, loves_first_half, offset) in [
        ("ada", true, 0.0),
        ("bob", true, 0.5),
        ("can", true, 0.0),
        ("dil", true, 0.5),
        ("cem", false, 0.0),
        ("deniz", false, 0.5),
        ("ece", false, 0.0),
    ] {
        let user = app.user(name).await;
        for film in 1..=FILMS {
            let first_half = film <= FILMS / 2;
            let stars: f32 = if first_half == loves_first_half {
                4.5
            } else {
                1.5
            };
            app.rate(&user, film, stars - offset * (film % 2) as f32)
                .await;
        }
        users.push(user);
    }
    // Ada hides every section of her cinema. Her ratings still feed the taste model (FR-02.3),
    // but not "also liked", a list anyone can read (choice 78, SR-39): film 1 keeps three
    // public fans, Bob, Can and Dil.
    let ada = &users[0];
    let hidden = app
        .patch(
            "/api/users/me/privacy",
            ada.bearer(),
            json!({"profile": "private", "diary": "private", "reviews": "private",
                   "lists": "private", "watchlist": "private", "stats": "private"}),
        )
        .await;
    expect(&hidden, StatusCode::OK);
    // The server's first scheduled run fits the model on every rating.
    app.state.recommender.recompute_twins().await.unwrap();

    let also_liked = app
        .get("/api/recommendations/films/1/also-liked", None)
        .await;
    expect(&also_liked, StatusCode::OK);
    let films = ids(&also_liked.1["films"]);
    assert!(!films.is_empty(), "{}", also_liked.1);
    assert!(
        films.iter().all(|f| (2..=6).contains(f)),
        "film 1's fans liked films 2-6 only: {films:?}"
    );
    assert!(
        !also_liked.1.to_string().contains(&ada.id.0.to_string()),
        "the answer never names who liked what: {}",
        also_liked.1
    );

    // A new user rates ten films over HTTP and logs the eleventh in the diary: the events reach
    // the recommender, and "For you" is personal and leaves out every film she rated or watched.
    let mut events = app.state.events.subscribe();
    let eve = app.user("eve").await;
    for film in (1..=5).chain(7..=11) {
        let stars = if film <= 6 { 4.5 } else { 1.5 };
        app.rate(&eve, film, stars).await;
    }
    let entry = app.log_film(&eve, 12, None).await;
    forward(&app, &mut events).await;

    let for_you = app.get("/api/recommendations/for-you", eve.bearer()).await;
    expect(&for_you, StatusCode::OK);
    assert_eq!(for_you.1["source"], "personal", "{}", for_you.1);
    // Film 6 is all she has left. It is on Home's "People who liked X also liked" too, and the
    // two shelves share films only like this, when For you would be empty without them (UI-118).
    assert_eq!(ids(&for_you.1["films"]), [6], "{}", for_you.1);

    // "Watched" is read live (D10): after Eve deletes the diary entry of film 12 (never rated),
    // film 12 comes back into her list, without a refit. Film 6 is left to the other shelf now.
    let deleted = app
        .delete(&format!("/api/diary/{entry}"), eve.bearer())
        .await;
    expect(&deleted, StatusCode::NO_CONTENT);
    let for_you = app.get("/api/recommendations/for-you", eve.bearer()).await;
    expect(&for_you, StatusCode::OK);
    assert_eq!(for_you.1["source"], "personal", "{}", for_you.1);
    assert_eq!(ids(&for_you.1["films"]), [12], "{}", for_you.1);
    let because = app
        .get("/api/recommendations/because-you-liked", eve.bearer())
        .await;
    expect(&because, StatusCode::OK);
    assert_eq!(ids(&because.1["films"]), [6], "{}", because.1);

    // Films 1, 2 and 6 are popular in the catalogue, in that order (the TMDB import fills these
    // columns; `catalog.popular` needs enough votes and a good average).
    sqlx::query(
        "UPDATE catalog.films
         SET vote_count = 500, vote_average = 7.5,
             popularity = CASE id WHEN 1 THEN 30 WHEN 2 THEN 20 ELSE 10 END
         WHERE id IN (1, 2, 6)",
    )
    .execute(&app.db)
    .await
    .unwrap();

    // Taking a rating back over HTTP leaves nine: too few for a personal list, one short.
    let removed = app.delete("/api/ratings/1", eve.bearer()).await;
    expect(&removed, StatusCode::NO_CONTENT);
    forward(&app, &mut events).await;
    let for_you = app.get("/api/recommendations/for-you", eve.bearer()).await;
    expect(&for_you, StatusCode::OK);
    assert_eq!(
        for_you.1,
        json!({"source": "popular", "reason": "too_few_ratings", "ratings": 9,
               "ratings_needed": 1, "films": for_you.1["films"]})
    );
    // Film 2 is left out: Eve rated it. Film 1 is back: she took its rating back.
    assert_eq!(
        ids(&for_you.1["films"]),
        [1, 6],
        "watched films are left out of the popular list too: {}",
        for_you.1
    );
}
