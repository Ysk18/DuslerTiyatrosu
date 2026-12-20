//! What moderation's queue panel reads about a review (BG-STAFF-05, W-MOD-01 `.1600-review`):
//! its film, the rating and watch date of its log and the spoiler mark, removed reviews
//! included.

mod common;

use common::new_user;
use kernel::{EventBus, FilmId};
use profile::{LogFilm, ProfileService, ReviewFacts};
use sqlx::PgPool;
use time::{Date, Month};
use uuid::Uuid;

const DUNE: FilmId = FilmId(438_631);

async fn setup(db: &PgPool) -> ProfileService {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date)
         VALUES ($1, 'Dune', 'Dune', '2021-09-15')",
    )
    .bind(DUNE)
    .execute(db)
    .await
    .unwrap();
    common::profile_service(db, EventBus::default())
}

/// Logs Dune on 1 Nov 2026 with `rating` stars and a review; returns `(entry, review)`.
async fn reviewed(
    db: &PgPool,
    service: &ProfileService,
    rating: Option<f32>,
    spoiler: bool,
) -> (Uuid, Uuid) {
    let user = new_user(db).await;
    let entry = service
        .log_film(
            user,
            LogFilm {
                film: DUNE,
                watched_on: "2026-11-01".to_owned(),
                rating,
                rewatch: false,
            },
        )
        .await
        .unwrap();
    service
        .write_review(user, entry, "Sand, everywhere.", spoiler)
        .await
        .unwrap();
    let review = sqlx::query_scalar("SELECT id FROM profile.reviews WHERE entry_id = $1")
        .bind(entry)
        .fetch_one(db)
        .await
        .unwrap();
    (entry, review)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn review_context_has_film_rating_spoiler(db: PgPool) {
    let service = setup(&db).await;
    let (entry, review) = reviewed(&db, &service, Some(3.5), true).await;
    let (unrated_entry, unrated) = reviewed(&db, &service, None, false).await;
    let source = service.review_source();

    assert_eq!(
        source.context(review).await.unwrap(),
        Some(ReviewFacts {
            entry,
            film: DUNE,
            film_title: "Dune".to_owned(),
            film_year: Some(2021),
            half_stars: Some(7),
            spoiler: true,
            watched_on: Date::from_calendar_date(2026, Month::November, 1).unwrap(),
        })
    );
    let facts = source.context(unrated).await.unwrap().unwrap();
    assert_eq!(
        (facts.entry, facts.half_stars, facts.spoiler),
        (unrated_entry, None, false)
    );
}

/// The queue keeps a removed review's item; its facts stay readable for the history.
#[sqlx::test(migrations = "../../db/migrations")]
async fn review_context_for_a_removed_review(db: PgPool) {
    let service = setup(&db).await;
    let (entry, review) = reviewed(&db, &service, Some(4.0), false).await;
    let source = service.review_source();
    source.remove(review).await.unwrap();

    let facts = source.context(review).await.unwrap().unwrap();

    assert_eq!(
        (facts.entry, facts.film, facts.half_stars),
        (entry, DUNE, Some(8))
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_review_has_no_context(db: PgPool) {
    let service = setup(&db).await;

    assert_eq!(
        service
            .review_source()
            .context(Uuid::now_v7())
            .await
            .unwrap(),
        None
    );
}
