//! Stored links to a newly blocked domain (FR-15.4; linked content design L1–L4): `screen`
//! keeps the hosts of every stored text with a link, and the five-minute scan queues the content
//! that links to a domain blocked later, read again from its owner area.

mod common;

use common::*;
use kernel::{Actor, Role};
use moderation::{
    ContentKind, ContentRef, DecisionAction, DecisionInput, ModerationService, NewBlockedDomain,
    Reason, ReportReason,
};
use sqlx::PgPool;
use uuid::Uuid;

async fn block(moderation: &ModerationService, staff: &Actor, domain: &str) {
    moderation
        .block_domain(
            staff,
            NewBlockedDomain {
                domain: domain.into(),
            },
        )
        .await
        .unwrap();
}

/// The open items about `target`.
async fn items_about(w: &World, staff: &Actor, target: ContentRef) -> Vec<moderation::QueueItem> {
    w.moderation
        .queue(staff, Default::default())
        .await
        .unwrap()
        .items
        .into_iter()
        .filter(|item| item.target == target)
        .collect()
}

async fn index_rows(w: &World) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM moderation.linked_content")
        .fetch_one(&w.db)
        .await
        .unwrap()
}

/// `content` in the fake source, screened as the owner area does before storing it.
async fn stored(w: &World, kind: ContentKind, author: &Actor, text: &str) -> ContentRef {
    let target = w.content(kind, author, text);
    w.moderation.screen(author.id, target, text).await.unwrap();
    target
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_stored_link_is_queued_once_its_domain_is_blocked(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let review = stored(
        &w,
        ContentKind::Review,
        &ada,
        "Loved it. Stream it free: https://spam.example/watch",
    )
    .await;
    assert!(items_about(&w, &deniz, review).await.is_empty());

    block(&w.moderation, &deniz, "spam.example").await;
    let listed = w.moderation.blocked_domains(&deniz).await.unwrap().entries;
    assert!(listed[0].scanning, "the scan has not run yet");

    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 1);

    let items = items_about(&w, &deniz, review).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].filter_reasons, vec![Reason::BlockedDomain]);
    assert_eq!(items[0].author_id, Some(ada.id.0));
    assert_eq!(
        items[0].text,
        "Loved it. Stream it free: https://spam.example/watch"
    );
    let listed = w.moderation.blocked_domains(&deniz).await.unwrap().entries;
    assert!(!listed[0].scanning);
    assert_eq!(listed[0].scan_queued, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_subdomain_is_found_and_other_domains_are_not(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let sub = stored(
        &w,
        ContentKind::Message,
        &ada,
        "https://promo.spam.example/a",
    )
    .await;
    let other = stored(&w, ContentKind::Message, &ada, "https://notspam.example/a").await;
    let lookalike = stored(&w, ContentKind::Message, &ada, "https://spam.example.org/a").await;

    block(&w.moderation, &deniz, "spam.example").await;
    w.moderation.scan_linked_content().await.unwrap();

    assert_eq!(items_about(&w, &deniz, sub).await.len(), 1);
    assert!(items_about(&w, &deniz, other).await.is_empty());
    assert!(items_about(&w, &deniz, lookalike).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_text_without_links_is_not_indexed(db: PgPool) {
    let w = World::new(db);
    let ada = w.user("ada", Role::User).await;

    stored(
        &w,
        ContentKind::Message,
        &ada,
        "See you at nine, spam.example is a word here",
    )
    .await;

    assert_eq!(index_rows(&w).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleted_content_is_not_queued_and_leaves_the_index(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    // Screened, then never stored or deleted since: the owner area answers NotFound.
    let gone = ContentRef {
        kind: ContentKind::Message,
        id: Uuid::now_v7(),
    };
    w.moderation
        .screen(ada.id, gone, "https://spam.example/x")
        .await
        .unwrap();
    assert_eq!(index_rows(&w).await, 1);

    block(&w.moderation, &deniz, "spam.example").await;
    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 0);

    assert!(items_about(&w, &deniz, gone).await.is_empty());
    assert_eq!(
        index_rows(&w).await,
        0,
        "nothing is kept about deleted content"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_text_edited_without_the_link_is_not_queued(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let review = stored(&w, ContentKind::Review, &ada, "https://spam.example/x").await;
    // The owner area changed the text since; the index still has the old host.
    w.source.put(review.id, ada.id, "No link any more.");

    block(&w.moderation, &deniz, "spam.example").await;
    w.moderation.scan_linked_content().await.unwrap();

    assert!(items_about(&w, &deniz, review).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_second_run_does_not_queue_the_same_content_again(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let review = stored(&w, ContentKind::Review, &ada, "https://spam.example/x").await;
    block(&w.moderation, &deniz, "spam.example").await;

    w.moderation.scan_linked_content().await.unwrap();
    // A run that sees the domain still to scan, as if the first had stopped before marking it.
    sqlx::query("UPDATE moderation.blocked_domains SET scanned_at = NULL")
        .execute(&w.db)
        .await
        .unwrap();
    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 0);

    let items = items_about(&w, &deniz, review).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].flag_count, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn blocking_a_domain_again_scans_again(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let review = stored(&w, ContentKind::Review, &ada, "https://spam.example/x").await;
    block(&w.moderation, &deniz, "spam.example").await;
    w.moderation.scan_linked_content().await.unwrap();

    w.moderation
        .unblock_domain(&deniz, "spam.example")
        .await
        .unwrap();
    block(&w.moderation, &deniz, "spam.example").await;
    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 1);

    assert_eq!(items_about(&w, &deniz, review).await[0].flag_count, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removed_content_is_not_queued_again(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let review = stored(&w, ContentKind::Review, &ada, "https://spam.example/x").await;
    block(&w.moderation, &deniz, "spam.example").await;
    w.moderation.scan_linked_content().await.unwrap();
    let item = items_about(&w, &deniz, review).await[0].id;
    w.moderation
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
        .unwrap();

    w.moderation
        .unblock_domain(&deniz, "spam.example")
        .await
        .unwrap();
    block(&w.moderation, &deniz, "spam.example").await;
    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 0);

    assert!(items_about(&w, &deniz, review).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_domain_with_nothing_linking_to_it_finishes_at_once(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    block(&w.moderation, &deniz, "quiet.example").await;

    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 0);

    let listed = w.moderation.blocked_domains(&deniz).await.unwrap().entries;
    assert!(!listed[0].scanning);
    assert_eq!(listed[0].scan_queued, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_domain_with_more_matches_than_one_run_takes_goes_on_in_the_next_run(db: PgPool) {
    // #235 review: the per-domain bound (200 in production) leaves the domain scanning, and
    // the next run takes the rest.
    let mut w = World::new(db);
    w.moderation = w.moderation.clone().with_scan_limits(10, 2);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let mut targets = Vec::new();
    for n in 0..3 {
        targets.push(
            stored(
                &w,
                ContentKind::Message,
                &ada,
                &format!("https://spam.example/{n}"),
            )
            .await,
        );
    }
    block(&w.moderation, &deniz, "spam.example").await;

    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 2);
    let listed = w.moderation.blocked_domains(&deniz).await.unwrap().entries;
    assert!(listed[0].scanning, "one content is left for the next run");

    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 1);
    let listed = w.moderation.blocked_domains(&deniz).await.unwrap().entries;
    assert!(!listed[0].scanning);
    assert_eq!(listed[0].scan_queued, 3);
    for target in targets {
        assert_eq!(items_about(&w, &deniz, target).await.len(), 1);
    }
}

/// SR-02 (#255): blocking a domain must not copy private messages into the staff queue. A
/// message in a private conversation found by the scan (its link indexed before this rule) is
/// left alone and leaves the index; staff get its text only from a member's report.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_scan_leaves_a_private_conversation_alone(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let text = "meet here https://maps.example/x";
    let private = w.content(ContentKind::Message, &ada, text);
    sqlx::query(
        "INSERT INTO moderation.linked_content (target_kind, target_id, author_id, hosts)
         VALUES ('message', $1, $2, ARRAY['maps.example'])",
    )
    .bind(private.id)
    .bind(ada.id.0)
    .execute(&w.db)
    .await
    .unwrap();
    w.source.set_private(private.id);
    let public = stored(&w, ContentKind::Message, &ada, text).await;

    block(&w.moderation, &deniz, "maps.example").await;
    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 1);

    assert!(items_about(&w, &deniz, private).await.is_empty());
    assert_eq!(items_about(&w, &deniz, public).await.len(), 1);
}

/// SR-02: a private conversation's text is screened (a blocked word refuses it) but a flag
/// stores nothing and its links are not indexed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_text_is_refused_when_blocked_but_never_queued_or_indexed(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    w.moderation.set_filter(moderation::Filter::new(
        [
            ("supheli", moderation::WordAction::Flag),
            ("yasakli", moderation::WordAction::Block),
        ],
        ["spam.example"],
    ));
    let flagged = w.content(ContentKind::Message, &ada, "supheli https://maps.example");
    w.moderation
        .screen_private(ada.id, flagged, "supheli https://maps.example")
        .await
        .unwrap();
    assert!(items_about(&w, &deniz, flagged).await.is_empty());
    assert_eq!(index_rows(&w).await, 0);

    for refused in [
        "yasakli",
        "see https://spam.example",
        "see http://maps.example",
    ] {
        let target = w.content(ContentKind::Message, &ada, refused);
        let result = w.moderation.screen_private(ada.id, target, refused).await;
        assert!(
            matches!(result, Err(kernel::AppError::Validation(_))),
            "{refused}: {result:?}"
        );
    }
}

/// #425 review: a restore puts the content's links back into the index, so a domain blocked
/// after the restore finds it again.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_restored_content_is_found_by_a_later_scan(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ilker = w.user("ilker", Role::Admin).await;
    let ada = w.user("ada", Role::User).await;
    let bob = w.user("bob", Role::User).await;
    let review = stored(&w, ContentKind::Review, &ada, "see https://later.example/x").await;
    w.moderation
        .report(&bob, report(review, ReportReason::Spam))
        .await
        .unwrap();
    let item = items_about(&w, &deniz, review).await[0].id;
    let removal = w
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
        .unwrap();
    assert_eq!(index_rows(&w).await, 0, "the removal forgets the links");

    w.moderation.restore(&ilker, removal.id).await.unwrap();

    assert_eq!(index_rows(&w).await, 1);
    block(&w.moderation, &deniz, "later.example").await;
    assert_eq!(w.moderation.scan_linked_content().await.unwrap(), 1);
}
