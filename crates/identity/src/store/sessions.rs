//! `identity.sessions` and `identity.refresh_tokens`.

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// A new session. `parent`: the app session whose hand-off code made it (ADR 0036); `None` for a
/// login.
#[allow(clippy::too_many_arguments, reason = "one row, all values needed")]
pub(crate) async fn insert_session(
    conn: &mut PgConnection,
    id: Uuid,
    user: Uuid,
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
    user_agent: Option<&str>,
    client: &str,
    parent: Option<Uuid>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.sessions
                (id, user_id, created_at, last_used_at, expires_at, user_agent, client, parent_id)
         VALUES ($1, $2, $3, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user)
    .bind(now)
    .bind(expires_at)
    .bind(user_agent)
    .bind(client)
    .bind(parent)
    .execute(conn)
    .await?;
    Ok(())
}

/// The client a session was made for (`web` or `mobile`); `None` for an unknown session.
pub(crate) async fn client_of(
    conn: &mut PgConnection,
    session: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT client FROM identity.sessions WHERE id = $1")
        .bind(session)
        .fetch_optional(conn)
        .await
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

/// A session with a parent (a hand-off code's web session, ADR 0036) is alive only while its
/// parent is too: not revoked, not past its end, not deleted. `s` is the session's alias.
const PARENT_ALIVE: &str = "(s.parent_id IS NULL OR EXISTS (
        SELECT 1 FROM identity.sessions parent
         WHERE parent.id = s.parent_id AND parent.revoked_at IS NULL AND parent.expires_at > $3))";

/// What every token resolution and refresh needs, in one indexed query (spec §7.1, §7.2): the
/// user's current role, whether the session is alive (not revoked, not past its absolute end, its
/// parent alive if it has one), whether the e-mail is still verified and whether the user is
/// suspended. `None` when the session does not exist for that user (or the user was deleted).
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct SessionState {
    pub(crate) role: String,
    pub(crate) alive: bool,
    pub(crate) verified: bool,
    pub(crate) suspended: bool,
}

pub(crate) async fn session_state(
    conn: &mut PgConnection,
    session: Uuid,
    user: Uuid,
    now: OffsetDateTime,
) -> Result<Option<SessionState>, sqlx::Error> {
    let sql = format!(
        "SELECT u.role::text AS role,
                (s.revoked_at IS NULL AND s.expires_at > $3 AND {PARENT_ALIVE}) AS alive,
                u.email_verified_at IS NOT NULL AS verified,
                EXISTS (SELECT 1 FROM identity.suspensions p
                         WHERE p.user_id = u.id AND p.lifted_at IS NULL AND p.starts_at <= $3
                           AND (p.ends_at IS NULL OR p.ends_at > $3)) AS suspended
           FROM identity.sessions s
           JOIN identity.users u ON u.id = s.user_id
          WHERE s.id = $1 AND s.user_id = $2"
    );
    // Only the constant `PARENT_ALIVE` is formatted in; the values are bind parameters.
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session)
        .bind(user)
        .bind(now)
        .fetch_optional(conn)
        .await
}

/// Locks one session row (`FOR UPDATE`) before its tokens, the order of the cascade when a
/// session or user is deleted. `false` when the session is gone.
pub(crate) async fn lock(conn: &mut PgConnection, session: Uuid) -> Result<bool, sqlx::Error> {
    let row: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM identity.sessions WHERE id = $1 FOR UPDATE")
            .bind(session)
            .fetch_optional(conn)
            .await?;
    Ok(row.is_some())
}

/// A refresh token with its session, locked for the rotation.
#[derive(Debug, sqlx::FromRow)]
pub(crate) struct RefreshRow {
    pub(crate) id: Uuid,
    pub(crate) session_id: Uuid,
    pub(crate) user_id: Uuid,
    pub(crate) token_expires_at: OffsetDateTime,
    pub(crate) used_at: Option<OffsetDateTime>,
    pub(crate) session_expires_at: OffsetDateTime,
}

/// Locks the token and its session (`FOR UPDATE`), so two refreshes with the same token run one
/// after the other: the second sees `used_at` and is treated as reuse.
pub(crate) async fn find_refresh_for_update(
    conn: &mut PgConnection,
    hash: &[u8; 32],
) -> Result<Option<RefreshRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT r.id, r.session_id, s.user_id, r.expires_at AS token_expires_at, r.used_at,
                s.expires_at AS session_expires_at
           FROM identity.refresh_tokens r
           JOIN identity.sessions s ON s.id = r.session_id
          WHERE r.token_hash = $1
            FOR UPDATE OF r, s",
    )
    .bind(hash.as_slice())
    .fetch_optional(conn)
    .await
}

/// Marks `old` used, inserts its successor and touches the session.
#[allow(
    clippy::too_many_arguments,
    reason = "one statement batch, all values needed"
)]
pub(crate) async fn rotate(
    conn: &mut PgConnection,
    old: Uuid,
    new: Uuid,
    session: Uuid,
    hash: &[u8; 32],
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE identity.refresh_tokens SET used_at = $2, replaced_by = $3 WHERE id = $1")
        .bind(old)
        .bind(now)
        .bind(new)
        .execute(&mut *conn)
        .await?;
    insert_refresh_token(&mut *conn, new, session, hash, now, expires_at).await?;
    sqlx::query("UPDATE identity.sessions SET last_used_at = $2 WHERE id = $1")
        .bind(session)
        .bind(now)
        .execute(conn)
        .await?;
    Ok(())
}

/// Revokes one session and the live sessions its hand-off codes made (its children, ADR 0036)
/// in one statement; returns the ids that were still live.
pub(crate) async fn revoke(
    conn: &mut PgConnection,
    session: Uuid,
    reason: &str,
    now: OffsetDateTime,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE identity.sessions SET revoked_at = $3, revoked_reason = $2
          WHERE (id = $1 OR parent_id = $1) AND revoked_at IS NULL
         RETURNING id",
    )
    .bind(session)
    .bind(reason)
    .bind(now)
    .fetch_all(conn)
    .await
}

/// Unties `session` from its parent: it no longer ends with the app session that made it (a
/// password change made in that browser keeps it, ADR 0036).
pub(crate) async fn detach(conn: &mut PgConnection, session: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE identity.sessions SET parent_id = NULL WHERE id = $1")
        .bind(session)
        .execute(conn)
        .await?;
    Ok(())
}

/// Revokes every live session of `user` except `keep`; returns the revoked ids.
pub(crate) async fn revoke_all(
    conn: &mut PgConnection,
    user: Uuid,
    reason: &str,
    now: OffsetDateTime,
    keep: Option<Uuid>,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE identity.sessions SET revoked_at = $3, revoked_reason = $2
          WHERE user_id = $1 AND revoked_at IS NULL AND ($4::uuid IS NULL OR id <> $4)
         RETURNING id",
    )
    .bind(user)
    .bind(reason)
    .bind(now)
    .bind(keep)
    .fetch_all(conn)
    .await
}

/// Revokes every live session of `user` but `keep` and the app session `keep` came from (its
/// parent, ADR 0036: revoking it would end `keep` too); returns the revoked ids. A session with no
/// parent keeps only itself.
pub(crate) async fn revoke_others(
    conn: &mut PgConnection,
    user: Uuid,
    reason: &str,
    now: OffsetDateTime,
    keep: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE identity.sessions SET revoked_at = $3, revoked_reason = $2
          WHERE user_id = $1 AND revoked_at IS NULL AND id <> $4
            AND id IS DISTINCT FROM (SELECT parent_id FROM identity.sessions WHERE id = $4)
         RETURNING id",
    )
    .bind(user)
    .bind(reason)
    .bind(now)
    .bind(keep)
    .fetch_all(conn)
    .await
}

/// The session and user a refresh token belongs to, in any state.
pub(crate) async fn session_of_refresh(
    conn: &mut PgConnection,
    hash: &[u8; 32],
) -> Result<Option<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.id, s.user_id FROM identity.refresh_tokens r
           JOIN identity.sessions s ON s.id = r.session_id
          WHERE r.token_hash = $1",
    )
    .bind(hash.as_slice())
    .fetch_optional(conn)
    .await
}

/// The user whose current refresh token `hash` is: not used (rotated) or expired, and its session
/// alive (not revoked, before its absolute end). Reads only: no lock, no rotation, no reuse
/// revocation (the suspension notice, BG-ID-04).
pub(crate) async fn user_of_refresh_token(
    conn: &mut PgConnection,
    hash: &[u8; 32],
    now: OffsetDateTime,
) -> Result<Option<Uuid>, sqlx::Error> {
    // `PARENT_ALIVE` compares with `$3`; the same time is bound twice.
    let sql = format!(
        "SELECT s.user_id FROM identity.refresh_tokens r
           JOIN identity.sessions s ON s.id = r.session_id
          WHERE r.token_hash = $1 AND r.used_at IS NULL AND r.expires_at > $2
            AND s.revoked_at IS NULL AND s.expires_at > $2 AND {PARENT_ALIVE}"
    );
    // Only the constant `PARENT_ALIVE` is formatted in; the values are bind parameters.
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(hash.as_slice())
        .bind(now)
        .bind(now)
        .fetch_optional(conn)
        .await
}

/// The user's sessions that are not revoked (their sockets must close).
pub(crate) async fn live_sessions(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM identity.sessions WHERE user_id = $1 AND revoked_at IS NULL FOR UPDATE",
    )
    .bind(user)
    .fetch_all(conn)
    .await
}

/// Clean-up: deletes sessions past their absolute end or revoked before `revoked_before` (their
/// refresh tokens cascade). Returns the number deleted.
pub(crate) async fn delete_ended(
    conn: &mut PgConnection,
    now: OffsetDateTime,
    revoked_before: OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let deleted = sqlx::query(
        "DELETE FROM identity.sessions
          WHERE expires_at <= $1 OR (revoked_at IS NOT NULL AND revoked_at <= $2)",
    )
    .bind(now)
    .bind(revoked_before)
    .execute(conn)
    .await?;
    Ok(deleted.rows_affected())
}

/// Clean-up: deletes expired refresh tokens. Used but unexpired ones stay: they are what detects
/// a replayed token (spec §7.2).
pub(crate) async fn delete_expired_refresh_tokens(
    conn: &mut PgConnection,
    now: OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let deleted = sqlx::query("DELETE FROM identity.refresh_tokens WHERE expires_at <= $1")
        .bind(now)
        .execute(conn)
        .await?;
    Ok(deleted.rows_affected())
}
