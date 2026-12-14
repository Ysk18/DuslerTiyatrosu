//! The admin statistics' counts (FR-04.7, ADR 0026).

use sqlx::PgPool;

/// Movie Nights and Film Events moderation has not removed, cancelled and past ones included.
pub async fn platform_counts(db: &PgPool) -> sqlx::Result<(i64, i64)> {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM screenings.movie_nights WHERE removed_at IS NULL),
                (SELECT count(*) FROM screenings.film_events WHERE removed_at IS NULL)",
    )
    .fetch_one(db)
    .await
}
