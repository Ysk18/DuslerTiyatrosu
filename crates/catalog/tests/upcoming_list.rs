//! The "Coming Soon" list (FR-06.2–FR-06.5; design
//! `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md` §7) with a fixed
//! "today".

use catalog::CatalogService;
use kernel::{AppError, FilmId};
use sqlx::PgPool;
use time::{Date, Month};

fn today() -> Date {
    Date::from_calendar_date(2026, Month::November, 25).unwrap()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

/// A film on tonight's list: primary date, optional Turkish date, popularity, genres.
async fn listed(
    db: &PgPool,
    id: i64,
    primary: &str,
    turkish: Option<&str>,
    popularity: f32,
    genres: &str,
) {
    sqlx::query(
        "INSERT INTO catalog.films
             (id, title, original_title, release_date, poster_path, genre_ids, popularity)
         VALUES ($1, $2, $2, $3::date, '/p.jpg', $4::integer[], $5)",
    )
    .bind(id)
    .bind(format!("Film {id}"))
    .bind(primary)
    .bind(genres)
    .bind(popularity)
    .execute(db)
    .await
    .unwrap();
    if let Some(date) = turkish {
        sqlx::query(
            "INSERT INTO catalog.releases_tr (film_id, release_date, release_type)
             VALUES ($1, $2::date, 3)",
        )
        .bind(id)
        .bind(date)
        .execute(db)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO catalog.upcoming_films (film_id, listed, added_by_sync, last_listed_on)
         VALUES ($1, true, true, '2026-11-25')",
    )
    .bind(id)
    .execute(db)
    .await
    .unwrap();
}

async fn seed_genres(db: &PgPool) {
    sqlx::query("INSERT INTO catalog.genres (id, name) VALUES (28, 'Aksiyon'), (27, 'Korku')")
        .execute(db)
        .await
        .unwrap();
}

fn ids(films: &catalog::UpcomingFilms) -> Vec<FilmId> {
    films.films.iter().map(|film| film.id).collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn lists_films_from_today_on_nearest_first(db: PgPool) {
    seed_genres(&db).await;
    // The Turkish date counts when it is known (FR-06.3).
    listed(&db, 1, "2026-12-20", Some("2026-12-01"), 10.0, "{28}").await;
    listed(&db, 2, "2026-11-30", None, 10.0, "{28}").await;
    // Same date: the more popular first.
    listed(&db, 3, "2026-11-30", None, 90.0, "{27}").await;
    // Out today in Turkey: still listed on its release day (FR-06.5).
    listed(&db, 4, "2026-10-01", Some("2026-11-25"), 10.0, "{28}").await;
    // Out yesterday: gone.
    listed(&db, 5, "2026-11-24", None, 99.0, "{28}").await;

    let films = CatalogService::new(db)
        .upcoming(&pairs(&[]), today())
        .await
        .unwrap();

    assert_eq!(
        ids(&films),
        vec![FilmId(4), FilmId(3), FilmId(2), FilmId(1)]
    );
    let first = &films.films[0];
    assert_eq!(first.release_date, today());
    assert!(first.turkish_date);
    assert_eq!(first.title, "Film 4");
    assert_eq!(first.poster_path.as_deref(), Some("/p.jpg"));
    assert_eq!(first.genres, vec!["Aksiyon".to_owned()]);
    assert!(!films.films[1].turkish_date);
    assert_eq!(films.page, 1);
    assert!(!films.has_more);
}

/// The screens group the list by month: in each one the films with a Turkish date come first,
/// so the many worldwide releases do not bury them.
#[sqlx::test(migrations = "../../db/migrations")]
async fn turkish_dates_come_first_within_a_month(db: PgPool) {
    listed(&db, 1, "2026-12-01", None, 99.0, "{}").await;
    listed(&db, 2, "2026-12-01", Some("2026-12-25"), 1.0, "{}").await;
    listed(&db, 3, "2026-12-01", Some("2026-12-11"), 1.0, "{}").await;
    listed(&db, 4, "2026-12-02", None, 50.0, "{}").await;
    // The next month stays after all of December.
    listed(&db, 5, "2027-01-08", Some("2027-01-08"), 99.0, "{}").await;
    // A year later, the same month is its own group.
    listed(&db, 6, "2027-12-03", Some("2027-12-03"), 99.0, "{}").await;

    let films = CatalogService::new(db)
        .upcoming(&pairs(&[]), today())
        .await
        .unwrap();

    assert_eq!(ids(&films), [3, 2, 1, 4, 5, 6].map(FilmId));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_tracked_film_off_the_list_is_not_shown(db: PgPool) {
    listed(&db, 1, "2026-12-01", None, 10.0, "{}").await;
    listed(&db, 2, "2026-12-02", None, 10.0, "{}").await;
    sqlx::query("UPDATE catalog.upcoming_films SET listed = false WHERE film_id = 2")
        .execute(&db)
        .await
        .unwrap();

    let films = CatalogService::new(db)
        .upcoming(&pairs(&[]), today())
        .await
        .unwrap();

    assert_eq!(ids(&films), vec![FilmId(1)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn filters_by_genre(db: PgPool) {
    // FR-06.4.
    seed_genres(&db).await;
    listed(&db, 1, "2026-12-01", None, 10.0, "{28}").await;
    listed(&db, 2, "2026-12-02", None, 10.0, "{27,28}").await;
    listed(&db, 3, "2026-12-03", None, 10.0, "{27}").await;

    let films = CatalogService::new(db)
        .upcoming(&pairs(&[("genre", "27")]), today())
        .await
        .unwrap();

    assert_eq!(ids(&films), vec![FilmId(2), FilmId(3)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn pages_hold_twenty_films(db: PgPool) {
    for id in 1..=25 {
        listed(&db, id, "2026-12-01", None, 100.0 - id as f32, "{}").await;
    }
    let service = CatalogService::new(db);

    let first = service.upcoming(&pairs(&[]), today()).await.unwrap();
    let second = service
        .upcoming(&pairs(&[("page", "2")]), today())
        .await
        .unwrap();

    assert_eq!(first.films.len(), 20);
    assert!(first.has_more);
    assert_eq!(ids(&second), (21..=25).map(FilmId).collect::<Vec<_>>());
    assert_eq!(second.page, 2);
    assert!(!second.has_more);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn bad_parameters_are_validation_errors(db: PgPool) {
    let service = CatalogService::new(db);
    for bad in [
        ("genre", "x"),
        ("genre", "0"),
        ("genre", "28,27"),
        ("page", "0"),
        ("page", "51"),
        ("page", "x"),
    ] {
        let error = service.upcoming(&pairs(&[bad]), today()).await.unwrap_err();
        assert!(
            matches!(error, AppError::Validation(_)),
            "{bad:?}: {error:?}"
        );
    }
}

/// BG-CAT-10 (W-SOON-01, M-SOON-01, UI-053): on one day, Turkish-dated films first.
#[sqlx::test(migrations = "../../db/migrations")]
async fn turkish_dated_film_comes_first_on_its_day_even_when_less_popular(db: PgPool) {
    seed_genres(&db).await;
    // Same day: a popular worldwide-dated film and a small Turkish release.
    listed(&db, 1, "2026-12-04", None, 90.0, "{18}").await;
    listed(&db, 2, "2026-11-01", Some("2026-12-04"), 5.0, "{18}").await;
    // The next day, worldwide only.
    listed(&db, 3, "2026-12-05", None, 99.0, "{18}").await;
    let service = CatalogService::new(db);

    let films = service.upcoming(&pairs(&[]), today()).await.unwrap();
    assert_eq!(ids(&films), [FilmId(2), FilmId(1), FilmId(3)]);
}

/// The genre chips offer only genres the list has films for.
#[sqlx::test(migrations = "../../db/migrations")]
async fn upcoming_genres_are_those_of_the_listed_films(db: PgPool) {
    seed_genres(&db).await;
    sqlx::query("INSERT INTO catalog.genres (id, name) VALUES (18, 'Dram'), (35, 'Komedi')")
        .execute(&db)
        .await
        .unwrap();
    listed(&db, 1, "2026-12-01", None, 10.0, "{28,27}").await;
    listed(&db, 2, "2026-12-02", None, 10.0, "{28}").await;
    // Already out, and off tonight's list.
    listed(&db, 3, "2026-11-01", None, 10.0, "{18}").await;
    listed(&db, 4, "2026-12-03", None, 10.0, "{35}").await;
    sqlx::query("UPDATE catalog.upcoming_films SET listed = false WHERE film_id = 4")
        .execute(&db)
        .await
        .unwrap();

    let genres = CatalogService::new(db)
        .upcoming_genres(today())
        .await
        .unwrap();

    let names: Vec<_> = genres.into_iter().map(|genre| genre.name).collect();
    assert_eq!(names, ["Aksiyon", "Korku"]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn films_without_a_poster_come_after_all_the_others(db: PgPool) {
    listed(&db, 1, "2026-12-01", Some("2026-12-01"), 99.0, "{}").await;
    listed(&db, 2, "2026-12-05", Some("2026-12-05"), 1.0, "{}").await;
    listed(&db, 3, "2027-01-08", None, 1.0, "{}").await;
    listed(&db, 4, "2027-02-02", None, 1.0, "{}").await;
    // No poster yet: after every film with one, in the same order among themselves.
    sqlx::query("UPDATE catalog.films SET poster_path = NULL WHERE id IN (1, 3)")
        .execute(&db)
        .await
        .unwrap();

    let films = CatalogService::new(db)
        .upcoming(&pairs(&[]), today())
        .await
        .unwrap();

    assert_eq!(ids(&films), [2, 4, 1, 3].map(FilmId));
}
