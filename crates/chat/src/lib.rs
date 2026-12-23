//! Public and private rooms, invite codes, room moderators, messages with spoiler tags, private messages between matches.
//!
//! Plan tasks: T-11. See `CLAUDE.md` in this crate for the rules.

mod counts;
mod domain;
mod encounters;
mod http;
mod photos;
mod room_names;
mod service;
mod store;
#[cfg(feature = "test-util")]
pub mod testing;

pub use counts::ChatCounts;
pub use domain::{
    ACTIVE_INVITES_PER_ROOM, CONVERSATIONS_PER_USER, ChatUser, EarlierInvite, HISTORY_PAGE,
    INVITE_VALID_DAYS, Invite, InviteEnd, ItemContent, MESSAGE_MAX, Member, Membership, MyRoom,
    NewMessage, NewRoom, OpenedConversation, PUBLIC_ROOMS_PAGE, PublicRoom, REMOVALS_PAGE,
    ROOM_MEMBER_LIMIT, ROOMS_PER_USER, Removal, Reply, RoomCard, RoomDetails, RoomKind, RoomRole,
    SPOILER_MARK_THRESHOLD, SPOILER_MARK_WINDOW_DAYS, Spoiler, TimelineItem,
};
pub use encounters::SharedRooms;
pub use http::{ApiDoc, router};
pub use photos::ChatPhotos;
pub use room_names::RoomNames;
pub use service::{AccountDeletion, ChatService, MessageSource, RoomAccess, RoomSource};
