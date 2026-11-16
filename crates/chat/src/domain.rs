//! Pure business rules of the chat area: plain Rust, no database, HTTP or async.

use kernel::{FilmEventId, MovieNightId, RoomId};
use uuid::Uuid;

/// What kind of room: anyone can join a public room (FR-11.2); a private room needs an invite
/// code (FR-11.3); a direct room is the private conversation of two matched users (FR-11.12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoomKind {
    Public,
    Private,
    Direct,
}

impl RoomKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Private => "private",
            Self::Direct => "direct",
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        [Self::Public, Self::Private, Self::Direct]
            .into_iter()
            .find(|kind| kind.as_str() == value)
    }
}

/// A member's role inside one room (FR-11.6). It is separate from the platform role
/// (`kernel::Role`). Direct rooms have two `Member`s and no owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoomRole {
    Owner,
    Moderator,
    Member,
}

impl RoomRole {
    /// Owner or room moderator: may change or cancel the room's Movie Nights and Film Events
    /// (FR-13.10, FR-14.6), remove members and delete messages.
    pub fn can_moderate(self) -> bool {
        matches!(self, Self::Owner | Self::Moderator)
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Moderator => "moderator",
            Self::Member => "member",
        }
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        [Self::Owner, Self::Moderator, Self::Member]
            .into_iter()
            .find(|role| role.as_str() == value)
    }
}

/// A user's membership of a room, as `ChatService::ensure_member` returns it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Membership {
    pub room: RoomId,
    pub kind: RoomKind,
    pub role: RoomRole,
}

/// A card in the room timeline (FR-11.15). `screenings` owns what the card shows; chat keeps
/// only its place in the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoomCard {
    MovieNight(MovieNightId),
    FilmEvent(FilmEventId),
}

impl RoomCard {
    /// `(card_kind, card_id)` as stored in `chat.messages`.
    pub(crate) fn key(self) -> (&'static str, Uuid) {
        match self {
            Self::MovieNight(id) => ("movie_night", id.0),
            Self::FilmEvent(id) => ("film_event", id.0),
        }
    }
}

/// The two users of a direct room in the stored order (`user_low < user_high`).
pub(crate) fn conversation_pair(a: Uuid, b: Uuid) -> (Uuid, Uuid) {
    if a < b { (a, b) } else { (b, a) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_owner_and_room_moderators_may_moderate() {
        assert!(RoomRole::Owner.can_moderate());
        assert!(RoomRole::Moderator.can_moderate());
        assert!(!RoomRole::Member.can_moderate());
    }

    #[test]
    fn kinds_and_roles_round_trip_through_their_stored_names() {
        for kind in [RoomKind::Public, RoomKind::Private, RoomKind::Direct] {
            assert_eq!(RoomKind::parse(kind.as_str()), Some(kind));
        }
        for role in [RoomRole::Owner, RoomRole::Moderator, RoomRole::Member] {
            assert_eq!(RoomRole::parse(role.as_str()), Some(role));
        }
        assert_eq!(RoomKind::parse("group"), None);
        assert_eq!(RoomRole::parse("admin"), None);
    }

    #[test]
    fn a_card_is_keyed_by_its_kind_and_id() {
        let id = Uuid::now_v7();
        assert_eq!(
            RoomCard::MovieNight(MovieNightId(id)).key(),
            ("movie_night", id)
        );
        assert_eq!(
            RoomCard::FilmEvent(FilmEventId(id)).key(),
            ("film_event", id)
        );
    }

    #[test]
    fn a_pair_has_one_order_whoever_comes_first() {
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        assert_eq!(conversation_pair(a, b), conversation_pair(b, a));
        let (low, high) = conversation_pair(b, a);
        assert!(low < high);
    }
}
