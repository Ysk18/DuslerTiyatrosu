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

/// For each of `owners` that exists: whether they are suspended now, and whether a block
/// stands between them and `viewer` (either direction; `false` for a guest). Missing users are
/// left out.
pub(crate) async fn owners_state(
    conn: &mut PgConnection,
    owners: &[Uuid],
    viewer: Option<Uuid>,
    now: OffsetDateTime,
) -> Result<Vec<(Uuid, bool, bool)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT u.id,
                EXISTS (SELECT 1 FROM identity.suspensions s
                         WHERE s.user_id = u.id AND s.lifted_at IS NULL AND s.starts_at <= $2
                           AND (s.ends_at IS NULL OR s.ends_at > $2)) AS suspended,
                EXISTS (SELECT 1 FROM identity.blocks b
                         WHERE (b.blocker = u.id AND b.blocked = $3)
                            OR (b.blocker = $3 AND b.blocked = u.id)) AS blocked
           FROM identity.users u
          WHERE u.id = ANY($1)",
    )
    .bind(owners)
    .bind(now)
    .bind(viewer)
    .fetch_all(conn)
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
