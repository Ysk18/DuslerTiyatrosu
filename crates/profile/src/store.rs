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

/// Adds the film to the user's watchlist; a film already on it keeps its place.
pub async fn add_to_watchlist(db: &PgPool, user: UserId, film: FilmId) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO profile.watchlist (user_id, film_id) VALUES ($1, $2)
         ON CONFLICT (user_id, film_id) DO NOTHING",
    )
    .bind(user)
    .bind(film)
    .execute(db)
    .await?;
    Ok(())
}

/// Removes the film from the user's watchlist, if it is there.
pub async fn remove_from_watchlist(
    db: &PgPool,
    user: UserId,
    film: FilmId,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM profile.watchlist WHERE user_id = $1 AND film_id = $2")
        .bind(user)
        .bind(film)
        .execute(db)
        .await?;
    Ok(())
}

/// The user's watchlist, most recently added first.
pub async fn watchlist(db: &PgPool, user: UserId) -> Result<Vec<FilmId>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT film_id FROM profile.watchlist WHERE user_id = $1
         ORDER BY added_at DESC, film_id DESC",
    )
    .bind(user)
    .fetch_all(db)
    .await
}

/// Whether the film is on the user's watchlist.
pub async fn is_on_watchlist(db: &PgPool, user: UserId, film: FilmId) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM profile.watchlist WHERE user_id = $1 AND film_id = $2)",
    )
    .bind(user)
    .bind(film)
    .fetch_one(db)
    .await
}

/// Every `(user, film)` pair where one of `films` is on the user's watchlist.
pub async fn watchers(db: &PgPool, films: &[FilmId]) -> Result<Vec<(UserId, FilmId)>, sqlx::Error> {
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query_as("SELECT user_id, film_id FROM profile.watchlist WHERE film_id = ANY($1)")
        .bind(&film_ids)
        .fetch_all(db)
        .await
}
