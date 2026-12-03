//! `identity.blocks`.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// Whether `target` may be blocked by `blocker`: a verified account that is not suspended at
/// `now` and has not blocked `blocker`. Anything else does not exist for `blocker`.
pub(crate) async fn is_blockable(
    conn: &mut PgConnection,
    blocker: Uuid,
    target: Uuid,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM identity.users u
              WHERE u.id = $2 AND u.email_verified_at IS NOT NULL
                AND NOT EXISTS (SELECT 1 FROM identity.suspensions s
                                 WHERE s.user_id = u.id AND s.lifted_at IS NULL
                                   AND s.starts_at <= $3
                                   AND (s.ends_at IS NULL OR s.ends_at > $3))
                AND NOT EXISTS (SELECT 1 FROM identity.blocks b
                                 WHERE b.blocker = u.id AND b.blocked = $1))",
    )
    .bind(blocker)
    .bind(target)
    .bind(now)
    .fetch_one(conn)
    .await
}

/// Whether `blocker` has blocked `blocked` (one direction).
pub(crate) async fn exists(
    conn: &mut PgConnection,
    blocker: Uuid,
    blocked: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM identity.blocks WHERE blocker = $1 AND blocked = $2)",
    )
    .bind(blocker)
    .bind(blocked)
    .fetch_one(conn)
    .await
}

/// Stores the block; `false` when it already existed.
pub(crate) async fn insert(
    conn: &mut PgConnection,
    blocker: Uuid,
    blocked: Uuid,
    now: OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    let inserted = sqlx::query(
        "INSERT INTO identity.blocks (blocker, blocked, created_at) VALUES ($1, $2, $3)
         ON CONFLICT DO NOTHING",
    )
    .bind(blocker)
    .bind(blocked)
    .bind(now)
    .execute(conn)
    .await?
    .rows_affected();
    Ok(inserted == 1)
}

pub(crate) async fn delete(
    conn: &mut PgConnection,
    blocker: Uuid,
    blocked: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM identity.blocks WHERE blocker = $1 AND blocked = $2")
        .bind(blocker)
        .bind(blocked)
        .execute(conn)
        .await?;
    Ok(())
}

/// A block in either direction between `a` and `b`.
pub(crate) async fn exists_between(
    conn: &mut PgConnection,
    a: Uuid,
    b: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM identity.blocks
                         WHERE (blocker = $1 AND blocked = $2) OR (blocker = $2 AND blocked = $1))",
    )
    .bind(a)
    .bind(b)
    .fetch_one(conn)
    .await
}

/// Everyone `user` blocked or is blocked by, each once.
pub(crate) async fn blocked_with(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT blocked FROM identity.blocks WHERE blocker = $1
         UNION
         SELECT blocker FROM identity.blocks WHERE blocked = $1",
    )
    .bind(user)
    .fetch_all(conn)
    .await
}

/// One page of the users `blocker` blocked, newest first: `(id, username, blocked at)`.
/// Fetches `limit` rows from `offset`.
pub(crate) async fn page_of(
    conn: &mut PgConnection,
    blocker: Uuid,
    offset: i64,
    limit: i64,
) -> Result<Vec<(Uuid, String, OffsetDateTime)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT b.blocked, u.username::text, b.created_at
           FROM identity.blocks b
           JOIN identity.users u ON u.id = b.blocked
          WHERE b.blocker = $1
          ORDER BY b.created_at DESC, b.blocked
          OFFSET $2 LIMIT $3",
    )
    .bind(blocker)
    .bind(offset)
    .bind(limit)
    .fetch_all(conn)
    .await
}
