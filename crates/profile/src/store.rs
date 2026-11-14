//! SQL of the profile area. Every query targets the `profile` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

use kernel::{FilmId, UserId};
use sqlx::PgPool;

/// Replaces the user's favorite films with `films`, in this order, in one transaction.
pub async fn replace_favorites(
    db: &PgPool,
    user: UserId,
    films: &[FilmId],
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query("DELETE FROM profile.favorites WHERE user_id = $1")
        .bind(user)
        .execute(&mut *tx)
        .await?;
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query(
        "INSERT INTO profile.favorites (user_id, position, film_id)
         SELECT $1, film.position, film.id
         FROM UNNEST($2::bigint[]) WITH ORDINALITY AS film (id, position)",
    )
    .bind(user)
    .bind(&film_ids)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// The user's favorite films, first position first.
pub async fn favorites(db: &PgPool, user: UserId) -> Result<Vec<FilmId>, sqlx::Error> {
    sqlx::query_scalar("SELECT film_id FROM profile.favorites WHERE user_id = $1 ORDER BY position")
        .bind(user)
        .fetch_all(db)
        .await
}
