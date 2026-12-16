//! Spoiler marks from chat in the queue (FR-15.12, contract K6): `spoiler_marks` and
//! `spoiler_marks_closed_at`. Chat counts; these tests hand over sets directly.

mod common;

use common::*;
use kernel::{Actor, Role, RoomId};
use moderation::{
    ContentKind, DecisionAction, DecisionInput, QueueItemDetail, QueueQuery, ReportReason,
    SPOILER_ITEM_TEXT, SpoilerMark,
};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

fn mark(by: &Actor, text: &str, minutes_ago: i64) -> SpoilerMark {
    SpoilerMark {
        message: Uuid::now_v7(),
        room: RoomId(Uuid::now_v7()),
        room_name: "Friday Club".into(),
        text: text.into(),
        marked_by: Some(by.id),
        marked_at: OffsetDateTime::now_utc() - Duration::minutes(minutes_ago),
    }
}

async fn user_items(world: &World, staff: &Actor) -> Vec<QueueItemDetail> {
    let page = world
        .moderation
        .queue(
            staff,
            QueueQuery {
                kind: Some(ContentKind::User),
                ..QueueQuery::default()
            },
        )
        .await
        .unwrap();
    let mut items = Vec::new();
    for item in page.items {
        items.push(world.moderation.queue_item(staff, item.id).await.unwrap());
    }
    items
}

fn dismiss() -> DecisionInput {
    DecisionInput {
        action: DecisionAction::Dismiss,
        reason: None,
        details: None,
        suspend_days: None,
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reached_marks_open_one_user_item_with_the_marks(db: PgPool) {
    let world = World::new(db);
    let (author, deniz, staff) = (
        world.user("author", Role::User).await,
        world.user("deniz", Role::User).await,
        world.user("staff", Role::Moderator).await,
    );
    let marks = vec![
        mark(&deniz, "one", 30),
        mark(&deniz, "two", 20),
        mark(&deniz, "three", 10),
    ];

    world
        .moderation
        .spoiler_marks(author.id, marks.clone(), true)
        .await
        .unwrap();
    world
        .moderation
        .spoiler_marks(author.id, marks.clone(), true)
        .await
        .unwrap();

    let items = user_items(&world, &staff).await;
    assert_eq!(items.len(), 1);
    let item = &items[0];
    assert_eq!(item.item.target.id, author.id.0);
    assert_eq!(item.item.author_name, "author");
    assert_eq!(item.item.text, SPOILER_ITEM_TEXT);
    assert_eq!(item.item.spoiler_mark_count, 3);
    assert_eq!(item.reports, vec![]);
    let shown: Vec<_> = item
        .spoiler_marks
        .iter()
        .map(|m| {
            (
                m.message_id,
                m.room_name.as_str(),
                m.text.as_str(),
                m.marked_by_name.as_str(),
            )
        })
        .collect();
    let expected: Vec<_> = marks
        .iter()
        .map(|m| (m.message, "Friday Club", m.text.as_str(), "deniz"))
        .collect();
    assert_eq!(shown, expected);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn marks_below_the_threshold_open_nothing(db: PgPool) {
    let world = World::new(db);
    let (author, deniz, staff) = (
        world.user("author", Role::User).await,
        world.user("deniz", Role::User).await,
        world.user("staff", Role::Moderator).await,
    );

    world
        .moderation
        .spoiler_marks(author.id, vec![mark(&deniz, "one", 1)], false)
        .await
        .unwrap();

    assert_eq!(user_items(&world, &staff).await, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_whole_set_replaces_the_marks_of_the_open_item(db: PgPool) {
    let world = World::new(db);
    let (author, deniz, staff) = (
        world.user("author", Role::User).await,
        world.user("deniz", Role::User).await,
        world.user("staff", Role::Moderator).await,
    );
    let marks = vec![
        mark(&deniz, "one", 30),
        mark(&deniz, "two", 20),
        mark(&deniz, "three", 10),
    ];
    world
        .moderation
        .spoiler_marks(author.id, marks.clone(), true)
        .await
        .unwrap();

    // A mark was removed in chat; the rest are below the threshold, but the item stays open.
    world
        .moderation
        .spoiler_marks(author.id, vec![marks[0].clone(), marks[2].clone()], false)
        .await
        .unwrap();
    let items = user_items(&world, &staff).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].spoiler_marks.len(), 2);

    // An empty set leaves the item open: the Moderator dismisses it.
    world
        .moderation
        .spoiler_marks(author.id, vec![], false)
        .await
        .unwrap();
    let items = user_items(&world, &staff).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].spoiler_marks, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn marks_join_an_open_profile_item_and_keep_its_copy(db: PgPool) {
    let world = World::new(db);
    let (author, reporter, deniz, staff) = (
        world.user("author", Role::User).await,
        world.user("reporter", Role::User).await,
        world.user("deniz", Role::User).await,
        world.user("staff", Role::Moderator).await,
    );
    world
        .source
        .put(author.id.0, author.id, "Bio: cheap tickets");
    world
        .moderation
        .report(
            &reporter,
            report(
                moderation::ContentRef {
                    kind: ContentKind::User,
                    id: author.id.0,
                },
                ReportReason::Spam,
            ),
        )
        .await
        .unwrap();

    world
        .moderation
        .spoiler_marks(
            author.id,
            vec![
                mark(&deniz, "one", 30),
                mark(&deniz, "two", 20),
                mark(&deniz, "three", 10),
            ],
            true,
        )
        .await
        .unwrap();

    let items = user_items(&world, &staff).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].item.text, "Bio: cheap tickets");
    assert_eq!(items[0].item.report_count, 1);
    assert_eq!(items[0].spoiler_marks.len(), 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn closing_an_item_with_marks_resets_the_count(db: PgPool) {
    let world = World::new(db);
    let (author, deniz, staff) = (
        world.user("author", Role::User).await,
        world.user("deniz", Role::User).await,
        world.user("staff", Role::Moderator).await,
    );
    assert_eq!(
        world
            .moderation
            .spoiler_marks_closed_at(author.id)
            .await
            .unwrap(),
        None
    );
    world
        .moderation
        .spoiler_marks(
            author.id,
            vec![
                mark(&deniz, "one", 30),
                mark(&deniz, "two", 20),
                mark(&deniz, "three", 10),
            ],
            true,
        )
        .await
        .unwrap();
    let item = user_items(&world, &staff).await[0].item.id;

    world
        .moderation
        .decide(&staff, item, dismiss())
        .await
        .unwrap();

    let closed = world
        .moderation
        .spoiler_marks_closed_at(author.id)
        .await
        .unwrap()
        .expect("closed");
    assert!(closed <= OffsetDateTime::now_utc());
    assert_eq!(user_items(&world, &staff).await, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_item_closed_without_marks_does_not_reset_the_count(db: PgPool) {
    let world = World::new(db);
    let (author, reporter, staff) = (
        world.user("author", Role::User).await,
        world.user("reporter", Role::User).await,
        world.user("staff", Role::Moderator).await,
    );
    world.source.put(author.id.0, author.id, "Bio");
    world
        .moderation
        .report(
            &reporter,
            report(
                moderation::ContentRef {
                    kind: ContentKind::User,
                    id: author.id.0,
                },
                ReportReason::Spam,
            ),
        )
        .await
        .unwrap();
    let item = user_items(&world, &staff).await[0].item.id;

    world
        .moderation
        .decide(&staff, item, dismiss())
        .await
        .unwrap();

    assert_eq!(
        world
            .moderation
            .spoiler_marks_closed_at(author.id)
            .await
            .unwrap(),
        None
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_who_deleted_the_account_keeps_their_name_on_the_mark(db: PgPool) {
    let world = World::new(db.clone());
    let (author, deniz, staff) = (
        world.user("author", Role::User).await,
        world.user("deniz", Role::User).await,
        world.user("staff", Role::Moderator).await,
    );
    let mut marks = vec![
        mark(&deniz, "one", 30),
        mark(&deniz, "two", 20),
        mark(&deniz, "three", 10),
    ];
    world
        .moderation
        .spoiler_marks(author.id, marks.clone(), true)
        .await
        .unwrap();

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(deniz.id.0)
        .execute(&db)
        .await
        .unwrap();
    for mark in &mut marks {
        mark.marked_by = None;
    }
    world
        .moderation
        .spoiler_marks(author.id, marks, true)
        .await
        .unwrap();

    let items = user_items(&world, &staff).await;
    assert!(
        items[0]
            .spoiler_marks
            .iter()
            .all(|m| m.marked_by.is_none() && m.marked_by_name == "deniz")
    );
}
