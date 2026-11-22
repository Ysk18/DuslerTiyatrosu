//! Public and private rooms, invite codes, room moderators, messages with spoiler tags, private messages between matches.
//!
//! Plan tasks: T-11. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod service;
mod store;
#[cfg(feature = "test-util")]
pub mod testing;

pub use domain::{Membership, RoomCard, RoomKind, RoomRole};
pub use http::{ApiDoc, router};
pub use service::ChatService;
