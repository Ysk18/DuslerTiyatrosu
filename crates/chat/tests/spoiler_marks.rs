//! Spoiler marks (FR-11.17) and their count for the moderator queue (FR-15.12, moderation
//! contract K6). The clock is controlled by moving stored marks back in time. Each test gets a
//! fresh database with every migration applied.

mod common;

use chat::{ItemContent, RoomCard, RoomRole, Spoiler, TimelineItem, testing};
use common::*;
use kernel::{Actor, DomainEvent, MessageId, MovieNightId, RoomId};
use moderation::{ContentKind, DecisionAction, DecisionInput, QueueItemDetail, QueueQuery};
use sqlx::PgPool;
use uuid::Uuid;

/// A room of `owner` with two room moderators, a member and the author of the marked messages.
struct Room {
    id: RoomId,
    owner: Actor,
    moderator: Actor,
    second_moderator: Actor,
    member: Actor,
    author: Actor,
}

async fn room(h: &Harness, db: &PgPool) -> Room {
    let (owner, moderator, second_moderator, member, author) = (
        user(db).await,
        user(db).await,
        user(db).await,
        user(db).await,
        user(db).await,
    );
    let id = private_room(
        &h.chat,
        &owner,
        &[&moderator, &second_moderator, &member, &author],
    )
    .await;
    testing::set_role(&h.chat, id, moderator.id, RoomRole::Moderator).await;
    testing::set_role(&h.chat, id, second_moderator.id, RoomRole::Moderator).await;
    Room {
        id,
        owner,
        moderator,
        second_moderator,
        member,
        author,
    }
}

async fn say(h: &Harness, room: &Room, body: &str) -> MessageId {
    h.chat
        .send(&room.author, room.id, text(body))
        .await
        .unwrap()
        .id
}

/// `by` marks a message of the author in a new room of `by`'s. The marks of one room count once
/// a day (SR-43), so tests that need several counted marks on one day spread them over rooms.
async fn mark_elsewhere(h: &Harness, room: &Room, by: &Actor, body: &str) -> (RoomId, MessageId) {
    let other = private_room(&h.chat, by, &[&room.author]).await;
    let message = h
        .chat
        .send(&room.author, other, text(body))
        .await
        .unwrap()
        .id;
    h.chat.mark_spoiler(by, other, message).await.unwrap();
    (other, message)
}

/// Moves the mark on `message` `days` days back.
async fn age(db: &PgPool, message: MessageId, days: i32) {
    sqlx::query(
        "UPDATE chat.spoiler_marks SET marked_at = marked_at - make_interval(days => $2)
          WHERE message_id = $1",
    )
    .bind(message.0)
    .bind(days)
    .execute(db)
    .await
    .unwrap();
}

/// The open queue items about users.
async fn user_items(h: &Harness, db: &PgPool) -> Vec<QueueItemDetail> {
    let moderator = staff(db).await;
    let page = h
        .moderation
        .queue(
            &moderator,
            QueueQuery {
                kind: Some(ContentKind::User),
                ..QueueQuery::default()
            },
        )
        .await
        .unwrap();
    let mut items = Vec::new();
    for item in page.items {
        items.push(h.moderation.queue_item(&moderator, item.id).await.unwrap());
    }
    items
}

async fn dismiss(h: &Harness, db: &PgPool, item: Uuid) {
    h.moderation
        .decide(
            &staff(db).await,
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

fn text_of(item: &TimelineItem) -> (&ItemContent, bool) {
    match &item.content {
        content @ ItemContent::Text { marked, .. } => (content, *marked),
        other => panic!("expected a text message, got {other:?}"),
    }
}

// Marking (FR-11.17)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_marks_a_message_and_every_reader_sees_it_hidden(db: PgPool) {
    let mut h = harness(&db);
    let room = room(&h, &db).await;
    let message = say(&h, &room, "The twist is that he was dead all along.").await;
    h.published();
    let mut phone = h.connect(&room.member);
    h.hub.join_room(room.member.id, room.id);

    h.chat
        .mark_spoiler(&room.moderator, room.id, message)
        .await
        .unwrap();

    for reader in [&room.member, &room.author, &room.owner] {
        let history = h.chat.history(reader, room.id, None).await.unwrap();
        let (content, marked) = text_of(&history[0]);
        assert!(marked, "{content:?}");
        // The author's own tag stays empty: the mark names no film.
        assert!(matches!(content, ItemContent::Text { spoiler: None, .. }));
    }
    let received = frames(&mut phone);
    assert_eq!(kinds(&received), vec!["chat.spoiler_mark"]);
    assert_eq!(received[0].data["id"], serde_json::json!(message));
    assert_eq!(received[0].data["marked"], true);
    assert_eq!(
        h.published(),
        vec![DomainEvent::SpoilerMarked {
            room: room.id,
            message,
            author: room.author.id,
        }]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn marking_twice_tells_the_author_once(db: PgPool) {
    let mut h = harness(&db);
    let room = room(&h, &db).await;
    let message = say(&h, &room, "Rosebud is the sled.").await;
    h.published();

    h.chat
        .mark_spoiler(&room.owner, room.id, message)
        .await
        .unwrap();
    h.chat
        .mark_spoiler(&room.moderator, room.id, message)
        .await
        .unwrap();

    assert_eq!(h.published().len(), 1);
    assert_eq!(
        count(&db, "SELECT count(*) FROM chat.spoiler_marks").await,
        1
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_cannot_mark_and_the_author_cannot_remove_a_mark(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let message = say(&h, &room, "The top keeps spinning.").await;

    assert_forbidden(h.chat.mark_spoiler(&room.member, room.id, message).await);
    h.chat
        .mark_spoiler(&room.owner, room.id, message)
        .await
        .unwrap();
    assert_forbidden(h.chat.unmark_spoiler(&room.author, room.id, message).await);
    assert_forbidden(h.chat.unmark_spoiler(&room.member, room.id, message).await);

    let history = h.chat.history(&room.member, room.id, None).await.unwrap();
    assert!(text_of(&history[0]).1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_or_owner_cannot_remove_the_mark_on_their_own_message(db: PgPool) {
    // FR-11.17: the author never removes a mark, also when they moderate the room.
    let h = harness(&db);
    let room = room(&h, &db).await;
    let by_moderator = h
        .chat
        .send(
            &room.moderator,
            room.id,
            text("The narrator is the killer."),
        )
        .await
        .unwrap()
        .id;
    let by_owner = h
        .chat
        .send(&room.owner, room.id, text("Rosebud is the sled."))
        .await
        .unwrap()
        .id;
    h.chat
        .mark_spoiler(&room.second_moderator, room.id, by_moderator)
        .await
        .unwrap();
    h.chat
        .mark_spoiler(&room.second_moderator, room.id, by_owner)
        .await
        .unwrap();

    assert_forbidden(
        h.chat
            .unmark_spoiler(&room.moderator, room.id, by_moderator)
            .await,
    );
    assert_forbidden(h.chat.unmark_spoiler(&room.owner, room.id, by_owner).await);

    let history = h.chat.history(&room.member, room.id, None).await.unwrap();
    assert!(history.iter().all(|item| text_of(item).1));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_removes_the_mark(db: PgPool) {
    let mut h = harness(&db);
    let room = room(&h, &db).await;
    let message = say(&h, &room, "Bruce Willis was a ghost.").await;
    h.chat
        .mark_spoiler(&room.moderator, room.id, message)
        .await
        .unwrap();
    h.published();
    let mut laptop = h.connect(&room.author);
    h.hub.join_room(room.author.id, room.id);

    h.chat
        .unmark_spoiler(&room.second_moderator, room.id, message)
        .await
        .unwrap();
    h.chat
        .unmark_spoiler(&room.second_moderator, room.id, message)
        .await
        .unwrap();

    let history = h.chat.history(&room.member, room.id, None).await.unwrap();
    assert!(!text_of(&history[0]).1);
    let received = frames(&mut laptop);
    assert_eq!(kinds(&received), vec!["chat.spoiler_mark"]);
    assert_eq!(received[0].data["marked"], false);
    assert_eq!(
        h.published(),
        vec![DomainEvent::SpoilerMarkRemoved {
            room: room.id,
            message,
            author: room.author.id,
        }]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_other_members_text_messages_can_be_marked(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let own = h
        .chat
        .send(&room.moderator, room.id, text("mine"))
        .await
        .unwrap()
        .id;
    let tagged = h
        .chat
        .send(
            &room.author,
            room.id,
            chat::NewMessage {
                text: "tagged by the author".into(),
                spoiler: Some(Spoiler { film: None }),
                reply_to: None,
            },
        )
        .await
        .unwrap()
        .id;
    let deleted = say(&h, &room, "gone").await;
    h.chat
        .delete_message(&room.author, room.id, deleted)
        .await
        .unwrap();
    let card = h
        .chat
        .post_card(
            room.owner.id,
            room.id,
            RoomCard::MovieNight(MovieNightId(Uuid::now_v7())),
        )
        .await
        .unwrap();
    let elsewhere = private_room(&h.chat, &room.author, &[]).await;
    let other_room = h
        .chat
        .send(&room.author, elsewhere, text("elsewhere"))
        .await
        .unwrap()
        .id;

    assert_invalid(
        h.chat.mark_spoiler(&room.moderator, room.id, own).await,
        "your own",
    );
    assert_invalid(
        h.chat.mark_spoiler(&room.moderator, room.id, tagged).await,
        "already tagged",
    );
    assert_invalid(
        h.chat.mark_spoiler(&room.moderator, room.id, deleted).await,
        "deleted",
    );
    assert_invalid(
        h.chat.mark_spoiler(&room.moderator, room.id, card).await,
        "text messages",
    );
    assert_not_found(
        h.chat
            .mark_spoiler(&room.moderator, room.id, other_room)
            .await,
    );
    assert_not_found(
        h.chat
            .mark_spoiler(&room.moderator, room.id, MessageId(Uuid::now_v7()))
            .await,
    );
    assert_not_found(h.chat.mark_spoiler(&user(&db).await, room.id, tagged).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_conversation_has_no_spoiler_marks(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (h.account("ada").await, h.account("deniz").await);
    h.matched(&ada, &deniz).await;
    let room = h
        .chat
        .open_conversation(&ada, deniz.id)
        .await
        .unwrap()
        .membership
        .room;
    let message = h.chat.send(&deniz, room, text("he dies")).await.unwrap().id;

    assert_forbidden(h.chat.mark_spoiler(&ada, room, message).await);
    assert_forbidden(h.chat.unmark_spoiler(&ada, room, message).await);
}

// Counting for the moderator queue (FR-15.12)

#[sqlx::test(migrations = "../../db/migrations")]
async fn three_marks_by_one_room_moderator_on_one_day_count_once(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    for body in ["one", "two", "three"] {
        let message = say(&h, &room, body).await;
        h.chat
            .mark_spoiler(&room.moderator, room.id, message)
            .await
            .unwrap();
    }

    assert_eq!(user_items(&h, &db).await, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_third_counted_mark_puts_the_author_in_the_queue_with_the_marks(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let first = say(&h, &room, "one").await;
    let second = say(&h, &room, "two").await;
    let third = say(&h, &room, "three").await;

    h.chat
        .mark_spoiler(&room.owner, room.id, first)
        .await
        .unwrap();
    age(&db, first, 2).await;
    h.chat
        .mark_spoiler(&room.moderator, room.id, second)
        .await
        .unwrap();
    age(&db, second, 1).await;
    // Two days count twice: not yet.
    assert_eq!(user_items(&h, &db).await, vec![]);
    h.chat
        .mark_spoiler(&room.second_moderator, room.id, third)
        .await
        .unwrap();

    let items = user_items(&h, &db).await;
    assert_eq!(items.len(), 1);
    let item = &items[0];
    assert_eq!(item.item.target.id, room.author.id.0);
    assert_eq!(item.item.author_id, Some(room.author.id.0));
    assert_eq!(item.item.spoiler_mark_count, 3);
    let marks: Vec<_> = item
        .spoiler_marks
        .iter()
        .map(|mark| (mark.message_id, mark.text.as_str(), mark.marked_by))
        .collect();
    assert_eq!(
        marks,
        vec![
            (first.0, "one", Some(room.owner.id.0)),
            (second.0, "two", Some(room.moderator.id.0)),
            (third.0, "three", Some(room.second_moderator.id.0)),
        ]
    );
    assert!(
        item.spoiler_marks
            .iter()
            .all(|mark| mark.room_id == room.id.0)
    );
    assert!(
        item.spoiler_marks
            .iter()
            .all(|mark| mark.marked_by_name.starts_with("t_"))
    );
}

/// SR-43: the owner appoints room moderators freely, so the marks of one room count once a day,
/// whoever made them.
#[sqlx::test(migrations = "../../db/migrations")]
async fn three_room_moderators_of_one_room_count_once_a_day(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    for (body, by) in ["one", "two", "three"].into_iter().zip([
        &room.owner,
        &room.moderator,
        &room.second_moderator,
    ]) {
        let message = say(&h, &room, body).await;
        h.chat.mark_spoiler(by, room.id, message).await.unwrap();
    }

    assert_eq!(user_items(&h, &db).await, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn marks_spread_over_31_days_open_nothing(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let first = say(&h, &room, "one").await;
    let second = say(&h, &room, "two").await;
    let third = say(&h, &room, "three").await;

    h.chat
        .mark_spoiler(&room.owner, room.id, first)
        .await
        .unwrap();
    age(&db, first, 31).await;
    h.chat
        .mark_spoiler(&room.owner, room.id, second)
        .await
        .unwrap();
    age(&db, second, 15).await;
    h.chat
        .mark_spoiler(&room.owner, room.id, third)
        .await
        .unwrap();

    assert_eq!(user_items(&h, &db).await, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn marks_within_30_days_by_one_room_moderator_open_an_item(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let first = say(&h, &room, "one").await;
    let second = say(&h, &room, "two").await;
    let third = say(&h, &room, "three").await;

    h.chat
        .mark_spoiler(&room.owner, room.id, first)
        .await
        .unwrap();
    age(&db, first, 29).await;
    h.chat
        .mark_spoiler(&room.owner, room.id, second)
        .await
        .unwrap();
    age(&db, second, 15).await;
    h.chat
        .mark_spoiler(&room.owner, room.id, third)
        .await
        .unwrap();

    let items = user_items(&h, &db).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].spoiler_marks.len(), 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_fourth_counted_mark_joins_the_open_item(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let messages = [
        say(&h, &room, "one").await,
        say(&h, &room, "two").await,
        say(&h, &room, "three").await,
        say(&h, &room, "four").await,
    ];
    for ((message, by), days) in messages[..3]
        .iter()
        .zip([&room.owner, &room.moderator, &room.second_moderator])
        .zip([3, 2, 1])
    {
        h.chat.mark_spoiler(by, room.id, *message).await.unwrap();
        age(&db, *message, days).await;
    }
    let opened = user_items(&h, &db).await[0].item.id;
    // Today has no counted mark of this room yet, so the next one counts.

    h.chat
        .mark_spoiler(&room.owner, room.id, messages[3])
        .await
        .unwrap();

    let items = user_items(&h, &db).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].item.id, opened);
    assert_eq!(items[0].spoiler_marks.len(), 4);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn after_a_dismissed_item_the_old_marks_no_longer_count(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let one = say(&h, &room, "one").await;
    h.chat
        .mark_spoiler(&room.owner, room.id, one)
        .await
        .unwrap();
    mark_elsewhere(&h, &room, &room.moderator, "two").await;
    mark_elsewhere(&h, &room, &room.second_moderator, "three").await;
    let first_item = user_items(&h, &db).await[0].item.id;
    dismiss(&h, &db, first_item).await;
    // The marks stay on the messages.
    assert_eq!(
        count(&db, "SELECT count(*) FROM chat.spoiler_marks").await,
        3
    );

    let fourth = say(&h, &room, "four").await;
    h.chat
        .mark_spoiler(&room.owner, room.id, fourth)
        .await
        .unwrap();
    assert_eq!(
        user_items(&h, &db).await,
        vec![],
        "one new mark opens nothing"
    );

    mark_elsewhere(&h, &room, &room.moderator, "five").await;
    mark_elsewhere(&h, &room, &room.second_moderator, "six").await;
    let items = user_items(&h, &db).await;
    assert_eq!(items.len(), 1, "three new marks open a new item");
    assert_ne!(items[0].item.id, first_item);
    let texts: Vec<_> = items[0]
        .spoiler_marks
        .iter()
        .map(|mark| mark.text.as_str())
        .collect();
    assert_eq!(texts, vec!["four", "five", "six"]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_item_closed_for_reports_alone_does_not_reset_the_count(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let first = say(&h, &room, "one").await;
    h.chat
        .mark_spoiler(&room.owner, room.id, first)
        .await
        .unwrap();
    // A report on the profile opened an item about the author, closed since, without marks.
    sqlx::query(
        "INSERT INTO moderation.queue_items
                (id, kind, target_id, author_id, author_name, text, closed_at)
         VALUES ($1, 'user', $2, $2, 'author', 'bio', now())",
    )
    .bind(Uuid::now_v7())
    .bind(room.author.id.0)
    .execute(&db)
    .await
    .unwrap();

    mark_elsewhere(&h, &room, &room.moderator, "two").await;
    mark_elsewhere(&h, &room, &room.second_moderator, "three").await;

    let items = user_items(&h, &db).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].spoiler_marks.len(), 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_marked_message_is_still_shown_to_the_moderator(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let first = say(&h, &room, "Darth Vader is his father.").await;
    h.chat
        .mark_spoiler(&room.owner, room.id, first)
        .await
        .unwrap();
    // The author deletes it before the third mark.
    h.chat
        .delete_message(&room.author, room.id, first)
        .await
        .unwrap();
    mark_elsewhere(&h, &room, &room.moderator, "two").await;
    mark_elsewhere(&h, &room, &room.second_moderator, "three").await;

    let items = user_items(&h, &db).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].spoiler_marks[0].message_id, first.0);
    assert_eq!(items[0].spoiler_marks[0].text, "Darth Vader is his father.");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_mark_is_not_counted(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let first = say(&h, &room, "one").await;
    let second = say(&h, &room, "two").await;
    let third = say(&h, &room, "three").await;

    h.chat
        .mark_spoiler(&room.owner, room.id, first)
        .await
        .unwrap();
    h.chat
        .mark_spoiler(&room.moderator, room.id, second)
        .await
        .unwrap();
    h.chat
        .unmark_spoiler(&room.owner, room.id, second)
        .await
        .unwrap();
    h.chat
        .mark_spoiler(&room.second_moderator, room.id, third)
        .await
        .unwrap();

    assert_eq!(user_items(&h, &db).await, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_mark_removed_later_leaves_the_open_item(db: PgPool) {
    let h = harness(&db);
    let room = room(&h, &db).await;
    let one = say(&h, &room, "one").await;
    h.chat
        .mark_spoiler(&room.owner, room.id, one)
        .await
        .unwrap();
    let (second_room, two) = mark_elsewhere(&h, &room, &room.moderator, "two").await;
    mark_elsewhere(&h, &room, &room.second_moderator, "three").await;

    h.chat
        .unmark_spoiler(&room.moderator, second_room, two)
        .await
        .unwrap();

    let items = user_items(&h, &db).await;
    assert_eq!(items.len(), 1, "the Moderator closes the item");
    let texts: Vec<_> = items[0]
        .spoiler_marks
        .iter()
        .map(|mark| mark.text.as_str())
        .collect();
    assert_eq!(texts, vec!["one", "three"]);
    assert_eq!(items[0].item.spoiler_mark_count, 2);
}
