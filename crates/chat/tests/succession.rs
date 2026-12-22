//! Who inherits a room when its owner leaves or deletes their account (FR-11.7; SR-41 #294,
//! SR-42 #295): a public room passes only to a verified member, otherwise it becomes private,
//! and a suspended member inherits only when nobody else can.

mod common;

use chat::{RoomKind, RoomRole, testing};
use common::*;
use kernel::{Actor, RoomId};
use sqlx::PgPool;

/// A public room of a verified owner, joined by `members` one after the other (so the first
/// is the longest-standing).
async fn public_room_joined_by(h: &Harness, db: &PgPool, members: &[&Actor]) -> (Actor, RoomId) {
    let owner = user(db).await;
    let room = testing::room(&h.chat, RoomKind::Public, owner.id, &[]).await;
    for member in members {
        h.chat.join_public_room(member, room).await.unwrap();
    }
    (owner, room)
}

async fn role(h: &Harness, actor: &Actor, room: RoomId) -> RoomRole {
    h.chat.room(actor, room).await.unwrap().role
}

async fn kind(h: &Harness, actor: &Actor, room: RoomId) -> RoomKind {
    h.chat.room(actor, room).await.unwrap().kind
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_public_room_passes_to_the_longest_standing_verified_member(db: PgPool) {
    let h = harness(&db);
    let (moderator, member, verified) = (user(&db).await, user(&db).await, user(&db).await);
    verify(&db, &verified).await;
    let (owner, room) = public_room_joined_by(&h, &db, &[&moderator, &member, &verified]).await;
    h.chat
        .set_room_role(&owner, room, moderator.id, RoomRole::Moderator)
        .await
        .unwrap();

    h.chat.leave_room(&owner, room).await.unwrap();

    assert_eq!(role(&h, &verified, room).await, RoomRole::Owner);
    assert_eq!(role(&h, &moderator, room).await, RoomRole::Moderator);
    assert_eq!(kind(&h, &verified, room).await, RoomKind::Public);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_public_room_without_a_verified_member_becomes_private(db: PgPool) {
    let h = harness(&db);
    let (member, moderator) = (user(&db).await, user(&db).await);
    let (owner, room) = public_room_joined_by(&h, &db, &[&member, &moderator]).await;
    h.chat
        .set_room_role(&owner, room, moderator.id, RoomRole::Moderator)
        .await
        .unwrap();

    h.chat.leave_room(&owner, room).await.unwrap();

    assert_eq!(role(&h, &moderator, room).await, RoomRole::Owner);
    assert_eq!(kind(&h, &moderator, room).await, RoomKind::Private);
    // Gone from Discover: nobody can join it without an invite code now.
    assert_not_found(h.chat.public_room(room).await);
    assert_not_found(h.chat.join_public_room(&user(&db).await, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_member_does_not_inherit_a_room(db: PgPool) {
    let h = harness(&db);
    let (moderator, member) = (user(&db).await, user(&db).await);
    let (owner, room) = public_room_joined_by(&h, &db, &[&moderator, &member]).await;
    h.chat
        .set_room_role(&owner, room, moderator.id, RoomRole::Moderator)
        .await
        .unwrap();
    verify(&db, &moderator).await;
    verify(&db, &member).await;
    identity::testing::suspend(&db, moderator.id).await;

    h.chat.leave_room(&owner, room).await.unwrap();

    assert_eq!(role(&h, &member, room).await, RoomRole::Owner);
    assert_eq!(kind(&h, &member, room).await, RoomKind::Public);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_owner_is_shown_the_successor_the_same_rule_picks(db: PgPool) {
    let h = harness(&db);
    let (member, verified) = (user(&db).await, user(&db).await);
    verify(&db, &verified).await;
    let (owner, room) = public_room_joined_by(&h, &db, &[&member, &verified]).await;

    let details = h.chat.room(&owner, room).await.unwrap();

    assert_eq!(details.successor.map(|person| person.id), Some(verified.id));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_owners_public_room_passes_to_a_verified_member(db: PgPool) {
    let h = harness(&db);
    let (member, verified) = (user(&db).await, user(&db).await);
    verify(&db, &verified).await;
    let (owner, room) = public_room_joined_by(&h, &db, &[&member, &verified]).await;

    delete_account(&db, &h, &owner).await;

    assert_eq!(role(&h, &verified, room).await, RoomRole::Owner);
    assert_eq!(kind(&h, &verified, room).await, RoomKind::Public);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_owners_public_room_without_a_verified_member_becomes_private(db: PgPool) {
    let h = harness(&db);
    let member = user(&db).await;
    let (owner, room) = public_room_joined_by(&h, &db, &[&member]).await;

    delete_account(&db, &h, &owner).await;

    assert_eq!(role(&h, &member, room).await, RoomRole::Owner);
    assert_eq!(kind(&h, &member, room).await, RoomKind::Private);
}
