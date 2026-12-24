//! The moderator queue: reports and filter flags stored and grouped by target (FR-02.8, FR-15.5).
//! See `docs/superpowers/specs/2026-11-19-moderation-queue-design.md`.

mod common;

use common::*;
use kernel::{AppError, Role, RoomId};
use moderation::{
    ContentContext, ContentKind, ContentRef, ContextItem, ContextMessage, ContextReview,
    ContextRoom, ContextRoomKind, ContextRoomView, ContextScreening, DecisionAction, DecisionInput,
    Filter, ItemContext, QUEUE_PAGE, QueueQuery, QueueSource, REPORTS_PER_HOUR, Reason,
    ReportReason, ReviewContext, ScreeningContext, SpoilerMark, WordAction,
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

// BG-STAFF-05: what surrounds the content in the item panel (W-MOD-01 `.item-open`, `.1600-review`)

/// `domain::PANEL_AROUND`: the messages before and after the reported one.
const PANEL_AROUND: u8 = 3;

/// A Moderator, Ada and Bob, and Ada's `target` reported by Bob; returns the open item's id.
async fn reported(world: &World, target: ContentRef) -> Uuid {
    let bob = world.user("bob", Role::User).await;
    world
        .moderation
        .report(&bob, report(target, ReportReason::Spam))
        .await
        .unwrap();
    let staff = world.user("deniz", Role::Moderator).await;
    world.moderation.queue(&staff, all()).await.unwrap().items[0].id
}

fn at(minute: i64) -> OffsetDateTime {
    // 2026-12-16 20:00 UTC.
    OffsetDateTime::from_unix_timestamp(1_797_451_200).unwrap() + time::Duration::minutes(minute)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn context_maps_the_fake_sources_window(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let cem = world.user("cem", Role::User).await;
    let target = world.message(&ada, "buy now");
    let item = reported(&world, target).await;
    let staff = world.user("staff", Role::Moderator).await;
    let room = Uuid::now_v7();
    let (before, card, deleted) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let gone = kernel::UserId(Uuid::now_v7());
    let message = |id, author: Option<kernel::UserId>, minute, text: Option<&str>| ContextItem {
        id,
        author,
        created_at: at(minute),
        text: text.map(str::to_owned),
        deleted: false,
        removed: false,
        target: false,
    };
    world.source.set_context(
        target.id,
        ContentContext {
            room: Some(ContextRoom {
                id: room,
                kind: ContextRoomKind::Private,
                name: Some("Friday Club".into()),
            }),
            around: vec![
                message(before, Some(cem.id), 0, Some("anyone?")),
                ContextItem {
                    target: true,
                    ..message(target.id, Some(ada.id), 1, Some("buy now"))
                },
                message(card, None, 2, None),
                ContextItem {
                    deleted: true,
                    ..message(deleted, Some(gone), 3, None)
                },
            ],
            review: None,
            screening: None,
        },
    );

    let detail = world.moderation.queue_item(&staff, item).await.unwrap();

    let shown =
        |id, author: Option<&kernel::Actor>, name: Option<&str>, minute, text: Option<&str>| {
            ContextMessage {
                id,
                author_id: author.map(|a| a.id.0),
                author_name: name.map(str::to_owned),
                sent_at: at(minute),
                text: text.map(str::to_owned),
                deleted: false,
                removed: false,
                target: false,
            }
        };
    assert_eq!(
        detail.context,
        Some(ItemContext {
            room: Some(ContextRoomView {
                id: room,
                kind: ContextRoomKind::Private,
                name: Some("Friday Club".into()),
            }),
            around: vec![
                shown(before, Some(&cem), Some("cem"), 0, Some("anyone?")),
                ContextMessage {
                    target: true,
                    ..shown(target.id, Some(&ada), Some("ada"), 1, Some("buy now"))
                },
                shown(card, None, None, 2, None),
                ContextMessage {
                    author_id: Some(gone.0),
                    deleted: true,
                    ..shown(deleted, None, None, 3, None)
                },
            ],
            review: None,
            screening: None,
        })
    );
    assert!(
        world
            .source
            .context_calls()
            .contains(&(target.id, PANEL_AROUND))
    );
}

/// #468: a reported Movie Night or Film Event shows its room and when it takes place, with the
/// number of people taking part (W-MOD-01 `CTX_NIGHT`).
#[sqlx::test(migrations = "../../db/migrations")]
async fn context_maps_a_nights_room_time_and_people(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let target = world.content(ContentKind::MovieNight, &ada, "Sunday double feature?");
    let item = reported(&world, target).await;
    let staff = world.user("staff", Role::Moderator).await;
    let room = Uuid::now_v7();
    world.source.set_context(
        target.id,
        ContentContext {
            room: Some(ContextRoom {
                id: room,
                kind: ContextRoomKind::Public,
                name: Some("Slow Cinema Club".into()),
            }),
            around: vec![],
            review: None,
            screening: Some(ContextScreening {
                starts_at: at(90),
                people: 7,
            }),
        },
    );

    let detail = world.moderation.queue_item(&staff, item).await.unwrap();

    let context = detail.context.unwrap();
    assert_eq!(
        context.room.map(|room| room.name),
        Some(Some("Slow Cinema Club".into()))
    );
    assert_eq!(
        context.screening,
        Some(ScreeningContext {
            starts_at: at(90),
            participants: 7,
        })
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn context_maps_a_review_with_half_star_rating(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let target = world.content(ContentKind::Review, &ada, "loved it");
    let item = reported(&world, target).await;
    let staff = world.user("staff", Role::Moderator).await;
    let entry = Uuid::now_v7();
    world.source.set_context(
        target.id,
        ContentContext {
            room: None,
            around: vec![],
            review: Some(ContextReview {
                entry,
                film: kernel::FilmId(603),
                film_title: "The Matrix".into(),
                film_year: Some(1999),
                half_stars: Some(7),
                spoiler: true,
                watched_on: time::Date::from_calendar_date(2026, time::Month::December, 1).unwrap(),
            }),
            screening: None,
        },
    );

    let detail = world.moderation.queue_item(&staff, item).await.unwrap();

    assert_eq!(
        detail.context,
        Some(ItemContext {
            room: None,
            around: vec![],
            review: Some(ReviewContext {
                diary_entry_id: entry,
                film_id: 603,
                film_title: "The Matrix".into(),
                release_year: Some(1999),
                rating: Some(3.5),
                spoiler: true,
                watched_on: "2026-12-01".into(),
            }),
            screening: None,
        })
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn closed_item_skips_the_context_call(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let target = world.message(&ada, "buy now");
    let item = reported(&world, target).await;
    let staff = world.user("staff", Role::Moderator).await;
    world.source.set_context(
        target.id,
        ContentContext {
            room: Some(ContextRoom {
                id: Uuid::now_v7(),
                kind: ContextRoomKind::Public,
                name: Some("Cinephiles".into()),
            }),
            around: vec![],
            review: None,
            screening: None,
        },
    );
    let open = world.moderation.queue_item(&staff, item).await.unwrap();
    assert!(open.context.is_some(), "positive control: open");

    world
        .moderation
        .decide(
            &staff,
            item,
            DecisionInput {
                action: DecisionAction::Dismiss,
                reason: None,
                details: None,
                suspend_days: None,
            },
        )
        .await
        .unwrap();
    let calls = world.source.context_calls().len();
    let closed = world.moderation.queue_item(&staff, item).await.unwrap();

    assert_eq!(closed.context, None);
    assert!(
        !world.source.context_calls()[calls..]
            .iter()
            .any(|&(_, around)| around == PANEL_AROUND),
        "no panel context for a closed item"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_source_without_context_gives_none(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let target = world.message(&ada, "buy now");
    let item = reported(&world, target).await;
    let staff = world.user("staff", Role::Moderator).await;

    let detail = world.moderation.queue_item(&staff, item).await.unwrap();

    assert_eq!(detail.context, None, "the panel keeps the stored text");
    assert_eq!(detail.item.text, "buy now");
}

// BG-STAFF-06: links on queue rows (W-MOD-01 rows)

#[sqlx::test(migrations = "../../db/migrations")]
async fn queue_rows_take_room_and_diary_entry_from_the_fake_source(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let staff = world.user("staff", Role::Moderator).await;
    let message = world.message(&ada, "buy now");
    let gone = world.message(&ada, "deleted since");
    let review = world.content(ContentKind::Review, &ada, "loved it");
    let list = world.content(ContentKind::List, &ada, "best of");
    for target in [message, gone, review, list] {
        world
            .moderation
            .report(&bob, report(target, ReportReason::Spam))
            .await
            .unwrap();
    }
    let room = ContextRoom {
        id: Uuid::now_v7(),
        kind: ContextRoomKind::Public,
        name: Some("Cinephiles".into()),
    };
    world.source.set_context(
        message.id,
        ContentContext {
            room: Some(room.clone()),
            around: vec![],
            review: None,
            screening: None,
        },
    );
    let entry = Uuid::now_v7();
    world.source.set_context(
        review.id,
        ContentContext {
            room: None,
            around: vec![],
            review: Some(ContextReview {
                entry,
                film: kernel::FilmId(603),
                film_title: "The Matrix".into(),
                film_year: Some(1999),
                half_stars: None,
                spoiler: false,
                watched_on: time::Date::from_calendar_date(2026, time::Month::December, 1).unwrap(),
            }),
            screening: None,
        },
    );

    let page = world.moderation.queue(&staff, all()).await.unwrap();

    let room_view = ContextRoomView {
        id: room.id,
        kind: ContextRoomKind::Public,
        name: Some("Cinephiles".into()),
    };
    let links: Vec<_> = page
        .items
        .iter()
        .map(|item| {
            (
                item.target,
                item.author_username.clone(),
                item.room.clone(),
                item.diary_entry_id,
            )
        })
        .collect();
    let ada_name = Some("ada".to_owned());
    assert_eq!(
        links,
        vec![
            (message, ada_name.clone(), Some(room_view.clone()), None),
            (gone, ada_name.clone(), None, None),
            (review, ada_name.clone(), None, Some(entry)),
            (list, ada_name, None, None),
        ]
    );
    let mut calls = world.source.context_calls();
    calls.sort();
    let mut asked = vec![(message.id, 0), (gone.id, 0), (review.id, 0)];
    asked.sort();
    assert_eq!(calls, asked, "rows ask once, with no messages around");

    let detail = world
        .moderation
        .queue_item(&staff, page.items[0].id)
        .await
        .unwrap();
    assert_eq!(detail.item.room, Some(room_view));
    let history = world
        .moderation
        .content_history(&staff, review)
        .await
        .unwrap();
    assert_eq!(history[0].item.diary_entry_id, Some(entry));
}

// BG-STAFF-04: the author card on the queue item (W-MOD-01 panel, `.author-is-a-moderator`).
// Needs identity's real `staff_user_cards` (--identity-providers): red until it lands.

fn removal() -> DecisionInput {
    DecisionInput {
        action: DecisionAction::Remove,
        reason: Some(ReportReason::Spam),
        details: None,
        suspend_days: None,
    }
}

/// `author`'s new message reported by a new reporter; returns the open item's id.
async fn reported_item(world: &World, staff: &kernel::Actor, author: &kernel::Actor) -> Uuid {
    let target = world.message(author, "buy now");
    let reporter = world
        .user(
            &format!("r{}", &Uuid::now_v7().simple().to_string()[24..]),
            Role::User,
        )
        .await;
    world
        .moderation
        .report(&reporter, report(target, ReportReason::Spam))
        .await
        .unwrap();
    let page = world.moderation.queue(staff, all()).await.unwrap();
    page.items
        .into_iter()
        .find(|item| item.target == target)
        .unwrap()
        .id
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn item_detail_has_author_card(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let staff = world.user("deniz", Role::Moderator).await;
    world.cards.put(ada.id, "Ada Lovelace", "v1");
    let item = reported_item(&world, &staff, &ada).await;

    let author = world
        .moderation
        .queue_item(&staff, item)
        .await
        .unwrap()
        .author
        .expect("the author's card");

    assert_eq!(author.id, ada.id.0);
    assert_eq!(author.username, "ada");
    assert_eq!(author.display_name.as_deref(), Some("Ada Lovelace"));
    assert_eq!(author.photo_version.as_deref(), Some("v1"));
    assert_eq!(author.role, identity::UserRole::User);
    let age = OffsetDateTime::now_utc() - author.joined_at;
    assert!(age < time::Duration::minutes(5), "joined just now: {age}");
    assert_eq!(
        (author.removals, author.suspensions, author.suspended_now),
        (0, 0, false)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removals_leave_out_the_item_itself(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let staff = world.user("deniz", Role::Moderator).await;
    let earlier = reported_item(&world, &staff, &ada).await;
    world
        .moderation
        .decide(
            &staff,
            earlier,
            DecisionInput {
                suspend_days: Some(1),
                ..removal()
            },
        )
        .await
        .unwrap();
    let item = reported_item(&world, &staff, &ada).await;

    let card = |detail: moderation::QueueItemDetail| detail.author.expect("the author's card");
    let open = card(world.moderation.queue_item(&staff, item).await.unwrap());
    assert_eq!(
        (open.removals, open.suspensions, open.suspended_now),
        (1, 1, true),
        "one earlier removal and its suspension"
    );

    world
        .moderation
        .decide(&staff, item, removal())
        .await
        .unwrap();
    let removed = card(world.moderation.queue_item(&staff, item).await.unwrap());
    assert_eq!(removed.removals, 1, "the item's own removal is not counted");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn author_card_null_after_account_deletion(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let staff = world.user("deniz", Role::Moderator).await;
    let item = reported_item(&world, &staff, &ada).await;
    let before = world.moderation.queue_item(&staff, item).await.unwrap();
    assert!(
        before.author.is_some(),
        "positive control: the card is there"
    );

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(ada.id.0)
        .execute(&world.db)
        .await
        .unwrap();

    let after = world.moderation.queue_item(&staff, item).await.unwrap();
    assert_eq!(after.author, None);
    assert_eq!(after.item.author_name, "ada");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn moderator_author_shows_role_moderator(db: PgPool) {
    let world = World::new(db);
    let mia = world.user("mia", Role::Moderator).await;
    let staff = world.user("deniz", Role::Moderator).await;
    let item = reported_item(&world, &staff, &mia).await;

    let author = world
        .moderation
        .queue_item(&staff, item)
        .await
        .unwrap()
        .author;

    assert_eq!(
        author.map(|card| card.role),
        Some(identity::UserRole::Moderator)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_authors_card_has_no_display_name(db: PgPool) {
    // Decision 7: no staff bypass; the profile card follows what this viewer may see.
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    let ece = world.user("ece", Role::Moderator).await;
    world.cards.put(ada.id, "Ada Lovelace", "v1");
    world.cards.hide(ada.id, deniz.id);
    let item = reported_item(&world, &deniz, &ada).await;

    let hidden = world
        .moderation
        .queue_item(&deniz, item)
        .await
        .unwrap()
        .author;
    let shown = world
        .moderation
        .queue_item(&ece, item)
        .await
        .unwrap()
        .author;

    let hidden = hidden.expect("the card itself stays");
    assert_eq!(hidden.username, "ada");
    assert_eq!((hidden.display_name, hidden.photo_version), (None, None));
    let shown = shown.expect("positive control");
    assert_eq!(shown.display_name.as_deref(), Some("Ada Lovelace"));
}

/// #423 review: an open item's copy and author change together, so a room whose owner changes
/// while its item is open shows the new owner's text under the new owner's name (and SEC-MOD-04
/// compares with them). Events cannot flip: only their creator changes their texts (SR-24).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_later_signal_moves_the_text_and_its_author_together(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let cem = world.user("cem", Role::User).await;
    let deniz = world.user("deniz", Role::Moderator).await;
    flag_word(&world, "rubbish");
    // Ada owns the room and Cem reports it.
    let target = world.content(ContentKind::Room, &ada, "Film club");
    world
        .moderation
        .report(&cem, report(target, ReportReason::Spam))
        .await
        .unwrap();

    // Ada leaves; Bob owns the room now and writes a flagged description.
    world.source.put(target.id, bob.id, "rubbish club");
    world
        .moderation
        .screen(bob.id, target, "rubbish club")
        .await
        .unwrap();

    let items = world.moderation.queue(&deniz, all()).await.unwrap().items;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].author_id, Some(bob.id.0));
    assert_eq!(items[0].author_name, "bob");
    assert_eq!(items[0].text, "rubbish club");
}

/// SR-18 (#271): a staff member never sees an item about their own content (D9 extended from
/// "does not decide" to "does not see"): not in the queue or its count, not the detail with its
/// reporters, open or closed, and not in the histories. The other staff see all of it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn staff_never_see_items_about_their_own_content(db: PgPool) {
    let world = World::new(db);
    let deniz = world.user("deniz", Role::Moderator).await;
    let mia = world.user("mia", Role::Moderator).await;
    let bob = world.user("bob", Role::User).await;
    let target = world.message(&deniz, "my own words");
    world
        .moderation
        .report(&bob, report(target, ReportReason::Harassment))
        .await
        .unwrap();

    let own = world.moderation.queue(&deniz, all()).await.unwrap();
    assert!(own.items.is_empty(), "{:?}", own.items);
    assert_eq!(own.total, 0);
    let others = world.moderation.queue(&mia, all()).await.unwrap();
    assert_eq!(others.total, 1);
    let item = others.items[0].id;

    let hidden = |deniz_sees: &'static str| {
        move |result: Result<(), AppError>| {
            assert!(
                matches!(result, Err(AppError::NotFound)),
                "{deniz_sees}: {result:?}"
            );
        }
    };
    for closed in [false, true] {
        if closed {
            world
                .moderation
                .decide(
                    &mia,
                    item,
                    DecisionInput {
                        action: DecisionAction::Dismiss,
                        reason: None,
                        details: None,
                        suspend_days: None,
                    },
                )
                .await
                .unwrap();
        }
        hidden("the item")(world.moderation.queue_item(&deniz, item).await.map(|_| ()));
        hidden("the content's history")(
            world
                .moderation
                .content_history(&deniz, target)
                .await
                .map(|_| ()),
        );
        hidden("their own history")(
            world
                .moderation
                .user_history(&deniz, deniz.id, None)
                .await
                .map(|_| ()),
        );
        let detail = world.moderation.queue_item(&mia, item).await.unwrap();
        assert_eq!(detail.reports.len(), 1, "closed: {closed}");
        assert_eq!(
            world
                .moderation
                .content_history(&mia, target)
                .await
                .unwrap()
                .len(),
            1
        );
        world
            .moderation
            .user_history(&mia, deniz.id, None)
            .await
            .unwrap();
    }
}
