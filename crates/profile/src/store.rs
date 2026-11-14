//! SQL of the profile area. Every query targets the `profile` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

use kernel::{FilmId, UserId};
use sqlx::PgPool;

/// Sets the user's current rating of the film, replacing an older one.
pub async fn upsert_rating(
    db: &PgPool,
    user: UserId,
    film: FilmId,
    half_stars: i16,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO profile.ratings (user_id, film_id, half_stars)
         VALUES ($1, $2, $3)
         ON CONFLICT (user_id, film_id)
         DO UPDATE SET half_stars = EXCLUDED.half_stars, rated_at = now()",
    )
    .bind(user)
    .bind(film)
    .bind(half_stars)
    .execute(db)
    .await?;
    Ok(())
}

/// Deletes the user's rating of the film; returns whether there was one.
pub async fn delete_rating(db: &PgPool, user: UserId, film: FilmId) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM profile.ratings WHERE user_id = $1 AND film_id = $2")
        .bind(user)
        .bind(film)
        .execute(db)
        .await?;
    Ok(result.rows_affected() > 0)
}

/// The user's current rating of the film in half stars, if any.
pub async fn rating(db: &PgPool, user: UserId, film: FilmId) -> Result<Option<i16>, sqlx::Error> {
    sqlx::query_scalar("SELECT half_stars FROM profile.ratings WHERE user_id = $1 AND film_id = $2")
        .bind(user)
        .bind(film)
        .fetch_optional(db)
        .await
}

/// Every rating as `(user, film, half stars)`.
pub async fn all_ratings(db: &PgPool) -> Result<Vec<(UserId, FilmId, i16)>, sqlx::Error> {
    sqlx::query_as("SELECT user_id, film_id, half_stars FROM profile.ratings")
        .fetch_all(db)
        .await
}
