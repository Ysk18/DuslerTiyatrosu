//! Profile's part of the admin statistics (FR-04.7, ADR 0026): logged films are diary entries
//! (every log, rewatches included); reviews are those moderation has not removed.

use std::collections::HashMap;

use identity::{PlatformCount, StatsSource};
use profile::ProfileCounts;
use sqlx::PgPool;
use uuid::Uuid;

/// A diary entry of `user` for film 1; with a review when `review` is given (`removed` says
/// whether moderation removed it).
async fn log(db: &PgPool, user: kernel::UserId, review: Option<bool>) {
    let entry = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO profile.diary_entries (id, user_id, film_id, watched_on)
         VALUES ($1, $2, 1, current_date)",
    )
    .bind(entry)
    .bind(user.0)
    .execute(db)
    .await
    .unwrap();
    if let Some(removed) = review {
        sqlx::query(
            "INSERT INTO profile.reviews (id, entry_id, body, removed_at)
             VALUES ($1, $2, 'A slow, quiet film.', CASE WHEN $3 THEN now() END)",
        )
        .bind(Uuid::now_v7())
        .bind(entry)
        .bind(removed)
        .execute(db)
        .await
        .unwrap();
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn counts_its_own_records(db: PgPool) {
    let counts = |db: PgPool| async move {
        ProfileCounts::new(db)
            .counts()
            .await
            .unwrap()
            .into_iter()
            .collect::<HashMap<_, _>>()
    };
    assert_eq!(
        counts(db.clone()).await,
        HashMap::from([(PlatformCount::LoggedFilms, 0), (PlatformCount::Reviews, 0)])
    );

    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title) VALUES (1, 'Stalker', 'Stalker')",
    )
    .execute(&db)
    .await
    .unwrap();
    let ada = identity::testing::user(&db).await;
    let bob = identity::testing::user(&db).await;
    log(&db, ada, None).await;
    log(&db, ada, Some(false)).await;
    log(&db, bob, Some(false)).await;
    log(&db, bob, Some(true)).await;

    assert_eq!(
        counts(db).await,
        HashMap::from([(PlatformCount::LoggedFilms, 4), (PlatformCount::Reviews, 2)])
    );
}
