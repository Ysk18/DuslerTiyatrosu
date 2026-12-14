//! `CatalogService::popular`: the fallback list of recommendations (FR-10.4, NFR-22).

use catalog::CatalogService;
use kernel::FilmId;
use sqlx::PgPool;

/// `(id, release date, popularity, vote average, vote count)`
async fn insert_films(db: &PgPool, films: &[(i64, Option<&str>, f32, f32, i32)]) {
    for (id, release_date, popularity, vote_average, vote_count) in films {
        sqlx::query(
            "INSERT INTO catalog.films
                 (id, title, original_title, release_date, popularity, vote_average, vote_count)
             VALUES ($1, 'Film', 'Film', $2::date, $3, $4, $5)",
        )
        .bind(id)
        .bind(release_date)
        .bind(popularity)
        .bind(vote_average)
        .bind(vote_count)
        .execute(db)
        .await
        .unwrap();
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn returns_released_well_rated_films_most_popular_first(db: PgPool) {
    insert_films(
        &db,
        &[
            (1, Some("2010-07-15"), 50.0, 8.4, 30_000),
            (2, Some("2014-11-05"), 90.0, 8.6, 35_000),
            (3, Some("2019-01-01"), 70.0, 7.0, 500),
            // Popular but poorly rated, too few votes, or not released.
            (4, Some("2020-01-01"), 99.0, 4.5, 20_000),
            (5, Some("2021-01-01"), 98.0, 9.0, 40),
            (6, Some("2999-01-01"), 97.0, 8.0, 1_000),
            (7, None, 96.0, 8.0, 1_000),
        ],
    )
    .await;

    let popular = CatalogService::new(db).popular(10).await.unwrap();

    assert_eq!(popular, vec![FilmId(2), FilmId(3), FilmId(1)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn returns_at_most_the_requested_number_and_at_least_one(db: PgPool) {
    let films: Vec<(i64, Option<&str>, f32, f32, i32)> = (1..=5)
        .map(|id| (id, Some("2010-01-01"), id as f32, 7.5, 1_000))
        .collect();
    insert_films(&db, &films).await;
    let service = CatalogService::new(db);

    assert_eq!(
        service.popular(2).await.unwrap(),
        vec![FilmId(5), FilmId(4)]
    );
    assert_eq!(service.popular(0).await.unwrap(), vec![FilmId(5)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_empty_catalogue_gives_an_empty_list(db: PgPool) {
    let popular = CatalogService::new(db).popular(20).await.unwrap();
    assert!(popular.is_empty());
}
