//! Screenings' part of the admin statistics (FR-04.7, ADR 0026): every Movie Night and Film
//! Event, cancelled and ended ones included, except those moderation removed.

use std::collections::HashMap;

use identity::{PlatformCount, StatsSource};
use screenings::ScreeningsCounts;
use sqlx::PgPool;
use uuid::Uuid;

async fn night(db: &PgPool, removed: bool) {
    sqlx::query(
        "INSERT INTO screenings.movie_nights
                (id, room_id, created_by_name, starts_at, voting_deadline, removed_at)
         VALUES ($1, $2, 'ada', now() + interval '2 days', now() + interval '1 day',
                 CASE WHEN $3 THEN now() END)",
    )
    .bind(Uuid::now_v7())
    .bind(Uuid::now_v7())
    .bind(removed)
    .execute(db)
    .await
    .unwrap();
}

async fn event(db: &PgPool, removed: bool) {
    sqlx::query(
        "INSERT INTO screenings.film_events
                (id, room_id, created_by_name, film_id, starts_at, venue_name, venue_address,
                 removed_at)
         VALUES ($1, $2, 'ada', 1, now() + interval '2 days', 'Moda Hall', 'Moda, Istanbul',
                 CASE WHEN $3 THEN now() END)",
    )
    .bind(Uuid::now_v7())
    .bind(Uuid::now_v7())
    .bind(removed)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn counts_its_own_records(db: PgPool) {
    let counts = |db: PgPool| async move {
        ScreeningsCounts::new(db)
            .counts()
            .await
            .unwrap()
            .into_iter()
            .collect::<HashMap<_, _>>()
    };
    assert_eq!(
        counts(db.clone()).await,
        HashMap::from([
            (PlatformCount::MovieNights, 0),
            (PlatformCount::FilmEvents, 0)
        ])
    );

    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title) VALUES (1, 'Alien', 'Alien')",
    )
    .execute(&db)
    .await
    .unwrap();
    night(&db, false).await;
    night(&db, false).await;
    night(&db, true).await;
    event(&db, false).await;
    event(&db, true).await;

    assert_eq!(
        counts(db).await,
        HashMap::from([
            (PlatformCount::MovieNights, 2),
            (PlatformCount::FilmEvents, 1)
        ])
    );
}
