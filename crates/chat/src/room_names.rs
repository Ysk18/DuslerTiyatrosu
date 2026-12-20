//! Room names for notification's subjects (BG-CHAT-17, social.md BG-SOC-07).

use kernel::{AppError, RoomId};
use sqlx::PgPool;

use crate::store;

/// Room names for notification's subjects (BG-SOC-07). Holds only the pool, like
/// [`crate::ChatCounts`], so the notification adapter that holds it makes no reference cycle and
/// can be built before `ChatService`.
#[derive(Clone)]
pub struct RoomNames {
    db: PgPool,
}

impl RoomNames {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// The current name of `room`, whatever its state (open, closed by its last member, removed
    /// by moderation) and without an actor check: a server-side lookup for notification's
    /// subjects, only for rooms a notice already concerns. It must never back an HTTP answer to
    /// an arbitrary user. `None` for a private conversation (no name) and for an unknown room.
    pub async fn room_name(&self, room: RoomId) -> Result<Option<String>, AppError> {
        Ok(store::room_name(&self.db, room.0).await?.flatten())
    }
}
