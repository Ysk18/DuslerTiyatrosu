//! The moderator queue: reports and filter flags stored and grouped by target (FR-02.8, FR-15.5).
//! See `docs/superpowers/specs/2026-11-19-moderation-queue-design.md`.

mod common;

use common::*;
use kernel::{AppError, Role, RoomId};
use moderation::{
    ContentKind, ContentRef, Filter, QUEUE_PAGE, QueueQuery, QueueSource, REPORTS_PER_HOUR, Reason,
    ReportReason, SpoilerMark, WordAction,
};
use sqlx::PgPool;
use time::OffsetDateTime;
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

// BG-STAFF-03: source and reason filters, and the total (W-MOD-01)

/// One open item of each signal mix, opened in this order.
struct Signals {
    world: World,
    staff: kernel::Actor,
    /// A message with a spam report.
    reported: ContentRef,
    /// A message with a flagged word.
    flagged: ContentRef,
    /// A review with a harassment report and a flagged word.
    both: ContentRef,
    /// A user item opened by room moderators' spoiler marks.
    marked: ContentRef,
    /// A message with an "other" report and a blocked-domain flag (the linked content scan).
    domain: ContentRef,
}

impl Signals {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db);
        let ada = world.user("ada", Role::User).await;
        let bob = world.user("bob", Role::User).await;
        let staff = world.user("deniz", Role::Moderator).await;
        flag_word(&world, "rubbish");
        let moderation = &world.moderation;

        let reported = world.message(&ada, "buy now");
        moderation
            .report(&bob, report(reported, ReportReason::Spam))
            .await
            .unwrap();
        let flagged = world.message(&ada, "what rubbish");
        moderation
            .screen(ada.id, flagged, "what rubbish")
            .await
            .unwrap();
        let both = world.content(ContentKind::Review, &ada, "rubbish film");
        moderation
            .screen(ada.id, both, "rubbish film")
            .await
            .unwrap();
        moderation
            .report(&bob, report(both, ReportReason::Harassment))
            .await
            .unwrap();
        let marks = vec![SpoilerMark {
            message: Uuid::now_v7(),
            room: RoomId(Uuid::now_v7()),
            room_name: "Friday Club".into(),
            text: "the twist is".into(),
            marked_by: Some(bob.id),
            marked_at: OffsetDateTime::now_utc(),
        }];
        moderation.spoiler_marks(ada.id, marks, true).await.unwrap();
        let marked = ContentRef {
            kind: ContentKind::User,
            id: ada.id.0,
        };
        let domain = world.message(&ada, "see bad.example");
        moderation
            .report(&bob, report(domain, ReportReason::Other))
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO moderation.flags (id, item_id, reasons, text)
             SELECT $1, i.id, '{blocked_domain}', 'see bad.example'
               FROM moderation.queue_items i WHERE i.target_id = $2 AND i.closed_at IS NULL",
        )
        .bind(Uuid::now_v7())
        .bind(domain.id)
        .execute(&world.db)
        .await
        .unwrap();
        Self {
            world,
            staff,
            reported,
            flagged,
            both,
            marked,
            domain,
        }
    }

    /// The targets of the first page for `query`, and its total.
    async fn queue(&self, query: QueueQuery) -> (Vec<ContentRef>, u64) {
        let page = self
            .world
            .moderation
            .queue(&self.staff, query)
            .await
            .unwrap();
        let targets = page.items.into_iter().map(|item| item.target).collect();
        (targets, page.total)
    }
}

fn from(source: QueueSource) -> QueueQuery {
    QueueQuery {
        source: Some(source),
        ..all()
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn source_reports_lists_only_reported_items(db: PgPool) {
    let s = Signals::new(db).await;

    assert_eq!(
        s.queue(from(QueueSource::Reports)).await,
        (vec![s.reported, s.both, s.domain], 3)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn source_filter_lists_only_flagged_items(db: PgPool) {
    let s = Signals::new(db).await;

    assert_eq!(
        s.queue(from(QueueSource::Filter)).await,
        (vec![s.flagged, s.both, s.domain], 3)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn source_spoiler_marks(db: PgPool) {
    let s = Signals::new(db).await;

    assert_eq!(
        s.queue(from(QueueSource::SpoilerMarks)).await,
        (vec![s.marked], 1)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn report_reason_filters(db: PgPool) {
    let s = Signals::new(db).await;
    let reason = |reason| QueueQuery {
        report_reason: Some(reason),
        ..all()
    };

    assert_eq!(
        s.queue(reason(ReportReason::Spam)).await,
        (vec![s.reported], 1)
    );
    assert_eq!(
        s.queue(reason(ReportReason::Harassment)).await,
        (vec![s.both], 1)
    );
    assert_eq!(s.queue(reason(ReportReason::Spoiler)).await, (vec![], 0));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn filter_reason_filters(db: PgPool) {
    let s = Signals::new(db).await;
    let reason = |reason| QueueQuery {
        filter_reason: Some(reason),
        ..all()
    };

    assert_eq!(
        s.queue(reason(Reason::FlaggedWord)).await,
        (vec![s.flagged, s.both], 2)
    );
    assert_eq!(
        s.queue(reason(Reason::BlockedDomain)).await,
        (vec![s.domain], 1)
    );
    assert_eq!(s.queue(reason(Reason::InsecureLink)).await, (vec![], 0));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn filters_combine_with_kind(db: PgPool) {
    let s = Signals::new(db).await;
    let messages = |query: QueueQuery| QueueQuery {
        kind: Some(ContentKind::Message),
        ..query
    };

    assert_eq!(
        s.queue(messages(from(QueueSource::Reports))).await,
        (vec![s.reported, s.domain], 2)
    );
    assert_eq!(
        s.queue(QueueQuery {
            kind: Some(ContentKind::Review),
            ..from(QueueSource::Filter)
        })
        .await,
        (vec![s.both], 1)
    );
    assert_eq!(
        s.queue(messages(QueueQuery {
            report_reason: Some(ReportReason::Harassment),
            ..all()
        }))
        .await,
        (vec![], 0)
    );
    assert_eq!(
        s.queue(QueueQuery {
            source: Some(QueueSource::Filter),
            report_reason: Some(ReportReason::Other),
            ..all()
        })
        .await,
        (vec![s.domain], 1),
        "source and reason together"
    );
    assert_eq!(s.queue(all()).await.1, 5, "positive control: every item");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn total_counts_all_pages_and_ignores_after(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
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
    let reported = world.message(&ada, "buy now");
    world
        .moderation
        .report(&bob, report(reported, ReportReason::Spam))
        .await
        .unwrap();

    let first = world.moderation.queue(&deniz, all()).await.unwrap();
    let second = world
        .moderation
        .queue(
            &deniz,
            QueueQuery {
                after: first.next,
                ..all()
            },
        )
        .await
        .unwrap();
    let flagged = world
        .moderation
        .queue(&deniz, from(QueueSource::Filter))
        .await
        .unwrap();

    let all_items = u64::try_from(QUEUE_PAGE).unwrap() + 2;
    assert_eq!(first.items.len(), QUEUE_PAGE);
    assert_eq!(first.total, all_items);
    assert_eq!(second.items.len(), 2);
    assert_eq!(second.total, all_items, "`after` does not change the total");
    assert_eq!(flagged.total, all_items - 1);
}
