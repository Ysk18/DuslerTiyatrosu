//! Closing a queue item with a decision (FR-15.6, FR-15.8). See
//! `docs/superpowers/specs/2026-12-01-moderation-decisions-design.md` (rules D1–D8).

mod common;

use common::*;
use kernel::{AppError, DomainEvent, EventBus, Role};
use moderation::{DecisionAction, DecisionInput, Filter, ReportReason, WordAction};
use sqlx::PgPool;

fn dismiss() -> DecisionInput {
    DecisionInput {
        action: DecisionAction::Dismiss,
        reason: None,
        details: None,
        suspend_days: None,
    }
}

fn remove(reason: ReportReason, details: Option<&str>) -> DecisionInput {
    DecisionInput {
        action: DecisionAction::Remove,
        reason: Some(reason),
        details: details.map(str::to_owned),
        suspend_days: None,
    }
}

/// Ada's message, reported by Bob; Deniz moderates.
struct Case {
    world: World,
    ada: kernel::Actor,
    bob: kernel::Actor,
    deniz: kernel::Actor,
    target: moderation::ContentRef,
    item: uuid::Uuid,
    bus: EventBus,
}

impl Case {
    async fn new(db: PgPool) -> Self {
        let bus = EventBus::default();
        let mut world = World::new(db);
        world.moderation = world.moderation.clone().with_events(bus.clone());
        let ada = world.user("ada", Role::User).await;
        let bob = world.user("bob", Role::User).await;
        let deniz = world.user("deniz", Role::Moderator).await;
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
        Self {
            world,
            ada,
            bob,
            deniz,
            target,
            item,
            bus,
        }
    }
}

/// Every event published so far.
fn drain(events: &mut tokio::sync::broadcast::Receiver<DomainEvent>) -> Vec<DomainEvent> {
    std::iter::from_fn(|| events.try_recv().ok()).collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn dismissing_closes_the_item_and_keeps_the_content(db: PgPool) {
    let c = Case::new(db).await;
    let mut events = c.bus.subscribe();

    let decision = c
        .world
        .moderation
        .decide(&c.deniz, c.item, dismiss())
        .await
        .unwrap();

    assert_eq!(decision.action, DecisionAction::Dismiss);
    assert_eq!(decision.decided_by_name, "deniz");
    assert!(c.world.source.removed().is_empty());
    let queue = c
        .world
        .moderation
        .queue(&c.deniz, Default::default())
        .await
        .unwrap();
    assert!(queue.items.is_empty(), "the item is closed");
    assert_eq!(
        drain(&mut events),
        [DomainEvent::ReportsReviewed {
            item: c.item,
            reporters: vec![c.bob.id],
        }],
        "the reporter learns only that it was reviewed; no removal notice"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removing_hides_the_content_and_tells_the_author(db: PgPool) {
    let c = Case::new(db).await;
    let mut events = c.bus.subscribe();

    let decision = c
        .world
        .moderation
        .decide(
            &c.deniz,
            c.item,
            remove(ReportReason::Spam, Some("Ticket spam.")),
        )
        .await
        .unwrap();

    assert_eq!(decision.action, DecisionAction::Remove);
    assert_eq!(decision.reason, Some(ReportReason::Spam));
    assert_eq!(decision.details.as_deref(), Some("Ticket spam."));
    assert_eq!(c.world.source.removed(), [c.target.id]);
    let published = drain(&mut events);
    assert!(
        published.contains(&DomainEvent::ReportsReviewed {
            item: c.item,
            reporters: vec![c.bob.id],
        }),
        "{published:?}"
    );
    let removed = published
        .into_iter()
        .find(|event| matches!(event, DomainEvent::ContentRemoved { .. }))
        .expect("a removal notice");
    match removed {
        DomainEvent::ContentRemoved {
            author,
            kind,
            id,
            reason,
        } => {
            assert_eq!(author, c.ada.id);
            assert_eq!(kind, "message");
            assert_eq!(id, c.target.id);
            assert_eq!(
                reason, "Spam. Ticket spam.",
                "a sentence for the notice (#105)"
            );
        }
        other => panic!("unexpected event {other:?}"),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_second_decision_is_a_conflict_that_names_the_first(db: PgPool) {
    // D1, UC-15.2 E3: two moderators at once.
    let c = Case::new(db).await;
    let emre = c.world.user("emre", Role::Admin).await;
    c.world
        .moderation
        .decide(&c.deniz, c.item, remove(ReportReason::Spam, None))
        .await
        .unwrap();

    let error = c
        .world
        .moderation
        .decide(&emre, c.item, dismiss())
        .await
        .unwrap_err();

    match error {
        AppError::Conflict(message) => {
            assert!(message.contains("deniz"), "{message}");
        }
        other => panic!("expected Conflict, got {other:?}"),
    }
    assert_eq!(c.world.source.removed().len(), 1, "nothing removed twice");
}

/// A source whose `remove` waits until the test lets it go.
struct GatedSource {
    inner: std::sync::Arc<FakeSource>,
    entered: tokio::sync::Notify,
    release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl moderation::ContentSource for GatedSource {
    async fn snapshot(
        &self,
        viewer: &kernel::Actor,
        id: uuid::Uuid,
    ) -> Result<moderation::ContentSnapshot, AppError> {
        self.inner.snapshot(viewer, id).await
    }

    async fn remove(&self, id: uuid::Uuid) -> Result<(), AppError> {
        self.entered.notify_one();
        self.release.notified().await;
        self.inner.remove(id).await
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_dismiss_during_a_removal_waits_and_loses(db: PgPool) {
    // #124 review (SEC-MOD-02): the item is locked and closed before anything is removed, so a
    // dismiss that arrives while the content is being removed waits for the lock and gets a
    // conflict; it can never be stored as the decision of content that is gone.
    let c = Case::new(db).await;
    let mut events = c.bus.subscribe();
    let gate = std::sync::Arc::new(GatedSource {
        inner: c.world.source.clone(),
        entered: tokio::sync::Notify::new(),
        release: tokio::sync::Notify::new(),
    });
    c.world
        .moderation
        .set_source(moderation::ContentKind::Message, gate.clone());
    let emre = c.world.user("emre", Role::Admin).await;

    let removal = tokio::spawn({
        let moderation = c.world.moderation.clone();
        let (deniz, item) = (c.deniz, c.item);
        async move {
            moderation
                .decide(&deniz, item, remove(ReportReason::Spam, None))
                .await
        }
    });
    gate.entered.notified().await;
    let dismissal = tokio::spawn({
        let moderation = c.world.moderation.clone();
        let item = c.item;
        async move { moderation.decide(&emre, item, dismiss()).await }
    });
    // The dismiss waits for the removal's row lock.
    let waiting = || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM pg_stat_activity
              WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(&c.world.db)
        .await
        .unwrap()
    };
    let started = std::time::Instant::now();
    while waiting().await == 0 {
        assert!(started.elapsed().as_secs() < 10, "the dismiss never waited");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    gate.release.notify_one();

    let removed = removal.await.unwrap().unwrap();
    assert_eq!(removed.action, DecisionAction::Remove);
    match dismissal.await.unwrap().unwrap_err() {
        AppError::Conflict(message) => assert!(message.contains("deniz"), "{message}"),
        other => panic!("expected Conflict, got {other:?}"),
    }
    assert_eq!(c.world.source.removed(), [c.target.id]);
    assert!(
        drain(&mut events)
            .iter()
            .any(|event| matches!(event, DomainEvent::ContentRemoved { .. })),
        "the author is told"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removal_needs_a_reason_and_short_details(db: PgPool) {
    // D3.
    let c = Case::new(db).await;
    let moderation = &c.world.moderation;
    let no_reason = DecisionInput {
        reason: None,
        ..remove(ReportReason::Spam, None)
    };

    for input in [
        no_reason,
        remove(ReportReason::Spam, Some(&"x".repeat(501))),
    ] {
        assert!(matches!(
            moderation.decide(&c.deniz, c.item, input).await,
            Err(AppError::Validation(_))
        ));
    }
    assert!(c.world.source.removed().is_empty());
    assert_eq!(
        moderation
            .queue(&c.deniz, Default::default())
            .await
            .unwrap()
            .items
            .len(),
        1,
        "the item stays open"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_staff_decide_and_an_unknown_item_is_not_found(db: PgPool) {
    let c = Case::new(db).await;

    assert!(matches!(
        c.world.moderation.decide(&c.bob, c.item, dismiss()).await,
        Err(AppError::Forbidden)
    ));
    assert!(matches!(
        c.world
            .moderation
            .decide(&c.deniz, uuid::Uuid::now_v7(), dismiss())
            .await,
        Err(AppError::NotFound)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_report_after_a_decision_opens_a_new_item(db: PgPool) {
    let c = Case::new(db).await;
    c.world
        .moderation
        .decide(&c.deniz, c.item, dismiss())
        .await
        .unwrap();
    let cem = c.world.user("cem", Role::User).await;

    c.world
        .moderation
        .report(&cem, report(c.target, ReportReason::Harassment))
        .await
        .unwrap();

    let items = c
        .world
        .moderation
        .queue(&c.deniz, Default::default())
        .await
        .unwrap()
        .items;
    assert_eq!(items.len(), 1);
    assert_ne!(items[0].id, c.item);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_moderators_decision_keeps_the_name(db: PgPool) {
    // D6, ADR 0020.
    let c = Case::new(db).await;
    c.world
        .moderation
        .decide(&c.deniz, c.item, dismiss())
        .await
        .unwrap();

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(c.deniz.id.0)
        .execute(&c.world.db)
        .await
        .unwrap();

    let (by, name): (Option<uuid::Uuid>, String) = sqlx::query_as(
        "SELECT decided_by, decided_by_name FROM moderation.decisions WHERE item_id = $1",
    )
    .bind(c.item)
    .fetch_one(&c.world.db)
    .await
    .unwrap();
    assert_eq!((by, name.as_str()), (None, "deniz"));
}

fn suspend(days: u16) -> DecisionInput {
    DecisionInput {
        suspend_days: Some(days),
        ..remove(ReportReason::Harassment, Some("Repeated insults."))
    }
}

/// The open queue item about `target`.
async fn item_of(
    world: &World,
    staff: &kernel::Actor,
    target: moderation::ContentRef,
) -> uuid::Uuid {
    world
        .moderation
        .queue(staff, Default::default())
        .await
        .unwrap()
        .items
        .into_iter()
        .find(|item| item.target == target)
        .expect("the item is in the queue")
        .id
}

/// Whether the item `item` about `target` is still open: nothing was decided.
async fn is_open(c: &Case, target: moderation::ContentRef, item: uuid::Uuid) -> bool {
    // Read in the database: the moderator may be the author, who sees no history (SR-18).
    let (open, decided): (bool, bool) = sqlx::query_as(
        "SELECT i.closed_at IS NULL,
                EXISTS (SELECT 1 FROM moderation.decisions d WHERE d.item_id = i.id)
           FROM moderation.queue_items i
          WHERE i.id = $1 AND i.kind = $2 AND i.target_id = $3",
    )
    .bind(item)
    .bind(target.kind.as_str())
    .bind(target.id)
    .fetch_one(&c.world.db)
    .await
    .expect("the item is about the target");
    open && !decided
}

// FR-15.7, design section 4: suspending the author from the queue, through identity.

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_moderator_suspends_the_author_for_at_most_30_days(db: PgPool) {
    let c = Case::new(db).await;
    let before = time::OffsetDateTime::now_utc();

    let decision = c
        .world
        .moderation
        .decide(&c.deniz, c.item, suspend(7))
        .await
        .unwrap();

    let until = decision
        .suspended_until
        .expect("the decision records the end");
    let week = time::Duration::days(7);
    assert!(until >= before + week && until <= time::OffsetDateTime::now_utc() + week);
    assert!(
        c.world
            .identity
            .policy()
            .is_suspended(c.ada.id)
            .await
            .unwrap(),
        "identity holds the suspension"
    );
    assert_eq!(c.world.source.removed(), vec![c.target.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn staff_and_oneself_are_not_suspended_and_nothing_is_decided(db: PgPool) {
    let c = Case::new(db).await;
    let mia = c.world.user("mia", Role::Moderator).await;
    let by_staff = c.world.message(&mia, "rude words");
    let by_deniz = c.world.message(&c.deniz, "more rude words");
    for target in [by_staff, by_deniz] {
        c.world
            .moderation
            .report(&c.bob, report(target, ReportReason::Harassment))
            .await
            .unwrap();
        // Deniz does not see an item about their own message (SR-18): Mia finds it.
        let finder = if target == by_deniz { &mia } else { &c.deniz };
        let item = item_of(&c.world, finder, target).await;

        let refused = c.world.moderation.decide(&c.deniz, item, suspend(3)).await;

        if target == by_staff {
            assert!(
                matches!(&refused, Err(AppError::Validation(message)) if message.contains("Decide without a suspension")),
                "{refused:?}"
            );
        } else {
            // Oneself: D9 refuses the whole decision before identity is asked.
            assert!(matches!(refused, Err(AppError::Forbidden)), "{refused:?}");
        }
        assert!(is_open(&c, target, item).await, "the item stays open");
    }
    assert!(c.world.source.removed().is_empty(), "nothing was removed");
}

/// D9 (#124 review): an item about a moderator's own content or profile is left to the other
/// staff, whatever the decision.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_moderator_does_not_decide_about_their_own_content(db: PgPool) {
    let c = Case::new(db).await;
    // Deniz does not even see these items (SR-18): Mia finds them.
    let mia = c.world.user("mia", Role::Moderator).await;
    let message = c.world.message(&c.deniz, "my own words");
    let profile = c
        .world
        .content(moderation::ContentKind::User, &c.deniz, "deniz's bio");
    for target in [message, profile] {
        c.world
            .moderation
            .report(&c.bob, report(target, ReportReason::Harassment))
            .await
            .unwrap();
        let item = item_of(&c.world, &mia, target).await;

        for input in [dismiss(), remove(ReportReason::Harassment, None)] {
            let refused = c.world.moderation.decide(&c.deniz, item, input).await;
            assert!(matches!(refused, Err(AppError::Forbidden)), "{refused:?}");
        }
        assert!(is_open(&c, target, item).await, "the item stays open");
    }
    assert!(c.world.source.removed().is_empty(), "nothing was removed");

    let item = item_of(&c.world, &mia, message).await;
    c.world
        .moderation
        .decide(&mia, item, dismiss())
        .await
        .expect("another moderator decides");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_author_already_suspended_is_a_conflict_and_the_item_stays_open(db: PgPool) {
    let c = Case::new(db).await;
    c.world
        .identity
        .suspend(
            &c.deniz,
            c.ada.id,
            "Earlier spam.",
            Some(time::OffsetDateTime::now_utc() + time::Duration::days(1)),
        )
        .await
        .unwrap();

    let refused = c
        .world
        .moderation
        .decide(&c.deniz, c.item, suspend(7))
        .await;

    assert!(matches!(refused, Err(AppError::Conflict(_))), "{refused:?}");
    assert!(is_open(&c, c.target, c.item).await);
    assert!(c.world.source.removed().is_empty());
    c.world
        .moderation
        .decide(&c.deniz, c.item, remove(ReportReason::Spam, None))
        .await
        .expect("deciding without a suspension still works");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_author_who_deleted_their_account_cannot_be_suspended(db: PgPool) {
    let c = Case::new(db).await;
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(c.ada.id)
        .execute(&c.world.db)
        .await
        .unwrap();

    assert!(matches!(
        c.world
            .moderation
            .decide(&c.deniz, c.item, suspend(7))
            .await,
        Err(AppError::Validation(_))
    ));
    assert!(is_open(&c, c.target, c.item).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_second_decision_suspends_nobody_again(db: PgPool) {
    // SEC-MOD-02: the item is locked and closed before identity is asked, so a decision that
    // lost the race suspends nobody.
    let c = Case::new(db).await;
    c.world
        .moderation
        .decide(&c.deniz, c.item, dismiss())
        .await
        .unwrap();

    assert!(matches!(
        c.world
            .moderation
            .decide(&c.deniz, c.item, suspend(7))
            .await,
        Err(AppError::Conflict(_))
    ));
    assert!(
        !c.world
            .identity
            .policy()
            .is_suspended(c.ada.id)
            .await
            .unwrap()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn every_live_reporter_is_told_once_and_a_deleted_one_is_left_out(db: PgPool) {
    // Design section 5, #124 (@tahacali): one event per item, naming the live reporters.
    let c = Case::new(db).await;
    let cem = c.world.user("cem", Role::User).await;
    let dora = c.world.user("dora", Role::User).await;
    for reporter in [&cem, &dora] {
        c.world
            .moderation
            .report(reporter, report(c.target, ReportReason::Spam))
            .await
            .unwrap();
    }
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(dora.id.0)
        .execute(&c.world.db)
        .await
        .unwrap();
    let mut events = c.bus.subscribe();

    c.world
        .moderation
        .decide(&c.deniz, c.item, dismiss())
        .await
        .unwrap();

    assert_eq!(
        drain(&mut events),
        [DomainEvent::ReportsReviewed {
            item: c.item,
            reporters: vec![c.bob.id, cem.id],
        }]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_item_only_the_filter_flagged_tells_no_reporter(db: PgPool) {
    let bus = EventBus::default();
    let mut world = World::new(db);
    world.moderation = world.moderation.clone().with_events(bus.clone());
    world.moderation.set_filter(Filter::new(
        [("rubbish", WordAction::Flag)],
        Vec::<&str>::new(),
    ));
    let ada = world.user("ada", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let target = world.message(&ada, "rubbish");
    world
        .moderation
        .screen(ada.id, target, "rubbish")
        .await
        .unwrap();
    let item = world
        .moderation
        .queue(&deniz, Default::default())
        .await
        .unwrap()
        .items[0]
        .id;
    let mut events = bus.subscribe();

    world
        .moderation
        .decide(&deniz, item, dismiss())
        .await
        .unwrap();

    assert!(drain(&mut events).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_refused_second_decision_tells_nobody_again(db: PgPool) {
    let c = Case::new(db).await;
    c.world
        .moderation
        .decide(&c.deniz, c.item, dismiss())
        .await
        .unwrap();
    let mut events = c.bus.subscribe();

    let second = c.world.moderation.decide(&c.deniz, c.item, dismiss()).await;

    assert!(matches!(second, Err(AppError::Conflict(_))));
    assert!(drain(&mut events).is_empty());
}

// SR-19 (#272): separation of duties and undoing a removal.

/// A staff member who filed a report on an item does not decide it: the reporter and the judge
/// are two people (D9 extended).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_staff_reporter_does_not_decide_the_item(db: PgPool) {
    let c = Case::new(db).await;
    let mia = c.world.user("mia", Role::Moderator).await;
    let target = c.world.message(&c.ada, "more tickets");
    c.world
        .moderation
        .report(&c.deniz, report(target, ReportReason::Spam))
        .await
        .unwrap();
    let item = item_of(&c.world, &mia, target).await;

    for input in [dismiss(), remove(ReportReason::Spam, None)] {
        let refused = c.world.moderation.decide(&c.deniz, item, input).await;
        assert!(matches!(refused, Err(AppError::Forbidden)), "{refused:?}");
    }
    c.world
        .moderation
        .decide(&mia, item, dismiss())
        .await
        .expect("another moderator decides");
}

/// Decisions have their own hourly limit per staff member (SR-19): one account cannot clear or
/// remove the queue in a burst.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_staff_member_makes_at_most_100_decisions_an_hour(db: PgPool) {
    let c = Case::new(db).await;
    c.world.moderation.set_filter(moderation::Filter::new(
        [("rubbish", moderation::WordAction::Flag)],
        Vec::<&str>::new(),
    ));
    assert_eq!(moderation::DECISIONS_PER_HOUR, 100);
    let mut items = vec![c.item];
    for _ in 0..moderation::DECISIONS_PER_HOUR {
        let target = c.world.message(&c.ada, "rubbish");
        c.world
            .moderation
            .screen(c.ada.id, target, "rubbish")
            .await
            .unwrap();
        // Read in the database: the queue answers 50 a page.
        let item: uuid::Uuid =
            sqlx::query_scalar("SELECT id FROM moderation.queue_items WHERE target_id = $1")
                .bind(target.id)
                .fetch_one(&c.world.db)
                .await
                .unwrap();
        items.push(item);
    }
    for item in &items[..100] {
        c.world
            .moderation
            .decide(&c.deniz, *item, dismiss())
            .await
            .unwrap();
    }

    let refused = c
        .world
        .moderation
        .decide(&c.deniz, items[100], dismiss())
        .await;
    assert!(
        matches!(refused, Err(AppError::RateLimited { .. })),
        "{refused:?}"
    );
    let mia = c.world.user("mia", Role::Moderator).await;
    c.world
        .moderation
        .decide(&mia, items[100], dismiss())
        .await
        .expect("another staff member has their own limit");
}

/// A removal can be undone by an Admin (SR-19): the owner area restores the content and the
/// decision says who restored it. Moderators cannot, a dismissal has nothing to restore, and a
/// removal is restored once.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_admin_restores_a_removal_once(db: PgPool) {
    let c = Case::new(db).await;
    let ilker = c.world.user("ilker", Role::Admin).await;
    let removal = c
        .world
        .moderation
        .decide(&c.deniz, c.item, remove(ReportReason::Spam, None))
        .await
        .unwrap();
    assert_eq!(removal.restored_at, None);

    let refused = c.world.moderation.restore(&c.deniz, removal.id).await;
    assert!(matches!(refused, Err(AppError::Forbidden)), "{refused:?}");
    assert!(c.world.source.restored().is_empty());

    let restored = c
        .world
        .moderation
        .restore(&ilker, removal.id)
        .await
        .unwrap();
    assert!(restored.restored_at.is_some());
    assert_eq!(restored.restored_by_name.as_deref(), Some("ilker"));
    assert_eq!(c.world.source.restored(), vec![c.target.id]);

    let again = c.world.moderation.restore(&ilker, removal.id).await;
    assert!(matches!(again, Err(AppError::Conflict(_))), "{again:?}");
    let history = c
        .world
        .moderation
        .content_history(&ilker, c.target)
        .await
        .unwrap();
    assert!(history[0].decision.as_ref().unwrap().restored_at.is_some());

    let other = c.world.message(&c.ada, "other tickets");
    c.world
        .moderation
        .report(&c.bob, report(other, ReportReason::Spam))
        .await
        .unwrap();
    let item = item_of(&c.world, &c.deniz, other).await;
    let dismissal = c
        .world
        .moderation
        .decide(&c.deniz, item, dismiss())
        .await
        .unwrap();
    let nothing = c.world.moderation.restore(&ilker, dismissal.id).await;
    assert!(matches!(nothing, Err(AppError::Conflict(_))), "{nothing:?}");
    let unknown = c
        .world
        .moderation
        .restore(&ilker, uuid::Uuid::now_v7())
        .await;
    assert!(matches!(unknown, Err(AppError::NotFound)), "{unknown:?}");
    assert_eq!(c.world.source.restored(), vec![c.target.id]);
}

/// #444: the restore calls the owner area with no connection held, so the decision is marked
/// restored before the call. When the owner area fails, the mark is taken back: the removal stays
/// in place and an Admin can try again.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_restore_leaves_the_removal_to_restore_again(db: PgPool) {
    let c = Case::new(db).await;
    let ilker = c.world.user("ilker", Role::Admin).await;
    let removal = c
        .world
        .moderation
        .decide(&c.deniz, c.item, remove(ReportReason::Spam, None))
        .await
        .unwrap();

    c.world.source.set_restore_fails(true);
    let failed = c.world.moderation.restore(&ilker, removal.id).await;
    assert!(matches!(failed, Err(AppError::Internal(_))), "{failed:?}");
    let history = c
        .world
        .moderation
        .content_history(&ilker, c.target)
        .await
        .unwrap();
    let decision = history[0].decision.as_ref().unwrap();
    assert_eq!(decision.restored_at, None);
    assert_eq!(decision.restored_by_name, None);

    c.world.source.set_restore_fails(false);
    let restored = c
        .world
        .moderation
        .restore(&ilker, removal.id)
        .await
        .unwrap();
    assert!(restored.restored_at.is_some());
    assert_eq!(c.world.source.restored(), vec![c.target.id]);
}

/// #425 review: restoring an older removal must not undo a newer one. A profile is removed,
/// set again and removed again; the older removal waits until the newer one is restored.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_older_removal_is_restored_only_after_the_newer_one(db: PgPool) {
    let c = Case::new(db).await;
    let ilker = c.world.user("ilker", Role::Admin).await;
    let first = c
        .world
        .moderation
        .decide(&c.deniz, c.item, remove(ReportReason::Spam, None))
        .await
        .unwrap();
    c.world
        .moderation
        .report(&c.bob, report(c.target, ReportReason::Harassment))
        .await
        .unwrap();
    let item = item_of(&c.world, &c.deniz, c.target).await;
    let second = c
        .world
        .moderation
        .decide(&c.deniz, item, remove(ReportReason::Harassment, None))
        .await
        .unwrap();

    let refused = c.world.moderation.restore(&ilker, first.id).await;
    assert!(
        matches!(&refused, Err(AppError::Conflict(message)) if message.contains("newer removal")),
        "{refused:?}"
    );
    assert!(c.world.source.restored().is_empty());

    c.world.moderation.restore(&ilker, second.id).await.unwrap();
    c.world.moderation.restore(&ilker, first.id).await.unwrap();
    assert_eq!(c.world.source.restored(), vec![c.target.id, c.target.id]);
}

/// A refused decision gives its attempt back (#425 review): only decisions made count.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_refused_decision_does_not_count_against_the_limit(db: PgPool) {
    let c = Case::new(db).await;
    for _ in 0..moderation::DECISIONS_PER_HOUR {
        // A removal without a reason is refused (D3).
        let refused = c
            .world
            .moderation
            .decide(
                &c.deniz,
                c.item,
                DecisionInput {
                    action: DecisionAction::Remove,
                    reason: None,
                    details: None,
                    suspend_days: None,
                },
            )
            .await;
        assert!(
            matches!(refused, Err(AppError::Validation(_))),
            "{refused:?}"
        );
    }

    c.world
        .moderation
        .decide(&c.deniz, c.item, dismiss())
        .await
        .expect("the refused attempts were given back");
}
