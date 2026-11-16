//! SQL of the chat area. Every query targets the `chat` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

/// `(kind, role)` of `user` in the open room `room`, if they are a member.
pub async fn membership(
    db: &PgPool,
    user: Uuid,
    room: Uuid,
) -> sqlx::Result<Option<(String, String)>> {
    sqlx::query_as(
        "SELECT r.kind, m.role
           FROM chat.members m
           JOIN chat.rooms r ON r.id = m.room_id
          WHERE m.room_id = $1 AND m.user_id = $2 AND r.closed_at IS NULL",
    )
    .bind(room)
    .bind(user)
    .fetch_optional(db)
    .await
}

/// Whether `room` exists and is open.
pub async fn room_is_open(db: &PgPool, room: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM chat.rooms WHERE id = $1 AND closed_at IS NULL)",
    )
    .bind(room)
    .fetch_one(db)
    .await
}

/// The members of `room`, longest-standing first.
pub async fn members(db: &PgPool, room: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT user_id FROM chat.members WHERE room_id = $1 ORDER BY joined_at, user_id",
    )
    .bind(room)
    .fetch_all(db)
    .await
}

/// Adds the card `(kind, id)` to `room`'s timeline unless that card already exists. Returns
/// the card's timeline item and the room it is in.
pub async fn insert_card(
    db: &PgPool,
    item: Uuid,
    room: Uuid,
    author: Uuid,
    (kind, id): (&str, Uuid),
) -> sqlx::Result<(Uuid, Uuid)> {
    sqlx::query(
        "INSERT INTO chat.messages (id, room_id, author_id, card_kind, card_id)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (card_kind, card_id) WHERE card_kind IS NOT NULL DO NOTHING",
    )
    .bind(item)
    .bind(room)
    .bind(author)
    .bind(kind)
    .bind(id)
    .execute(db)
    .await?;
    sqlx::query_as("SELECT id, room_id FROM chat.messages WHERE card_kind = $1 AND card_id = $2")
        .bind(kind)
        .bind(id)
        .fetch_one(db)
        .await
}

// Writes used by `crate::testing` now and by the room use cases of WBS-11.1 later.

pub async fn insert_room(
    db: impl PgExecutor<'_>,
    room: Uuid,
    kind: &str,
    name: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO chat.rooms (id, kind, name) VALUES ($1, $2, $3)")
        .bind(room)
        .bind(kind)
        .bind(name)
        .execute(db)
        .await?;
    Ok(())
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

pub async fn set_role(db: &PgPool, room: Uuid, user: Uuid, role: &str) -> sqlx::Result<u64> {
    let done = sqlx::query("UPDATE chat.members SET role = $3 WHERE room_id = $1 AND user_id = $2")
        .bind(room)
        .bind(user)
        .bind(role)
        .execute(db)
        .await?;
    Ok(done.rows_affected())
}

pub async fn delete_member(db: &PgPool, room: Uuid, user: Uuid) -> sqlx::Result<u64> {
    let done = sqlx::query("DELETE FROM chat.members WHERE room_id = $1 AND user_id = $2")
        .bind(room)
        .bind(user)
        .execute(db)
        .await?;
    Ok(done.rows_affected())
}

pub async fn close_room(db: &PgPool, room: Uuid) -> sqlx::Result<u64> {
    let done =
        sqlx::query("UPDATE chat.rooms SET closed_at = now() WHERE id = $1 AND closed_at IS NULL")
            .bind(room)
            .execute(db)
            .await?;
    Ok(done.rows_affected())
}

/// The direct room of the pair `(low, high)`, if it exists.
pub async fn conversation(
    db: impl PgExecutor<'_>,
    low: Uuid,
    high: Uuid,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "SELECT room_id FROM chat.conversations WHERE user_low = $1 AND user_high = $2",
    )
    .bind(low)
    .bind(high)
    .fetch_optional(db)
    .await
}

/// Records `room` as the conversation of `(low, high)`. False when the pair already has one.
pub async fn insert_conversation(
    db: impl PgExecutor<'_>,
    low: Uuid,
    high: Uuid,
    room: Uuid,
) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "INSERT INTO chat.conversations (user_low, user_high, room_id) VALUES ($1, $2, $3)
         ON CONFLICT (user_low, user_high) DO NOTHING",
    )
    .bind(low)
    .bind(high)
    .bind(room)
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}
