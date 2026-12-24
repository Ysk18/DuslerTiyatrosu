//! Members, room roles, removals and invite codes.

use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

/// The role of `user` in `room`, if they are a member.
pub async fn role_of(
    db: impl PgExecutor<'_>,
    room: Uuid,
    user: Uuid,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT role FROM chat.members WHERE room_id = $1 AND user_id = $2")
        .bind(room)
        .bind(user)
        .fetch_optional(db)
        .await
}

/// The rooms and conversations both `a` and `b` are members of, at most `limit`.
pub async fn shared_rooms(
    db: impl PgExecutor<'_>,
    a: Uuid,
    b: Uuid,
    limit: i64,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT mine.room_id FROM chat.members mine
         JOIN chat.members theirs ON theirs.room_id = mine.room_id AND theirs.user_id = $2
         WHERE mine.user_id = $1
         ORDER BY mine.room_id
         LIMIT $3",
    )
    .bind(a)
    .bind(b)
    .bind(limit)
    .fetch_all(db)
    .await
}

pub async fn member_count(db: impl PgExecutor<'_>, room: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT count(*) FROM chat.members WHERE room_id = $1")
        .bind(room)
        .fetch_one(db)
        .await
}

/// `(user, role)` of every member, longest-standing first.
pub async fn members_with_roles(
    db: impl PgExecutor<'_>,
    room: Uuid,
) -> sqlx::Result<Vec<(Uuid, String)>> {
    sqlx::query_as(
        "SELECT user_id, role FROM chat.members WHERE room_id = $1 ORDER BY joined_at, user_id",
    )
    .bind(room)
    .fetch_all(db)
    .await
}

/// `(user, role, joined_at)` of the members of `room`, longest-standing first; `joined_at` as
/// RFC 3339 UTC text (BG-CHAT-04).
pub async fn members_with_roles_and_dates(
    db: impl PgExecutor<'_>,
    room: Uuid,
) -> sqlx::Result<Vec<(Uuid, String, String)>> {
    sqlx::query_as(
        "SELECT user_id, role, chat.rfc3339(joined_at)
           FROM chat.members WHERE room_id = $1 ORDER BY joined_at, user_id",
    )
    .bind(room)
    .fetch_all(db)
    .await
}

pub async fn insert_member(
    db: impl PgExecutor<'_>,
    room: Uuid,
    user: Uuid,
    role: &str,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO chat.members (room_id, user_id, role) VALUES ($1, $2, $3)")
        .bind(room)
        .bind(user)
        .bind(role)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn set_role(
    db: impl PgExecutor<'_>,
    room: Uuid,
    user: Uuid,
    role: &str,
) -> sqlx::Result<u64> {
    let done = sqlx::query("UPDATE chat.members SET role = $3 WHERE room_id = $1 AND user_id = $2")
        .bind(room)
        .bind(user)
        .bind(role)
        .execute(db)
        .await?;
    Ok(done.rows_affected())
}

/// Mutes or unmutes the counters of `room` for its member `user` (BG-CHAT-12).
pub async fn set_muted(db: &PgPool, room: Uuid, user: Uuid, muted: bool) -> sqlx::Result<u64> {
    let done =
        sqlx::query("UPDATE chat.members SET muted = $3 WHERE room_id = $1 AND user_id = $2")
            .bind(room)
            .bind(user)
            .bind(muted)
            .execute(db)
            .await?;
    Ok(done.rows_affected())
}

/// The other member of the private conversation `room` than `user`, and whether they muted it.
pub async fn other_member(
    db: &PgPool,
    room: Uuid,
    user: Uuid,
) -> sqlx::Result<Option<(Uuid, bool)>> {
    sqlx::query_as("SELECT user_id, muted FROM chat.members WHERE room_id = $1 AND user_id <> $2")
        .bind(room)
        .bind(user)
        .fetch_optional(db)
        .await
}

pub async fn delete_member(db: impl PgExecutor<'_>, room: Uuid, user: Uuid) -> sqlx::Result<u64> {
    let done = sqlx::query("DELETE FROM chat.members WHERE room_id = $1 AND user_id = $2")
        .bind(room)
        .bind(user)
        .execute(db)
        .await?;
    Ok(done.rows_affected())
}

pub async fn is_removed(db: impl PgExecutor<'_>, room: Uuid, user: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM chat.removals WHERE room_id = $1 AND user_id = $2)",
    )
    .bind(room)
    .bind(user)
    .fetch_one(db)
    .await
}

/// Records that `by`, whose username is `by_name` now, removed `user` from `room`.
pub async fn insert_removal(
    db: impl PgExecutor<'_>,
    room: Uuid,
    user: Uuid,
    by: Uuid,
    by_name: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO chat.removals (room_id, user_id, removed_by, removed_by_name)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (room_id, user_id) DO NOTHING",
    )
    .bind(room)
    .bind(user)
    .bind(by)
    .bind(by_name)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_removal(db: &PgPool, room: Uuid, user: Uuid) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM chat.removals WHERE room_id = $1 AND user_id = $2")
        .bind(room)
        .bind(user)
        .execute(db)
        .await?;
    Ok(())
}

/// `(user, removed_at, removed_by, removed_by_name)` of a removal; `removed_at` as RFC 3339 UTC
/// text.
pub type RemovalRow = (Uuid, String, Option<Uuid>, Option<String>);

/// The users removed from `room`, most recent first.
pub async fn removals(
    db: &PgPool,
    room: Uuid,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<RemovalRow>> {
    sqlx::query_as(
        "SELECT user_id, chat.rfc3339(removed_at), removed_by, removed_by_name
           FROM chat.removals
          WHERE room_id = $1
          ORDER BY removed_at DESC, user_id
          LIMIT $2 OFFSET $3",
    )
    .bind(room)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Stores a new invite code valid for `days` days. `None` when the code is already taken.
pub async fn insert_invite(
    db: impl PgExecutor<'_>,
    code: &str,
    room: Uuid,
    by: Uuid,
    days: i32,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(
        "INSERT INTO chat.invites (code, room_id, created_by, expires_at)
         VALUES ($1, $2, $3, now() + make_interval(days => $4))
         ON CONFLICT (code) DO NOTHING
         RETURNING chat.rfc3339(expires_at)",
    )
    .bind(code)
    .bind(room)
    .bind(by)
    .bind(days)
    .fetch_optional(db)
    .await
}

/// Codes of `room` that still work: not revoked and not expired.
pub async fn active_invite_count(db: impl PgExecutor<'_>, room: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT count(*) FROM chat.invites
          WHERE room_id = $1 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(room)
    .fetch_one(db)
    .await
}

/// The open private room a valid code leads to: not revoked and not expired (FR-11.3).
pub async fn invite_room(db: &PgPool, code: &str) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "SELECT i.room_id
           FROM chat.invites i
           JOIN chat.rooms r ON r.id = i.room_id
          WHERE i.code = $1 AND i.revoked_at IS NULL AND i.expires_at > now()
            AND r.kind = 'private' AND r.closed_at IS NULL",
    )
    .bind(code)
    .fetch_optional(db)
    .await
}

/// `(code, expires_at)` of the valid codes of `room`, newest first.
pub async fn active_invites(db: &PgPool, room: Uuid) -> sqlx::Result<Vec<(String, String)>> {
    sqlx::query_as(
        "SELECT code, chat.rfc3339(expires_at)
           FROM chat.invites
          WHERE room_id = $1 AND revoked_at IS NULL AND expires_at > now()
          ORDER BY created_at DESC, code",
    )
    .bind(room)
    .fetch_all(db)
    .await
}

/// `(code, revoked, ended_at)` of the codes of `room` that stopped working in the last `days`
/// days, the latest first. A code revoked after it had expired ended when it expired.
pub async fn earlier_invites(
    db: &PgPool,
    room: Uuid,
    days: i32,
    limit: i64,
) -> sqlx::Result<Vec<(String, bool, String)>> {
    sqlx::query_as(
        "SELECT i.code, COALESCE(i.revoked_at < i.expires_at, false), chat.rfc3339(e.ended_at)
           FROM chat.invites i
          CROSS JOIN LATERAL (SELECT LEAST(i.revoked_at, i.expires_at) AS ended_at) e
          WHERE i.room_id = $1
            AND (i.revoked_at IS NOT NULL OR i.expires_at <= now())
            AND e.ended_at > now() - make_interval(days => $2)
          ORDER BY e.ended_at DESC, i.code
          LIMIT $3",
    )
    .bind(room)
    .bind(days)
    .bind(limit)
    .fetch_all(db)
    .await
}

pub async fn revoke_invite(db: &PgPool, room: Uuid, code: &str) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE chat.invites SET revoked_at = now()
          WHERE room_id = $1 AND code = $2 AND revoked_at IS NULL",
    )
    .bind(room)
    .bind(code)
    .execute(db)
    .await?;
    Ok(())
}
