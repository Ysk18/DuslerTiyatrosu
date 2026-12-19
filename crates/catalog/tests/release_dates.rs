//! `CatalogService::release_dates`: the dates profile shows on film cards and sorts the
//! watchlist by (BG-CAT-12, for BG-PROF-04 and BG-PROF-05).

use catalog::{CatalogService, ReleaseDate};
use kernel::{AppError, FilmId};
use sqlx::PgPool;
use time::{Date, Month};

const BOTH_DATES: FilmId = FilmId(27205);
const PRIMARY_ONLY: FilmId = FilmId(157336);
const TURKISH_ONLY: FilmId = FilmId(155);
const NO_DATE: FilmId = FilmId(1001);
const UNKNOWN: FilmId = FilmId(999_999);

fn date(year: i32, month: Month, day: u8) -> Date {
    Date::from_calendar_date(year, month, day).unwrap()
}

async fn seed(db: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title, release_date) VALUES
             (27205, 'Başlangıç', 'Inception', '2010-07-15'),
             (157336, 'Yıldızlararası', 'Interstellar', '2014-11-05'),
             (155, 'Kara Şövalye', 'The Dark Knight', NULL),
             (1001, 'Az Bilinen', 'Little Known', NULL);
         INSERT INTO catalog.releases_tr (film_id, release_date, release_type) VALUES
             (27205, '2010-07-30', 3),
             (155, '2008-07-25', 3);",
    )
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn release_dates_in_one_call(db: PgPool) {
    seed(&db).await;
    let dates = CatalogService::new(db)
        .release_dates(&[BOTH_DATES, PRIMARY_ONLY, TURKISH_ONLY, BOTH_DATES])
        .await
        .unwrap();

    assert_eq!(dates.len(), 3, "a repeated id gives one entry");
    assert_eq!(
        dates[&BOTH_DATES],
        ReleaseDate {
            date: date(2010, Month::July, 30),
            turkish: true,
        }
    );
    assert_eq!(
        dates[&PRIMARY_ONLY],
        ReleaseDate {
            date: date(2014, Month::November, 5),
            turkish: false,
        }
    );
    assert_eq!(
        dates[&TURKISH_ONLY],
        ReleaseDate {
            date: date(2008, Month::July, 25),
            turkish: true,
        }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_and_dateless_films_left_out(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let dates = service
        .release_dates(&[NO_DATE, UNKNOWN, PRIMARY_ONLY])
        .await
        .unwrap();
    assert_eq!(dates.keys().collect::<Vec<_>>(), [&PRIMARY_ONLY]);

    assert!(service.release_dates(&[]).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn over_1000_ids_is_validation(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let mut films: Vec<FilmId> = (1_000_001..=1_000_999).map(FilmId).collect();
    films.push(PRIMARY_ONLY);
    assert_eq!(films.len(), 1000);
    assert_eq!(service.release_dates(&films).await.unwrap().len(), 1);

    films.push(UNKNOWN);
    assert!(matches!(
        service.release_dates(&films).await,
        Err(AppError::Validation(_))
    ));
}
