//! In-process domain events.
//!
//! Publish an event only after the transaction that caused it has committed. Use events for
//! side effects (notifications, recomputation, cleanup) and write handlers so that receiving
//! the same event twice is harmless. Security rules never depend on events: they are checked
//! synchronously through `identity`.

use tokio::sync::broadcast;
use uuid::Uuid;

use crate::{FilmId, MessageId, MovieNightId, RoomId, SessionId, UserId};

/// Every event one area announces to the others. Add variants as features land.
#[derive(Debug, Clone, PartialEq)]
pub enum DomainEvent {
    UserBlocked {
        blocker: UserId,
        blocked: UserId,
    },
    UserSuspended {
        user: UserId,
    },
    /// These sessions of `user` ended (logout, logout everywhere, refresh token reuse, password
    /// reset or change). The realtime hub closes the sockets opened from them (identity auth
    /// spec, section 10.4).
    SessionsRevoked {
        user: UserId,
        sessions: Vec<SessionId>,
    },
    RatingLogged {
        user: UserId,
        film: FilmId,
    },
    /// `requester` sent `target` a match request that now waits for an answer (FR-09.4); for the
    /// notification that tells `target`.
    MatchRequested {
        requester: UserId,
        target: UserId,
    },
    /// `requester` withdrew their pending request to `target` (FR-09.4); notification takes back
    /// the notice that told `target` (FR-12.5). A declined request publishes
    /// [`DomainEvent::MatchRequestDeclined`], which only the target's notification handles, so the
    /// requester never learns of a decline.
    MatchRequestWithdrawn {
        requester: UserId,
        target: UserId,
    },
    /// `target` declined `requester`'s pending request (FR-09.4). Only for `target`'s own
    /// notification (its "Match request" notice is marked read); the requester is never told.
    MatchRequestDeclined {
        requester: UserId,
        target: UserId,
    },
    MatchApproved {
        a: UserId,
        b: UserId,
    },
    MessageSent {
        room: RoomId,
        message: MessageId,
        author: UserId,
    },
    /// `author` sent `message` in the private conversation `room` to `recipient` (FR-11.12).
    /// Published together with `MessageSent`; for the notification (FR-12.1, FR-12.7).
    DirectMessageSent {
        room: RoomId,
        message: MessageId,
        author: UserId,
        recipient: UserId,
    },
    /// The owner of `room` appointed `user` as a room moderator (FR-11.6); for the notification
    /// that tells `user` (FR-12.1).
    RoomModeratorAppointed {
        room: RoomId,
        user: UserId,
    },
    /// The owner or a room moderator of `room` marked `author`'s `message` as a spoiler
    /// (FR-11.17); for the notification that tells `author` (FR-12.1). The marker is not named.
    SpoilerMarked {
        room: RoomId,
        message: MessageId,
        author: UserId,
    },
    /// The mark of [`DomainEvent::SpoilerMarked`] was removed: an unread notice about it goes.
    SpoilerMarkRemoved {
        room: RoomId,
        message: MessageId,
        author: UserId,
    },
    /// The owner or a room moderator removed `user` from `room` (FR-11.5); for the notification
    /// that tells `user` (FR-12.1).
    RoomMemberRemoved {
        room: RoomId,
        user: UserId,
    },
    /// `user` left `room` on their own (FR-11.5); `screenings` takes them out of the room's open
    /// nights and events (screenings design A3).
    RoomMemberLeft {
        room: RoomId,
        user: UserId,
    },
    /// `owner` became the owner of `room` because the previous owner left or deleted their account
    /// (FR-11.7); for the notice that tells `owner` (FR-12.1).
    RoomOwnerChanged {
        room: RoomId,
        owner: UserId,
    },
    /// `room` closed: its last member left (FR-11.7) or moderation removed it (FR-15.6);
    /// `screenings` cancels its open nights and events.
    RoomClosed {
        room: RoomId,
    },
    MovieNightCreated {
        night: MovieNightId,
        room: RoomId,
    },
    /// A Movie Night or Film Event notice for `recipients` (FR-13.9, FR-13.10, FR-13.12,
    /// FR-14.5, FR-14.6; screenings design J2). `kind`: "night_created", "vote_reminder",
    /// "night_decided", "night_pick_needed", "night_live", "night_changed", "night_cancelled",
    /// "event_changed", "event_cancelled", "event_reminder". `target` is the night or event.
    ScreeningNotice {
        kind: &'static str,
        room: RoomId,
        target: Uuid,
        recipients: Vec<UserId>,
    },
    ReleaseUpcoming {
        film: FilmId,
    },
    /// Moderation removed a piece of content (FR-15.6); the owning area has already hidden it.
    /// `kind` is the content kind's `snake_case` name (`"review"`, `"movie_night"`, ...).
    ContentRemoved {
        author: UserId,
        kind: &'static str,
        id: Uuid,
        reason: String,
    },
    /// Staff closed moderation queue item `item`; its `reporters` learn only that their report was
    /// reviewed, never the decision (FR-15.8, FR-12.1). Reporters who deleted their account are
    /// left out; an item nobody reported publishes nothing. The notice links to the reporter's
    /// own report list, not to the content (moderation decisions design, section 5).
    ReportsReviewed {
        item: Uuid,
        reporters: Vec<UserId>,
    },
    /// An Admin decided on `user`'s verification application `application` (FR-03.3, FR-03.5):
    /// approved, rejected or the blue tick removed; for the notice that tells `user` (FR-12.1).
    /// `reason` is the rejection note or the revocation reason, the text the user already sees
    /// on their status card; the deciding Admin is not named.
    VerificationDecided {
        user: UserId,
        application: Uuid,
        decision: VerificationDecision,
        reason: Option<String>,
    },
}

/// What an Admin decided on a verification application ([`DomainEvent::VerificationDecided`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerificationDecision {
    Approved,
    Rejected,
    Revoked,
}

/// Fan-out channel for [`DomainEvent`]s. Cloning shares the same channel.
#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<DomainEvent>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    /// Delivers to every current subscriber. Publishing with no subscribers is not an error.
    pub fn publish(&self, event: DomainEvent) {
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<DomainEvent> {
        self.sender.subscribe()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(1024)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[tokio::test]
    async fn subscribers_receive_published_events() {
        let bus = EventBus::default();
        let mut receiver = bus.subscribe();
        let event = DomainEvent::UserSuspended {
            user: UserId(Uuid::nil()),
        };

        bus.publish(event.clone());

        assert_eq!(receiver.recv().await.unwrap(), event);
    }

    #[tokio::test]
    async fn sessions_revoked_is_delivered() {
        let bus = EventBus::default();
        let mut receiver = bus.subscribe();
        let event = DomainEvent::SessionsRevoked {
            user: UserId(Uuid::nil()),
            sessions: vec![SessionId(Uuid::now_v7()), SessionId(Uuid::now_v7())],
        };

        bus.publish(event.clone());

        assert_eq!(receiver.recv().await.unwrap(), event);
    }

    #[test]
    fn publishing_without_subscribers_is_fine() {
        EventBus::default().publish(DomainEvent::ReleaseUpcoming { film: FilmId(1) });
    }
}
