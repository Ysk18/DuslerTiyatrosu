//! Messages: send, history, spoilers and delete (FR-11.8–FR-11.11, FR-11.15). Each test gets a
//! fresh database with every migration applied.

mod common;

use chat::{ItemContent, NewMessage, RoomCard, RoomRole, Spoiler, testing};
use common::*;
use kernel::{DomainEvent, FilmId, MessageId, MovieNightId};
use sqlx::PgPool;
use uuid::Uuid;

// Sending (FR-11.8)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_message_is_stored_then_announced_and_delivered(db: PgPool) {
    let mut h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let mut phone = h.connect(&deniz);
    h.hub.join_room(deniz.id, room);

    let sent = h
        .chat
        .send(&ada, room, text("Friday at nine?"))
        .await
        .unwrap();

    assert_eq!(sent.author, Some(ada.id));
    assert_eq!(sent.room, room);
    assert_eq!(
        sent.content,
        ItemContent::Text {
            body: "Friday at nine?".into(),
            spoiler: None,
            marked: false,
        }
    );
    assert_eq!(
        h.chat.history(&deniz, room, None).await.unwrap(),
        vec![sent.clone()]
    );
    assert_eq!(
        h.published(),
        vec![DomainEvent::MessageSent {
            room,
            message: sent.id,
            author: ada.id
        }]
    );
    let received = frames(&mut phone);
    assert_eq!(kinds(&received), vec!["chat.message"]);
    assert_eq!(received[0].data["id"], serde_json::json!(sent.id));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_live_message_names_its_author_like_the_history(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (h.account("ada").await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let mut phone = h.connect(&deniz);
    h.hub.join_room(deniz.id, room);

    let sent = h
        .chat
        .send(&ada, room, text("Friday at nine?"))
        .await
        .unwrap();

    let received = frames(&mut phone);
    assert_eq!(
        received[0].data,
        serde_json::json!({
            "id": sent.id,
            "room": room,
            "author": {"id": ada.id, "username": "ada", "verified": false, "photo_version": null},
            "created_at": sent.created_at,
            "kind": "text",
            "body": "Friday at nine?",
        }),
        "the same JSON as a message of GET /api/rooms/{{room}}/messages (FR-03.4)"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_message_also_names_its_recipient_for_the_notification(db: PgPool) {
    let mut h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let conversation = testing::conversation(&h.chat, ada.id, deniz.id).await;

    let sent = h
        .chat
        .send(&ada, conversation, text("Did you see it?"))
        .await
        .unwrap();

    assert_eq!(
        h.published(),
        vec![
            DomainEvent::MessageSent {
                room: conversation,
                message: sent.id,
                author: ada.id
            },
            DomainEvent::DirectMessageSent {
                room: conversation,
                message: sent.id,
                author: ada.id,
                recipient: deniz.id
            },
        ]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn empty_and_too_long_messages_are_refused(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;

    assert_invalid(h.chat.send(&ada, room, text("  \n ")).await, "empty");
    assert_invalid(
        h.chat.send(&ada, room, text(&"a".repeat(2_001))).await,
        "2000",
    );
    h.chat
        .send(&ada, room, text(&"ş".repeat(2_000)))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_sent_message_is_stored_without_trailing_space(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;

    h.chat.send(&ada, room, text("hello  \n")).await.unwrap();

    let history = h.chat.history(&ada, room, None).await.unwrap();
    assert_eq!(
        history[0].content,
        ItemContent::Text {
            body: "hello".into(),
            spoiler: None,
            marked: false,
        }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_text_is_refused_and_nothing_is_stored_or_announced(db: PgPool) {
    let mut h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;

    let result = h
        .chat
        .send(&ada, room, text("free tickets at http://cheap.example"))
        .await;

    assert_invalid(result, "https");
    assert_eq!(count(&db, "SELECT count(*) FROM chat.messages").await, 0);
    assert_eq!(h.published(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_non_member_cannot_send(db: PgPool) {
    let h = harness(&db);
    let room = private_room(&h.chat, &user(&db).await, &[]).await;

    assert_not_found(h.chat.send(&user(&db).await, room, text("hello?")).await);
}

// Spoilers (FR-11.11)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_spoiler_keeps_its_tag_and_film(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let arrival = film(&db, 329_865, "Arrival").await;

    let tagged = h
        .chat
        .send(
            &ada,
            room,
            NewMessage {
                text: "The letters were never about time.".into(),
                spoiler: Some(Spoiler {
                    film: Some(arrival),
                }),
                reply_to: None,
            },
        )
        .await
        .unwrap();
    let untitled = h
        .chat
        .send(
            &ada,
            room,
            NewMessage {
                text: "The ending!".into(),
                spoiler: Some(Spoiler { film: None }),
                reply_to: None,
            },
        )
        .await
        .unwrap();

    let history = h.chat.history(&ada, room, None).await.unwrap();
    assert_eq!(history, vec![untitled, tagged]);
    match &history[1].content {
        ItemContent::Text { spoiler, .. } => assert_eq!(
            *spoiler,
            Some(Spoiler {
                film: Some(arrival)
            })
        ),
        other => panic!("expected a text, got {other:?}"),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_spoiler_about_an_unknown_film_is_refused(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;

    let result = h
        .chat
        .send(
            &ada,
            room,
            NewMessage {
                text: "He was dead all along".into(),
                spoiler: Some(Spoiler {
                    film: Some(FilmId(999_999_999)),
                }),
                reply_to: None,
            },
        )
        .await;

    assert_invalid(result, "Unknown film");
    assert_eq!(count(&db, "SELECT count(*) FROM chat.messages").await, 0);
}

// History (FR-11.9, FR-11.15)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_history_comes_in_pages_of_50_newest_first(db: PgPool) {
    let h = harness(&db);
    let (ada, bora) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bora]).await;
    let mut sent = Vec::new();
    // Two authors: one user sends at most 30 messages a minute (tests/limits.rs).
    for n in 0..55 {
        let author = if n % 2 == 0 { &ada } else { &bora };
        sent.push(
            h.chat
                .send(author, room, text(&format!("#{n}")))
                .await
                .unwrap()
                .id,
        );
    }

    let first = h.chat.history(&ada, room, None).await.unwrap();
    let second = h
        .chat
        .history(&ada, room, Some(first.last().unwrap().id))
        .await
        .unwrap();

    let ids = |page: &[chat::TimelineItem]| page.iter().map(|item| item.id).collect::<Vec<_>>();
    let newest_first: Vec<MessageId> = sent.iter().rev().copied().collect();
    assert_eq!(ids(&first), newest_first[..50]);
    assert_eq!(ids(&second), newest_first[50..]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cards_and_messages_share_one_timeline(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let before = h.chat.send(&ada, room, text("who is in?")).await.unwrap();
    let night = RoomCard::MovieNight(MovieNightId(Uuid::now_v7()));
    let card = h.chat.post_card(ada.id, room, night).await.unwrap();
    let after = h.chat.send(&ada, room, text("me!")).await.unwrap();

    let history = h.chat.history(&ada, room, None).await.unwrap();

    assert_eq!(
        history.iter().map(|item| item.id).collect::<Vec<_>>(),
        vec![after.id, card, before.id]
    );
    assert_eq!(history[1].content, ItemContent::Card { card: night });
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_card_is_delivered_once(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let mut phone = h.connect(&deniz);
    h.hub.join_room(deniz.id, room);
    let night = RoomCard::MovieNight(MovieNightId(Uuid::now_v7()));

    h.chat.post_card(ada.id, room, night).await.unwrap();
    h.chat.post_card(ada.id, room, night).await.unwrap();

    let received = frames(&mut phone);
    assert_eq!(kinds(&received), vec!["chat.message"]);
    assert_eq!(received[0].data["kind"], "card");
    assert_eq!(received[0].data["author"]["id"], serde_json::json!(ada.id));
    assert!(received[0].data["author"]["username"].is_string());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_history_is_only_for_members(db: PgPool) {
    let h = harness(&db);
    let room = private_room(&h.chat, &user(&db).await, &[]).await;

    assert_not_found(h.chat.history(&user(&db).await, room, None).await);
}

// Deleting (FR-11.10)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_author_deletes_a_message_and_the_others_see_message_deleted(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let sent = h.chat.send(&deniz, room, text("oops")).await.unwrap();
    let mut laptop = h.connect(&ada);
    h.hub.join_room(ada.id, room);

    h.chat.delete_message(&deniz, room, sent.id).await.unwrap();
    h.chat.delete_message(&deniz, room, sent.id).await.unwrap();

    let history = h.chat.history(&ada, room, None).await.unwrap();
    assert_eq!(history[0].id, sent.id);
    assert_eq!(history[0].content, ItemContent::Deleted);
    assert_eq!(kinds(&frames(&mut laptop)), vec!["chat.message_deleted"]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn room_moderators_delete_any_message_and_members_only_their_own(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator, member, author) = (
        user(&db).await,
        user(&db).await,
        user(&db).await,
        user(&db).await,
    );
    let room = private_room(&h.chat, &owner, &[&moderator, &member, &author]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;
    let first = h.chat.send(&author, room, text("one")).await.unwrap();
    let second = h.chat.send(&author, room, text("two")).await.unwrap();

    assert_forbidden(h.chat.delete_message(&member, room, first.id).await);
    h.chat
        .delete_message(&moderator, room, first.id)
        .await
        .unwrap();
    h.chat
        .delete_message(&owner, room, second.id)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_message_of_another_room_or_a_card_cannot_be_deleted_here(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let here = private_room(&h.chat, &ada, &[]).await;
    let elsewhere = private_room(&h.chat, &ada, &[]).await;
    let other = h
        .chat
        .send(&ada, elsewhere, text("elsewhere"))
        .await
        .unwrap();
    let card = h
        .chat
        .post_card(
            ada.id,
            here,
            RoomCard::MovieNight(MovieNightId(Uuid::now_v7())),
        )
        .await
        .unwrap();

    assert_not_found(h.chat.delete_message(&ada, here, other.id).await);
    assert_not_found(
        h.chat
            .delete_message(&ada, here, MessageId(Uuid::now_v7()))
            .await,
    );
    assert_invalid(h.chat.delete_message(&ada, here, card).await, "card");
}

// Live updates for screenings (room contract design §8 question 2, screenings design J3)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_broadcast_reaches_the_members_of_the_room(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let mut phone = h.connect(&deniz);
    h.hub.join_room(deniz.id, room);
    let night = MovieNightId(Uuid::now_v7());

    h.chat.broadcast(
        room,
        "screenings.night_updated",
        &serde_json::json!({ "id": night }),
    );

    let received = frames(&mut phone);
    assert_eq!(kinds(&received), vec!["screenings.night_updated"]);
    assert_eq!(received[0].data["id"], serde_json::json!(night));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_broadcast_cannot_pretend_to_be_a_chat_frame(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let mut laptop = h.connect(&ada);
    h.hub.join_room(ada.id, room);

    h.chat
        .broadcast(room, "chat.message", &serde_json::json!({ "body": "fake" }));

    assert_eq!(frames(&mut laptop), vec![]);
}
