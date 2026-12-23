//! Moderation on a pool of one connection (#444). A use case must not ask another area while it
//! holds a transaction: chat's sources, for one, take their own connection from the pool. On a
//! busy pool every holder then waits for a second connection that never comes, until the acquire
//! timeout (dev log 2026-11-28, #174).

mod common;

use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use common::*;
use kernel::{Actor, AppError, Role};
use moderation::{
    ContentContext, ContentKind, ContentSnapshot, ContentSource, DecisionAction, DecisionInput,
    ReportReason,
};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use uuid::Uuid;

/// An owner area that writes through its own connection from the pool, as chat's
/// `MessageSource` and `RoomSource` do.
struct PoolSource {
    db: PgPool,
    inner: Arc<FakeSource>,
}

impl PoolSource {
    async fn touch(&self) -> Result<(), AppError> {
        let mut conn = self.db.acquire().await?;
        sqlx::query("SELECT 1").execute(&mut *conn).await?;
        Ok(())
    }
}

#[async_trait]
impl ContentSource for PoolSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        self.inner.snapshot(viewer, id).await
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.touch().await?;
        self.inner.remove(id).await
    }

    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        self.touch().await?;
        self.inner.restore(id).await
    }

    async fn context(&self, id: Uuid, around: u8) -> Result<Option<ContentContext>, AppError> {
        self.inner.context(id, around).await
    }
}

async fn one_connection(options: PgPoolOptions, connect: PgConnectOptions) -> PgPool {
    options
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(connect)
        .await
        .unwrap()
}

fn remove() -> DecisionInput {
    DecisionInput {
        action: DecisionAction::Remove,
        reason: Some(ReportReason::Spam),
        details: None,
        suspend_days: None,
    }
}

/// #444: an Admin's restore takes one connection at a time.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_restore_needs_no_second_connection(options: PgPoolOptions, connect: PgConnectOptions) {
    let db = one_connection(options, connect).await;
    let w = World::new(db.clone());
    let ada = w.user("ada", Role::User).await;
    let bob = w.user("bob", Role::User).await;
    let deniz = w.user("deniz", Role::Moderator).await;
    let ilker = w.user("ilker", Role::Admin).await;
    let target = w.message(&ada, "buy cheap tickets");
    w.moderation
        .report(&bob, report(target, ReportReason::Spam))
        .await
        .unwrap();
    let item = w
        .moderation
        .queue(&deniz, Default::default())
        .await
        .unwrap()
        .items[0]
        .id;
    let removal = w.moderation.decide(&deniz, item, remove()).await.unwrap();
    w.moderation.set_source(
        ContentKind::Message,
        Arc::new(PoolSource {
            db,
            inner: w.source.clone(),
        }),
    );

    let restored = w.moderation.restore(&ilker, removal.id).await.unwrap();

    assert!(restored.restored_at.is_some());
    assert_eq!(w.source.restored(), vec![target.id]);
}

/// The same rule for a removal: `decide` keeps the item locked in its transaction while the
/// owner area removes the content (and while identity suspends the author), so a removal holds
/// two connections too. Not fixed with #444: the lock is what lets only one of two moderators
/// decide (SEC-MOD-02), so the fix needs its own design.
#[sqlx::test(migrations = "../../db/migrations")]
#[ignore = "#444 follow-up: decide holds the item's transaction while the owner area removes"]
async fn a_removal_needs_no_second_connection(options: PgPoolOptions, connect: PgConnectOptions) {
    let db = one_connection(options, connect).await;
    let w = World::new(db.clone());
    let ada = w.user("ada", Role::User).await;
    let bob = w.user("bob", Role::User).await;
    let deniz = w.user("deniz", Role::Moderator).await;
    let target = w.message(&ada, "buy cheap tickets");
    w.moderation
        .report(&bob, report(target, ReportReason::Spam))
        .await
        .unwrap();
    let item = w
        .moderation
        .queue(&deniz, Default::default())
        .await
        .unwrap()
        .items[0]
        .id;
    w.moderation.set_source(
        ContentKind::Message,
        Arc::new(PoolSource {
            db,
            inner: w.source.clone(),
        }),
    );

    w.moderation.decide(&deniz, item, remove()).await.unwrap();

    assert_eq!(w.source.removed(), vec![target.id]);
}
