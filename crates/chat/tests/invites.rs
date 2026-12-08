//! Invite codes of private rooms (FR-11.3, FR-11.4, design D3 and D4). Each test gets a fresh
//! database with every migration applied.

mod common;

use chat::{INVITE_VALID_DAYS, RoomRole, testing};
use common::*;
use sqlx::PgPool;

const ALPHABET: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_creates_a_code_valid_for_7_days(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&moderator]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;

    let invite = h.chat.create_invite(&moderator, room).await.unwrap();

    assert_eq!(invite.room, room);
    assert_eq!(invite.code.len(), 8);
    assert!(
        invite.code.chars().all(|c| ALPHABET.contains(c)),
        "{}",
        invite.code
    );
    assert!(invite.expires_at.ends_with('Z'), "{}", invite.expires_at);
    let days: i32 = sqlx::query_scalar(
        "SELECT extract(day FROM expires_at - created_at)::int FROM chat.invites",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(days, INVITE_VALID_DAYS);
    assert_eq!(h.chat.invites(&owner, room).await.unwrap(), vec![invite]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_valid_code_lets_a_user_join_and_is_entered_in_any_case(db: PgPool) {
    let h = harness(&db);
    let (owner, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    let typed = format!("  {}\n", invite.code.to_lowercase());

    let joined = h.chat.join_with_code(&deniz, IP, &typed).await.unwrap();
    let again = h
        .chat
        .join_with_code(&deniz, IP, &invite.code)
        .await
        .unwrap();

    assert_eq!(joined.room, room);
    assert_eq!(joined.role, RoomRole::Member);
    assert_eq!(joined, again);
    assert_eq!(
        h.chat.members(room).await.unwrap(),
        vec![owner.id, deniz.id]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_expired_and_revoked_codes_are_all_invalid(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let expired = h.chat.create_invite(&owner, room).await.unwrap();
    let revoked = h.chat.create_invite(&owner, room).await.unwrap();
    sqlx::query("UPDATE chat.invites SET expires_at = now() - interval '1 second' WHERE code = $1")
        .bind(&expired.code)
        .execute(&db)
        .await
        .unwrap();
    h.chat
        .revoke_invite(&owner, room, &revoked.code)
        .await
        .unwrap();

    for code in ["ABCD2345", "not a code", "", &expired.code, &revoked.code] {
        assert_invalid(
            h.chat.join_with_code(&user(&db).await, IP, code).await,
            "Invalid invite code",
        );
    }
    assert_eq!(h.chat.invites(&owner, room).await.unwrap(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_user_is_told_only_that_the_code_is_invalid(db: PgPool) {
    let h = harness(&db);
    let (owner, troll) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&troll]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    h.chat.remove_member(&owner, room, troll.id).await.unwrap();

    assert_invalid(
        h.chat.join_with_code(&troll, IP, &invite.code).await,
        "Invalid invite code",
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_code_of_a_closed_room_is_invalid(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    testing::close(&h.chat, room).await;

    assert_invalid(
        h.chat
            .join_with_code(&user(&db).await, IP, &invite.code)
            .await,
        "Invalid invite code",
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_full_room_refuses_a_valid_code(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let members = users(&db, 99).await;
    let refs: Vec<_> = members.iter().collect();
    let room = private_room(&h.chat, &owner, &refs).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();

    assert_conflict(
        h.chat
            .join_with_code(&user(&db).await, IP, &invite.code)
            .await,
        "room is full",
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_owner_and_room_moderators_of_a_private_room_manage_codes(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let private = private_room(&h.chat, &owner, &[&member]).await;
    let public = public_room(&h.chat, &owner, &[]).await;

    assert_forbidden(h.chat.create_invite(&member, private).await);
    assert_forbidden(h.chat.invites(&member, private).await);
    assert_forbidden(h.chat.revoke_invite(&member, private, "ABCD2345").await);
    assert_not_found(h.chat.create_invite(&user(&db).await, private).await);
    assert_invalid(
        h.chat.create_invite(&owner, public).await,
        "Only private rooms",
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn revoking_twice_or_an_unknown_code_is_harmless(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();

    h.chat
        .revoke_invite(&owner, room, &invite.code)
        .await
        .unwrap();
    h.chat
        .revoke_invite(&owner, room, &invite.code)
        .await
        .unwrap();
    h.chat
        .revoke_invite(&owner, room, "nonsense")
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn joining_with_a_code_starts_the_room_frames(db: PgPool) {
    let h = harness(&db);
    let (owner, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    let mut phone = h.connect(&deniz);

    h.chat
        .join_with_code(&deniz, IP, &invite.code)
        .await
        .unwrap();
    h.chat.send(&owner, room, text("welcome")).await.unwrap();

    assert_eq!(kinds(&frames(&mut phone)), vec!["chat.message"]);
}
