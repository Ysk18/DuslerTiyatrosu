//! A restore whose request is dropped (#463 review). The decision is marked restored and
//! committed before the owner area is called (#444), so the call and its undo must not depend on
//! the request: when the client goes away or the 30 s request timeout fires, the handler's future
//! is dropped. Without its own task the content stays removed while the decision says restored,
//! and every retry gets the `409`.

mod common;

use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use common::*;
use kernel::{Actor, AppError, Role};
use moderation::{
    ContentContext, ContentKind, ContentSnapshot, ContentSource, DecisionAction, DecisionInput,
    ReportReason,
};
use sqlx::PgPool;
use tokio::sync::{Notify, Semaphore};
use uuid::Uuid;

/// An owner area whose `restore` says it has started, then waits until the gate opens.
struct GatedSource {
    inner: Arc<FakeSource>,
    entered: Arc<Notify>,
    gate: Arc<Semaphore>,
}

#[async_trait]
impl ContentSource for GatedSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        self.inner.snapshot(viewer, id).await
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.inner.remove(id).await
    }

    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        self.entered.notify_one();
        let _open = self.gate.acquire().await.map_err(AppError::internal)?;
        self.inner.restore(id).await
    }

    async fn context(&self, id: Uuid, around: u8) -> Result<Option<ContentContext>, AppError> {
        self.inner.context(id, around).await
    }
}

/// Ada's message, removed by Deniz; Ilker is the Admin who restores it through a gated source.
struct Case {
    world: World,
    ilker: Actor,
    target: moderation::ContentRef,
    removal: Uuid,
    entered: Arc<Notify>,
    gate: Arc<Semaphore>,
}

impl Case {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db);
        let ada = world.user("ada", Role::User).await;
        let bob = world.user("bob", Role::User).await;
        let deniz = world.user("deniz", Role::Moderator).await;
        let ilker = world.user("ilker", Role::Admin).await;
        let target = world.message(&ada, "buy cheap tickets");
        world
            .moderation
            .report(&bob, report(target, ReportReason::Spam))
            .await
            .unwrap();
        let item = world
            .moderation
            .queue(&deniz, Default::default())
            .await
            .unwrap()
            .items[0]
            .id;
        let removal = world
            .moderation
            .decide(
                &deniz,
                item,
                DecisionInput {
                    action: DecisionAction::Remove,
                    reason: Some(ReportReason::Spam),
                    details: None,
                    suspend_days: None,
                },
            )
            .await
            .unwrap()
            .id;
        let entered = Arc::new(Notify::new());
        let gate = Arc::new(Semaphore::new(0));
        world.moderation.set_source(
            ContentKind::Message,
            Arc::new(GatedSource {
                inner: world.source.clone(),
                entered: entered.clone(),
                gate: gate.clone(),
            }),
        );
        Self {
            world,
            ilker,
            target,
            removal,
            entered,
            gate,
        }
    }

    /// Starts the restore and drops it once the owner area has been called, as axum drops a
    /// handler whose client went away; then opens the gate.
    async fn restore_and_drop(&self) {
        tokio::select! {
            result = self.world.moderation.restore(&self.ilker, self.removal) => {
                panic!("the restore ended before the owner area was called: {result:?}");
            }
            () = self.entered.notified() => {}
        }
        self.gate.add_permits(1);
    }

    async fn restored_at_is_set(&self) -> bool {
        let history = self
            .world
            .moderation
            .content_history(&self.ilker, self.target)
            .await
            .unwrap();
        history[0].decision.as_ref().unwrap().restored_at.is_some()
    }
}

/// Waits up to 5 s for `done`.
async fn eventually(mut done: impl AsyncFnMut() -> bool) -> bool {
    for _ in 0..50 {
        if done().await {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    false
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_dropped_restore_still_brings_the_content_back(db: PgPool) {
    let c = Case::new(db).await;

    c.restore_and_drop().await;

    let source = c.world.source.clone();
    let target = c.target.id;
    assert!(
        eventually(async || source.restored() == vec![target]).await,
        "the content stayed removed"
    );
    assert!(c.restored_at_is_set().await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_dropped_restore_that_fails_takes_its_mark_back(db: PgPool) {
    let c = Case::new(db).await;
    c.world.source.set_restore_fails(true);

    c.restore_and_drop().await;

    assert!(
        eventually(async || !c.restored_at_is_set().await).await,
        "the decision stayed marked restored"
    );
    assert!(c.world.source.restored().is_empty());
    // The removal can be restored again.
    c.world.source.set_restore_fails(false);
    c.gate.add_permits(1);
    c.world
        .moderation
        .restore(&c.ilker, c.removal)
        .await
        .unwrap();
    assert_eq!(c.world.source.restored(), vec![c.target.id]);
}
