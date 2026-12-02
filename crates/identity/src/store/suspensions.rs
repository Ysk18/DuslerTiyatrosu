//! `identity.suspensions`.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

pub(crate) async fn is_active(
    conn: &mut PgConnection,
    user: Uuid,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM identity.suspensions
                         WHERE user_id = $1 AND lifted_at IS NULL AND starts_at <= $2
                           AND (ends_at IS NULL OR ends_at > $2))",
    )
    .bind(user)
    .bind(now)
    .fetch_one(conn)
    .await
}

/// Every user with an active suspension now, each once. The table holds one row per moderator
/// action, so this is small; it serves aggregates that leave suspended users out (FR-08.7).
pub(crate) async fn active_users(
    conn: &mut PgConnection,
    now: OffsetDateTime,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT DISTINCT user_id FROM identity.suspensions
          WHERE lifted_at IS NULL AND starts_at <= $1 AND (ends_at IS NULL OR ends_at > $1)",
    )
    .bind(now)
    .fetch_all(conn)
    .await
}
