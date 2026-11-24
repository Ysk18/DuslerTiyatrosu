//! SQL of the chat area. Every query targets the `chat` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).
//!
//! Functions that take `impl PgExecutor` run on the pool or inside a transaction (`&mut *tx`).
//! Times leave the database as RFC 3339 text through `chat.rfc3339` (design D9).

mod members;
mod messages;
mod rooms;

pub use members::*;
pub use messages::*;
pub use rooms::*;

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
pub async fn room_is_open(db: impl PgExecutor<'_>, room: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM chat.rooms WHERE id = $1 AND closed_at IS NULL)",
    )
    .bind(room)
    .fetch_one(db)
    .await
}

/// The members of `room`, longest-standing first.
pub async fn members(db: impl PgExecutor<'_>, room: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "SELECT user_id FROM chat.members WHERE room_id = $1 ORDER BY joined_at, user_id",
    )
    .bind(room)
    .fetch_all(db)
    .await
}

/// The direct room of the pair `(low, high)`, if it exists.
#[cfg_attr(
    not(feature = "test-util"),
    allow(
        dead_code,
        reason = "used by open_conversation (FR-11.12) once #44 is merged"
    )
)]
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
#[cfg_attr(
    not(feature = "test-util"),
    allow(
        dead_code,
        reason = "used by open_conversation (FR-11.12) once #44 is merged"
    )
)]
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
