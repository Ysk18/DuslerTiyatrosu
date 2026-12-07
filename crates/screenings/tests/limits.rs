//! The write limit of the screenings routes (design section 12, SEC-SCR-01, FR-02.9): at most
//! 60 writes a minute per user, so one account cannot flood a room with nights, events or votes.

mod common;

use common::*;
use kernel::AppError;
use screenings::NewMovieNight;
use sqlx::PgPool;
use time::Duration;

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_61st_write_in_a_minute_is_refused_for_that_user_only(db: PgPool) {
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let room = world.room(&ada, &[&bob]).await;
    let screenings = &world.screenings;
    let night = screenings
        .create_night(
            &ada,
            NewMovieNight {
                room,
                title: None,
                starts_at: NOW + Duration::days(2),
                voting_deadline: NOW + Duration::days(1),
            },
        )
        .await
        .unwrap();
    screenings
        .add_candidate(&ada, night.id, MATRIX)
        .await
        .unwrap();

    // Two writes so far; the same vote again is a write too (NFR-32 makes it harmless).
    for _ in 0..58 {
        screenings.vote(&ada, night.id, MATRIX, true).await.unwrap();
    }
    let refused = screenings.vote(&ada, night.id, MATRIX, true).await;
    assert!(
        matches!(refused, Err(AppError::RateLimited { .. })),
        "expected RateLimited, got {refused:?}"
    );
    assert!(
        matches!(
            screenings.join_night(&ada, night.id).await,
            Err(AppError::RateLimited { .. })
        ),
        "every write route shares the limit"
    );

    screenings.join_night(&bob, night.id).await.unwrap();
    screenings.movie_night(&ada, night.id).await.unwrap();
}
