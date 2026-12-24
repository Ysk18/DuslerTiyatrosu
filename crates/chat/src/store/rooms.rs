//! Rooms: creating, locking, listing and closing them.

use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

/// Locks the room row for a membership change (design D2). `(kind, open)`, or `None` if the
/// room does not exist.
pub async fn lock_room(
    db: impl PgExecutor<'_>,
    room: Uuid,
) -> sqlx::Result<Option<(String, bool)>> {
    sqlx::query_as("SELECT kind, closed_at IS NULL FROM chat.rooms WHERE id = $1 FOR UPDATE")
        .bind(room)
        .fetch_optional(db)
        .await
}

/// Holds the room joins of `user` until the transaction ends, so the per-user room cap holds when
/// one user joins several rooms at once (design D13). Join paths take it after the room lock.
pub async fn lock_rooms_of(db: impl PgExecutor<'_>, user: Uuid) -> sqlx::Result<()> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('chat.rooms_of:' || $1::text, 0))")
        .bind(user)
        .execute(db)
        .await?;
    Ok(())
}

/// How many open public and private rooms `user` is a member of; private conversations have
/// their own limit (SR-44, [`conversation_partners`]).
pub async fn open_room_count(db: impl PgExecutor<'_>, user: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT count(*)
           FROM chat.members m
           JOIN chat.rooms r ON r.id = m.room_id
          WHERE m.user_id = $1 AND r.closed_at IS NULL AND r.kind <> 'direct'",
    )
    .bind(user)
    .fetch_one(db)
    .await
}

/// The other users of `user`'s open private conversations, for the conversation limit (SR-44):
/// the caller leaves out those blocked with `user`.
pub async fn conversation_partners(db: impl PgExecutor<'_>, user: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT other.user_id
           FROM chat.members m
           JOIN chat.rooms r ON r.id = m.room_id AND r.kind = 'direct' AND r.closed_at IS NULL
           JOIN chat.members other ON other.room_id = r.id AND other.user_id <> m.user_id
          WHERE m.user_id = $1",
    )
    .bind(user)
    .fetch_all(db)
    .await
}

/// The open rooms `user` is a member of, in id order: the order account deletion locks them
/// in, so two transactions that lock several rooms cannot deadlock on them.
pub async fn open_rooms_of(db: impl PgExecutor<'_>, user: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT r.id
           FROM chat.members m
           JOIN chat.rooms r ON r.id = m.room_id
          WHERE m.user_id = $1 AND r.closed_at IS NULL
          ORDER BY r.id",
    )
    .bind(user)
    .fetch_all(db)
    .await
}

/// Who wrote a room's name and description: the user and their username now, kept for after
/// the account is deleted (SEC-CHAT-15).
#[derive(Debug, Clone, Copy)]
pub struct TextBy<'a> {
    pub user: Uuid,
    pub name: Option<&'a str>,
}

/// A new room; `texts` is `None` for a private conversation, which has no name.
pub async fn insert_room(
    db: impl PgExecutor<'_>,
    room: Uuid,
    kind: &str,
    name: Option<&str>,
    description: Option<&str>,
    texts: Option<TextBy<'_>>,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO chat.rooms (id, kind, name, description, text_by, text_by_name)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(room)
    .bind(kind)
    .bind(name)
    .bind(description)
    .bind(texts.map(|texts| texts.user))
    .bind(texts.and_then(|texts| texts.name))
    .execute(db)
    .await?;
    Ok(())
}

/// New texts by `texts.user`, who becomes their writer. True if they changed; the same texts
/// again change nothing, not even the writer.
pub async fn update_room(
    db: &PgPool,
    room: Uuid,
    name: &str,
    description: Option<&str>,
    texts: TextBy<'_>,
) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "UPDATE chat.rooms SET name = $2, description = $3, text_by = $4, text_by_name = $5 \
         WHERE id = $1 AND (name, description) IS DISTINCT FROM ($2, $3)",
    )
    .bind(room)
    .bind(name)
    .bind(description)
    .bind(texts.user)
    .bind(texts.name)
    .execute(db)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Makes a public room private (SR-41): its new owner has no blue tick, so it leaves Discover and
/// is joined only with an invite code from now on.
pub async fn make_private(db: impl PgExecutor<'_>, room: Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE chat.rooms SET kind = 'private' WHERE id = $1 AND kind = 'public'")
        .bind(room)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn close_room(db: impl PgExecutor<'_>, room: Uuid) -> sqlx::Result<u64> {
    let done =
        sqlx::query("UPDATE chat.rooms SET closed_at = now() WHERE id = $1 AND closed_at IS NULL")
            .bind(room)
            .execute(db)
            .await?;
    Ok(done.rows_affected())
}

/// `(kind, name, description, viewer's role, viewer muted it, members)` of an open room the viewer
/// is in.
pub type RoomRow = (String, Option<String>, Option<String>, String, bool, i64);

pub async fn room_details(db: &PgPool, room: Uuid, viewer: Uuid) -> sqlx::Result<Option<RoomRow>> {
    sqlx::query_as(
        "SELECT r.kind, r.name, r.description, m.role, m.muted,
                (SELECT count(*) FROM chat.members x WHERE x.room_id = r.id)
           FROM chat.rooms r
           JOIN chat.members m ON m.room_id = r.id AND m.user_id = $2
          WHERE r.id = $1 AND r.closed_at IS NULL",
    )
    .bind(room)
    .bind(viewer)
    .fetch_optional(db)
    .await
}

/// `(id, name, description, owner, members)` of a public room.
pub type PublicRoomRow = (Uuid, String, Option<String>, Uuid, i64);

/// The open public rooms as [`PublicRoomRow`]s, as a literal so that queries stay `&'static str`:
/// Discover and the preview of one room can never show different rooms or fields.
macro_rules! open_public_rooms {
    () => {
        "SELECT r.id, r.name, r.description, o.user_id,
                (SELECT count(*) FROM chat.members x WHERE x.room_id = r.id) AS member_count
           FROM chat.rooms r
           JOIN chat.members o ON o.room_id = r.id AND o.role = 'owner'
          WHERE r.kind = 'public' AND r.closed_at IS NULL"
    };
}

/// The open public room `room` (BG-CHAT-09); `None` for any other room.
pub async fn public_room(db: &PgPool, room: Uuid) -> sqlx::Result<Option<PublicRoomRow>> {
    sqlx::query_as(concat!(open_public_rooms!(), " AND r.id = $1"))
        .bind(room)
        .fetch_optional(db)
        .await
}

/// Open public rooms, most members first, optionally only those whose name matches the `LIKE`
/// pattern `name_like` (case-insensitive).
pub async fn public_rooms(
    db: &PgPool,
    name_like: Option<&str>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<PublicRoomRow>> {
    sqlx::query_as(concat!(
        open_public_rooms!(),
        " AND ($1::text IS NULL OR r.name ILIKE $1)
          ORDER BY member_count DESC, r.created_at, r.id
          LIMIT $2 OFFSET $3"
    ))
    .bind(name_like)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// The ids of the open rooms and conversations of `user`, each with the other member of a
/// private conversation (`None` for a group room), for a new `/ws` connection and
/// `ChatService::rooms_of`.
pub async fn open_room_ids(db: &PgPool, user: Uuid) -> sqlx::Result<Vec<(Uuid, Option<Uuid>)>> {
    sqlx::query_as(
        "SELECT m.room_id, other.user_id
           FROM chat.members m
           JOIN chat.rooms r ON r.id = m.room_id
           LEFT JOIN chat.members other
                  ON r.kind = 'direct' AND other.room_id = r.id AND other.user_id <> m.user_id
          WHERE m.user_id = $1 AND r.closed_at IS NULL",
    )
    .bind(user)
    .fetch_all(db)
    .await
}

/// The name of `room` in any state: `None` for an unknown room, `Some(None)` for a private
/// conversation (BG-CHAT-17).
pub async fn room_name(db: &PgPool, room: Uuid) -> sqlx::Result<Option<Option<String>>> {
    sqlx::query_scalar("SELECT name FROM chat.rooms WHERE id = $1")
        .bind(room)
        .fetch_optional(db)
        .await
}

/// `(kind, name)` of `room` in any state; `None` for an unknown room.
pub async fn room_kind_and_name(
    db: &PgPool,
    room: Uuid,
) -> sqlx::Result<Option<(String, Option<String>)>> {
    sqlx::query_as("SELECT kind, name FROM chat.rooms WHERE id = $1")
        .bind(room)
        .fetch_optional(db)
        .await
}

/// A row of a user's own room list.
#[derive(Debug, sqlx::FromRow)]
pub struct MyRoomRow {
    pub id: Uuid,
    pub kind: String,
    pub name: Option<String>,
    pub other: Option<Uuid>,
    pub role: String,
    pub members: i64,
    pub unread: i64,
    pub muted: bool,
    /// The newest item the user sees (BG-CHAT-10).
    pub last_item: Option<Uuid>,
}

/// The open rooms of `user`, the most recently active first, with their unread counters
/// (design D7): the other members' visible items after the read mark, or after joining.
/// `hidden_authors`' messages are not counted as unread, never the newest item and so never move
/// a room up, and a private conversation with one of `blocked` is left out (FR-11.9, FR-11.12). A
/// removed message is not the newest item, also for staff: the list is no moderation tool. In a
/// group room `user` owns or moderates, only `staff_hidden` (the suspended authors) are left out
/// of the counter: a blocked member's messages still need them (SR-16). There the newest item
/// leaves out `staff_unpreviewed`, the suspended authors and those `user` blocked (whose messages
/// the room collapses), but not a member who blocked `user`: the room shows that member's
/// messages unmarked, so skipping them here would tell `user` about the block (SEC-WEB-05).
pub async fn my_rooms(
    db: &PgPool,
    user: Uuid,
    hidden_authors: &[Uuid],
    blocked: &[Uuid],
    staff_hidden: &[Uuid],
    staff_unpreviewed: &[Uuid],
) -> sqlx::Result<Vec<MyRoomRow>> {
    sqlx::query_as(
        "SELECT r.id, r.kind, r.name, other.user_id AS other, m.role, m.muted,
                (SELECT count(*) FROM chat.members x WHERE x.room_id = r.id) AS members,
                (SELECT count(*) FROM chat.messages g
                  WHERE g.room_id = r.id
                    AND COALESCE(g.author_id, g.card_author_id) IS DISTINCT FROM m.user_id
                    AND (g.author_id IS NULL OR g.author_id <> ALL($2)
                         OR (r.kind <> 'direct' AND m.role IN ('owner', 'moderator')
                             AND g.author_id <> ALL($4)))
                    AND g.deleted_at IS NULL AND g.removed_at IS NULL
                    AND g.created_at > COALESCE(rm.last_read_at, m.joined_at)) AS unread,
                last.id AS last_item
           FROM chat.members m
           JOIN chat.rooms r ON r.id = m.room_id
           LEFT JOIN chat.read_marks rm ON rm.room_id = r.id AND rm.user_id = m.user_id
           LEFT JOIN chat.members other
                  ON r.kind = 'direct' AND other.room_id = r.id AND other.user_id <> m.user_id
           LEFT JOIN LATERAL (
                SELECT g.id, g.created_at FROM chat.messages g
                 WHERE g.room_id = r.id AND g.removed_at IS NULL
                   AND (g.author_id IS NULL
                        OR CASE WHEN r.kind <> 'direct' AND m.role IN ('owner', 'moderator')
                                THEN g.author_id <> ALL($5)
                                ELSE g.author_id <> ALL($2) END)
                 ORDER BY g.created_at DESC, g.id DESC
                 LIMIT 1) last ON true
          WHERE m.user_id = $1 AND r.closed_at IS NULL
            AND (other.user_id IS NULL OR other.user_id <> ALL($3))
          ORDER BY last.created_at DESC NULLS LAST, m.joined_at DESC, r.id
          LIMIT $6",
    )
    .bind(user)
    .bind(hidden_authors)
    .bind(blocked)
    .bind(staff_hidden)
    .bind(staff_unpreviewed)
    // The rooms and conversations a user can be in (D13, D16); conversations that come back
    // after an unblock can pass it, and the least recently active are left out.
    .bind(crate::ROOMS_PER_USER + crate::CONVERSATIONS_PER_USER)
    .fetch_all(db)
    .await
}

/// Marks `room` as read by `user` now (FR-11.14).
pub async fn mark_read(db: &PgPool, room: Uuid, user: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO chat.read_marks (room_id, user_id, last_read_at) VALUES ($1, $2, now())
         ON CONFLICT (room_id, user_id) DO UPDATE SET last_read_at = now()",
    )
    .bind(room)
    .bind(user)
    .execute(db)
    .await?;
    Ok(())
}

/// `(kind, name, description, text_by, text_by_name)` of a room that moderation has not removed:
/// who wrote the texts, and their username for after the account is gone (SEC-CHAT-15).
pub type RoomSnapshotRow = (
    String,
    Option<String>,
    Option<String>,
    Option<Uuid>,
    Option<String>,
);

pub async fn room_snapshot(db: &PgPool, room: Uuid) -> sqlx::Result<Option<RoomSnapshotRow>> {
    sqlx::query_as(
        "SELECT r.kind, r.name, r.description, r.text_by, r.text_by_name
           FROM chat.rooms r
          WHERE r.id = $1 AND r.removed_at IS NULL",
    )
    .bind(room)
    .fetch_optional(db)
    .await
}

/// Removes and closes the room (FR-15.6). True if this call removed it; repeating it changes
/// nothing and returns false.
pub async fn remove_room(db: &PgPool, room: Uuid) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "UPDATE chat.rooms
            SET removed_at = now(), closed_at = COALESCE(closed_at, now())
          WHERE id = $1 AND removed_at IS NULL",
    )
    .bind(room)
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Opens a removed room again (SR-19, an Admin's restore), on the caller's connection with the
/// room locked. It stays closed when it was closed before the removal (`remove_room` set
/// `closed_at` with the same `now()` only when it was open) or when `reopen` is false (nobody is
/// left to own it). `false` when the room was not removed.
pub async fn restore_room(conn: &mut PgConnection, room: Uuid, reopen: bool) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "UPDATE chat.rooms
            SET closed_at = CASE WHEN $2 AND closed_at = removed_at THEN NULL ELSE closed_at END,
                removed_at = NULL
          WHERE id = $1 AND removed_at IS NOT NULL",
    )
    .bind(room)
    .bind(reopen)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Whether `room` has an owner among its members.
pub async fn has_owner(db: impl PgExecutor<'_>, room: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM chat.members WHERE room_id = $1 AND role = 'owner')",
    )
    .bind(room)
    .fetch_one(db)
    .await
}

/// The admin statistics' rooms (FR-04.7, ADR 0026): open public and private rooms, not closed
/// by their last member (FR-11.7) or by moderation (`remove_room` also closes the room);
/// private conversations are not rooms.
pub async fn count_rooms(db: &PgPool) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT count(*) FROM chat.rooms WHERE kind <> 'direct' AND closed_at IS NULL",
    )
    .fetch_one(db)
    .await
}
