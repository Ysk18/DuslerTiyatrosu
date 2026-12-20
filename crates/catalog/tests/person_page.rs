//! The full filmography of a person (BG-CAT-07, W-PERSON-01, M-PERSON-01, UI-113): every film of
//! the catalogue TMDB credits them with, stored from `movie_credits` in `catalog.person_films`.

use std::time::Duration;

use catalog::{CatalogService, OnDemandFetch, TmdbClient, TmdbConfig};
use kernel::PersonId;
use serde_json::json;
use sqlx::PgPool;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param},
};

fn service(db: PgPool, server: &MockServer) -> CatalogService {
    let mut config = TmdbConfig::new("test-token");
    config.base_url = server.uri();
    config.requests_per_second = 1000;
    config.retry_base_delay = Duration::from_millis(1);
    CatalogService::new(db).with_tmdb(TmdbClient::new(config).unwrap(), OnDemandFetch::default())
}

/// Films 10 and 11 in the list without details; Nolan stored from a credit elsewhere.
async fn seed(db: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title, release_date) VALUES
             (10, 'Takip', 'Following', '1998-09-12'),
             (11, 'Akıl Defteri', 'Memento', '2000-10-11');
         INSERT INTO catalog.people (id, name, known_for_department)
         VALUES (525, 'Christopher Nolan', 'Directing');",
    )
    .execute(db)
    .await
    .unwrap();
}

fn nolan_answer() -> serde_json::Value {
    json!({
        "id": 525,
        "biography": "English director.",
        "birthday": "1970-07-30",
        "deathday": null,
        "movie_credits": {
            "cast": [{"id": 11, "character": "Cameo"}, {"id": 999, "character": "Elsewhere"}],
            "crew": [
                {"id": 10, "job": "Director"},
                {"id": 11, "job": "Writer"},
                {"id": 999, "job": "Director"}
            ]
        }
    })
}

async fn mock_nolan(server: &MockServer, times: u64) {
    Mock::given(method("GET"))
        .and(path("/person/525"))
        .and(query_param("append_to_response", "movie_credits"))
        .respond_with(ResponseTemplate::new(200).set_body_json(nolan_answer()))
        .expect(times)
        .mount(server)
        .await;
}

fn directed(page: &catalog::PersonPage) -> Vec<&str> {
    page.directed
        .iter()
        .map(|film| film.original_title.as_str())
        .collect()
}

fn acted(page: &catalog::PersonPage) -> Vec<(&str, Option<&str>)> {
    page.acted
        .iter()
        .map(|a| (a.film.original_title.as_str(), a.character.as_deref()))
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn filmography_lists_catalogue_films_without_details(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    mock_nolan(&server, 1).await;
    let service = service(db, &server);

    for _ in 0..2 {
        let page = service
            .person_page(PersonId(525), &catalog::FetchClient::default())
            .await
            .unwrap();
        assert_eq!(page.biography, "English director.");
        assert_eq!(directed(&page), ["Following"]);
        assert_eq!(acted(&page), [("Memento", Some("Cameo"))]);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn films_outside_the_catalogue_are_left_out(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    mock_nolan(&server, 1).await;
    let service = service(db.clone(), &server);

    service
        .person_page(PersonId(525), &catalog::FetchClient::default())
        .await
        .unwrap();

    let stored: Vec<(i64, String)> = sqlx::query_as(
        "SELECT film_id, role FROM catalog.person_films WHERE person_id = 525
         ORDER BY film_id, role",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        stored,
        [(10, "director".to_owned()), (11, "cast".to_owned())]
    );
    let films: i64 = sqlx::query_scalar("SELECT count(*) FROM catalog.films")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(films, 2, "the film list does not grow from person pages");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn refetch_after_30_days(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    mock_nolan(&server, 2).await;
    let service = service(db.clone(), &server);

    service
        .person_page(PersonId(525), &catalog::FetchClient::default())
        .await
        .unwrap();
    service
        .person_page(PersonId(525), &catalog::FetchClient::default())
        .await
        .unwrap();
    sqlx::query(
        "UPDATE catalog.people SET filmography_fetched_at = now() - interval '31 days'
         WHERE id = 525",
    )
    .execute(&db)
    .await
    .unwrap();
    service
        .person_page(PersonId(525), &catalog::FetchClient::default())
        .await
        .unwrap();
    // `expect(2)` is checked when the server drops.
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn tmdb_down_shows_stored_filmography(db: PgPool) {
    seed(&db).await;
    // Details stored before this change: no filmography fetch yet, one stored row.
    sqlx::raw_sql(
        "UPDATE catalog.people SET biography = 'Stored.', details_fetched_at = now() WHERE id = 525;
         INSERT INTO catalog.person_films (person_id, film_id, role) VALUES (525, 10, 'director');",
    )
    .execute(&db)
    .await
    .unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let service = service(db, &server);

    let page = service
        .person_page(PersonId(525), &catalog::FetchClient::default())
        .await
        .unwrap();
    assert_eq!(page.biography, "Stored.");
    assert_eq!(directed(&page), ["Following"]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_answer_without_movie_credits_still_counts_as_fetched(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/person/525"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 525, "biography": "Short.", "birthday": null, "deathday": null
        })))
        .expect(1)
        .mount(&server)
        .await;
    let service = service(db, &server);

    for _ in 0..2 {
        let page = service
            .person_page(PersonId(525), &catalog::FetchClient::default())
            .await
            .unwrap();
        assert_eq!(page.biography, "Short.");
        assert!(page.directed.is_empty());
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn person_films_character_only_for_cast(db: PgPool) {
    seed(&db).await;
    let result = sqlx::query(
        "INSERT INTO catalog.person_films (person_id, film_id, role, character)
         VALUES (525, 10, 'director', 'Nobody')",
    )
    .execute(&db)
    .await;
    assert!(result.is_err());
    sqlx::query(
        "INSERT INTO catalog.person_films (person_id, film_id, role, character)
         VALUES (525, 10, 'cast', 'Somebody')",
    )
    .execute(&db)
    .await
    .unwrap();
}
