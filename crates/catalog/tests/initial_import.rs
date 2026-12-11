//! Initial TMDB import against a mocked TMDB (wiremock) and a fresh database per test.

use std::time::Duration;

use catalog::{ImportOptions, TmdbClient, TmdbConfig, initial_import};
use serde_json::{Value, json};
use sqlx::PgPool;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path, query_param, query_param_is_missing},
};

const API_KEY: &str = "test-key";

fn client(server: &MockServer) -> TmdbClient {
    let mut config = TmdbConfig::new(API_KEY);
    config.base_url = server.uri();
    config.requests_per_second = 1000;
    config.retry_base_delay = Duration::from_millis(1);
    TmdbClient::new(config).unwrap()
}

fn options() -> ImportOptions {
    ImportOptions {
        first_year: 2010,
        last_year: 2010,
        permanent_top: 1,
    }
}

fn page(results: Value, total_pages: u32) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "page": 1,
        "total_pages": total_pages,
        "total_results": 0,
        "results": results,
    }))
}

fn film(id: i64, title: &str, popularity: f64, language: &str) -> Value {
    json!({
        "id": id,
        "title": title,
        "original_title": title,
        "original_language": language,
        "release_date": "2010-07-15",
        "poster_path": format!("/{id}.jpg"),
        "genre_ids": [28, 878],
        "popularity": popularity,
        "vote_average": 8.4,
        "vote_count": 1000,
    })
}

async fn mock_genres(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/genre/movie/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "genres": [{"id": 28, "name": "Aksiyon"}, {"id": 878, "name": "Bilim-Kurgu"}]
        })))
        .mount(server)
        .await;
}

/// Turkish discover pass: one Turkish film. Matched before the general pass.
async fn mock_turkish_list(server: &MockServer, results: Value) {
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .and(query_param("with_original_language", "tr"))
        .respond_with(page(results, 1))
        .with_priority(1)
        .mount(server)
        .await;
}

fn inception_details() -> Value {
    let cast: Vec<Value> = (0..16)
        .map(|order| {
            json!({
                "id": 6000 + order,
                "name": format!("Actor {order}"),
                "credit_id": format!("cast-{order}"),
                "character": format!("Role {order}"),
                "order": order,
                "known_for_department": "Acting",
                "popularity": 10.0,
            })
        })
        .collect();
    json!({
        "id": 27205,
        "overview": "Rüya hırsızı Cobb...",
        "runtime": 148,
        "original_language": "en",
        "backdrop_path": "/backdrop.jpg",
        "credits": {
            "cast": cast,
            "crew": [
                {"id": 525, "name": "Christopher Nolan", "credit_id": "crew-director",
                 "job": "Director", "department": "Directing"},
                {"id": 9999, "name": "Some Gaffer", "credit_id": "crew-gaffer",
                 "job": "Gaffer", "department": "Lighting"}
            ]
        },
        "watch/providers": {"results": {
            "TR": {
                "link": "https://www.themoviedb.org/movie/27205/watch?locale=TR",
                "flatrate": [{"provider_id": 8, "provider_name": "Netflix",
                              "logo_path": "/netflix.jpg", "display_priority": 1}],
                "rent": [{"provider_id": 2, "provider_name": "Apple TV",
                          "logo_path": "/apple.jpg", "display_priority": 3}]
            },
            "US": {
                "buy": [{"provider_id": 2, "provider_name": "Apple TV",
                         "logo_path": "/apple.jpg", "display_priority": 3}]
            }
        }},
        "release_dates": {"results": [
            {"iso_3166_1": "US", "release_dates": [
                {"release_date": "2010-07-16T00:00:00.000Z", "type": 3}]},
            {"iso_3166_1": "TR", "release_dates": [
                {"release_date": "2010-07-30T00:00:00.000Z", "type": 3},
                {"release_date": "2010-12-01T00:00:00.000Z", "type": 5}]}
        ]}
    })
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn imports_the_film_list_and_the_permanent_details(db: PgPool) {
    let server = MockServer::start().await;
    mock_genres(&server).await;
    mock_turkish_list(&server, json!([film(265177, "Kış Uykusu", 5.0, "tr")])).await;
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .and(header(
            "Authorization",
            format!("Bearer {API_KEY}").as_str(),
        ))
        .and(query_param_is_missing("api_key"))
        .and(query_param("vote_count.gte", "20"))
        .and(query_param("with_runtime.gte", "40"))
        .and(query_param("include_adult", "false"))
        .and(query_param("primary_release_date.gte", "2010-01-01"))
        .and(query_param("primary_release_date.lte", "2010-12-31"))
        .respond_with(page(
            json!([
                film(27205, "Başlangıç", 80.0, "en"),
                film(1001, "Az bilinen film", 1.0, "en")
            ]),
            1,
        ))
        .with_priority(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/movie/27205"))
        .and(query_param(
            "append_to_response",
            "credits,watch/providers,release_dates",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(inception_details()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/movie/265177"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 265177,
            "overview": "",
            "runtime": 196,
            "original_language": "tr",
            "release_dates": {"results": [{"iso_3166_1": "TR", "release_dates": [
                {"release_date": "2014-06-13T00:00:00.000Z", "type": 3}]}]}
        })))
        .mount(&server)
        .await;

    let report = initial_import(&db, &client(&server), &options())
        .await
        .unwrap();

    assert_eq!(report.details, 2);
    assert_eq!(report.details_failed, 0);

    // The film list holds every film, with title, year, poster and genres.
    let films: Vec<(i64, String, Option<String>, Vec<i32>)> =
        sqlx::query_as("SELECT id, title, poster_path, genre_ids FROM catalog.films ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(films.len(), 3);
    assert_eq!(films[1].0, 27205);
    assert_eq!(films[1].1, "Başlangıç");
    assert_eq!(films[1].2.as_deref(), Some("/27205.jpg"));
    assert_eq!(films[1].3, vec![28, 878]);

    let genre: String = sqlx::query_scalar("SELECT name FROM catalog.genres WHERE id = 878")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(genre, "Bilim-Kurgu");

    // Permanent details: the most popular film and the Turkish film, not the obscure one.
    let details: Vec<(i64, bool, Option<i32>)> = sqlx::query_as(
        "SELECT film_id, permanent, runtime_minutes FROM catalog.film_details ORDER BY film_id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        details,
        vec![(27205, true, Some(148)), (265177, true, Some(196))]
    );

    // Main cast (15 of 16) and key crew (the director, not the gaffer).
    let cast: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM catalog.credits WHERE film_id = 27205 AND kind = 'cast'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(cast, 15);
    let crew: Vec<(i64, Option<String>)> = sqlx::query_as(
        "SELECT person_id, job FROM catalog.credits WHERE film_id = 27205 AND kind = 'crew'",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(crew, vec![(525, Some("Director".to_owned()))]);

    // Watch providers per country, flatrate shown as stream.
    let providers: Vec<(String, String, i32)> = sqlx::query_as(
        "SELECT country::text, kind, provider_id FROM catalog.film_providers
         WHERE film_id = 27205 ORDER BY country, kind",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        providers,
        vec![
            ("TR".to_owned(), "rent".to_owned(), 2),
            ("TR".to_owned(), "stream".to_owned(), 8),
            ("US".to_owned(), "buy".to_owned(), 2),
        ]
    );

    // Turkish release dates: the theatrical one.
    let releases: Vec<(i64, String, i16)> = sqlx::query_as(
        "SELECT film_id, release_date::text, release_type FROM catalog.releases_tr ORDER BY film_id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        releases,
        vec![
            (27205, "2010-07-30".to_owned(), 3),
            (265177, "2014-06-13".to_owned(), 3)
        ]
    );

    // The run is recorded.
    let run: (String, i32, Option<String>) = sqlx::query_as(
        "SELECT status, films_upserted, error FROM catalog.import_runs WHERE kind = 'initial'",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(run, ("succeeded".to_owned(), 3, None));

    // Running again updates the same rows instead of failing or duplicating them.
    initial_import(&db, &client(&server), &options())
        .await
        .unwrap();
    let films: i64 = sqlx::query_scalar("SELECT count(*) FROM catalog.films")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(films, 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn splits_a_year_with_too_many_pages_into_months(db: PgPool) {
    let server = MockServer::start().await;
    mock_genres(&server).await;
    mock_turkish_list(&server, json!([])).await;
    // The whole year has more pages than TMDB returns.
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .and(query_param("primary_release_date.gte", "2010-01-01"))
        .and(query_param("primary_release_date.lte", "2010-12-31"))
        .respond_with(page(json!([]), 501))
        .with_priority(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .respond_with(page(json!([film(27205, "Başlangıç", 80.0, "en")]), 1))
        .with_priority(3)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/movie/27205"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 27205})))
        .mount(&server)
        .await;

    initial_import(&db, &client(&server), &options())
        .await
        .unwrap();

    let requests = server.received_requests().await.unwrap();
    let february = requests.iter().any(|request| {
        request
            .url
            .query_pairs()
            .any(|(key, value)| key == "primary_release_date.lte" && value == "2010-02-28")
    });
    assert!(february, "the year is asked again month by month");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn retries_when_tmdb_answers_too_many_requests(db: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/genre/movie/list"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0"))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    mock_genres(&server).await;
    mock_turkish_list(&server, json!([])).await;
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .respond_with(page(json!([]), 1))
        .mount(&server)
        .await;

    let report = initial_import(&db, &client(&server), &options())
        .await
        .unwrap();
    assert_eq!(report.films, 0);

    let genre_requests = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|request| request.url.path() == "/genre/movie/list")
        .count();
    assert_eq!(genre_requests, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn records_a_failed_run_when_tmdb_is_down(db: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let result = initial_import(&db, &client(&server), &options()).await;
    assert!(result.is_err());

    let run: (String, Option<String>, bool) =
        sqlx::query_as("SELECT status, error, finished_at IS NOT NULL FROM catalog.import_runs")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(run.0, "failed");
    assert!(run.2);
    let error = run.1.unwrap();
    assert!(error.contains("503"), "{error}");
    assert!(!error.contains(API_KEY), "the API key is never recorded");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_whose_details_fail_does_not_stop_the_import(db: PgPool) {
    let server = MockServer::start().await;
    mock_genres(&server).await;
    mock_turkish_list(&server, json!([film(265177, "Kış Uykusu", 5.0, "tr")])).await;
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .respond_with(page(json!([film(27205, "Başlangıç", 80.0, "en")]), 1))
        .with_priority(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/movie/27205"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/movie/265177"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 265177})))
        .mount(&server)
        .await;

    let report = initial_import(&db, &client(&server), &options())
        .await
        .unwrap();
    assert_eq!(report.details, 1);
    assert_eq!(report.details_failed, 1);

    let details: Vec<i64> = sqlx::query_scalar("SELECT film_id FROM catalog.film_details")
        .fetch_all(&db)
        .await
        .unwrap();
    assert_eq!(details, vec![265177]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_network_error_never_records_or_shows_the_token(db: PgPool) {
    // Nothing listens on this port, so the request fails before any HTTP status.
    let mut config = TmdbConfig::new(API_KEY);
    config.base_url = "http://127.0.0.1:9".to_owned();
    config.retry_base_delay = Duration::from_millis(1);
    let tmdb = TmdbClient::new(config).unwrap();

    let error = initial_import(&db, &tmdb, &options()).await.unwrap_err();
    for text in [error.to_string(), format!("{error:?}")] {
        assert!(!text.contains(API_KEY), "{text}");
    }

    let stored: String =
        sqlx::query_scalar("SELECT error FROM catalog.import_runs WHERE status = 'failed'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(!stored.contains(API_KEY), "{stored}");
}

/// Two writers that lock shared watch-provider rows in opposite orders deadlock, and
/// PostgreSQL aborts one of them. Seen on staging, where the import stores eight films at once
/// against a remote database. Here a second transaction holds provider 2, the import of a film
/// that lists provider 8 before provider 2 starts, and the transaction then asks for provider 8.
/// Writing the rows in id order makes the import wait for provider 2 before it holds anything.
#[sqlx::test(migrations = "../../db/migrations")]
async fn stores_shared_providers_in_id_order_so_parallel_writers_do_not_deadlock(db: PgPool) {
    sqlx::query(
        "INSERT INTO catalog.providers (id, name, logo_path, display_priority)
         VALUES (2, 'Apple TV', '/apple.jpg', 3), (8, 'Netflix', '/netflix.jpg', 1)",
    )
    .execute(&db)
    .await
    .unwrap();

    let server = MockServer::start().await;
    mock_genres(&server).await;
    mock_turkish_list(&server, json!([])).await;
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .respond_with(page(json!([film(27205, "Başlangıç", 80.0, "en")]), 1))
        .with_priority(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/movie/27205"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 27205,
            "watch/providers": {"results": {"TR": {"flatrate": [
                {"provider_id": 8, "provider_name": "Netflix",
                 "logo_path": "/netflix.jpg", "display_priority": 1},
                {"provider_id": 2, "provider_name": "Apple TV",
                 "logo_path": "/apple.jpg", "display_priority": 3}
            ]}}}
        })))
        .mount(&server)
        .await;

    let mut other = db.begin().await.unwrap();
    sqlx::query("UPDATE catalog.providers SET display_priority = 4 WHERE id = 2")
        .execute(&mut *other)
        .await
        .unwrap();

    let import = tokio::spawn({
        let db = db.clone();
        let tmdb = client(&server);
        async move { initial_import(&db, &tmdb, &options()).await }
    });

    // Wait until the import is blocked on a provider row.
    let mut blocked = false;
    for _ in 0..200 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        if waiting > 0 {
            blocked = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(blocked, "the import waits for provider 2");

    sqlx::query("UPDATE catalog.providers SET display_priority = 2 WHERE id = 8")
        .execute(&mut *other)
        .await
        .expect("the other writer is not chosen as a deadlock victim");
    other.commit().await.unwrap();

    let report = import.await.unwrap().unwrap();
    assert_eq!(report.details, 1);
    assert_eq!(
        report.details_failed, 0,
        "the import is not a deadlock victim"
    );

    let providers: Vec<i32> = sqlx::query_scalar(
        "SELECT provider_id FROM catalog.film_providers WHERE film_id = 27205 ORDER BY provider_id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(providers, vec![2, 8]);
}

/// Waits until a query of this test database waits for a lock held by another transaction.
async fn wait_for_a_lock(db: &PgPool) -> bool {
    for _ in 0..200 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(db)
        .await
        .unwrap();
        if waiting > 0 {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    false
}

/// Inserts a film in `tx` without committing it, as the upcoming sync does in its transaction.
async fn insert_uncommitted_film(tx: &mut sqlx::PgConnection, id: i64) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title)
         VALUES ($1, 'Other', 'Other')",
    )
    .bind(id)
    .execute(tx)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn stores_the_film_list_in_id_order_so_parallel_writers_do_not_deadlock(db: PgPool) {
    let server = MockServer::start().await;
    mock_genres(&server).await;
    mock_turkish_list(&server, json!([])).await;
    // TMDB lists 102 before 101.
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .respond_with(page(
            json!([
                film(102, "İkinci", 90.0, "en"),
                film(101, "Birinci", 80.0, "en")
            ]),
            1,
        ))
        .with_priority(2)
        .mount(&server)
        .await;

    let mut other = db.begin().await.unwrap();
    insert_uncommitted_film(&mut other, 101).await;

    let import = tokio::spawn({
        let db = db.clone();
        let tmdb = client(&server);
        async move { initial_import(&db, &tmdb, &options()).await }
    });
    assert!(wait_for_a_lock(&db).await, "the import waits for film 101");

    // In TMDB's order the import would hold 102 by now, and this insert would close a cycle.
    insert_uncommitted_film(&mut other, 102).await;
    other.commit().await.unwrap();

    let report = import
        .await
        .unwrap()
        .expect("the import is not a deadlock victim");
    assert_eq!(report.films, 2);
    let titles: Vec<String> = sqlx::query_scalar("SELECT title FROM catalog.films ORDER BY id")
        .fetch_all(&db)
        .await
        .unwrap();
    assert_eq!(titles, vec!["Birinci", "İkinci"]);
}
