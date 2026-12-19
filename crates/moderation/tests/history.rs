//! What staff decided, and what a reporter may know about it (FR-15.8). See
//! `docs/superpowers/specs/2026-12-01-moderation-decisions-design.md` (D6, D7, section 6).

mod common;

use common::*;
use kernel::{Actor, AppError, Role, UserId};
use moderation::{
    ContentRef, DecisionAction, DecisionInput, Filter, ReportReason, ReportStatus, WordAction,
};
use sqlx::PgPool;
use uuid::Uuid;

fn dismiss() -> DecisionInput {
    DecisionInput {
        action: DecisionAction::Dismiss,
        reason: None,
        details: None,
        suspend_days: None,
    }
}

fn remove(reason: ReportReason) -> DecisionInput {
    DecisionInput {
        action: DecisionAction::Remove,
        reason: Some(reason),
        details: Some("Ticket spam.".into()),
        suspend_days: None,
    }
}

/// The open item of `target`, as staff see it in the queue.
async fn item_of(world: &World, staff: &Actor, target: ContentRef) -> Uuid {
    world
        .moderation
        .content_history(staff, target)
        .await
        .unwrap()
        .into_iter()
        .find(|entry| entry.decision.is_none())
        .expect("an open item")
        .item
        .id
}

/// Reports `target` as `reporter` and closes the item with `input`.
async fn decide(
    world: &World,
    reporter: &Actor,
    staff: &Actor,
    target: ContentRef,
    input: DecisionInput,
) -> Uuid {
    world
        .moderation
        .report(reporter, report(target, ReportReason::Spam))
        .await
        .unwrap();
    let item = item_of(world, staff, target).await;
    world.moderation.decide(staff, item, input).await.unwrap();
    item
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_users_history_lists_decisions_on_their_content_newest_first(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let first = world.message(&ada, "buy cheap tickets");
    let second = world.message(&ada, "cheap tickets again");
    let bobs = world.message(&bob, "fine message");
    let still_open = world.message(&ada, "not decided yet");

    decide(&world, &bob, &deniz, first, dismiss()).await;
    decide(&world, &bob, &deniz, second, remove(ReportReason::Spam)).await;
    decide(&world, &ada, &deniz, bobs, dismiss()).await;
    world
        .moderation
        .report(&bob, report(still_open, ReportReason::Spam))
        .await
        .unwrap();

    let page = world
        .moderation
        .user_history(&deniz, ada.id, None)
        .await
        .unwrap();

    let targets: Vec<Uuid> = page.decisions.iter().map(|entry| entry.target.id).collect();
    assert_eq!(
        targets,
        [second.id, first.id],
        "only decided items, newest first"
    );
    let newest = &page.decisions[0];
    assert_eq!(newest.decision.action, DecisionAction::Remove);
    assert_eq!(newest.decision.reason, Some(ReportReason::Spam));
    assert_eq!(newest.decision.decided_by_name, "deniz");
    assert_eq!(newest.text, "cheap tickets again");
    assert_eq!(newest.author_name, "ada");
    assert_eq!(page.next, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_users_history_comes_in_pages_of_50(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    world.moderation.set_filter(Filter::new(
        [("rubbish", WordAction::Flag)],
        Vec::<&str>::new(),
    ));
    for _ in 0..51 {
        let target = world.message(&ada, "rubbish");
        world
            .moderation
            .screen(ada.id, target, "rubbish")
            .await
            .unwrap();
        let item = item_of(&world, &deniz, target).await;
        world
            .moderation
            .decide(&deniz, item, dismiss())
            .await
            .unwrap();
    }

    let first = world
        .moderation
        .user_history(&deniz, ada.id, None)
        .await
        .unwrap();
    let second = world
        .moderation
        .user_history(&deniz, ada.id, first.next)
        .await
        .unwrap();

    assert_eq!(first.decisions.len(), 50);
    assert!(first.next.is_some());
    assert_eq!(second.decisions.len(), 1);
    assert_eq!(second.next, None);
    assert!(
        first.decisions[49].decision.decided_at >= second.decisions[0].decision.decided_at,
        "the second page is older"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_user_has_no_history(db: PgPool) {
    let world = World::new(db);
    let deniz = world.user("deniz", Role::Moderator).await;

    assert!(matches!(
        world
            .moderation
            .user_history(&deniz, UserId(Uuid::now_v7()), None)
            .await,
        Err(AppError::NotFound)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_content_history_shows_every_item_with_its_decision(db: PgPool) {
    // W-MOD-05: a target reported again after a dismissal has two items.
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let cem = world.user("cem", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let target = world.message(&ada, "buy cheap tickets");
    let dismissed = decide(&world, &bob, &deniz, target, dismiss()).await;
    world
        .moderation
        .report(&cem, report(target, ReportReason::Harassment))
        .await
        .unwrap();

    let history = world
        .moderation
        .content_history(&deniz, target)
        .await
        .unwrap();

    assert_eq!(history.len(), 2);
    assert!(history[0].decision.is_none(), "the open item comes first");
    assert_eq!(history[0].closed_at, None);
    assert_eq!(history[0].item.report_reasons, [ReportReason::Harassment]);
    assert_eq!(history[1].item.id, dismissed);
    assert!(history[1].closed_at.is_some());
    assert_eq!(
        history[1].decision.as_ref().unwrap().action,
        DecisionAction::Dismiss
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn content_without_items_has_an_empty_history(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let target = world.message(&ada, "never reported");

    assert!(
        world
            .moderation
            .content_history(&deniz, target)
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_staff_read_the_histories(db: PgPool) {
    // D7, FR-15.10.
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let target = world.message(&ada, "anything");

    assert!(matches!(
        world.moderation.user_history(&ada, ada.id, None).await,
        Err(AppError::Forbidden)
    ));
    assert!(matches!(
        world.moderation.content_history(&ada, target).await,
        Err(AppError::Forbidden)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reporter_sees_reviewed_but_not_the_decision(db: PgPool) {
    // D7, FR-15.8: open or reviewed, with the time; never the action or who decided.
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let removed = world.message(&ada, "buy cheap tickets");
    let open = world.message(&ada, "still waiting");
    decide(&world, &bob, &deniz, removed, remove(ReportReason::Spam)).await;
    world
        .moderation
        .report(&bob, report(open, ReportReason::Harassment))
        .await
        .unwrap();

    let page = world.moderation.my_reports(&bob, None).await.unwrap();

    assert_eq!(page.reports.len(), 2);
    let newest = &page.reports[0];
    assert_eq!(newest.target, open);
    assert_eq!(newest.reason, ReportReason::Harassment);
    assert_eq!(newest.status, ReportStatus::Open);
    let reviewed = &page.reports[1];
    assert_eq!(reviewed.target, removed);
    assert_eq!(reviewed.status, ReportStatus::Reviewed);
    let json = serde_json::to_string(reviewed).unwrap();
    for hidden in ["remove", "deniz", "Ticket spam", "decided"] {
        assert!(!json.contains(hidden), "{hidden} leaked: {json}");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reporter_sees_only_their_own_reports(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let cem = world.user("cem", Role::User).await;
    let target = world.message(&ada, "buy cheap tickets");
    world
        .moderation
        .report(&bob, report(target, ReportReason::Spam))
        .await
        .unwrap();

    assert!(
        world
            .moderation
            .my_reports(&cem, None)
            .await
            .unwrap()
            .reports
            .is_empty()
    );
    assert_eq!(
        world
            .moderation
            .my_reports(&bob, None)
            .await
            .unwrap()
            .reports
            .len(),
        1
    );
}

// BG-STAFF-07: the user on a user's decision history (W-MOD-04). Needs identity's real
// `staff_user_cards` (--identity-providers): red until it lands.

#[sqlx::test(migrations = "../../db/migrations")]
async fn history_page_names_the_user_with_no_decisions(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let staff = world.user("deniz", Role::Moderator).await;
    world.cards.put(ada.id, "Ada Lovelace", "v1");

    let page = world
        .moderation
        .user_history(&staff, ada.id, None)
        .await
        .unwrap();

    assert!(page.decisions.is_empty());
    assert_eq!(page.user.id, ada.id.0);
    assert_eq!(page.user.username, "ada");
    assert_eq!(page.user.display_name.as_deref(), Some("Ada Lovelace"));
    assert_eq!(page.user.role, identity::UserRole::User);
    assert_eq!(
        (
            page.user.removals,
            page.user.suspensions,
            page.user.suspended_now
        ),
        (0, 0, false)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn history_user_counts_all_removals(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let staff = world.user("deniz", Role::Moderator).await;
    for input in [
        remove(ReportReason::Spam),
        dismiss(),
        remove(ReportReason::Other),
    ] {
        let target = world.message(&ada, "buy now");
        decide(&world, &bob, &staff, target, input).await;
    }

    let page = world
        .moderation
        .user_history(&staff, ada.id, None)
        .await
        .unwrap();

    assert_eq!(page.decisions.len(), 3);
    assert_eq!(page.user.removals, 2, "every removal, the dismissal not");
}
