//! Whether two users ever met in chat, for moderation's reporting rule (SR-20). Pool-only, like
//! [`crate::RoomNames`], so the moderation adapter that holds it makes no reference cycle.

use kernel::{AppError, UserId};
use sqlx::PgPool;

#[derive(Clone)]
pub struct SharedRooms {
    db: PgPool,
}

impl SharedRooms {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Whether `a` and `b` have a private conversation (in any state, a block's hidden one too)
    /// or are members of one room now. Server-side only: moderation asks it after the reporter's
    /// own view already failed, and it must never back an answer about the room itself.
    pub async fn have_shared(&self, a: UserId, b: UserId) -> Result<bool, AppError> {
        let (low, high) = if a.0 < b.0 { (a.0, b.0) } else { (b.0, a.0) };
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM chat.conversations
                             WHERE user_low = $1 AND user_high = $2)
                 OR EXISTS (SELECT 1 FROM chat.members m
                              JOIN chat.members o ON o.room_id = m.room_id
                             WHERE m.user_id = $3 AND o.user_id = $4)",
        )
        .bind(low)
        .bind(high)
        .bind(a.0)
        .bind(b.0)
        .fetch_one(&self.db)
        .await?)
    }
}
