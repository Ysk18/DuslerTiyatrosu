//! The shelves (FR-07.6): every film a user logged appears once, sorted by watch date, rating or
//! release year and filtered by the year watched; they follow the diary's privacy section.

mod common;

use common::new_user;
use identity::testing::suspend;
use kernel::{AppError, EventBus, FilmId, UserId};
use profile::{LogFilm, ProfileService, ShelfSort};
use sqlx::PgPool;

const DUNE: FilmId = FilmId(438_631); // 2021
const ARRIVAL: FilmId = FilmId(329_865); // 2016
const STALKER: FilmId = FilmId(1398); // no release date

async fn setup(db: &PgPool) -> (ProfileService, UserId, String) {
    for (film, title, date) in [
        (DUNE, "Dune", Some("2021-09-15")),
        (ARRIVAL, "Arrival", Some("2016-11-10")),
        (STALKER, "Stalker", None),
    ] {
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title, release_date)
             VALUES ($1, $2, $2, $3::date)",
        )
        .bind(film)
        .bind(title)
        .bind(date)
        .execute(db)
        .await
        .unwrap();
    }
    let service = common::profile_service(db, EventBus::default());
    let owner = new_user(db).await;
    let name = sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(owner)
        .fetch_one(db)
        .await
        .unwrap();
    (service, owner, name)
}

async fn log(service: &ProfileService, user: UserId, film: FilmId, day: &str, rating: Option<f32>) {
    service
        .log_film(
            user,
            LogFilm {
                film,
                watched_on: day.to_owned(),
                rating,
                rewatch: false,
            },
        )
        .await
        .unwrap();
}

/// Dune twice (2025 and 2026, rated 3 then 4), Arrival in 2026 (unrated), Stalker in 2025 (5).
async fn seeded(db: &PgPool) -> (ProfileService, String) {
    let (service, owner, name) = setup(db).await;
    log(&service, owner, DUNE, "2025-03-01", Some(3.0)).await;
    log(&service, owner, STALKER, "2025-06-01", Some(5.0)).await;
    log(&service, owner, ARRIVAL, "2026-01-10", None).await;
    log(&service, owner, DUNE, "2026-02-01", Some(4.0)).await;
    (service, name)
}

async fn shelf(
    service: &ProfileService,
    name: &str,
    sort: ShelfSort,
    year: Option<i32>,
) -> Vec<(FilmId, String, Option<f32>)> {
    service
        .visible_shelves(None, name, sort, year, 1)
        .await
        .unwrap()
        .items
        .into_iter()
        .map(|item| (item.film.id, item.last_watched, item.rating))
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn each_watched_film_is_on_the_shelves_once_newest_watch_first(db: PgPool) {
    let (service, name) = seeded(&db).await;

    assert_eq!(
        shelf(&service, &name, ShelfSort::Watched, None).await,
        vec![
            (DUNE, "2026-02-01".to_owned(), Some(4.0)),
            (ARRIVAL, "2026-01-10".to_owned(), None),
            (STALKER, "2025-06-01".to_owned(), Some(5.0)),
        ]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn shelves_sort_by_rating_with_unrated_films_last(db: PgPool) {
    let (service, name) = seeded(&db).await;

    let films: Vec<FilmId> = shelf(&service, &name, ShelfSort::Rating, None)
        .await
        .into_iter()
        .map(|(film, _, _)| film)
        .collect();

    assert_eq!(films, vec![STALKER, DUNE, ARRIVAL]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn shelves_sort_by_release_year_with_unknown_years_last(db: PgPool) {
    let (service, name) = seeded(&db).await;

    let films: Vec<FilmId> = shelf(&service, &name, ShelfSort::Release, None)
        .await
        .into_iter()
        .map(|(film, _, _)| film)
        .collect();

    assert_eq!(films, vec![DUNE, ARRIVAL, STALKER]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_year_filter_keeps_the_films_watched_that_year(db: PgPool) {
    let (service, name) = seeded(&db).await;

    assert_eq!(
        shelf(&service, &name, ShelfSort::Watched, Some(2025)).await,
        vec![
            (STALKER, "2025-06-01".to_owned(), Some(5.0)),
            (DUNE, "2025-03-01".to_owned(), Some(4.0)),
        ]
    );
    assert!(
        shelf(&service, &name, ShelfSort::Release, Some(2024))
            .await
            .is_empty()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn every_sort_pages_by_thirty(db: PgPool) {
    let (service, owner, name) = setup(&db).await;
    for id in 1..=31 {
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title, release_date)
             VALUES ($1, 'F', 'F', make_date(1950 + $2, 1, 1))",
        )
        .bind(10_000 + id)
        .bind(id as i32)
        .execute(&db)
        .await
        .unwrap();
        log(&service, owner, FilmId(10_000 + id), "2026-01-01", None).await;
    }

    for sort in [ShelfSort::Watched, ShelfSort::Rating, ShelfSort::Release] {
        let first = service
            .visible_shelves(None, &name, sort, None, 1)
            .await
            .unwrap();
        let second = service
            .visible_shelves(None, &name, sort, None, 2)
            .await
            .unwrap();
        assert_eq!(first.items.len(), 30, "{sort:?}");
        assert!(first.has_more, "{sort:?}");
        assert_eq!(second.items.len(), 1, "{sort:?}");
        assert!(!second.has_more, "{sort:?}");
    }
    // Newest release first: page 2 holds the oldest film.
    let last = service
        .visible_shelves(None, &name, ShelfSort::Release, None, 2)
        .await
        .unwrap();
    assert_eq!(last.items[0].film.release_year, Some(1951));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn hidden_shelves_and_bad_filters_are_refused(db: PgPool) {
    let (service, owner, name) = setup(&db).await;

    for (year, page) in [(Some(2026), 0), (None, 101)] {
        assert!(matches!(
            service
                .visible_shelves(None, &name, ShelfSort::Watched, year, page)
                .await,
            Err(AppError::Validation(_))
        ));
    }

    suspend(&db, owner).await;
    assert!(matches!(
        service
            .visible_shelves(None, &name, ShelfSort::Watched, None, 1)
            .await,
        Err(AppError::NotFound)
    ));
}

/// BG-PROF-03: the shelves' total counts every film on them, not just the page's.
#[sqlx::test(migrations = "../../db/migrations")]
async fn shelves_total_counts_every_page(db: PgPool) {
    let (service, owner, name) = setup(&db).await;
    for id in 1..=31 {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'F', 'F')")
            .bind(10_000 + id)
            .execute(&db)
            .await
            .unwrap();
        log(&service, owner, FilmId(10_000 + id), "2026-01-01", None).await;
    }

    for sort in [ShelfSort::Watched, ShelfSort::Rating, ShelfSort::Release] {
        let first = service
            .visible_shelves(None, &name, sort, None, 1)
            .await
            .unwrap();
        assert_eq!((first.has_more, first.total), (true, 31), "{sort:?}");
    }
}

/// BG-PROF-03: a rewatch is one film on the shelves, so one in the total; the year filter
/// applies.
#[sqlx::test(migrations = "../../db/migrations")]
async fn shelves_total_counts_a_rewatch_once(db: PgPool) {
    let (service, name) = seeded(&db).await;

    let all = service
        .visible_shelves(None, &name, ShelfSort::Watched, None, 1)
        .await
        .unwrap();
    assert_eq!(all.total, 3);
    let year = service
        .visible_shelves(None, &name, ShelfSort::Watched, Some(2026), 1)
        .await
        .unwrap();
    assert_eq!(year.total, 2);
}

/// SR-14, SEC-PROF-03: the release sort reads at most the 3000 most recently watched films
/// (every film the 100 pages can show), so a huge diary cannot make one request read it whole.
/// An older viewing past the bound is left out of this sort; the total still counts it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_release_sort_reads_at_most_3000_films(db: PgPool) {
    let (service, owner, name) = setup(&db).await;
    // Dune (2021) watched first, then 3000 films from 2000 watched later.
    log(&service, owner, DUNE, "2025-01-01", None).await;
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date)
         SELECT id, 'F', 'F', DATE '2000-01-01' FROM generate_series(100000, 102999) AS id",
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO profile.diary_entries (id, user_id, film_id, watched_on)
         SELECT gen_random_uuid(), $1, id, DATE '2026-01-01'
         FROM generate_series(100000, 102999) AS id",
    )
    .bind(owner)
    .execute(&db)
    .await
    .unwrap();

    let first = service
        .visible_shelves(None, &name, ShelfSort::Release, None, 1)
        .await
        .unwrap();
    assert!(first.items.iter().all(|item| item.film.id != DUNE));
    assert_eq!(first.items[0].film.release_year, Some(2000));
    assert_eq!(first.total, 3001);
    let last = service
        .visible_shelves(None, &name, ShelfSort::Release, None, 100)
        .await
        .unwrap();
    assert_eq!(last.items.len(), 30);
    assert!(!last.has_more);
    assert!(last.items.iter().all(|item| item.film.id != DUNE));
}
