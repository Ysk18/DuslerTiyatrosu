//! Blocks and suspensions in chat (FR-02.6, FR-02.10, FR-11.9, FR-11.12, FR-11.13). Blocks are
//! identity's (`AccessPolicy::blocked_with`, `is_blocked`): while one exists in either direction
//! the two users stop seeing each other's messages, their private conversation is hidden, and
//! live messages between them are not delivered. Rooms and member lists stay as they are.

mod common;

use chat::{ItemContent, RoomRole, testing};
use common::*;
use kernel::{Actor, DomainEvent, RoomId, UserId};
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
    // cem runs the room: ada and bob are plain members (room staff: see below).
    let room = private_room(&h.chat, &cem, &[&ada, &bob]).await;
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
    let room = private_room(&h.chat, &cem, &[&ada, &bob]).await;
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

// SR-16 (#269): a block never hides a room's messages from the people who run it, so they can
// still delete, mark or remove. The owner and the room moderators see the messages of a member
// *they* blocked collapsed (`from_blocked`); the messages of a member who blocked *them* come
// unmarked, like anyone's, so nothing tells them they were blocked (SEC-WEB-05). The member stays
// hidden from everyone else as before.

/// `(author, from_blocked)` of `actor`'s text messages in `room`, oldest first.
async fn seen(h: &Harness, actor: &Actor, room: RoomId) -> Vec<(UserId, bool)> {
    let mut items = h.chat.history(actor, room, None).await.unwrap();
    items.reverse();
    items
        .into_iter()
        .filter(|item| matches!(item.content, ItemContent::Text { .. }))
        .filter_map(|item| item.author.map(|author| (author, item.from_blocked)))
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_owner_sees_a_blocked_members_messages_collapsed(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bob, &cem]).await;
    identity::testing::block(&db, ada.id, bob.id).await;

    h.chat.send(&bob, room, text("from bob")).await.unwrap();
    h.chat.send(&cem, room, text("from cem")).await.unwrap();

    assert_eq!(
        seen(&h, &ada, room).await,
        [(bob.id, true), (cem.id, false)]
    );
    // A collapsed message still needs the owner's attention.
    assert_eq!(unread(&h, &ada, room).await, 2);
    // bob runs nothing here: the owner's messages stay hidden from him.
    h.chat.send(&ada, room, text("from ada")).await.unwrap();
    assert_eq!(authors(&h, &bob, room).await, [bob.id, cem.id]);
}

/// The author of the newest item `actor`'s room list shows for `room`.
async fn preview_author(h: &Harness, actor: &Actor, room: RoomId) -> Option<UserId> {
    let rooms = h.chat.my_rooms(actor).await.unwrap();
    let listed = rooms.iter().find(|listed| listed.id == room).unwrap();
    listed.last.as_ref().and_then(|item| item.author)
}

/// #441 review: the room list shows no text of a member the owner blocked, the same as the room,
/// which collapses it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_room_list_previews_no_message_of_a_member_the_owner_blocked(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bob, &cem]).await;
    identity::testing::block(&db, ada.id, bob.id).await;

    h.chat.send(&cem, room, text("from cem")).await.unwrap();
    h.chat.send(&bob, room, text("from bob")).await.unwrap();

    assert_eq!(preview_author(&h, &ada, room).await, Some(cem.id));
}

/// SR-16, SEC-WEB-05: a member who blocked the owner reaches them unmarked in the room, so the
/// room list previews that message too. Skipping it would tell the owner they were blocked.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_room_list_previews_a_member_who_blocked_the_owner(db: PgPool) {
    let h = harness(&db);
    let (ada, troll, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&troll, &cem]).await;
    identity::testing::block(&db, troll.id, ada.id).await;

    h.chat.send(&cem, room, text("from cem")).await.unwrap();
    h.chat.send(&troll, room, text("spam")).await.unwrap();

    assert_eq!(preview_author(&h, &ada, room).await, Some(troll.id));
    // cem runs nothing, so troll's block hides nothing from cem either way: troll blocked ada.
    assert_eq!(preview_author(&h, &cem, room).await, Some(troll.id));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_who_blocks_the_room_staff_still_reaches_them_unmarked(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator, troll, cem) = (
        user(&db).await,
        user(&db).await,
        user(&db).await,
        user(&db).await,
    );
    let room = private_room(&h.chat, &owner, &[&moderator, &troll, &cem]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;
    identity::testing::block(&db, troll.id, owner.id).await;
    identity::testing::block(&db, troll.id, moderator.id).await;

    let spam = h.chat.send(&troll, room, text("spam")).await.unwrap();

    // No flag: the owner and the moderator blocked nobody, and must not learn that troll did.
    assert_eq!(seen(&h, &owner, room).await, [(troll.id, false)]);
    assert_eq!(seen(&h, &moderator, room).await, [(troll.id, false)]);
    assert_eq!(seen(&h, &cem, room).await, [(troll.id, false)]);
    // So they can act on it.
    h.chat
        .delete_message(&moderator, room, spam.id)
        .await
        .unwrap();
    h.chat.remove_member(&owner, room, troll.id).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_room_staff_get_a_blocked_members_message_live(db: PgPool) {
    let h = harness(&db);
    let (ada, moderator, bob, cem) = (
        user(&db).await,
        user(&db).await,
        user(&db).await,
        user(&db).await,
    );
    let room = private_room(&h.chat, &ada, &[&moderator, &bob, &cem]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;
    let mut phones = [h.connect(&ada), h.connect(&moderator), h.connect(&cem)];
    for (actor, phone) in [&ada, &moderator, &cem].into_iter().zip(&phones) {
        h.chat.subscribe_rooms(actor, phone.id()).await.unwrap();
    }
    // The owner blocked bob; bob blocked the room moderator.
    identity::testing::block(&db, ada.id, bob.id).await;
    identity::testing::block(&db, bob.id, moderator.id).await;

    h.chat.send(&bob, room, text("from bob")).await.unwrap();

    let [ada_phone, moderator_phone, cem_phone] = &mut phones;
    let owner_frames = frames(ada_phone);
    assert_eq!(kinds(&owner_frames), ["chat.message"]);
    assert_eq!(owner_frames[0].data["from_blocked"], true);
    let moderator_frames = frames(moderator_phone);
    assert_eq!(kinds(&moderator_frames), ["chat.message"]);
    assert!(moderator_frames[0].data.get("from_blocked").is_none());
    let member_frames = frames(cem_phone);
    assert_eq!(kinds(&member_frames), ["chat.message"]);
    assert!(member_frames[0].data.get("from_blocked").is_none());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_room_staff_can_reply_to_a_blocked_members_message(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, troll, cem) = (
        user(&db).await,
        user(&db).await,
        user(&db).await,
        user(&db).await,
    );
    let room = private_room(&h.chat, &ada, &[&bob, &troll, &cem]).await;
    identity::testing::block(&db, ada.id, bob.id).await;
    identity::testing::block(&db, troll.id, ada.id).await;
    let from_bob = h.chat.send(&bob, room, text("from bob")).await.unwrap();
    let from_troll = h.chat.send(&troll, room, text("from troll")).await.unwrap();

    h.chat
        .send(&ada, room, reply("Please keep it on topic.", from_bob.id))
        .await
        .unwrap();
    h.chat
        .send(&ada, room, reply("Please keep it on topic.", from_troll.id))
        .await
        .unwrap();
    // A plain member still cannot answer someone hidden from them.
    identity::testing::block(&db, cem.id, bob.id).await;
    assert!(
        h.chat
            .send(&cem, room, reply("hm", from_bob.id))
            .await
            .is_err()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_members_messages_stay_hidden_from_the_room_staff(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bob]).await;
    h.chat.send(&bob, room, text("from bob")).await.unwrap();

    identity::testing::suspend(&db, bob.id).await;

    // Suspensions are platform moderation (FR-02.10), not the room's: unchanged.
    assert_eq!(seen(&h, &ada, room).await, []);
}

// SEC-CHAT-16: an open room reads again after a block, without being told why

/// The rooms of the `chat.room_changed` frames waiting in `phone`, in order.
fn changed_rooms(phone: &mut realtime::Connection) -> Vec<String> {
    frames(phone)
        .into_iter()
        .filter(|frame| frame.kind == "chat.room_changed")
        .map(|frame| frame.data["room"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_block_asks_both_sides_open_shared_rooms_to_read_again(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let shared = private_room(&h.chat, &cem, &[&ada, &bob]).await;
    // A room bob is in without ada changes nothing.
    private_room(&h.chat, &cem, &[&bob]).await;
    let (mut ada_phone, mut bob_phone, mut cem_phone) =
        (h.connect(&ada), h.connect(&bob), h.connect(&cem));
    for (actor, phone) in [(&ada, &ada_phone), (&bob, &bob_phone), (&cem, &cem_phone)] {
        h.chat.subscribe_rooms(actor, phone.id()).await.unwrap();
    }
    identity::testing::block(&db, ada.id, bob.id).await;

    h.chat
        .handle_event(&DomainEvent::UserBlocked {
            blocker: ada.id,
            blocked: bob.id,
        })
        .await
        .unwrap();

    // The frame says only that the room changed, as on a join or a rename: nothing names the
    // block, and it goes only to the two of them, for the rooms they share.
    assert_eq!(changed_rooms(&mut bob_phone), [shared.0.to_string()]);
    assert_eq!(changed_rooms(&mut ada_phone), [shared.0.to_string()]);
    assert!(frames(&mut cem_phone).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn other_events_and_a_block_without_shared_rooms_send_nothing(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (user(&db).await, user(&db).await, user(&db).await);
    private_room(&h.chat, &cem, &[&bob]).await;
    let mut bob_phone = h.connect(&bob);
    h.chat.subscribe_rooms(&bob, bob_phone.id()).await.unwrap();

    h.chat
        .handle_event(&DomainEvent::UserBlocked {
            blocker: ada.id,
            blocked: bob.id,
        })
        .await
        .unwrap();
    h.chat
        .handle_event(&DomainEvent::UserSuspended { user: ada.id })
        .await
        .unwrap();

    assert!(frames(&mut bob_phone).is_empty());
}
