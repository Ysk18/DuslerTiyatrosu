//! Helpers shared by the notification use-case tests.

#![allow(
    dead_code,
    reason = "each test file uses a different part of the helpers"
)]

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use identity::{
    AccountType, ApplicationForm, IdentityService, VerificationService, mail::MemoryMailer, testing,
};
use kernel::{Actor, AppError, DomainEvent, FilmId, MessageId, Role, RoomId, SessionId, UserId};
use notification::{
    NoticeSubjects, NotificationKind, NotificationPhotos, NotificationService, NotificationView,
    Subject, SubjectFilm, SubjectOf,
};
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

/// The names chat, screenings and profile would give (BG-SOC-07): the same `subject` for every
/// question, or an error for `None`. It keeps the questions.
pub struct FakeSubjects {
    subject: Option<Subject>,
    asked: Mutex<Vec<SubjectOf>>,
}

impl FakeSubjects {
    pub fn asked(&self) -> Vec<SubjectOf> {
        self.asked.lock().unwrap().clone()
    }
}

#[async_trait]
impl NoticeSubjects for FakeSubjects {
    async fn subject(&self, of: SubjectOf) -> Result<Subject, AppError> {
        self.asked.lock().unwrap().push(of);
        self.subject
            .clone()
            .ok_or_else(|| AppError::Internal("the lookup failed".into()))
    }
}

/// The photos profile would give (#485): `version` for every user asked about, or an error for
/// `None`. It keeps who asked.
pub struct FakePhotos {
    version: Option<String>,
    readers: Mutex<Vec<UserId>>,
}

impl FakePhotos {
    pub fn readers(&self) -> Vec<UserId> {
        self.readers.lock().unwrap().clone()
    }
}

#[async_trait]
impl NotificationPhotos for FakePhotos {
    async fn photo_versions(
        &self,
        reader: UserId,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        self.readers.lock().unwrap().push(reader);
        let version = self
            .version
            .clone()
            .ok_or_else(|| AppError::Internal("the lookup failed".into()))?;
        Ok(users.iter().map(|user| (*user, version.clone())).collect())
    }
}

/// A subject's film with a poster.
pub fn subject_film(id: i64, title: &str) -> SubjectFilm {
    SubjectFilm {
        id: FilmId(id),
        title: title.into(),
        poster_path: Some(format!("/{id}.jpg")),
    }
}

/// A film in catalog's cache: a notice that names one refers to it.
pub async fn film(db: &PgPool, id: i64, title: &str) -> FilmId {
    sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
        .bind(id)
        .bind(title)
        .execute(db)
        .await
        .unwrap();
    FilmId(id)
}

impl Harness {
    /// From now on notices ask for names and get `subject` (`None`: the lookup fails).
    pub fn name_subjects(&mut self, subject: Option<Subject>) -> Arc<FakeSubjects> {
        let fake = Arc::new(FakeSubjects {
            subject,
            asked: Mutex::default(),
        });
        self.notifications = self.notifications.clone().with_subjects(fake.clone());
        fake
    }

    /// From now on notices ask for photos and get `version` (`None`: the lookup fails).
    pub fn show_photos(&mut self, version: Option<&str>) -> Arc<FakePhotos> {
        let fake = Arc::new(FakePhotos {
            version: version.map(str::to_owned),
            readers: Mutex::default(),
        });
        self.notifications = self.notifications.clone().with_photos(fake.clone());
        fake
    }

    /// A verified account named `name`, logged in.
    pub async fn account(&self, name: &str) -> Actor {
        let email = format!("{name}@solaris.test");
        testing::register_and_verify(&self.identity, &self.mailer, &email, name, PASSWORD).await;
        testing::log_in(&self.identity, &email, PASSWORD).await
    }

    /// Gives `actor` the blue tick as `account_type`: an application an Admin approves.
    pub async fn verify(&self, actor: &Actor, account_type: AccountType) {
        let verification = VerificationService::new(self.db.clone());
        let admin = Actor {
            id: testing::user(&self.db).await,
            role: Role::Admin,
            session: SessionId(Uuid::now_v7()),
        };
        testing::set_role(&self.db, admin.id, Role::Admin).await;
        let form = ApplicationForm {
            account_type,
            description: "Weekly screenings and reviews since 2019.".into(),
            link: "https://solaris.test".into(),
        };
        let application = verification.apply(actor, form).await.unwrap();
        verification.approve(&admin, application.id).await.unwrap();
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
