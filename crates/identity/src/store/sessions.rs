//! `identity.sessions` and `identity.refresh_tokens`.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

pub(crate) async fn insert_session(
    conn: &mut PgConnection,
    id: Uuid,
    user: Uuid,
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
    user_agent: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.sessions (id, user_id, created_at, last_used_at, expires_at, user_agent)
         VALUES ($1, $2, $3, $3, $4, $5)",
    )
    .bind(id)
    .bind(user)
    .bind(now)
    .bind(expires_at)
    .bind(user_agent)
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn insert_refresh_token(
    conn: &mut PgConnection,
    id: Uuid,
    session: Uuid,
    hash: &[u8; 32],
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.refresh_tokens (id, session_id, token_hash, created_at, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(session)
    .bind(hash.as_slice())
    .bind(now)
    .bind(expires_at)
    .execute(conn)
    .await?;
    Ok(())
}

/// What every token resolution needs, in one indexed query (spec §7.1): the user's current role,
/// whether the session is alive (not revoked, not past its absolute end) and whether the user is
/// suspended. `None` when the session does not exist for that user (or the user was deleted).
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct SessionState {
    pub(crate) role: String,
    pub(crate) alive: bool,
    pub(crate) suspended: bool,
}

pub(crate) async fn session_state(
    conn: &mut PgConnection,
    session: Uuid,
    user: Uuid,
    now: OffsetDateTime,
) -> Result<Option<SessionState>, sqlx::Error> {
    sqlx::query_as(
        "SELECT u.role::text AS role,
                (s.revoked_at IS NULL AND s.expires_at > $3) AS alive,
                EXISTS (SELECT 1 FROM identity.suspensions p
                         WHERE p.user_id = u.id AND p.lifted_at IS NULL AND p.starts_at <= $3
                           AND (p.ends_at IS NULL OR p.ends_at > $3)) AS suspended
           FROM identity.sessions s
           JOIN identity.users u ON u.id = s.user_id
          WHERE s.id = $1 AND s.user_id = $2",
    )
    .bind(session)
    .bind(user)
    .bind(now)
    .fetch_optional(conn)
    .await
}
