//! Blocks and suspensions in chat (FR-02.6, FR-02.10, FR-11.9, FR-11.12, FR-11.13). Blocks are
//! identity's (`AccessPolicy::blocked_with`, `is_blocked`): while one exists in either direction
//! the two users stop seeing each other's messages, their private conversation is hidden, and
//! live messages between them are not delivered. Rooms and member lists stay as they are.

mod common;

use chat::{ItemContent, testing};
use common::*;
use kernel::{Actor, RoomId, UserId};
use sqlx::PgPool;

/// The authors of `actor`'s history in `room`, oldest first.
async fn authors(h: &Harness, actor: &Actor, room: RoomId) -> Vec<UserId> {
    let mut items = h.chat.history(actor, room, None).await.unwrap();
    items.reverse();
    items
        .into_iter()
        .filter(|item| matches!(item.content, ItemContent::Text { .. }))
        .filter_map(|item| item.author)
        .collect()
}

async fn unread(h: &Harness, actor: &Actor, room: RoomId) -> i64 {
    h.chat
        .my_rooms(actor)
        .await
        .unwrap()
        .into_iter()
        .find(|row| row.id == room)
        .expect("the room is listed")
        .unread
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn messages_of_a_blocked_user_are_missing_from_the_history(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bob, &cem]).await;
    identity::testing::block(&db, ada.id, bob.id).await;

    h.chat.send(&bob, room, text("from bob")).await.unwrap();
    h.chat.send(&ada, room, text("from ada")).await.unwrap();
    h.chat.send(&cem, room, text("from cem")).await.unwrap();

    // Both directions: the blocker and the blocked user lose each other's messages.
    assert_eq!(authors(&h, &ada, room).await, [ada.id, cem.id]);
    assert_eq!(authors(&h, &bob, room).await, [bob.id, cem.id]);
    assert_eq!(authors(&h, &cem, room).await, [bob.id, ada.id, cem.id]);
    // The unread counters skip them too.
    assert_eq!(unread(&h, &ada, room).await, 1);
    assert_eq!(unread(&h, &bob, room).await, 1);
    assert_eq!(unread(&h, &cem, room).await, 2);

    // They come back when the block ends: nothing was deleted.
    h.identity.unblock(&ada, bob.id).await.unwrap();
    assert_eq!(authors(&h, &ada, room).await, [bob.id, ada.id, cem.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_is_hidden_from_both_users_while_a_block_exists(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (user(&db).await, user(&db).await);
    let conversation = testing::conversation(&h.chat, ada.id, bob.id).await;
    h.chat
        .send(&ada, conversation, text("see you"))
        .await
        .unwrap();
    identity::testing::block(&db, bob.id, ada.id).await;

    for me in [&ada, &bob] {
        assert!(h.chat.my_rooms(me).await.unwrap().is_empty());
        assert_not_found(h.chat.send(me, conversation, text("still there?")).await);
        assert_not_found(h.chat.history(me, conversation, None).await);
        assert_not_found(h.chat.mark_read(me, conversation).await);
    }

    // After the unblock the conversation is back, with what was said before.
    h.identity.unblock(&bob, ada.id).await.unwrap();
    assert_eq!(h.chat.my_rooms(&ada).await.unwrap()[0].id, conversation);
    assert_eq!(authors(&h, &bob, conversation).await, [ada.id]);
}

/// Reading the conversation itself answers like every other call on it (SEC-CHAT-13).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_conversation_is_not_found_when_read_directly(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;
    identity::testing::block(&db, ada.id, deniz.id).await;

    assert_not_found(h.chat.room(&ada, room).await);
    assert_not_found(h.chat.room(&deniz, room).await);

    h.identity.unblock(&ada, deniz.id).await.unwrap();
    assert!(h.chat.room(&deniz, room).await.is_ok());
}

/// SR-45: every call on a hidden conversation answers like a conversation that does not exist,
/// so neither user learns from another answer that a block hides it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_conversation_is_not_found_on_any_call(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;
    identity::testing::block(&db, deniz.id, ada.id).await;

    for (me, other) in [(&ada, &deniz), (&deniz, &ada)] {
        assert_not_found(h.chat.join_public_room(me, room).await);
        assert_not_found(h.chat.leave_room(me, room).await);
        assert_not_found(h.chat.remove_member(me, room, other.id).await);
        assert_not_found(
            h.chat
                .set_room_role(me, room, other.id, chat::RoomRole::Moderator)
                .await,
        );
    }

    // After the unblock the answers are those of a conversation again.
    h.identity.unblock(&deniz, ada.id).await.unwrap();
    assert!(h.chat.join_public_room(&ada, room).await.is_ok());
    assert_invalid(
        h.chat.leave_room(&ada, room).await,
        "A private conversation cannot be left",
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_cannot_be_opened_across_a_block(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (user(&db).await, user(&db).await);
    // The match row can outlive the block, so the block check is what refuses (SEC-CHAT-07).
    h.matched(&ada, &bob).await;
    identity::testing::block(&db, bob.id, ada.id).await;

    assert_not_found(h.chat.open_conversation(&ada, bob.id).await);
    assert_not_found(h.chat.open_conversation(&bob, ada.id).await);
    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM chat.rooms WHERE kind = 'direct'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(stored, 0, "no conversation is stored for a blocked pair");

    // After the unblock the matched pair can open it again.
    h.identity.unblock(&bob, ada.id).await.unwrap();
    let opened = h.chat.open_conversation(&ada, bob.id).await.unwrap();
    assert_eq!(
        h.chat.my_rooms(&bob).await.unwrap()[0].id,
        opened.membership.room
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_message_from_a_blocked_user_is_not_delivered_live(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bob, &cem]).await;
    let (mut ada_phone, mut bob_phone, mut cem_phone) =
        (h.connect(&ada), h.connect(&bob), h.connect(&cem));
    for (actor, phone) in [(&ada, &ada_phone), (&bob, &bob_phone), (&cem, &cem_phone)] {
        h.chat.subscribe_rooms(actor, phone.id()).await.unwrap();
    }
    identity::testing::block(&db, ada.id, bob.id).await;

    h.chat.send(&bob, room, text("from bob")).await.unwrap();
    h.chat.send(&ada, room, text("from ada")).await.unwrap();

    // Each sees their own message and not the other's; cem sees both.
    assert_eq!(kinds(&frames(&mut ada_phone)), ["chat.message"]);
    assert_eq!(kinds(&frames(&mut bob_phone)), ["chat.message"]);
    assert_eq!(
        kinds(&frames(&mut cem_phone)),
        ["chat.message", "chat.message"]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_users_messages_are_hidden(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, moderator) = (user(&db).await, user(&db).await, staff(&db).await);
    let room = private_room(&h.chat, &ada, &[&bob, &moderator]).await;
    h.chat.send(&bob, room, text("from bob")).await.unwrap();
    h.chat.send(&ada, room, text("from ada")).await.unwrap();

    identity::testing::suspend(&db, bob.id).await;

    assert_eq!(authors(&h, &ada, room).await, [ada.id]);
    assert_eq!(unread(&h, &ada, room).await, 0);
    // Moderators and Admins still see them (FR-02.10), for example to review a report.
    assert_eq!(authors(&h, &moderator, room).await, [bob.id, ada.id]);
    assert_eq!(unread(&h, &moderator, room).await, 2);
}
