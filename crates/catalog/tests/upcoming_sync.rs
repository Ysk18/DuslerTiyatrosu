//! The nightly upcoming sync (WBS-6.1, FR-06.1, FR-06.8; design
//! `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md` §3–§4) against a
//! mocked TMDB and a fixed "today".

use std::time::Duration;

use catalog::{
    AnyText, CatalogService, FilmTextScreen, ImportError, TmdbClient, TmdbConfig, UpcomingReport,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use time::{Date, Month};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param, query_param_is_missing},
};

fn client(server: &MockServer) -> TmdbClient {
    let mut config = TmdbConfig::new("test-key");
    config.base_url = server.uri();
    config.requests_per_second = 1000;
    config.retry_base_delay = Duration::from_millis(1);
    TmdbClient::new(config).unwrap()
}

/// The sync with a screen that refuses nothing.
async fn upcoming_sync(
    db: &PgPool,
    tmdb: &TmdbClient,
    today: Date,
) -> Result<UpcomingReport, ImportError> {
    catalog::upcoming_sync(db, tmdb, today, &AnyText).await
}

fn today() -> Date {
    Date::from_calendar_date(2026, Month::November, 25).unwrap()
}

fn tomorrow() -> Date {
    today().next_day().unwrap()
}

fn page(results: Vec<Value>, total_pages: u32) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "page": 1,
        "total_pages": total_pages,
        "total_results": 0,
        "results": results,
    }))
}

fn listed(id: i64) -> Value {
    json!({
        "id": id,
        "title": format!("Film {id}"),
        "original_title": format!("Film {id}"),
        "release_date": "2026-12-10",
        "poster_path": format!("/{id}.jpg"),
        "genre_ids": [28],
        "popularity": 50.0,
        "vote_average": 0.0,
        "vote_count": 0,
    })
}

/// `/movie/{id}` released on 10 December, with a Turkish theatrical date (or none) and the given
/// votes.
fn details(id: i64, turkish_date: Option<&str>, vote_count: i32) -> Value {
    released(id, "2026-12-10", turkish_date, vote_count)
}

fn released(id: i64, primary: &str, turkish_date: Option<&str>, vote_count: i32) -> Value {
    let releases: Vec<Value> = turkish_date
        .map(|date| {
            vec![json!({"iso_3166_1": "TR", "release_dates": [
                {"release_date": format!("{date}T00:00:00.000Z"), "type": 3}]})]
        })
        .unwrap_or_default();
    json!({
        "id": id,
        "title": format!("Film {id}"),
        "original_title": format!("Film {id}"),
        "release_date": primary,
        "poster_path": format!("/{id}.jpg"),
        "genres": [{"id": 28, "name": "Aksiyon"}],
        "popularity": 60.0,
        "vote_average": 7.0,
        "vote_count": vote_count,
        "overview": "",
        "runtime": 0,
        "credits": {"cast": [], "crew": []},
        "watch/providers": {"results": {}},
        "release_dates": {"results": releases},
    })
}

/// Turkish theatrical releases from today to 30 days ahead (design §3).
async fn mock_turkish(server: &MockServer, results: Vec<Value>, total_pages: u32) {
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .and(query_param("region", "TR"))
        .and(query_param("with_release_type", "3|2"))
        .and(query_param("release_date.gte", "2026-11-25"))
        .and(query_param("release_date.lte", "2026-12-25"))
        .and(query_param("sort_by", "popularity.desc"))
        .and(query_param_is_missing("vote_count.gte"))
        .respond_with(page(results, total_pages))
        .mount(server)
        .await;
}

/// The world's most popular films out from today to 30 days ahead.
async fn mock_world(server: &MockServer, results: Vec<Value>, total_pages: u32) {
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .and(query_param_is_missing("region"))
        .and(query_param("primary_release_date.gte", "2026-11-25"))
        .and(query_param("primary_release_date.lte", "2026-12-25"))
        .and(query_param("sort_by", "popularity.desc"))
        .and(query_param_is_missing("vote_count.gte"))
        .and(query_param_is_missing("with_runtime.gte"))
        .respond_with(page(results, total_pages))
        .mount(server)
        .await;
}

async fn mock_details(server: &MockServer, id: i64, body: Value) {
    Mock::given(method("GET"))
        .and(path(format!("/movie/{id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

/// `(film_id, listed, added_by_sync)` of every tracked film, by id.
async fn tracked(db: &PgPool) -> Vec<(i64, bool, bool)> {
    sqlx::query_as(
        "SELECT film_id, listed, added_by_sync FROM catalog.upcoming_films ORDER BY film_id",
    )
    .fetch_all(db)
    .await
    .unwrap()
}

async fn turkish_date(db: &PgPool, id: i64) -> Option<Date> {
    sqlx::query_scalar("SELECT release_date FROM catalog.releases_tr WHERE film_id = $1")
        .bind(id)
        .fetch_optional(db)
        .await
        .unwrap()
}

async fn insert_film(db: &PgPool, id: i64, release_date: &str) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date, vote_count)
         VALUES ($1, 'Old', 'Old', $2::date, 500)",
    )
    .bind(id)
    .bind(release_date)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn lists_turkish_releases_and_the_world_top_each_once(db: PgPool) {
    let server = MockServer::start().await;
    mock_turkish(&server, vec![listed(1), listed(2)], 1).await;
    mock_world(&server, vec![listed(2), listed(3)], 1).await;
    mock_details(&server, 1, details(1, Some("2026-12-04"), 0)).await;
    mock_details(&server, 2, details(2, Some("2026-12-11"), 0)).await;
    mock_details(&server, 3, details(3, None, 0)).await;

    let report = upcoming_sync(&db, &client(&server), today()).await.unwrap();

    assert_eq!(report.listed, 3);
    assert_eq!(report.added, 3);
    assert_eq!(report.refreshed, 3);
    assert_eq!(
        tracked(&db).await,
        vec![(1, true, true), (2, true, true), (3, true, true)]
    );
    assert_eq!(
        turkish_date(&db, 1).await,
        Date::from_calendar_date(2026, Month::December, 4).ok()
    );
    assert_eq!(turkish_date(&db, 3).await, None);
    // Details of a film the sync added are kept (§4.1).
    let permanent: Vec<bool> =
        sqlx::query_scalar("SELECT permanent FROM catalog.film_details ORDER BY film_id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(permanent, vec![true, true, true]);
    let run: (String, String) = sqlx::query_as("SELECT kind, status FROM catalog.import_runs")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(run, ("upcoming".to_owned(), "succeeded".to_owned()));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn takes_at_most_fifty_films_of_each_list(db: PgPool) {
    let server = MockServer::start().await;
    mock_turkish(&server, vec![], 1).await;
    // Every page answers 20 films with new ids from the page number.
    for page_number in 1..=5_i64 {
        let films: Vec<Value> = (0..20).map(|i| listed(page_number * 100 + i)).collect();
        Mock::given(method("GET"))
            .and(path("/discover/movie"))
            .and(query_param_is_missing("region"))
            .and(query_param("page", page_number.to_string().as_str()))
            .respond_with(page(films, 5))
            .mount(&server)
            .await;
    }
    Mock::given(method("GET"))
        .and(wiremock::matchers::path_regex(r"^/movie/\d+$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(details(0, None, 0)))
        .mount(&server)
        .await;

    let report = upcoming_sync(&db, &client(&server), today()).await.unwrap();

    assert_eq!(report.listed, 50);
    let pages_asked = server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| {
            r.url.path() == "/discover/movie" && !r.url.query().unwrap_or("").contains("region")
        })
        .count();
    assert_eq!(pages_asked, 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_already_in_the_catalogue_is_not_marked_added(db: PgPool) {
    insert_film(&db, 1, "2026-12-10").await;
    let server = MockServer::start().await;
    mock_turkish(&server, vec![listed(1)], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 1, details(1, Some("2026-12-10"), 500)).await;

    let report = upcoming_sync(&db, &client(&server), today()).await.unwrap();

    assert_eq!(report.added, 0);
    assert_eq!(tracked(&db).await, vec![(1, true, false)]);
    let permanent: bool =
        sqlx::query_scalar("SELECT permanent FROM catalog.film_details WHERE film_id = 1")
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(!permanent);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_that_left_the_list_stays_tracked_and_follows_a_moved_date(db: PgPool) {
    // FR-06.8: someone may have it on their watchlist, so its date must stay current.
    let server = MockServer::start().await;
    mock_turkish(&server, vec![listed(1)], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 1, details(1, Some("2026-12-10"), 0)).await;
    upcoming_sync(&db, &client(&server), today()).await.unwrap();

    server.reset().await;
    mock_turkish(&server, vec![], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 1, details(1, Some("2026-12-20"), 40)).await;
    let report = upcoming_sync(&db, &client(&server), today()).await.unwrap();

    assert_eq!(report.listed, 0);
    assert_eq!(report.refreshed, 1);
    assert_eq!(tracked(&db).await, vec![(1, false, true)]);
    assert_eq!(
        turkish_date(&db, 1).await,
        Date::from_calendar_date(2026, Month::December, 20).ok()
    );
    // The refresh also updates the film row, so the clean-up sees the votes (§4.1).
    let votes: i32 = sqlx::query_scalar("SELECT vote_count FROM catalog.films WHERE id = 1")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(votes, 40);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_it_did_not_add_is_tracked_until_its_date_has_passed(db: PgPool) {
    insert_film(&db, 1, "2026-11-25").await;
    let server = MockServer::start().await;
    mock_turkish(&server, vec![listed(1)], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 1, released(1, "2026-11-25", None, 500)).await;
    upcoming_sync(&db, &client(&server), today()).await.unwrap();

    server.reset().await;
    // The next night: both lists are empty.
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .respond_with(page(vec![], 1))
        .mount(&server)
        .await;
    mock_details(&server, 1, released(1, "2026-11-25", None, 500)).await;
    upcoming_sync(&db, &client(&server), tomorrow())
        .await
        .unwrap();

    // Released yesterday (25 Nov), no longer listed, not added by the sync: no longer tracked.
    assert_eq!(tracked(&db).await, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_list_keeps_the_previous_one(db: PgPool) {
    let server = MockServer::start().await;
    mock_turkish(&server, vec![listed(1)], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 1, details(1, Some("2026-12-10"), 0)).await;
    upcoming_sync(&db, &client(&server), today()).await.unwrap();

    server.reset().await;
    Mock::given(method("GET"))
        .and(path("/discover/movie"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    assert!(
        upcoming_sync(&db, &client(&server), tomorrow())
            .await
            .is_err()
    );

    assert_eq!(tracked(&db).await, vec![(1, true, true)]);
    let statuses: Vec<String> =
        sqlx::query_scalar("SELECT status FROM catalog.import_runs ORDER BY started_at")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(statuses, vec!["succeeded", "failed"]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_film_is_skipped(db: PgPool) {
    let server = MockServer::start().await;
    mock_turkish(&server, vec![listed(1), listed(2)], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 1, details(1, Some("2026-12-10"), 0)).await;
    Mock::given(method("GET"))
        .and(path("/movie/2"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    let report = upcoming_sync(&db, &client(&server), today()).await.unwrap();

    assert_eq!(report.listed, 2);
    assert_eq!(report.refreshed, 1);
    assert_eq!(report.refresh_failed, 1);
    assert_eq!(tracked(&db).await, vec![(1, true, true), (2, true, true)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_service_runs_the_sync_once_a_day(db: PgPool) {
    // Checked every hour (§8): it runs only when the last successful run is a day old.
    let server = MockServer::start().await;
    mock_turkish(&server, vec![listed(1)], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 1, details(1, None, 0)).await;
    let service = CatalogService::new(db.clone())
        .with_tmdb(client(&server), catalog::OnDemandFetch::default());

    assert!(
        service
            .sync_upcoming_if_due(today())
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        service
            .sync_upcoming_if_due(today())
            .await
            .unwrap()
            .is_none()
    );

    // Without TMDB there is nothing to sync.
    let offline = CatalogService::new(db);
    assert!(
        offline
            .sync_upcoming_if_due(today())
            .await
            .unwrap()
            .is_none()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn saves_the_list_in_id_order_so_parallel_writers_do_not_deadlock(db: PgPool) {
    let server = MockServer::start().await;
    // TMDB lists 102 before 101.
    mock_turkish(&server, vec![listed(102), listed(101)], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 101, details(101, None, 0)).await;
    mock_details(&server, 102, details(102, None, 0)).await;

    // Another writer (the initial import) is inserting 101 and has not committed yet.
    let mut other = db.begin().await.unwrap();
    let insert =
        "INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'Other', 'Other')";
    sqlx::query(insert)
        .bind(101_i64)
        .execute(&mut *other)
        .await
        .unwrap();

    let sync = tokio::spawn({
        let db = db.clone();
        let tmdb = client(&server);
        async move { upcoming_sync(&db, &tmdb, today()).await }
    });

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
    assert!(blocked, "the sync waits for film 101");

    // In TMDB's order the sync would hold 102 by now, and this insert would close a cycle.
    sqlx::query(insert)
        .bind(102_i64)
        .execute(&mut *other)
        .await
        .expect("the other writer is not chosen as a deadlock victim");
    other.commit().await.unwrap();

    let report = sync
        .await
        .unwrap()
        .expect("the sync is not a deadlock victim");
    assert_eq!(report.listed, 2);
    // The other writer added both films first, so the sync tracks them without adding them.
    assert_eq!(
        tracked(&db).await,
        vec![(101, true, false), (102, true, false)]
    );
}

/// Refuses text with the word "kumar".
struct NoGambling;

impl FilmTextScreen for NoGambling {
    fn allows(&self, text: &str) -> bool {
        !text.to_lowercase().contains("kumar")
    }
}

fn with(mut film: Value, field: &str, text: &str) -> Value {
    film[field] = json!(text);
    film
}

/// Anyone can add a film to TMDB (SR-36), so its text is checked like a user's.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_with_refused_text_is_neither_listed_nor_stored(db: PgPool) {
    let server = MockServer::start().await;
    let films = vec![
        listed(1),
        with(listed(2), "title", "Kumar Sitesi"),
        with(listed(3), "original_title", "KUMAR"),
        with(listed(4), "overview", "En iyi kumar burada"),
    ];
    mock_turkish(&server, films, 1).await;
    mock_world(&server, vec![with(listed(5), "title", "Kumar")], 1).await;
    for id in 1..=5 {
        mock_details(&server, id, details(id, None, 0)).await;
    }

    let report = catalog::upcoming_sync(&db, &client(&server), today(), &NoGambling)
        .await
        .unwrap();

    assert_eq!((report.listed, report.refused), (1, 4));
    assert_eq!(tracked(&db).await, vec![(1, true, true)]);
    let stored: Vec<i64> = sqlx::query_scalar("SELECT id FROM catalog.films")
        .fetch_all(&db)
        .await
        .unwrap();
    assert_eq!(stored, vec![1]);
}

/// The text can be changed at TMDB after the film was listed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn refused_text_never_replaces_the_stored_one_and_unlists_the_film(db: PgPool) {
    let server = MockServer::start().await;
    mock_turkish(&server, vec![listed(1), listed(2)], 1).await;
    mock_world(&server, vec![], 1).await;
    mock_details(&server, 1, details(1, None, 0)).await;
    mock_details(&server, 2, details(2, None, 0)).await;
    catalog::upcoming_sync(&db, &client(&server), today(), &NoGambling)
        .await
        .unwrap();

    server.reset().await;
    mock_turkish(&server, vec![listed(1), listed(2)], 1).await;
    mock_world(&server, vec![], 1).await;
    let changed = with(details(1, None, 0), "title", "Yeni Film");
    mock_details(&server, 1, with(changed, "overview", "Kumar oyna")).await;
    mock_details(&server, 2, details(2, None, 0)).await;
    let report = catalog::upcoming_sync(&db, &client(&server), today(), &NoGambling)
        .await
        .unwrap();

    assert_eq!((report.refreshed, report.refused), (1, 1));
    assert_eq!(tracked(&db).await, vec![(1, false, true), (2, true, true)]);
    let (title, overview): (String, String) = sqlx::query_as(
        "SELECT f.title, d.overview
         FROM catalog.films f JOIN catalog.film_details d ON d.film_id = f.id WHERE f.id = 1",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!((title.as_str(), overview.as_str()), ("Film 1", ""));
}
