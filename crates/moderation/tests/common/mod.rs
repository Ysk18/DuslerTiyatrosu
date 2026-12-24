#![allow(dead_code, reason = "each test file uses a different subset")]

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use identity::{
    IdentityService, ProfileCard, ProfileCards,
    mail::MemoryMailer,
    testing::{register_and_verify, test_service},
};
use kernel::{Actor, AppError, Role, SessionId, UserId};
use moderation::{
    ContentContext, ContentKind, ContentRef, ContentSnapshot, ContentSource, ModerationService,
    NewReport, ReportReason,
};
use sqlx::PgPool;
use uuid::Uuid;

pub const PASSWORD: &str = "correct horse battery staple";

/// An owner area whose content the test controls. Items it does not hold are `NotFound`, as
/// hidden ones are.
#[derive(Default)]
pub struct FakeSource {
    items: Mutex<HashMap<Uuid, ContentSnapshot>>,
    removed: Mutex<Vec<Uuid>>,
    restored: Mutex<Vec<Uuid>>,
    contexts: Mutex<HashMap<Uuid, ContentContext>>,
    private: Mutex<HashSet<Uuid>>,
    context_calls: Mutex<Vec<(Uuid, u8)>>,
    restore_fails: Mutex<bool>,
}

impl FakeSource {
    /// The ids `remove` was called with, in order.
    pub fn removed(&self) -> Vec<Uuid> {
        self.removed.lock().unwrap().clone()
    }

    /// `id` lives in a private conversation (SR-02: the scan leaves it alone).
    pub fn set_private(&self, id: Uuid) {
        self.private.lock().unwrap().insert(id);
    }

    /// The ids `restore` was called with, in order (SR-19).
    pub fn restored(&self) -> Vec<Uuid> {
        self.restored.lock().unwrap().clone()
    }

    /// Whether `restore` fails, as an owner area that cannot write does (#444).
    pub fn set_restore_fails(&self, fails: bool) {
        *self.restore_fails.lock().unwrap() = fails;
    }

    /// What `context` answers for `id` (BG-STAFF-05); without it, `Ok(None)`.
    pub fn set_context(&self, id: Uuid, context: ContentContext) {
        self.contexts.lock().unwrap().insert(id, context);
    }

    /// The `(id, around)` pairs `context` was called with, in order.
    pub fn context_calls(&self) -> Vec<(Uuid, u8)> {
        self.context_calls.lock().unwrap().clone()
    }

    /// Adds or edits an item.
    pub fn put(&self, id: Uuid, author: UserId, text: &str) {
        self.items
            .lock()
            .unwrap()
            .insert(id, ContentSnapshot::by(author, text.to_owned()));
    }
}

#[async_trait]
impl ContentSource for FakeSource {
    async fn snapshot(&self, _viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        self.items
            .lock()
            .unwrap()
            .get(&id)
            .cloned()
            .ok_or(AppError::NotFound)
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.removed.lock().unwrap().push(id);
        Ok(())
    }

    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        if *self.restore_fails.lock().unwrap() {
            return Err(AppError::internal("the owner area could not restore"));
        }
        self.restored.lock().unwrap().push(id);
        Ok(())
    }

    async fn context(&self, id: Uuid, around: u8) -> Result<Option<ContentContext>, AppError> {
        self.context_calls.lock().unwrap().push((id, around));
        Ok(self.contexts.lock().unwrap().get(&id).cloned())
    }

    async fn in_private_conversation(&self, id: Uuid) -> Result<bool, AppError> {
        Ok(self.private.lock().unwrap().contains(&id))
    }
}

/// Profile's display names and photos as the test sets them (BG-STAFF-04). Like profile's
/// real lookup it follows the viewer: a user hidden from a viewer gets no card (decision 7).
#[derive(Default)]
pub struct FakeProfileCards {
    cards: Mutex<HashMap<UserId, ProfileCard>>,
    hidden: Mutex<HashSet<(UserId, UserId)>>,
}

impl FakeProfileCards {
    pub fn put(&self, user: UserId, display_name: &str, photo_version: &str) {
        self.cards.lock().unwrap().insert(
            user,
            ProfileCard {
                display_name: Some(display_name.to_owned()),
                photo_version: Some(photo_version.to_owned()),
            },
        );
    }

    /// `user`'s profile is hidden from `viewer` (a private profile, a block).
    pub fn hide(&self, user: UserId, viewer: UserId) {
        self.hidden.lock().unwrap().insert((user, viewer));
    }
}

#[async_trait]
impl ProfileCards for FakeProfileCards {
    async fn cards(
        &self,
        viewer: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, ProfileCard>, AppError> {
        let cards = self.cards.lock().unwrap();
        let hidden = self.hidden.lock().unwrap();
        Ok(users
            .iter()
            .filter(|user| !hidden.contains(&(**user, viewer.id)))
            .filter_map(|user| cards.get(user).map(|card| (*user, card.clone())))
            .collect())
    }
}

/// Moderation with real identity users and one fake source for every content kind.
pub struct World {
    pub db: PgPool,
    pub identity: IdentityService,
    pub mailer: Arc<MemoryMailer>,
    pub moderation: ModerationService,
    pub source: Arc<FakeSource>,
    pub cards: Arc<FakeProfileCards>,
}

impl World {
    pub fn new(db: PgPool) -> Self {
        let (identity, mailer) = test_service(db.clone());
        let cards = Arc::new(FakeProfileCards::default());
        let moderation =
            ModerationService::new(db.clone(), identity.clone()).with_profile_cards(cards.clone());
        let source = Arc::new(FakeSource::default());
        for kind in ContentKind::ALL {
            moderation.set_source(kind, source.clone());
        }
        Self {
            db,
            identity,
            mailer,
            moderation,
            source,
            cards,
        }
    }

    /// A verified account named `name`, as an `Actor` with `role`.
    pub async fn user(&self, name: &str, role: Role) -> Actor {
        let id = register_and_verify(
            &self.identity,
            &self.mailer,
            &format!("{name}@solaris.test"),
            name,
            PASSWORD,
        )
        .await;
        if role != Role::User {
            identity::testing::set_role(&self.db, id, role).await;
        }
        Actor {
            id,
            role,
            session: SessionId(Uuid::now_v7()),
        }
    }

    /// A new message by `author` in the fake source.
    pub fn message(&self, author: &Actor, text: &str) -> ContentRef {
        self.content(ContentKind::Message, author, text)
    }

    pub fn content(&self, kind: ContentKind, author: &Actor, text: &str) -> ContentRef {
        let id = Uuid::now_v7();
        self.source.put(id, author.id, text);
        ContentRef { kind, id }
    }
}

pub fn report(target: ContentRef, reason: ReportReason) -> NewReport {
    NewReport {
        target,
        reason,
        comment: None,
    }
}
