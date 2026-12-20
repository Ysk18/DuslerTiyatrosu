//! The film API use cases (WBS-5.2): search, filters, film and person pages, with TMDB mocked
//! by `wiremock` for the details fetched on the first opening (FR-05.14).

use std::time::Duration;

use catalog::{
    CatalogService, FetchClient, OnDemandFetch, Platform, TmdbClient, TmdbConfig, UpcomingRelease,
    WatchKind,
};
use kernel::{AppError, FilmId, PersonId};
use serde_json::json;
use sqlx::PgPool;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

fn client(server: &MockServer) -> TmdbClient {
    let mut config = TmdbConfig::new("test-token");
    config.base_url = server.uri();
    config.requests_per_second = 1000;
    config.retry_base_delay = Duration::from_millis(1);
    TmdbClient::new(config).unwrap()
}

fn with_tmdb(db: PgPool, server: &MockServer, on_demand: OnDemandFetch) -> CatalogService {
    CatalogService::new(db).with_tmdb(client(server), on_demand)
}

/// A caller whose address is not known: they all share one client's budget.
fn anyone() -> FetchClient {
    FetchClient::default()
}

fn pairs(query: &[(&str, &str)]) -> Vec<(String, String)> {
    query
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

async fn titles(service: &CatalogService, query: &[(&str, &str)]) -> Vec<String> {
    service
        .search_films(&pairs(query))
        .await
        .unwrap()
        .films
        .into_iter()
        .map(|film| film.original_title)
        .collect()
}

/// Inception (2010) and Interstellar (2014) by Nolan with stored details; The Dark Knight
/// (2008) with DiCaprio-free cast; Kış Uykusu (2014) Turkish, list only; a film without details.
async fn seed(db: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.genres (id, name) VALUES
             (28, 'Aksiyon'), (878, 'Bilim-Kurgu'), (18, 'Dram'), (80, 'Suç');
         INSERT INTO catalog.films (id, title, original_title, release_date, poster_path, genre_ids, popularity)
         VALUES (27205, 'Başlangıç', 'Inception', '2010-07-15', '/inception.jpg', '{28,878}', 80),
                (157336, 'Yıldızlararası', 'Interstellar', '2014-11-05', '/interstellar.jpg', '{18,878}', 90),
                (155, 'Kara Şövalye', 'The Dark Knight', '2008-07-16', NULL, '{18,28,80}', 70),
                (265177, 'Kış Uykusu', 'Kış Uykusu', '2014-06-13', NULL, '{18}', 5),
                (1001, 'Az Bilinen', 'Little Known', '1999-01-01', NULL, '{18}', 1);
         INSERT INTO catalog.film_details (film_id, overview, runtime_minutes, permanent) VALUES
             (27205, 'Rüya hırsızı Cobb...', 148, true),
             (157336, 'Uzay yolculuğu...', 169, true),
             (155, 'Joker...', 152, true);
         INSERT INTO catalog.people (id, name, popularity, known_for_department) VALUES
             (525, 'Christopher Nolan', 10, 'Directing'),
             (6193, 'Leonardo DiCaprio', 30, 'Acting'),
             (1892, 'Matt Damon', 20, 'Acting'),
             (3894, 'Christian Bale', 25, 'Acting');
         INSERT INTO catalog.credits (id, film_id, person_id, kind, character, department, job, position) VALUES
             ('d1', 27205, 525, 'crew', NULL, 'Directing', 'Director', 0),
             ('d2', 157336, 525, 'crew', NULL, 'Directing', 'Director', 0),
             ('d3', 155, 525, 'crew', NULL, 'Directing', 'Director', 0),
             ('c1', 27205, 6193, 'cast', 'Cobb', NULL, NULL, 0),
             ('c2', 157336, 1892, 'cast', 'Mann', NULL, NULL, 3),
             ('c3', 155, 3894, 'cast', 'Bruce Wayne', NULL, NULL, 0),
             ('c4', 27205, 1892, 'cast', NULL, NULL, NULL, 9);
         INSERT INTO catalog.providers (id, name) VALUES
             (8, 'Netflix'), (1796, 'Netflix basic with Ads'), (2, 'Apple TV'),
             (350, 'Apple TV Plus'), (11, 'MUBI'), (1825, 'HBO Max Amazon Channel'),
             (119, 'Amazon Prime Video');
         INSERT INTO catalog.film_providers (film_id, country, kind, provider_id) VALUES
             (27205, 'TR', 'stream', 8), (27205, 'TR', 'stream', 1796), (27205, 'TR', 'rent', 2),
             (27205, 'TR', 'buy', 2), (27205, 'TR', 'stream', 350), (27205, 'TR', 'stream', 11),
             (27205, 'TR', 'stream', 1825), (27205, 'DE', 'stream', 119);",
    )
    .execute(db)
    .await
    .unwrap();
}

// --- search and filters (FR-05.5, FR-05.6) ---------------------------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn search_finds_full_and_partial_titles_and_typos(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    assert_eq!(titles(&service, &[("q", "Inception")]).await, ["Inception"]);
    assert_eq!(titles(&service, &[("q", "başlan")]).await, ["Inception"]);
    assert_eq!(
        titles(&service, &[("q", "Interstelar")]).await,
        ["Interstellar"]
    );
    assert!(titles(&service, &[("q", "zzzzqqq")]).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn search_takes_percent_and_underscore_literally(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    assert!(titles(&service, &[("q", "%")]).await.is_empty());
    assert!(titles(&service, &[("q", "_")]).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn without_text_the_most_popular_come_first(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    assert_eq!(
        titles(&service, &[]).await,
        [
            "Interstellar",
            "Inception",
            "The Dark Knight",
            "Kış Uykusu",
            "Little Known"
        ]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn each_filter_and_a_combination_keep_only_matching_films(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    // Any selected genre is enough (the design's "any of").
    assert_eq!(
        titles(&service, &[("genre", "80"), ("genre", "878")]).await,
        ["Interstellar", "Inception", "The Dark Knight"]
    );
    assert_eq!(
        titles(&service, &[("genre", "28,80")]).await,
        ["Inception", "The Dark Knight"]
    );
    // A single year and a range.
    assert_eq!(
        titles(&service, &[("year_from", "2014"), ("year_to", "2014")]).await,
        ["Interstellar", "Kış Uykusu"]
    );
    assert_eq!(
        titles(&service, &[("year_to", "2009")]).await,
        ["The Dark Knight", "Little Known"]
    );
    // Director and actor.
    assert_eq!(
        titles(&service, &[("director", "525")]).await,
        ["Interstellar", "Inception", "The Dark Knight"]
    );
    assert_eq!(
        titles(&service, &[("actor", "1892")]).await,
        ["Interstellar", "Inception"]
    );
    // Search text with filters.
    assert_eq!(
        titles(
            &service,
            &[("q", "in"), ("director", "525"), ("year_from", "2010")]
        )
        .await,
        ["Inception", "Interstellar"]
    );
}

/// One or two letters are in nearly every title, so "anywhere in the text" would read the whole
/// film list (SR-26): one character is a whole title, two start a word.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_very_short_search_matches_whole_titles_and_word_starts(db: PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title, popularity) VALUES
             (1, 'M', 'M', 1), (2, 'Yukarı Bak', 'Up', 1), (3, 'Upgrade', 'Upgrade', 9),
             (4, 'Giddy Up', 'Giddy Up', 5), (5, 'Süper Komşular', 'Supermarket', 99);
         INSERT INTO catalog.people (id, name) VALUES
             (1, 'Christopher Nolan'), (2, 'Noomi Rapace'), (3, 'Adriano Celentano');",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);

    assert_eq!(titles(&service, &[("q", "m")]).await, ["M"]);
    assert_eq!(
        titles(&service, &[("q", "up")]).await,
        ["Up", "Giddy Up", "Upgrade"]
    );
    // Three characters are found anywhere again.
    assert_eq!(titles(&service, &[("q", "per")]).await, ["Supermarket"]);

    let mut people: Vec<String> = service
        .search_people("no", None)
        .await
        .unwrap()
        .into_iter()
        .map(|person| person.name)
        .collect();
    people.sort();
    assert_eq!(people, ["Christopher Nolan", "Noomi Rapace"]);
    assert!(service.search_people("o", None).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn results_come_in_pages_of_twenty(db: PgPool) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, popularity)
         SELECT n, 'Film ' || n, 'Film ' || n, n FROM generate_series(1, 45) AS n",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);

    let first = service.search_films(&pairs(&[])).await.unwrap();
    assert_eq!(first.films.len(), 20);
    assert_eq!(first.films[0].id, FilmId(45));
    assert!(first.has_more);

    let last = service
        .search_films(&pairs(&[("page", "3")]))
        .await
        .unwrap();
    assert_eq!(last.films.len(), 5);
    assert_eq!(last.page, 3);
    assert!(!last.has_more);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn invalid_search_parameters_are_refused(db: PgPool) {
    let service = CatalogService::new(db);
    let long = "a".repeat(101);
    for query in [
        vec![("page", "0")],
        vec![("page", "51")],
        vec![("year_from", "2015"), ("year_to", "2010")],
        vec![("year_from", "abc")],
        vec![("genre", "action")],
        vec![("director", "-3")],
        vec![("q", long.as_str())],
    ] {
        let error = service.search_films(&pairs(&query)).await.unwrap_err();
        assert!(matches!(error, AppError::Validation(_)), "{query:?}");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn people_search_finds_names_best_match_first(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let people = service.search_people("nolan", None).await.unwrap();
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].id, PersonId(525));
    assert_eq!(people[0].known_for_department.as_deref(), Some("Directing"));

    let christians = service.search_people("christ", None).await.unwrap();
    assert_eq!(christians.len(), 2);

    assert!(matches!(
        service.search_people("  ", None).await,
        Err(AppError::Validation(_))
    ));
}

/// The Director and Actor filters offer only people the filter can find films for, whatever
/// TMDB knows them for.
#[sqlx::test(migrations = "../../db/migrations")]
async fn people_search_can_ask_for_directors_or_actors(db: PgPool) {
    seed(&db).await;
    sqlx::raw_sql(
        "INSERT INTO catalog.credits (id, film_id, person_id, kind, department, job)
         VALUES ('d4', 155, 1892, 'crew', 'Directing', 'Director')",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);
    let names = async |text: &str, role| -> Vec<String> {
        let people = service.search_people(text, Some(role)).await.unwrap();
        people.into_iter().map(|person| person.name).collect()
    };

    assert_eq!(
        names("dicaprio", catalog::PersonRole::Director).await,
        [""; 0]
    );
    assert_eq!(
        names("dicaprio", catalog::PersonRole::Actor).await,
        ["Leonardo DiCaprio"]
    );
    assert_eq!(names("nolan", catalog::PersonRole::Actor).await, [""; 0]);
    // Known for acting, and directed a film here.
    assert_eq!(
        names("damon", catalog::PersonRole::Director).await,
        ["Matt Damon"]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn genres_are_listed_by_name(db: PgPool) {
    seed(&db).await;
    let names: Vec<String> = CatalogService::new(db)
        .genres()
        .await
        .unwrap()
        .into_iter()
        .map(|genre| genre.name)
        .collect();
    assert_eq!(names, ["Aksiyon", "Bilim-Kurgu", "Dram", "Suç"]);
}

// --- film page (FR-05.3, FR-05.7, FR-05.11, FR-05.14, NFR-21) --------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn stored_details_are_shown_without_calling_tmdb(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let service = with_tmdb(db, &server, OnDemandFetch::default());

    let page = service
        .film_page(FilmId(27205), None, &anyone())
        .await
        .unwrap();
    assert_eq!(page.film.title, "Başlangıç");
    assert_eq!(page.film.runtime_minutes, Some(148));
    assert_eq!(page.film.directors[0].name, "Christopher Nolan");

    let details = page.details.expect("details are stored");
    assert_eq!(details.overview, "Rüya hırsızı Cobb...");
    let cast: Vec<(&str, Option<&str>)> = details
        .cast
        .iter()
        .map(|member| (member.name.as_str(), member.character.as_deref()))
        .collect();
    assert_eq!(
        cast,
        [("Leonardo DiCaprio", Some("Cobb")), ("Matt Damon", None)]
    );

    // Each platform once, MUBI last, no Amazon channel.
    let platforms: Vec<Platform> = details.platforms.iter().map(|p| p.platform).collect();
    assert_eq!(
        platforms,
        [Platform::Netflix, Platform::AppleTv, Platform::Mubi]
    );
    assert_eq!(
        details.platforms[0].search_url,
        "https://www.netflix.com/search?q=Ba%C5%9Flang%C4%B1%C3%A7"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn platforms_follow_the_country_and_are_hidden_without_data(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let germany = service
        .film_page(FilmId(27205), Some("DE"), &anyone())
        .await
        .unwrap();
    let platforms: Vec<Platform> = germany
        .details
        .unwrap()
        .platforms
        .iter()
        .map(|p| p.platform)
        .collect();
    assert_eq!(platforms, [Platform::PrimeVideo]);

    let france = service
        .film_page(FilmId(27205), Some("FR"), &anyone())
        .await
        .unwrap();
    assert!(france.details.unwrap().platforms.is_empty());

    for country in ["tr", "TUR", "1A"] {
        assert!(matches!(
            service
                .film_page(FilmId(27205), Some(country), &anyone())
                .await,
            Err(AppError::Validation(_))
        ));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn prime_video_offered_as_stream_and_rent_has_both_kinds(db: PgPool) {
    seed(&db).await;
    sqlx::raw_sql(
        "INSERT INTO catalog.providers (id, name, logo_path, display_priority) VALUES
             (9, 'Amazon Prime Video', '/prime.png', 2), (10, 'Amazon Video', '/video.png', 6);
         INSERT INTO catalog.film_providers (film_id, country, kind, provider_id) VALUES
             (155, 'TR', 'rent', 10), (155, 'TR', 'stream', 9), (155, 'DE', 'buy', 10);",
    )
    .execute(&db)
    .await
    .unwrap();

    let page = CatalogService::new(db)
        .film_page(FilmId(155), None, &anyone())
        .await
        .unwrap();
    let platforms = page.details.unwrap().platforms;
    assert_eq!(platforms.len(), 1);
    assert_eq!(platforms[0].platform, Platform::PrimeVideo);
    assert_eq!(platforms[0].kinds, [WatchKind::Stream, WatchKind::Rent]);
    assert_eq!(platforms[0].logo_path.as_deref(), Some("/prime.png"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn mubi_shows_last(db: PgPool) {
    seed(&db).await;
    let page = CatalogService::new(db)
        .film_page(FilmId(27205), None, &anyone())
        .await
        .unwrap();
    let platforms = page.details.unwrap().platforms;
    let last = platforms.last().unwrap();
    assert_eq!(last.platform, Platform::Mubi);
    assert_eq!(last.kinds, [WatchKind::Stream]);
    assert_eq!(
        last.search_url,
        "https://mubi.com/search/films?query=Ba%C5%9Flang%C4%B1%C3%A7"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_film_or_person_is_not_found(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    assert!(matches!(
        service.film_page(FilmId(42), None, &anyone()).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.person_page(PersonId(42), &anyone()).await,
        Err(AppError::NotFound)
    ));
}

fn little_known_details() -> serde_json::Value {
    json!({
        "id": 1001,
        "overview": "Az bilinen bir film.",
        "runtime": 95,
        "credits": {
            "cast": [{"id": 77, "name": "Yeni Oyuncu", "credit_id": "x1", "character": "Ali",
                      "order": 0, "popularity": 1.0}],
            "crew": [{"id": 78, "name": "Yeni Yönetmen", "credit_id": "x2",
                      "job": "Director", "department": "Directing"}]
        },
        "watch/providers": {"results": {"TR": {
            "flatrate": [{"provider_id": 337, "provider_name": "Disney Plus"}]
        }}}
    })
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_first_opening_fetches_the_details_once(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/movie/1001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(little_known_details()))
        .expect(1)
        .mount(&server)
        .await;
    let service = with_tmdb(db.clone(), &server, OnDemandFetch::default());

    for _ in 0..2 {
        let page = service
            .film_page(FilmId(1001), None, &anyone())
            .await
            .unwrap();
        assert_eq!(page.film.runtime_minutes, Some(95));
        assert_eq!(page.film.directors[0].name, "Yeni Yönetmen");
        let details = page.details.unwrap();
        assert_eq!(details.cast[0].name, "Yeni Oyuncu");
        assert_eq!(details.platforms[0].platform, Platform::DisneyPlus);
    }

    let permanent: bool =
        sqlx::query_scalar("SELECT permanent FROM catalog.film_details WHERE film_id = 1001")
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(
        !permanent,
        "details fetched on opening are evicted after 30 days"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_page_opened_after_the_clean_up_fetches_the_details_again(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/movie/1001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(little_known_details()))
        .expect(2)
        .mount(&server)
        .await;
    let service = with_tmdb(db.clone(), &server, OnDemandFetch::default());
    let open = || async {
        service
            .film_page(FilmId(1001), None, &anyone())
            .await
            .unwrap()
    };
    open().await;
    sqlx::query(
        "UPDATE catalog.film_details SET last_viewed_at = now() - interval '31 days'
         WHERE film_id = 1001",
    )
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(service.evict_unviewed_details().await.unwrap().details, 1);

    // While TMDB cannot be asked, the page has no details rather than empty ones.
    let page = CatalogService::new(db.clone())
        .film_page(FilmId(1001), None, &anyone())
        .await
        .unwrap();
    assert!(page.details.is_none());
    assert_eq!(page.film.runtime_minutes, Some(95));

    for _ in 0..2 {
        let details = open().await.details.unwrap();
        assert_eq!(details.cast[0].name, "Yeni Oyuncu");
        assert_eq!(details.platforms[0].platform, Platform::DisneyPlus);
    }
    // They count as viewed now, so the next clean-up keeps them.
    assert_eq!(service.evict_unviewed_details().await.unwrap().details, 0);
}

/// Moves the waits after failed fetches `interval` back, as if that much time had passed.
async fn pretend_passed(db: &PgPool, interval: &str) {
    for sql in [
        "UPDATE catalog.films SET details_retry_at = details_retry_at - $1::interval",
        "UPDATE catalog.people SET details_retry_at = details_retry_at - $1::interval",
    ] {
        sqlx::query(sql).bind(interval).execute(db).await.unwrap();
    }
}

async fn requests(server: &MockServer) -> usize {
    server.received_requests().await.unwrap().len()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn tmdb_down_slow_or_missing_shows_the_film_without_details(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db.clone());
    let page = service
        .film_page(FilmId(1001), None, &anyone())
        .await
        .unwrap();
    assert_eq!(page.film.title, "Az Bilinen");
    assert!(page.details.is_none(), "no TMDB client configured");

    let down = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&down)
        .await;
    let page = with_tmdb(db.clone(), &down, OnDemandFetch::default())
        .film_page(FilmId(1001), None, &anyone())
        .await
        .unwrap();
    assert!(page.details.is_none(), "TMDB fails");

    pretend_passed(&db, "10 minutes").await;
    let slow = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(little_known_details())
                .set_delay(Duration::from_secs(2)),
        )
        .mount(&slow)
        .await;
    let quick = OnDemandFetch {
        timeout: Duration::from_millis(200),
        ..OnDemandFetch::default()
    };
    let page = with_tmdb(db.clone(), &slow, quick)
        .film_page(FilmId(1001), None, &anyone())
        .await
        .unwrap();
    assert!(page.details.is_none(), "TMDB too slow");

    let stored: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM catalog.film_details WHERE film_id = 1001)",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(!stored);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_fetch_is_not_repeated_for_ten_minutes(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let service = with_tmdb(db.clone(), &server, OnDemandFetch::default());

    let film = FilmId(1001);
    assert!(
        service
            .film_page(film, None, &anyone())
            .await
            .unwrap()
            .details
            .is_none()
    );
    service.person_page(PersonId(525), &anyone()).await.unwrap();
    let asked = requests(&server).await;
    assert!(asked >= 2, "the film and the person were asked for");

    pretend_passed(&db, "9 minutes").await;
    assert!(
        service
            .film_page(film, None, &anyone())
            .await
            .unwrap()
            .details
            .is_none()
    );
    service.person_page(PersonId(525), &anyone()).await.unwrap();
    assert_eq!(requests(&server).await, asked);

    // TMDB is back and the wait is over: both are fetched.
    server.reset().await;
    Mock::given(method("GET"))
        .and(path("/movie/1001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(little_known_details()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/person/525"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 525, "biography": "Yönetmen.", "birthday": "1970-07-30", "deathday": null
        })))
        .mount(&server)
        .await;
    pretend_passed(&db, "1 minute").await;
    assert!(
        service
            .film_page(film, None, &anyone())
            .await
            .unwrap()
            .details
            .is_some()
    );
    let person = service.person_page(PersonId(525), &anyone()).await.unwrap();
    assert_eq!(person.biography, "Yönetmen.");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_tmdb_does_not_know_takes_one_fetch_a_day(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/movie/265177"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/movie/1001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(little_known_details()))
        .mount(&server)
        .await;
    let two = OnDemandFetch {
        per_minute: 2,
        ..OnDemandFetch::default()
    };
    let service = with_tmdb(db.clone(), &server, two);

    for _ in 0..5 {
        let page = service
            .film_page(FilmId(265177), None, &anyone())
            .await
            .unwrap();
        assert!(page.details.is_none());
    }
    assert_eq!(requests(&server).await, 1);
    // The repeated openings left the budget alone: another film is still fetched.
    let other = service
        .film_page(FilmId(1001), None, &anyone())
        .await
        .unwrap();
    assert!(other.details.is_some());

    let service = with_tmdb(db.clone(), &server, OnDemandFetch::default());
    pretend_passed(&db, "23 hours").await;
    service
        .film_page(FilmId(265177), None, &anyone())
        .await
        .unwrap();
    assert_eq!(requests(&server).await, 2);
    pretend_passed(&db, "1 hour").await;
    service
        .film_page(FilmId(265177), None, &anyone())
        .await
        .unwrap();
    assert_eq!(requests(&server).await, 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn on_demand_fetches_are_limited_per_minute(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/movie/1001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(little_known_details()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/movie/265177"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let one = OnDemandFetch {
        per_minute: 1,
        ..OnDemandFetch::default()
    };
    let service = with_tmdb(db, &server, one);

    assert!(
        service
            .film_page(FilmId(1001), None, &anyone())
            .await
            .unwrap()
            .details
            .is_some()
    );
    let over = service
        .film_page(FilmId(265177), None, &anyone())
        .await
        .unwrap();
    assert!(over.details.is_none());
    assert_eq!(over.film.title, "Kış Uykusu");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn one_client_cannot_use_up_the_fetches_of_everyone(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    for film in [1001, 265177] {
        let mut details = little_known_details();
        details["id"] = json!(film);
        Mock::given(method("GET"))
            .and(path(format!("/movie/{film}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(details))
            .mount(&server)
            .await;
    }
    let limits = OnDemandFetch {
        per_minute: 2,
        per_client: 1,
        ..OnDemandFetch::default()
    };
    let service = with_tmdb(db, &server, limits);
    let (ada, ben) = (
        FetchClient::new("198.51.100.7"),
        FetchClient::new("198.51.100.8"),
    );

    let first = service.film_page(FilmId(1001), None, &ada).await.unwrap();
    assert!(first.details.is_some());
    // Ada's share is used up, for films and people alike; the refusals cost the others nothing.
    for _ in 0..3 {
        let over = service.film_page(FilmId(265177), None, &ada).await.unwrap();
        assert!(over.details.is_none());
        service.person_page(PersonId(525), &ada).await.unwrap();
    }
    assert_eq!(requests(&server).await, 1);
    let other = service.film_page(FilmId(265177), None, &ben).await.unwrap();
    assert!(other.details.is_some());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_opening_moves_last_viewed_at_at_most_once_a_day(db: PgPool) {
    seed(&db).await;
    sqlx::raw_sql(
        "INSERT INTO catalog.film_details (film_id, permanent, last_viewed_at) VALUES
             (1001, false, now() - interval '10 days'),
             (265177, false, now() - interval '1 hour');
         UPDATE catalog.film_details SET last_viewed_at = now() - interval '10 days'
         WHERE film_id = 27205;",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db.clone());
    for film in [1001, 265177, 27205] {
        service
            .film_page(FilmId(film), None, &anyone())
            .await
            .unwrap();
    }

    let age = |film: i64| {
        let db = db.clone();
        async move {
            sqlx::query_scalar::<_, f64>(
                "SELECT extract(epoch FROM now() - last_viewed_at)::float8
                 FROM catalog.film_details WHERE film_id = $1",
            )
            .bind(film)
            .fetch_one(&db)
            .await
            .unwrap()
        }
    };
    assert!(age(1001).await < 60.0, "an old view moves to now");
    assert!(age(265177).await > 3000.0, "a view within a day is kept");
    assert!(
        age(27205).await > 86_400.0,
        "permanent details are not touched"
    );
}

// --- person page (FR-05.4) -------------------------------------------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_person_page_fetches_the_biography_once_and_lists_the_filmography(db: PgPool) {
    seed(&db).await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/person/525"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 525,
            "biography": "İngiliz yönetmen.",
            "birthday": "1970-07-30",
            "deathday": null
        })))
        .expect(1)
        .mount(&server)
        .await;
    let service = with_tmdb(db, &server, OnDemandFetch::default());

    for _ in 0..2 {
        let page = service.person_page(PersonId(525), &anyone()).await.unwrap();
        assert_eq!(page.name, "Christopher Nolan");
        assert_eq!(page.biography, "İngiliz yönetmen.");
        assert_eq!(page.birthday.as_deref(), Some("1970-07-30"));
        assert_eq!(page.deathday, None);
        let directed: Vec<&str> = page
            .directed
            .iter()
            .map(|film| film.original_title.as_str())
            .collect();
        assert_eq!(directed, ["Interstellar", "Inception", "The Dark Knight"]);
        assert!(page.acted.is_empty());
    }

    let damon = service
        .person_page(PersonId(1892), &anyone())
        .await
        .unwrap();
    let acted: Vec<(&str, Option<&str>)> = damon
        .acted
        .iter()
        .map(|a| (a.film.original_title.as_str(), a.character.as_deref()))
        .collect();
    assert_eq!(acted, [("Interstellar", Some("Mann")), ("Inception", None)]);
}

// --- release date on the film page (BG-CAT-01, W-FILM-01, M-FILM-01, UI-044) -----------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn film_page_uses_turkish_date_when_known(db: PgPool) {
    seed(&db).await;
    sqlx::query(
        "INSERT INTO catalog.releases_tr (film_id, release_date, release_type)
         VALUES (27205, '2010-07-30', 3)",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);

    let film = service
        .film_page(FilmId(27205), None, &anyone())
        .await
        .unwrap()
        .film;
    assert_eq!(film.release_date, Some(time::macros::date!(2010 - 07 - 30)));
    assert!(film.turkish_date);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn film_page_falls_back_to_primary_date(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let film = service
        .film_page(FilmId(27205), None, &anyone())
        .await
        .unwrap()
        .film;
    assert_eq!(film.release_date, Some(time::macros::date!(2010 - 07 - 15)));
    assert!(!film.turkish_date);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn no_date_is_null_and_not_turkish(db: PgPool) {
    seed(&db).await;
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title) VALUES (77, 'Tarihsiz', 'Dateless')",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);

    let film = service
        .film_page(FilmId(77), None, &anyone())
        .await
        .unwrap()
        .film;
    assert_eq!(film.release_date, None);
    assert!(!film.turkish_date);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn summaries_carry_the_release_date(db: PgPool) {
    seed(&db).await;
    sqlx::query(
        "INSERT INTO catalog.releases_tr (film_id, release_date, release_type)
         VALUES (155, '2008-07-25', 3)",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);

    let summaries = service
        .summaries(&[FilmId(155), FilmId(27205)])
        .await
        .unwrap();
    let dark_knight = &summaries[&FilmId(155)];
    assert_eq!(
        dark_knight.release_date,
        Some(time::macros::date!(2008 - 07 - 25))
    );
    assert!(dark_knight.turkish_date);
    let inception = &summaries[&FilmId(27205)];
    assert_eq!(
        inception.release_date,
        Some(time::macros::date!(2010 - 07 - 15))
    );
    assert!(!inception.turkish_date);
}

// --- directors on film cards (BG-CAT-02, W-SEARCH-02, M-SEARCH-02) ---------------------------

fn director_names(card: &catalog::FilmCard) -> Vec<&str> {
    card.directors.iter().map(|d| d.name.as_str()).collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn search_cards_carry_directors_when_details_stored(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    let cards = service
        .search_films(&pairs(&[("q", "Inception")]))
        .await
        .unwrap();
    assert_eq!(director_names(&cards.films[0]), ["Christopher Nolan"]);
    assert_eq!(cards.films[0].directors[0].id, PersonId(525));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn search_cards_have_empty_directors_without_details(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    let cards = service
        .search_films(&pairs(&[("q", "Kış Uykusu")]))
        .await
        .unwrap();
    assert_eq!(cards.films[0].original_title, "Kış Uykusu");
    assert!(cards.films[0].directors.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn person_page_cards_carry_directors(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    let nolan = service.person_page(PersonId(525), &anyone()).await.unwrap();
    assert!(
        nolan
            .directed
            .iter()
            .all(|card| director_names(card) == ["Christopher Nolan"])
    );
    let damon = service
        .person_page(PersonId(1892), &anyone())
        .await
        .unwrap();
    assert_eq!(director_names(&damon.acted[0].film), ["Christopher Nolan"]);
}

// --- sort and total (BG-CAT-03, W-SEARCH-02, M-SEARCH-01) ------------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn newest_orders_by_release_date(db: PgPool) {
    seed(&db).await;
    sqlx::query("INSERT INTO catalog.films (id, title, original_title, popularity) VALUES (77, 'Tarihsiz', 'Dateless', 999)")
        .execute(&db)
        .await
        .unwrap();
    let service = CatalogService::new(db);
    assert_eq!(
        titles(&service, &[("sort", "newest")]).await,
        [
            "Interstellar",
            "Kış Uykusu",
            "Inception",
            "The Dark Knight",
            "Little Known",
            "Dateless"
        ]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn rating_orders_by_vote_average(db: PgPool) {
    seed(&db).await;
    sqlx::raw_sql(
        "UPDATE catalog.films SET vote_average = 8.4, vote_count = 100 WHERE id = 155;
         UPDATE catalog.films SET vote_average = 8.4, vote_count = 900 WHERE id = 157336;
         UPDATE catalog.films SET vote_average = 8.8, vote_count = 10 WHERE id = 27205;
         UPDATE catalog.films SET vote_average = 7.0, vote_count = 50 WHERE id = 265177;",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);
    assert_eq!(
        titles(&service, &[("sort", "rating")]).await,
        [
            "Inception",
            "Interstellar",
            "The Dark Knight",
            "Kış Uykusu",
            "Little Known"
        ]
    );
    // The text filter still applies: two letters match the start of a word (SR-26), so "Az
    // Bilinen" is left out.
    assert_eq!(
        titles(&service, &[("sort", "rating"), ("q", "in")]).await,
        ["Inception", "Interstellar"]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn total_counts_all_pages(db: PgPool) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, popularity)
         SELECT n, 'Film ' || n, 'Film ' || n, n FROM generate_series(1, 25) AS n",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);
    let first = service.search_films(&pairs(&[])).await.unwrap();
    assert_eq!(first.films.len(), 20);
    assert_eq!(first.total, 25);
    let second = service
        .search_films(&pairs(&[("page", "2")]))
        .await
        .unwrap();
    assert_eq!(second.total, 25);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn total_respects_filters(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    let dramas = service
        .search_films(&pairs(&[("genre", "18")]))
        .await
        .unwrap();
    assert_eq!(dramas.total, 4);
    let nolan_2010s = service
        .search_films(&pairs(&[("director", "525"), ("year_from", "2010")]))
        .await
        .unwrap();
    assert_eq!(nolan_2010s.total, 2);
}

// --- genre filter "any of" (BG-CAT-04, W-SEARCH-02, M-SEARCH-01, UI-117) ---------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn any_returns_films_with_either_genre(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    assert_eq!(
        titles(&service, &[("genre", "878,80"), ("genre_match", "any")]).await,
        ["Interstellar", "Inception", "The Dark Knight"]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn all_returns_films_with_both(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    assert_eq!(
        titles(&service, &[("genre", "28,80"), ("genre_match", "all")]).await,
        ["The Dark Knight"]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn no_genre_means_no_filter_for_any(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    assert_eq!(titles(&service, &[("genre_match", "any")]).await.len(), 5);
}

// --- role filter on people (BG-CAT-05, M-SEARCH-01, W-SEARCH-02, UI-047) ---------------------

async fn people(service: &CatalogService, role: Option<catalog::PersonRole>) -> Vec<String> {
    service
        .search_people("Chris", role)
        .await
        .unwrap()
        .into_iter()
        .map(|person| person.name)
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn director_role_leaves_out_actors(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    assert_eq!(
        people(&service, Some(catalog::PersonRole::Director)).await,
        ["Christopher Nolan"]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn actor_role_leaves_out_directors(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    assert_eq!(
        people(&service, Some(catalog::PersonRole::Actor)).await,
        ["Christian Bale"]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn no_role_lists_everyone(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    let mut everyone = people(&service, None).await;
    everyone.sort();
    assert_eq!(everyone, ["Christian Bale", "Christopher Nolan"]);
}

// --- known-for department (BG-CAT-06, W-PERSON-01, M-PERSON-01, UI-112) ----------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn person_page_has_known_for_department(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    let nolan = service.person_page(PersonId(525), &anyone()).await.unwrap();
    assert_eq!(nolan.known_for_department.as_deref(), Some("Directing"));
}

// --- filters reading person_films (BG-CAT-05, BG-CAT-07, UI-047, UI-113) ---------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn director_filter_finds_films_known_only_from_person_films(db: PgPool) {
    seed(&db).await;
    sqlx::query(
        "INSERT INTO catalog.person_films (person_id, film_id, role) VALUES (525, 265177, 'director')",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);
    let found = service
        .search_films(&pairs(&[("director", "525")]))
        .await
        .unwrap();
    assert_eq!(
        found
            .films
            .iter()
            .map(|f| f.original_title.as_str())
            .collect::<Vec<_>>(),
        ["Interstellar", "Inception", "The Dark Knight", "Kış Uykusu"]
    );
    assert_eq!(found.total, 4);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn role_filter_finds_people_known_only_from_person_films(db: PgPool) {
    seed(&db).await;
    // Bale directs a list-only film in TMDB's credits; no stored credit says so.
    sqlx::query(
        "INSERT INTO catalog.person_films (person_id, film_id, role) VALUES (3894, 1001, 'director')",
    )
    .execute(&db)
    .await
    .unwrap();
    let service = CatalogService::new(db);
    let mut directors = people(&service, Some(catalog::PersonRole::Director)).await;
    directors.sort();
    assert_eq!(directors, ["Christian Bale", "Christopher Nolan"]);
}

// --- release dates ahead (FR-06.3) -----------------------------------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_that_is_not_out_has_an_upcoming_release(db: PgPool) {
    let today = catalog::today_in_istanbul();
    let day = |days| today.saturating_add(time::Duration::days(days));
    // (film, primary date, Turkish date)
    for (id, primary, turkish) in [
        (1_i64, Some(day(30)), Some(day(20))),
        (2, Some(day(30)), None),
        (3, Some(day(-30)), Some(day(10))),
        (4, Some(day(-30)), Some(today)),
        (5, Some(today), None),
        (6, None, None),
    ] {
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title, release_date)
             VALUES ($1, 'F', 'F', $2)",
        )
        .bind(id)
        .bind(primary)
        .execute(&db)
        .await
        .unwrap();
        if let Some(date) = turkish {
            sqlx::query(
                "INSERT INTO catalog.releases_tr (film_id, release_date, release_type)
                 VALUES ($1, $2, 3)",
            )
            .bind(id)
            .bind(date)
            .execute(&db)
            .await
            .unwrap();
        }
    }
    let service = CatalogService::new(db);
    let upcoming = async |id| service.upcoming_release(FilmId(id), today).await.unwrap();
    let release = |date, turkish_date, released| {
        Some(UpcomingRelease {
            date,
            turkish_date,
            released,
        })
    };

    assert_eq!(upcoming(1).await, release(day(20), true, false));
    assert_eq!(upcoming(2).await, release(day(30), false, false));
    // Out abroad, not in Turkey yet: people may have seen it.
    assert_eq!(upcoming(3).await, release(day(10), true, true));
    for out in [4, 5, 6, 99] {
        assert_eq!(upcoming(out).await, None, "film {out}");
    }
}
