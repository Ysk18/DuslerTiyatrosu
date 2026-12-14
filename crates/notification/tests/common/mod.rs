//! Helpers shared by the notification use-case tests.

#![allow(
    dead_code,
    reason = "each test file uses a different part of the helpers"
)]

use std::sync::Arc;

use identity::{IdentityService, VerificationService, mail::MemoryMailer, testing};
use kernel::{Actor, DomainEvent, MessageId, RoomId, UserId};
use notification::{NotificationKind, NotificationService, NotificationView};
use realtime::{Connection, Envelope, Hub, Outgoing};
use sqlx::PgPool;
use uuid::Uuid;

pub const PASSWORD: &str = "correct horse battery staple";

pub struct Harness {
    pub db: PgPool,
    pub notifications: NotificationService,
    pub hub: Hub,
    pub identity: IdentityService,
    mailer: Arc<MemoryMailer>,
}

pub fn harness(db: &PgPool) -> Harness {
    let (identity, mailer) = testing::test_service(db.clone());
    let hub = Hub::new();
    let notifications = NotificationService::new(
        db.clone(),
        identity.clone(),
        VerificationService::new(db.clone()),
        hub.clone(),
    );
    Harness {
        db: db.clone(),
        notifications,
        hub,
        identity,
        mailer,
    }
}

impl Harness {
    /// A verified account named `name`, logged in.
    pub async fn account(&self, name: &str) -> Actor {
        let email = format!("{name}@solaris.test");
        testing::register_and_verify(&self.identity, &self.mailer, &email, name, PASSWORD).await;
        testing::log_in(&self.identity, &email, PASSWORD).await
    }

    pub async fn handle(&self, event: DomainEvent) {
        self.notifications.handle_event(&event).await.unwrap();
    }

    /// Every notification of `actor`, newest first (the first page).
    pub async fn list(&self, actor: &Actor) -> Vec<NotificationView> {
        self.notifications.list(actor, 1).await.unwrap().items
    }

    pub async fn unread(&self, actor: &Actor) -> i64 {
        self.notifications.unread(actor).await.unwrap().unread
    }

    pub fn connect(&self, actor: &Actor) -> Connection {
        self.hub.connect(actor.id, actor.session)
    }

    /// A private message from `author` to `recipient` in `room`.
    pub async fn message(&self, room: RoomId, author: &Actor, recipient: &Actor) -> MessageId {
        let message = MessageId(Uuid::now_v7());
        self.handle(DomainEvent::DirectMessageSent {
            room,
            message,
            author: author.id,
            recipient: recipient.id,
        })
        .await;
        message
    }

    /// A screening notice of `kind` about `target` for `recipients`.
    pub async fn notice(
        &self,
        kind: &'static str,
        room: RoomId,
        target: Uuid,
        recipients: &[&Actor],
    ) {
        self.handle(DomainEvent::ScreeningNotice {
            kind,
            room,
            target,
            recipients: recipients.iter().map(|r| r.id).collect(),
        })
        .await;
    }
}

pub fn room() -> RoomId {
    RoomId(Uuid::now_v7())
}

pub fn kinds(items: &[NotificationView]) -> Vec<NotificationKind> {
    items.iter().map(|item| item.kind).collect()
}

/// Every frame waiting in `connection`, oldest first.
pub fn frames(connection: &mut Connection) -> Vec<Envelope> {
    let mut frames = Vec::new();
    while let Ok(item) = connection.try_recv() {
        match item {
            Outgoing::Frame(envelope) => frames.push(envelope),
            Outgoing::Close(reason) => panic!("unexpected close: {reason:?}"),
        }
    }
    frames
}

pub fn ids(actors: &[&Actor]) -> Vec<UserId> {
    actors.iter().map(|actor| actor.id).collect()
}
