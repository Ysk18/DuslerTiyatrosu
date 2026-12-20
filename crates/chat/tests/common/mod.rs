//! Helpers shared by the chat use-case tests.

#![allow(
    dead_code,
    reason = "each test file uses a different part of the helpers"
)]

use std::net::{IpAddr, Ipv4Addr};

use identity::{AccountType, ApplicationForm, VerificationService};

use chat::{ChatService, NewMessage, NewRoom, RoomKind, testing};
use kernel::{
    Actor, AppError, DomainEvent, EventBus, FilmId, MessageId, Role, RoomId, SessionId, UserId,
};
use moderation::ModerationService;
use realtime::{Connection, Envelope, Hub, Outgoing};
use recommender::RecommenderService;
use sqlx::PgPool;
use tokio::sync::broadcast;
use uuid::Uuid;

/// The caller's address in tests (`identity::ClientIp` without `ConnectInfo`).
pub const IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

/// A chat service with a hub and an event bus the test can watch.
pub struct Harness {
    pub chat: ChatService,
    pub hub: Hub,
    pub events: broadcast::Receiver<DomainEvent>,
    pub moderation: ModerationService,
    /// Where matches come from: private conversations open only between matched users.
    pub recommender: RecommenderService,
    pub identity: identity::IdentityService,
    mailer: std::sync::Arc<identity::mail::MemoryMailer>,
}

pub fn harness(db: &PgPool) -> Harness {
    let bus = EventBus::default();
    let events = bus.subscribe();
    let hub = Hub::new();
    let (identity, mailer) = identity::testing::test_service(db.clone());
    let moderation = ModerationService::new(db.clone(), identity.clone());
    let recommender = RecommenderService::new(
        db.clone(),
        EventBus::default(),
        std::sync::Arc::new(std::collections::HashMap::<UserId, recommender::Ratings>::new()),
    );
    let chat = ChatService::new(
        db.clone(),
        bus,
        moderation.clone(),
        hub.clone(),
        identity.clone(),
        VerificationService::new(db.clone()),
        recommender.clone(),
    );
    Harness {
        chat,
        hub,
        events,
        moderation,
        recommender,
        identity,
        mailer,
    }
}

impl Harness {
    /// A verified account named `name`, for use cases that read the user from `identity`
    /// (a report stores the reporter's name).
    pub async fn account(&self, name: &str) -> Actor {
        let id = identity::testing::register_and_verify(
            &self.identity,
            &self.mailer,
            &format!("{name}@solaris.test"),
            name,
            "correct horse battery staple",
        )
        .await;
        Actor {
            id,
            role: Role::User,
            session: SessionId(Uuid::now_v7()),
        }
    }

    /// Makes `a` and `b` a match: `a` asks and `b` approves (FR-09.4).
    pub async fn matched(&self, a: &Actor, b: &Actor) {
        self.recommender
            .request_match(a, b.id)
            .await
            .expect("send the match request");
        self.recommender
            .approve(b, a.id)
            .await
            .expect("approve the match request");
    }

    /// A WebSocket connection of `actor`, as `/ws` will open it.
    pub fn connect(&self, actor: &Actor) -> Connection {
        self.hub.connect(actor.id, SessionId(Uuid::now_v7()))
    }

    /// Every event published so far, oldest first.
    pub fn published(&mut self) -> Vec<DomainEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            events.push(event);
        }
        events
    }
}

/// A user with a row in `identity.users`, which chat's user columns reference (ADR 0020).
pub async fn user(db: &PgPool) -> Actor {
    Actor {
        id: identity::testing::user(db).await,
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    }
}

/// Identity as `services/api` builds it: with chat's deletion step registered.
pub fn identity_with_chat(db: &PgPool, h: &Harness) -> identity::IdentityService {
    let (identity, _, _) = identity::testing::google_test_service(db.clone());
    identity.with_deletion_step(std::sync::Arc::new(chat::AccountDeletion::new(&h.chat)))
}

/// Deletes `actor`'s account the way `DELETE /api/auth/account` does. Test users have no
/// password, so the confirmation is a fresh Google ID token (identity auth spec §6.1).
pub async fn delete_with(
    identity: &identity::IdentityService,
    actor: &Actor,
) -> Result<(), AppError> {
    let confirmation = identity::testing::google_only_confirmation(identity, actor).await;
    identity.delete_account(actor, confirmation).await
}

pub async fn delete_account(db: &PgPool, h: &Harness, actor: &Actor) {
    delete_with(&identity_with_chat(db, h), actor)
        .await
        .unwrap();
}

/// Gives `who` the blue tick (FR-03.4): an application that an Admin approves (T-03).
pub async fn verify(db: &PgPool, who: &Actor) {
    let verification = VerificationService::new(db.clone());
    let application = verification
        .apply(
            who,
            ApplicationForm {
                account_type: AccountType::FilmClub,
                description: "A film club that meets every Friday night.".into(),
                link: "https://example.org/club".into(),
            },
        )
        .await
        .expect("apply for the blue tick");
    let admin = Actor {
        role: Role::Admin,
        ..user(db).await
    };
    identity::testing::set_role(db, admin.id, Role::Admin).await;
    verification
        .approve(&admin, application.id)
        .await
        .expect("approve the blue tick");
}

/// A platform moderator. Chat reads the role from the `Actor`, so the row keeps the default role.
pub async fn staff(db: &PgPool) -> Actor {
    Actor {
        role: Role::Moderator,
        ..user(db).await
    }
}

/// `n` users, for the member limit.
pub async fn users(db: &PgPool, n: usize) -> Vec<Actor> {
    let mut users = Vec::with_capacity(n);
    for _ in 0..n {
        users.push(user(db).await);
    }
    users
}

/// A private room of `owner` with `members`, created as the tests of other crates do.
pub async fn private_room(chat: &ChatService, owner: &Actor, members: &[&Actor]) -> RoomId {
    let members: Vec<UserId> = members.iter().map(|m| m.id).collect();
    testing::room(chat, RoomKind::Private, owner.id, &members).await
}

/// A public room of `owner` with `members`, created directly so the owner need not be verified.
pub async fn public_room(chat: &ChatService, owner: &Actor, members: &[&Actor]) -> RoomId {
    let members: Vec<UserId> = members.iter().map(|m| m.id).collect();
    testing::room(chat, RoomKind::Public, owner.id, &members).await
}

pub fn new_private_room(name: &str) -> NewRoom {
    NewRoom {
        kind: RoomKind::Private,
        name: name.into(),
        description: None,
    }
}

pub fn text(body: &str) -> NewMessage {
    NewMessage {
        text: body.into(),
        spoiler: None,
        reply_to: None,
    }
}

/// `body` as an answer to `message` (BG-CHAT-11).
pub fn reply(body: &str, message: MessageId) -> NewMessage {
    NewMessage {
        reply_to: Some(message),
        ..text(body)
    }
}

/// A film in the catalogue, for spoiler tags.
pub async fn film(db: &PgPool, id: i64, title: &str) -> FilmId {
    sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
        .bind(id)
        .bind(title)
        .execute(db)
        .await
        .unwrap();
    FilmId(id)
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

pub fn kinds(frames: &[Envelope]) -> Vec<&str> {
    frames.iter().map(|frame| frame.kind.as_str()).collect()
}

pub fn assert_not_found<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::NotFound)),
        "expected NotFound, got {result:?}"
    );
}

pub fn assert_forbidden<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::Forbidden)),
        "expected Forbidden, got {result:?}"
    );
}

/// Asserts a `Validation` error whose message contains `part`.
pub fn assert_invalid<T: std::fmt::Debug>(result: Result<T, AppError>, part: &str) {
    match result {
        Err(AppError::Validation(message)) => assert!(
            message.contains(part),
            "expected a validation error about {part:?}, got {message:?}"
        ),
        other => panic!("expected Validation({part:?}), got {other:?}"),
    }
}

pub fn assert_conflict<T: std::fmt::Debug>(result: Result<T, AppError>, part: &str) {
    match result {
        Err(AppError::Conflict(message)) => assert!(message.contains(part), "got {message:?}"),
        other => panic!("expected Conflict({part:?}), got {other:?}"),
    }
}

pub async fn count(db: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(db).await.unwrap()
}
