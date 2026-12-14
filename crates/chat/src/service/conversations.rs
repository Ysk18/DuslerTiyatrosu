//! Private conversations (FR-11.12, design D16): a room of kind `Direct` between two matched
//! users, one per pair, opened the first time either of them presses "Message".

use kernel::{Actor, AppError, RoomId, UserId};

use super::ChatService;
use crate::domain::{self, Membership, OpenedConversation, ROOMS_PER_USER, RoomKind, RoomRole};
use crate::store;

/// The answer when either user is at the room limit (design D16): the same for both sides.
const AT_LIMIT: &str = "A private conversation can't be opened while one of you is in 100 rooms.";

impl ChatService {
    /// Opens the private conversation of `actor` and `other`: the existing one, or a new one
    /// with both as members. Only between matched users (`recommender::are_matched`); an
    /// unknown, suspended, blocked or unmatched user is `NotFound`, so the answer never tells
    /// which. A new conversation counts as one of the `ROOMS_PER_USER` rooms of each user:
    /// `Conflict` when either is at the limit. An existing one opens whatever the count. Both
    /// users' open sockets follow a new conversation at once.
    pub async fn open_conversation(
        &self,
        actor: &Actor,
        other: UserId,
    ) -> Result<OpenedConversation, AppError> {
        if other == actor.id {
            return Err(AppError::Validation(
                "You can't open a conversation with yourself.".into(),
            ));
        }
        let policy = self.identity.policy();
        policy.ensure_not_blocked(actor.id, other).await?;
        if policy.is_suspended(other).await?
            || !self.recommender.are_matched(actor.id, other).await?
        {
            return Err(AppError::NotFound);
        }

        let (low, high) = domain::conversation_pair(actor.id.0, other.0);
        if let Some(room) = existing(store::conversation(&self.db, low, high).await?)? {
            return Ok(opened(room, false));
        }

        let mut tx = self.db.begin().await?;
        // Both users' room joins, in the pair's order so two openings cannot deadlock.
        for user in [low, high] {
            store::lock_rooms_of(&mut *tx, user).await?;
        }
        // Opened by the other side meanwhile.
        if let Some(room) = existing(store::conversation(&mut *tx, low, high).await?)? {
            return Ok(opened(room, false));
        }
        for user in [low, high] {
            if store::open_room_count(&mut *tx, user).await? >= ROOMS_PER_USER {
                return Err(AppError::Conflict(AT_LIMIT.into()));
            }
        }
        let room = uuid::Uuid::now_v7();
        store::insert_room(&mut *tx, room, RoomKind::Direct.as_str(), None, None).await?;
        for user in [low, high] {
            store::insert_member(&mut *tx, room, user, RoomRole::Member.as_str()).await?;
        }
        store::insert_conversation(&mut *tx, low, high, room).await?;
        tx.commit().await?;

        let room = RoomId(room);
        self.hub.join_room(actor.id, room);
        self.hub.join_room(other, room);
        Ok(opened(room, true))
    }
}

/// The pair's open conversation; `NotFound` for a closed one, which cannot be opened again.
fn existing(found: Option<(uuid::Uuid, bool)>) -> Result<Option<RoomId>, AppError> {
    match found {
        Some((room, true)) => Ok(Some(RoomId(room))),
        Some((_, false)) => Err(AppError::NotFound),
        None => Ok(None),
    }
}

fn opened(room: RoomId, created: bool) -> OpenedConversation {
    OpenedConversation {
        membership: Membership {
            room,
            kind: RoomKind::Direct,
            role: RoomRole::Member,
        },
        created,
    }
}
