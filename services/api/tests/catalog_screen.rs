//! "Coming Soon" text from TMDB passes moderation's filter (SEC-CAT-06): catalog's port
//! `FilmTextScreen`, implemented by `ModerationTextScreen`, wired in `state.rs`.

use std::sync::Arc;

use api::AppState;
use catalog::{OnDemandFetch, TmdbClient, TmdbConfig};
use moderation::{Filter, WordAction};
use serde_json::{Value, json};
use sqlx::PgPool;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, path_regex},
};

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_moderators_word_list_keeps_a_film_off_coming_soon(db: PgPool) {
    let today = catalog::today_in_istanbul();
    let film = |id: i64, title: &str| {
        json!({"id": id, "title": title, "original_title": title,
               "release_date": today.to_string()})
    };
    let server = MockServer::start().await;
    let films: Vec<Value> = vec![
        film(1, "Kumar Sitesi"),
        film(2, "Supheli Bir Film"),
        film(3, "Dune"),
    ];
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "page": 1, "total_pages": 1, "total_results": 3, "results": films,
        })))
        .mount(&server)
        .await;
    // The details are not needed here: a film that cannot be refreshed stays listed.
    Mock::given(method("GET"))
        .and(path_regex(r"^/movie/\d+$"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    let mut config = TmdbConfig::new("test-key");
    config.base_url = server.uri();

    let state = AppState::new(
        db,
        identity::testing::test_config(),
        Arc::new(identity::mail::MemoryMailer::default()),
    );
    // A blocked word refuses the film; a flagged one does not, since nobody could review it.
    state.moderation.set_filter(Filter::new(
        [("kumar", WordAction::Block), ("supheli", WordAction::Flag)],
        Vec::<&str>::new(),
    ));
    let catalog = state
        .catalog
        .with_tmdb(TmdbClient::new(config).unwrap(), OnDemandFetch::default());

    let report = catalog.sync_upcoming_if_due(today).await.unwrap().unwrap();

    assert_eq!(report.refused, 1);
    let mut listed: Vec<String> = catalog
        .upcoming(&[], today)
        .await
        .unwrap()
        .films
        .into_iter()
        .map(|film| film.title)
        .collect();
    listed.sort();
    assert_eq!(listed, ["Dune", "Supheli Bir Film"]);
}
