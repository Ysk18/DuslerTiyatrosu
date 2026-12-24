//! Private conversations (FR-11.12, design D16): a room of kind `Direct` between two matched
//! users, one per pair, opened the first time either of them presses "Message".

use kernel::{Actor, AppError, RoomId, UserId};

use super::ChatService;
use crate::domain::{
    self, CONVERSATIONS_PER_USER, Membership, OpenedConversation, RoomKind, RoomRole,
};
use crate::store;

/// The answer when either user is at the conversation limit (design D16): the same for both
/// sides.
const AT_LIMIT: &str =
    "A private conversation can't be opened while one of you has 200 conversations.";

impl ChatService {
    /// Opens the private conversation of `actor` and `other`: the existing one, or a new one
    /// with both as members. Only between matched users (`recommender::are_matched`); an
    /// unknown, suspended, blocked or unmatched user is `NotFound`, so the answer never tells
    /// which. A new conversation counts as one of the `CONVERSATIONS_PER_USER` conversations of
    /// each user, not one of their rooms (SR-44); one hidden by a block does not count, so a user
    /// can always free a place. `Conflict` when either is at the limit. An existing one opens
    /// whatever the count. Both users' open sockets follow a new conversation at once.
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

        // Read before the locks: a block that comes meanwhile only frees a place.
        let blocked = [
            policy.blocked_with(UserId(low)).await?,
            policy.blocked_with(UserId(high)).await?,
        ];
        let mut tx = self.db.begin().await?;
        // Both users' room joins, in the pair's order so two openings cannot deadlock.
        for user in [low, high] {
            store::lock_rooms_of(&mut *tx, user).await?;
        }
        // Opened by the other side meanwhile.
        if let Some(room) = existing(store::conversation(&mut *tx, low, high).await?)? {
            return Ok(opened(room, false));
        }
        for (user, blocked) in [low, high].into_iter().zip(&blocked) {
            let partners = store::conversation_partners(&mut *tx, user).await?;
            let open = partners
                .into_iter()
                .filter(|partner| !blocked.contains(&UserId(*partner)))
                .count();
            if open as i64 >= CONVERSATIONS_PER_USER {
                return Err(AppError::Conflict(AT_LIMIT.into()));
            }
        }
        let room = uuid::Uuid::now_v7();
        store::insert_room(&mut *tx, room, RoomKind::Direct.as_str(), None, None, None).await?;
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
