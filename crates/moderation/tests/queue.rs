//! The moderator queue: reports and filter flags stored and grouped by target (FR-02.8, FR-15.5).
//! See `docs/superpowers/specs/2026-11-19-moderation-queue-design.md`.

mod common;

use common::*;
use kernel::{AppError, Role};
use moderation::{
    ContentKind, Filter, QUEUE_PAGE, QueueQuery, REPORTS_PER_HOUR, Reason, ReportReason, WordAction,
};
use sqlx::PgPool;
use uuid::Uuid;

fn all() -> QueueQuery {
    QueueQuery::default()
}

fn flag_word(world: &World, word: &str) {
    world
        .moderation
        .set_filter(Filter::new([(word, WordAction::Flag)], Vec::<&str>::new()));
}

// Grouping (FR-15.5)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_flag_and_two_reports_on_one_target_form_one_item(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let cem = world.user("cem", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    flag_word(&world, "rubbish");

    let target = world.message(&ada, "what rubbish");
    world
        .moderation
        .screen(ada.id, target, "what rubbish")
        .await
        .unwrap();
    world
        .moderation
        .report(&bob, report(target, ReportReason::Harassment))
        .await
        .unwrap();
    world
        .moderation
        .report(&cem, report(target, ReportReason::Spam))
        .await
        .unwrap();

    let page = world.moderation.queue(&deniz, all()).await.unwrap();
    assert_eq!(page.items.len(), 1);
    let item = &page.items[0];
    assert_eq!(item.target, target);
    assert_eq!(item.author_id, Some(ada.id.0));
    assert_eq!(item.author_name, "ada");
    assert_eq!(item.text, "what rubbish");
    assert_eq!(item.report_count, 2);
    assert_eq!(item.flag_count, 1);
    assert_eq!(
        item.report_reasons,
        [ReportReason::Harassment, ReportReason::Spam]
    );
    assert_eq!(item.filter_reasons, [Reason::FlaggedWord]);
    assert_eq!(page.next, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_reporter_twice_counts_once(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let target = world.message(&ada, "buy now");

    for reason in [ReportReason::Spam, ReportReason::Other] {
        world
            .moderation
            .report(&bob, report(target, reason))
            .await
            .unwrap();
    }

    let item = &world.moderation.queue(&deniz, all()).await.unwrap().items[0];
    assert_eq!(item.report_count, 1);
    assert_eq!(item.report_reasons, [ReportReason::Spam]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_edit_does_not_replace_what_an_earlier_report_saw(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let cem = world.user("cem", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;

    let target = world.message(&ada, "nasty words");
    world
        .moderation
        .report(&bob, report(target, ReportReason::Harassment))
        .await
        .unwrap();
    world.source.put(target.id, ada.id, "nothing to see here");
    world
        .moderation
        .report(&cem, report(target, ReportReason::Harassment))
        .await
        .unwrap();

    let item_id = world.moderation.queue(&deniz, all()).await.unwrap().items[0].id;
    let detail = world.moderation.queue_item(&deniz, item_id).await.unwrap();
    assert_eq!(detail.item.text, "nothing to see here");
    let seen: Vec<_> = detail.reports.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(seen, ["nasty words", "nothing to see here"]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_detail_shows_reporters_comments_and_flags(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let admin = world.user("burak", Role::Admin).await;
    flag_word(&world, "rubbish");

    let target = world.content(ContentKind::Review, &ada, "rubbish film");
    world
        .moderation
        .screen(ada.id, target, "rubbish film")
        .await
        .unwrap();
    let mut with_comment = report(target, ReportReason::Spoiler);
    with_comment.comment = Some("ruins the ending".into());
    world.moderation.report(&bob, with_comment).await.unwrap();

    let item_id = world.moderation.queue(&admin, all()).await.unwrap().items[0].id;
    let detail = world.moderation.queue_item(&admin, item_id).await.unwrap();
    assert_eq!(detail.reports.len(), 1);
    let entry = &detail.reports[0];
    assert_eq!(entry.reporter_id, Some(bob.id.0));
    assert_eq!(entry.reporter_name, "bob");
    assert_eq!(entry.reason, ReportReason::Spoiler);
    assert_eq!(entry.comment.as_deref(), Some("ruins the ending"));
    assert_eq!(detail.flags.len(), 1);
    assert_eq!(detail.flags[0].reasons, [Reason::FlaggedWord]);
    assert_eq!(detail.flags[0].text, "rubbish film");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_clean_or_blocked_text_adds_nothing(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    world.moderation.set_filter(Filter::new(
        [("rubbish", WordAction::Block)],
        Vec::<&str>::new(),
    ));

    let target = world.message(&ada, "fine");
    world
        .moderation
        .screen(ada.id, target, "fine")
        .await
        .unwrap();
    let blocked = world.moderation.screen(ada.id, target, "rubbish").await;
    assert!(
        matches!(blocked, Err(AppError::Validation(_))),
        "{blocked:?}"
    );

    assert!(
        world
            .moderation
            .queue(&deniz, all())
            .await
            .unwrap()
            .items
            .is_empty()
    );
}

// Order, filter and pages

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_oldest_item_comes_first_and_the_kind_filter_works(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;

    let first = world.message(&ada, "one");
    let review = world.content(ContentKind::Review, &ada, "two");
    let last = world.message(&ada, "three");
    for target in [first, review, last] {
        world
            .moderation
            .report(&bob, report(target, ReportReason::Spam))
            .await
            .unwrap();
    }
    // A new report on the oldest item does not move it.
    let cem = world.user("cem", Role::User).await;
    world
        .moderation
        .report(&cem, report(first, ReportReason::Spam))
        .await
        .unwrap();

    let targets = |page: moderation::QueuePage| -> Vec<_> {
        page.items.into_iter().map(|item| item.target).collect()
    };
    assert_eq!(
        targets(world.moderation.queue(&deniz, all()).await.unwrap()),
        [first, review, last]
    );
    let messages = QueueQuery {
        kind: Some(ContentKind::Message),
        ..all()
    };
    assert_eq!(
        targets(world.moderation.queue(&deniz, messages).await.unwrap()),
        [first, last]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_queue_comes_in_pages(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    flag_word(&world, "rubbish");
    for _ in 0..=QUEUE_PAGE {
        let target = world.message(&ada, "rubbish");
        world
            .moderation
            .screen(ada.id, target, "rubbish")
            .await
            .unwrap();
    }

    let first = world.moderation.queue(&deniz, all()).await.unwrap();
    assert_eq!(first.items.len(), QUEUE_PAGE);
    let after = first.next.expect("a second page");
    assert_eq!(after, first.items.last().unwrap().id);

    let second = world
        .moderation
        .queue(
            &deniz,
            QueueQuery {
                after: Some(after),
                ..all()
            },
        )
        .await
        .unwrap();
    assert_eq!(second.items.len(), 1);
    assert_eq!(second.next, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_report_after_a_decision_opens_a_new_item(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let cem = world.user("cem", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let target = world.message(&ada, "hmm");
    world
        .moderation
        .report(&bob, report(target, ReportReason::Spam))
        .await
        .unwrap();
    // Decisions come with the next part; close the item directly.
    sqlx::query("UPDATE moderation.queue_items SET closed_at = now()")
        .execute(&world.db)
        .await
        .unwrap();

    world
        .moderation
        .report(&cem, report(target, ReportReason::Spam))
        .await
        .unwrap();

    let items = world.moderation.queue(&deniz, all()).await.unwrap().items;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].report_count, 1);
}

// Rate limit (SEC-MOD-01)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reporter_is_limited_per_hour(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    for _ in 0..REPORTS_PER_HOUR {
        let target = world.message(&ada, "spam");
        world
            .moderation
            .report(&bob, report(target, ReportReason::Spam))
            .await
            .unwrap();
    }

    let target = world.message(&ada, "spam");
    let result = world
        .moderation
        .report(&bob, report(target, ReportReason::Spam))
        .await;
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "{result:?}"
    );

    // Other reporters are not affected.
    let cem = world.user("cem", Role::User).await;
    world
        .moderation
        .report(&cem, report(target, ReportReason::Spam))
        .await
        .unwrap();
}

// Account deletion (ADR 0020, SEC-ID-04)

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleted_reporters_and_authors_keep_their_names(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let target = world.message(&ada, "evidence");
    world
        .moderation
        .report(&bob, report(target, ReportReason::Harassment))
        .await
        .unwrap();

    sqlx::query("DELETE FROM identity.users WHERE id = ANY($1)")
        .bind(vec![ada.id.0, bob.id.0])
        .execute(&world.db)
        .await
        .unwrap();

    let item = world.moderation.queue(&deniz, all()).await.unwrap().items[0].clone();
    assert_eq!(item.author_id, None);
    assert_eq!(item.author_name, "ada");
    assert_eq!(item.text, "evidence");
    let detail = world.moderation.queue_item(&deniz, item.id).await.unwrap();
    assert_eq!(detail.reports[0].reporter_id, None);
    assert_eq!(detail.reports[0].reporter_name, "bob");
}

// Who may read the queue (FR-15.10, SEC-07)

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_moderators_and_admins_read_the_queue(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let target = world.message(&ada, "x");
    world
        .moderation
        .report(&bob, report(target, ReportReason::Spam))
        .await
        .unwrap();
    let item_id = world
        .moderation
        .queue(&world.user("deniz", Role::Moderator).await, all())
        .await
        .unwrap()
        .items[0]
        .id;

    // The reported user cannot see the report or the reporter.
    for user in [&ada, &bob] {
        let queue = world.moderation.queue(user, all()).await;
        assert!(matches!(queue, Err(AppError::Forbidden)), "{queue:?}");
        let detail = world.moderation.queue_item(user, item_id).await;
        assert!(matches!(detail, Err(AppError::Forbidden)), "{detail:?}");
    }
    let admin = world.user("burak", Role::Admin).await;
    assert_eq!(
        world
            .moderation
            .queue(&admin, all())
            .await
            .unwrap()
            .items
            .len(),
        1
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_item_is_not_found(db: PgPool) {
    let world = World::new(db);
    let deniz = world.user("deniz", Role::Moderator).await;
    let result = world.moderation.queue_item(&deniz, Uuid::now_v7()).await;
    assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
}
