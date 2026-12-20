//! Private conversations (FR-11.12, design D16): opened with "Message" between two matched users,
//! one per pair, and the same one from either side.

mod common;

use chat::{Membership, RoomKind, RoomRole, testing};
use common::*;
use sqlx::PgPool;

const LIMIT_TEXT: &str = "A private conversation can't be opened while one of you is in 100 rooms.";

#[sqlx::test(migrations = "../../db/migrations")]
async fn matched_users_open_one_conversation_that_both_are_in(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    h.matched(&ada, &deniz).await;

    let opened = h.chat.open_conversation(&ada, deniz.id).await.unwrap();

    assert!(opened.created);
    assert_eq!(
        opened.membership,
        Membership {
            room: opened.membership.room,
            kind: RoomKind::Direct,
            role: RoomRole::Member,
        }
    );
    for (me, other) in [(&ada, &deniz), (&deniz, &ada)] {
        let rooms = h.chat.my_rooms(me).await.unwrap();
        assert_eq!(rooms.len(), 1);
        assert_eq!(rooms[0].id, opened.membership.room);
        assert_eq!(rooms[0].kind, RoomKind::Direct);
        assert_eq!(rooms[0].other, Some(other.id));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn opening_again_from_either_side_gives_the_same_conversation(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    h.matched(&ada, &deniz).await;
    let first = h.chat.open_conversation(&ada, deniz.id).await.unwrap();

    let again = h.chat.open_conversation(&ada, deniz.id).await.unwrap();
    let other_side = h.chat.open_conversation(&deniz, ada.id).await.unwrap();

    assert!(!again.created);
    assert!(!other_side.created);
    assert_eq!(again.membership.room, first.membership.room);
    assert_eq!(other_side.membership.room, first.membership.room);
    assert_eq!(h.chat.my_rooms(&ada).await.unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_conversation_testing_helper_makes_is_found_too(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    h.matched(&ada, &deniz).await;
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;

    let opened = h.chat.open_conversation(&deniz, ada.id).await.unwrap();

    assert!(!opened.created);
    assert_eq!(opened.membership.room, room);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_names_the_other_person(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (h.account("ada").await, h.account("deniz").await);
    let conversation = testing::conversation(&h.chat, ada.id, deniz.id).await;
    let group = private_room(&h.chat, &ada, &[&deniz]).await;

    for (me, name) in [(&ada, "deniz"), (&deniz, "ada")] {
        let other = h.chat.room(me, conversation).await.unwrap().other;
        assert_eq!(other.expect("the other person").username, name);
    }
    let group = h.chat.room(&ada, group).await.unwrap();
    assert_eq!(group.other, None, "a group room has no other person");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_matched_users_can_open_one(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz, cem) = (user(&db).await, user(&db).await, user(&db).await);
    // A request that waits for an answer is not a match.
    h.recommender.request_match(&ada, deniz.id).await.unwrap();

    assert_not_found(h.chat.open_conversation(&ada, deniz.id).await);
    assert_not_found(h.chat.open_conversation(&deniz, ada.id).await);
    assert_not_found(h.chat.open_conversation(&ada, cem.id).await);
    assert_not_found(
        h.chat
            .open_conversation(&ada, kernel::UserId(uuid::Uuid::now_v7()))
            .await,
    );
    assert!(h.chat.my_rooms(&ada).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_with_yourself_is_refused(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;

    assert_invalid(h.chat.open_conversation(&ada, ada.id).await, "yourself");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_match_cannot_be_messaged(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    h.matched(&ada, &deniz).await;
    identity::testing::suspend(&db, deniz.id).await;

    assert_not_found(h.chat.open_conversation(&ada, deniz.id).await);
}

// The room limit (design D13): a conversation counts as one of the 100 rooms of each user.

#[sqlx::test(migrations = "../../db/migrations")]
async fn nobody_at_100_rooms_gets_a_new_conversation(db: PgPool) {
    let h = harness(&db);
    let (owner, ada, deniz) = (user(&db).await, user(&db).await, user(&db).await);
    h.matched(&ada, &deniz).await;
    for _ in 0..100 {
        testing::room(&h.chat, RoomKind::Private, owner.id, &[deniz.id]).await;
    }

    // The other user is at the limit: the same answer, from either side.
    assert_conflict(h.chat.open_conversation(&ada, deniz.id).await, LIMIT_TEXT);
    assert_conflict(h.chat.open_conversation(&deniz, ada.id).await, LIMIT_TEXT);
    assert!(h.chat.my_rooms(&ada).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_existing_conversation_opens_at_the_limit(db: PgPool) {
    let h = harness(&db);
    let (owner, ada, deniz) = (user(&db).await, user(&db).await, user(&db).await);
    h.matched(&ada, &deniz).await;
    let first = h.chat.open_conversation(&ada, deniz.id).await.unwrap();
    for _ in 0..99 {
        testing::room(&h.chat, RoomKind::Private, owner.id, &[ada.id]).await;
    }

    let again = h.chat.open_conversation(&ada, deniz.id).await.unwrap();

    assert_eq!(again.membership.room, first.membership.room);
}

// Live (FR-11.9): both users' open sockets follow the new conversation at once.

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_other_user_receives_the_first_message_live(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    h.matched(&ada, &deniz).await;
    let mut phone = h.connect(&deniz);

    let room = h.chat.open_conversation(&ada, deniz.id).await.unwrap();
    h.chat
        .send(&ada, room.membership.room, text("Saw your list. Stalker?"))
        .await
        .unwrap();

    assert_eq!(kinds(&frames(&mut phone)), vec!["chat.message"]);
}
