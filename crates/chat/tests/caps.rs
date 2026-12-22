//! Caps that keep every chat list bounded (design D13; `docs/security.md` SEC-CHAT-04): a user
//! is in at most 100 rooms, a room has at most 10 active invite codes, and the removals come in
//! pages of 50.

mod common;

use chat::{RoomKind, testing};
use common::*;
use sqlx::PgPool;

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_is_in_at_most_100_rooms(db: PgPool) {
    let h = harness(&db);
    let (owner, ada) = (user(&db).await, user(&db).await);
    let mut rooms = Vec::new();
    for _ in 0..100 {
        rooms.push(testing::room(&h.chat, RoomKind::Private, owner.id, &[ada.id]).await);
    }
    let public = public_room(&h.chat, &owner, &[]).await;
    let private = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, private).await.unwrap();

    assert_conflict(
        h.chat.create_room(&ada, new_private_room("One more")).await,
        "100 rooms",
    );
    assert_conflict(h.chat.join_public_room(&ada, public).await, "100 rooms");
    assert_conflict(
        h.chat.join_with_code(&ada, IP, &invite.code).await,
        "100 rooms",
    );
    assert_eq!(h.chat.my_rooms(&ada).await.unwrap().len(), 100);

    h.chat.leave_room(&ada, rooms[0]).await.unwrap();
    h.chat.join_public_room(&ada, public).await.unwrap();
}

/// SR-44 (#297): a match can open a conversation without the other side's choice, so
/// conversations never use up the 100 rooms.
#[sqlx::test(migrations = "../../db/migrations")]
async fn conversations_do_not_use_up_the_100_rooms(db: PgPool) {
    let h = harness(&db);
    let (owner, ada) = (user(&db).await, user(&db).await);
    for other in users(&db, 3).await {
        testing::conversation(&h.chat, ada.id, other.id).await;
    }
    for _ in 0..99 {
        testing::room(&h.chat, RoomKind::Private, owner.id, &[ada.id]).await;
    }

    h.chat
        .create_room(&ada, new_private_room("Room 100"))
        .await
        .unwrap();
    assert_eq!(h.chat.my_rooms(&ada).await.unwrap().len(), 103);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn rooms_that_closed_do_not_count(db: PgPool) {
    let h = harness(&db);
    let (owner, ada) = (user(&db).await, user(&db).await);
    for n in 0..100 {
        let room = testing::room(&h.chat, RoomKind::Private, owner.id, &[ada.id]).await;
        if n == 0 {
            testing::close(&h.chat, room).await;
        }
    }

    h.chat
        .create_room(&ada, new_private_room("Room 100"))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_has_at_most_10_active_invite_codes(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let mut codes = Vec::new();
    for _ in 0..10 {
        codes.push(h.chat.create_invite(&owner, room).await.unwrap().code);
    }

    assert_conflict(h.chat.create_invite(&owner, room).await, "Revoke one");
    assert_eq!(h.chat.invites(&owner, room).await.unwrap().len(), 10);

    h.chat.revoke_invite(&owner, room, &codes[0]).await.unwrap();
    h.chat.create_invite(&owner, room).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removed_users_come_in_pages_of_50_newest_first(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let removed = users(&db, 51).await;
    let ids: Vec<_> = removed.iter().map(|user| user.id).collect();
    let room = testing::room(&h.chat, RoomKind::Private, owner.id, &ids).await;
    for user in &removed {
        h.chat.remove_member(&owner, room, user.id).await.unwrap();
    }

    let users = |removals: Vec<chat::Removal>| -> Vec<_> {
        removals.into_iter().map(|removal| removal.user).collect()
    };
    let first = users(h.chat.removed_users(&owner, room, 0).await.unwrap());
    let second = users(h.chat.removed_users(&owner, room, 1).await.unwrap());

    let newest_first: Vec<_> = ids.iter().rev().copied().collect();
    assert_eq!(first, newest_first[..50]);
    assert_eq!(second, newest_first[50..]);
}
