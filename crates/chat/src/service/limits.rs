//! Rate limits of the chat use cases (design D12, SEC-CHAT-03), on identity's shared limiter
//! (ADR 0021). In memory per API instance; the hourly job calls
//! [`ChatService::retain_recent_limits`](super::ChatService::retain_recent_limits).

use identity::{KeyedLimit, Quota};

/// One `KeyedLimit` per rule. Keys are user ids, or the caller's address for `code_per_ip`.
/// Cheap to clone: every clone of the service shares the counters.
#[derive(Clone)]
pub(crate) struct Limits {
    /// Messages per user: enough for a fast Movie Night chat, stops a flood.
    pub(crate) send: KeyedLimit,
    pub(crate) create_room: KeyedLimit,
    /// Codes are valid for 7 days, so 20 a day is more than any room needs.
    pub(crate) create_invite: KeyedLimit,
    /// Every join of a public room counts: a loop of join and leave would otherwise announce
    /// `RoomMemberLeft` and send frames to every member each time.
    pub(crate) join_public: KeyedLimit,
    /// Only wrong codes count (`peek` first, `check` after a miss): 10 an hour makes guessing an
    /// 8-character code hopeless and never stops someone who mistypes.
    pub(crate) code_failures: KeyedLimit,
    /// Every attempt per address, against one person with many accounts.
    pub(crate) code_per_ip: KeyedLimit,
}

impl Limits {
    pub(crate) fn new() -> Self {
        Self {
            send: KeyedLimit::new("chat_send_per_user", Quota::per_minute(30)),
            create_room: KeyedLimit::new("chat_create_room_per_user", Quota::per_day(10)),
            create_invite: KeyedLimit::new("chat_create_invite_per_user", Quota::per_day(20)),
            join_public: KeyedLimit::new("chat_join_public_room_per_user", Quota::per_hour(30)),
            code_failures: KeyedLimit::new(
                "chat_invite_code_failures_per_user",
                Quota::per_hour(10),
            ),
            code_per_ip: KeyedLimit::new("chat_invite_code_per_ip", Quota::per_hour(30)),
        }
    }

    pub(crate) fn retain_recent(&self) {
        for limit in [
            &self.send,
            &self.create_room,
            &self.create_invite,
            &self.join_public,
            &self.code_failures,
            &self.code_per_ip,
        ] {
            limit.retain_recent();
        }
    }
}
