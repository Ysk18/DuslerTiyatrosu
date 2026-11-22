use kernel::{AppError, MessageId, RoomId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{Membership, RoomCard, RoomKind, RoomRole};
use crate::store;

/// Use cases of the chat area. Other crates reach chat data only through this type.
#[derive(Clone)]
pub struct ChatService {
    pub(crate) db: PgPool,
}

impl ChatService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // The room contract for `screenings` (docs/superpowers/specs/2026-11-16-chat-room-contract-design.md).

    /// The membership of `user` in `room`. `NotFound` when the room does not exist, is closed,
    /// or `user` is not a member: for a non-member a room does not exist (FR-02.5, FR-13.11,
    /// FR-14.7). Checked against the database on every call, never cached (FR-11.5).
    pub async fn ensure_member(&self, user: UserId, room: RoomId) -> Result<Membership, AppError> {
        let (kind, role) = store::membership(&self.db, user.0, room.0)
            .await?
            .ok_or(AppError::NotFound)?;
        Ok(Membership {
            room,
            kind: RoomKind::parse(&kind).ok_or_else(|| unknown("room kind", &kind))?,
            role: RoomRole::parse(&role).ok_or_else(|| unknown("room role", &role))?,
        })
    }

    /// The current members of `room`, longest-standing first. `NotFound` for an unknown or
    /// closed room. Not filtered by blocks: callers apply identity's rules where a list is shown.
    pub async fn members(&self, room: RoomId) -> Result<Vec<UserId>, AppError> {
        if !store::room_is_open(&self.db, room.0).await? {
            return Err(AppError::NotFound);
        }
        let members = store::members(&self.db, room.0).await?;
        Ok(members.into_iter().map(UserId).collect())
    }

    /// Adds the card of a new Movie Night or Film Event to the timeline of `room` (FR-11.15)
    /// and returns its timeline item. `author` must be a member (`NotFound` otherwise). Posting
    /// the same card again returns the first item and adds nothing; posting it to another room
    /// is a `Conflict`. Call it after the night or event is committed.
    pub async fn post_card(
        &self,
        author: UserId,
        room: RoomId,
        card: RoomCard,
    ) -> Result<MessageId, AppError> {
        self.ensure_member(author, room).await?;
        let (item, in_room) =
            store::insert_card(&self.db, Uuid::now_v7(), room.0, author.0, card.key()).await?;
        if in_room != room.0 {
            return Err(AppError::Conflict(
                "this card is already in another room".into(),
            ));
        }
        Ok(MessageId(item))
    }
}

/// A stored value outside the CHECK constraint: the schema and the code disagree.
fn unknown(what: &str, value: &str) -> AppError {
    AppError::internal(format!("unknown {what} {value:?} in the chat schema"))
}
