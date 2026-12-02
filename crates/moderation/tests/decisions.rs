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

#[sqlx::test(migrations = "../../db/migrations")]
#[ignore = "FR-15.7: suspending from the queue waits for identity's suspend use case (design section 4, #124)"]
async fn a_moderator_suspends_the_author_for_at_most_30_days(db: PgPool) {
    let c = Case::new(db).await;
    let input = DecisionInput {
        suspend_days: Some(7),
        ..remove(ReportReason::Spam, None)
    };

    let decision = c
        .world
        .moderation
        .decide(&c.deniz, c.item, input)
        .await
        .unwrap();

    assert!(decision.suspended_until.is_some());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspending_is_refused_until_identity_can_do_it(db: PgPool) {
    // Fail closed until the identity use case lands (section 4): nothing is stored or removed.
    let c = Case::new(db).await;
    let input = DecisionInput {
        suspend_days: Some(7),
        ..remove(ReportReason::Spam, None)
    };

    assert!(matches!(
        c.world.moderation.decide(&c.deniz, c.item, input).await,
        Err(AppError::Validation(_))
    ));
    assert!(c.world.source.removed().is_empty());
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
