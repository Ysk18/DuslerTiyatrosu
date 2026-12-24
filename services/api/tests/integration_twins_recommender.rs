//! Ratings to film twins, the whole chain (WBS-17.3; FR-09.1, FR-09.2, FR-09.6): users with a
//! long rating history get a recomputed model, then the twin list over HTTP shows the right
//! people in the right order with the same percent from both sides. A newcomer's ratings over
//! HTTP reach the recommender as `RatingLogged` and change their twins at once, before any refit;
//! a block hides a twin both ways and an unblock brings them back.

mod common;

use axum::http::StatusCode;
use common::{TestApp, User, expect};
use kernel::{DomainEvent, FilmId};
use serde_json::Value;
use sqlx::PgPool;
use tokio::sync::broadcast::Receiver;

/// Films 1–60 are one taste, 61–120 the other.
const FILMS: i64 = 120;
const HALF: i64 = FILMS / 2;

async fn catalogue(app: &TestApp) {
    let titles: Vec<String> = (1..=FILMS).map(|f| format!("Film {f}")).collect();
    let films: Vec<(i64, &str)> = (1..=FILMS).zip(titles.iter().map(String::as_str)).collect();
    app.films(&films).await;
}

/// What a fan of the first (or second) half gives `film`, with a small per-user twist so no two
/// users rate exactly alike.
fn stars(loves_first_half: bool, film: i64, twist: i64) -> f32 {
    let loved = (film <= HALF) == loves_first_half;
    let base: f32 = if loved { 4.5 } else { 1.5 };
    if (film + twist) % 7 == 0 {
        base - 0.5
    } else {
        base
    }
}

/// A rating history of all 120 films, written through the profile service as if over many
/// days: the HTTP route allows 60 writes a minute per user (SEC-PROF-01).
async fn history(app: &TestApp, user: &User, loves_first_half: bool, twist: i64) {
    for film in 1..=FILMS {
        app.state
            .profile
            .rate(user.id, FilmId(film), stars(loves_first_half, film, twist))
            .await
            .unwrap();
    }
}

/// Hands every waiting event to the recommender, as `jobs.rs` does in the server.
async fn forward(app: &TestApp, events: &mut Receiver<DomainEvent>) {
    while let Ok(event) = events.try_recv() {
        app.state.recommender.handle_event(&event).await.unwrap();
    }
}

async fn twins(app: &TestApp, viewer: &User) -> Value {
    let answer = app.get("/api/matches/twins", viewer.bearer()).await;
    expect(&answer, StatusCode::OK);
    answer.1
}

fn names(list: &Value) -> Vec<String> {
    list["twins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|twin| twin["user"]["username"].as_str().unwrap().to_owned())
        .collect()
}

fn percent_of(list: &Value, name: &str) -> Option<u64> {
    list["twins"]
        .as_array()
        .unwrap()
        .iter()
        .find(|twin| twin["user"]["username"] == name)
        .map(|twin| twin["match_percent"].as_u64().unwrap())
}

/// Six users: ada, bob and can love the first half; cem, deniz and ece love the second.
async fn six_with_history(app: &TestApp) -> Vec<User> {
    let mut users = Vec::new();
    for (twist, (name, loves_first_half)) in [
        ("ada", true),
        ("bob", true),
        ("can", true),
        ("cem", false),
        ("deniz", false),
        ("ece", false),
    ]
    .into_iter()
    .enumerate()
    {
        let user = app.user(name).await;
        history(app, &user, loves_first_half, twist as i64).await;
        users.push(user);
    }
    // The server's scheduled run fits the model on every rating.
    app.state.recommender.recompute_twins().await.unwrap();
    users
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn after_a_long_history_the_twin_list_shows_the_same_taste_in_score_order(db: PgPool) {
    let app = TestApp::new(db);
    catalogue(&app).await;
    let users = six_with_history(&app).await;
    let (ada, bob) = (&users[0], &users[1]);

    let list = twins(&app, ada).await;
    assert_eq!(list["status"], "ready", "{list}");
    let mut listed = names(&list);
    listed.sort();
    assert_eq!(listed, ["bob", "can"], "the other taste is no twin: {list}");

    // Ordered by percent, whole percents of 10 or more (FR-09.2, choice 83).
    let percents: Vec<u64> = list["twins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|twin| twin["match_percent"].as_u64().unwrap())
        .collect();
    assert!(
        percents.iter().all(|p| (10..=100).contains(p)),
        "{percents:?}"
    );
    assert!(percents.windows(2).all(|w| w[0] >= w[1]), "{percents:?}");

    // Ada's percent for Bob is Bob's percent for Ada (BG-SOC-04).
    let bob_list = twins(&app, bob).await;
    assert_eq!(percent_of(&list, "bob"), percent_of(&bob_list, "ada"));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_newcomers_ratings_over_http_change_their_twins_before_any_refit(db: PgPool) {
    let app = TestApp::new(db);
    catalogue(&app).await;
    six_with_history(&app).await;
    let mut events = app.state.events.subscribe();

    // Fil rates 24 films over HTTP like the first-half fans: 12 loved, 12 disliked.
    let fil = app.user("fil").await;
    let rated: Vec<i64> = (1..=12).chain(HALF + 1..=HALF + 12).collect();
    for &film in &rated {
        app.rate(&fil, film, stars(true, film, 0)).await;
    }
    forward(&app, &mut events).await;
    let mut first = names(&twins(&app, &fil).await);
    first.sort();
    assert_eq!(first, ["ada", "bob", "can"]);

    // Then Fil changes their mind and rates the same films the other way round.
    for &film in &rated {
        app.rate(&fil, film, stars(false, film, 0)).await;
    }
    forward(&app, &mut events).await;
    let mut second = names(&twins(&app, &fil).await);
    second.sort();
    assert_eq!(second, ["cem", "deniz", "ece"]);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_block_hides_a_twin_both_ways_and_an_unblock_brings_them_back(db: PgPool) {
    let app = TestApp::new(db);
    catalogue(&app).await;
    let users = six_with_history(&app).await;
    let (ada, bob) = (&users[0], &users[1]);
    let before = percent_of(&twins(&app, ada).await, "bob");
    assert!(before.is_some());

    app.block(ada, bob).await;
    assert_eq!(names(&twins(&app, ada).await), ["can"]);
    assert_eq!(names(&twins(&app, bob).await), ["can"]);

    // No recompute in between: the block is read on every request (FR-09.6), and so is its end.
    app.unblock(ada, bob).await;
    assert_eq!(percent_of(&twins(&app, ada).await, "bob"), before);
    assert!(names(&twins(&app, bob).await).contains(&"ada".to_owned()));
}
