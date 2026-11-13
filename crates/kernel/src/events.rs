//! In-process domain events.
//!
//! Publish an event only after the transaction that caused it has committed. Use events for
//! side effects (notifications, recomputation, cleanup) and write handlers so that receiving
//! the same event twice is harmless. Security rules never depend on events: they are checked
//! synchronously through `identity`.

use tokio::sync::broadcast;

use crate::{FilmId, MessageId, MovieNightId, RoomId, UserId};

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
    MatchApproved {
        a: UserId,
        b: UserId,
    },
    MessageSent {
        room: RoomId,
        message: MessageId,
        author: UserId,
    },
    MovieNightCreated {
        night: MovieNightId,
        room: RoomId,
    },
    ReleaseUpcoming {
        film: FilmId,
    },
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

    #[test]
    fn publishing_without_subscribers_is_fine() {
        EventBus::default().publish(DomainEvent::ReleaseUpcoming { film: FilmId(1) });
    }
}
