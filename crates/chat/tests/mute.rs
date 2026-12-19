//! Muting the counters of a room (BG-CHAT-12): a switch of one member, which ends with the
//! membership. A muted private conversation sends its member no message notice.

mod common;

use chat::testing;
use common::*;
use kernel::{Actor, DomainEvent, RoomId, UserId};
use sqlx::PgPool;

/// Whether `actor` has muted `room`, as the room list and the room itself say.
async fn muted(h: &Harness, actor: &Actor, room: RoomId) -> bool {
    let rooms = h.chat.my_rooms(actor).await.unwrap();
    let listed = rooms.iter().find(|row| row.id == room).expect("listed");
    let details = h.chat.room(actor, room).await.unwrap();
    assert_eq!(listed.muted, details.muted);
    details.muted
}

/// Who the direct message events published so far are for.
fn recipients(h: &mut Harness) -> Vec<UserId> {
    let events = h.published().into_iter();
    events
        .filter_map(|event| match event {
            DomainEvent::DirectMessageSent { recipient, .. } => Some(recipient),
            _ => None,
        })
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_mutes_and_unmutes_a_room(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    assert!(!muted(&h, &deniz, room).await);

    for _ in 0..2 {
        h.chat.set_muted(&deniz, room, true).await.unwrap();
        assert!(muted(&h, &deniz, room).await, "twice is fine");
    }
    h.chat.send(&ada, room, text("hello")).await.unwrap();
    let rooms = h.chat.my_rooms(&deniz).await.unwrap();
    assert_eq!(rooms[0].unread, 1, "the row keeps its own counter");

    for _ in 0..2 {
        h.chat.set_muted(&deniz, room, false).await.unwrap();
        assert!(!muted(&h, &deniz, room).await);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn muting_is_per_member(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let other = private_room(&h.chat, &ada, &[&deniz]).await;

    h.chat.set_muted(&deniz, room, true).await.unwrap();

    assert!(muted(&h, &deniz, room).await);
    assert!(!muted(&h, &ada, room).await);
    assert!(!muted(&h, &deniz, other).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_muted_conversation_sends_no_direct_message_event(db: PgPool) {
    let mut h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;
    h.chat.set_muted(&deniz, room, true).await.unwrap();

    h.chat.send(&ada, room, text("hello")).await.unwrap();

    let events = h.published();
    assert!(
        matches!(events[..], [DomainEvent::MessageSent { .. }]),
        "{events:?}"
    );
    h.chat.set_muted(&deniz, room, false).await.unwrap();
    h.chat.send(&ada, room, text("again")).await.unwrap();
    assert_eq!(recipients(&mut h), [deniz.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_other_side_of_a_muted_conversation_still_hears(db: PgPool) {
    let mut h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;
    h.chat.set_muted(&deniz, room, true).await.unwrap();

    h.chat.send(&deniz, room, text("hello")).await.unwrap();

    assert_eq!(recipients(&mut h), [ada.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_non_member_cannot_mute(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &ada, &[]).await;
    assert_not_found(h.chat.set_muted(&deniz, room, true).await);

    let conversation = testing::conversation(&h.chat, ada.id, deniz.id).await;
    identity::testing::block(&db, ada.id, deniz.id).await;
    assert_not_found(h.chat.set_muted(&deniz, conversation, true).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn leaving_ends_the_mute(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &ada, &[&deniz]).await;
    h.chat.set_muted(&deniz, room, true).await.unwrap();
    assert!(muted(&h, &deniz, room).await);

    h.chat.leave_room(&deniz, room).await.unwrap();
    h.chat.join_public_room(&deniz, room).await.unwrap();

    assert!(!muted(&h, &deniz, room).await);
}
