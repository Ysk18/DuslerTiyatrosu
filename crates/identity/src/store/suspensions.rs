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

/// Records a suspension of `user` starting at `starts_at`; `ends_at` `None` is indefinite.
pub(crate) async fn insert(
    conn: &mut PgConnection,
    user: Uuid,
    reason: &str,
    by: Uuid,
    by_name: Option<&str>,
    starts_at: OffsetDateTime,
    ends_at: Option<OffsetDateTime>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.suspensions
                (id, user_id, reason, suspended_by, suspended_by_name, starts_at, ends_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(reason)
    .bind(by)
    .bind(by_name)
    .bind(starts_at)
    .bind(ends_at)
    .execute(conn)
    .await?;
    Ok(())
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
