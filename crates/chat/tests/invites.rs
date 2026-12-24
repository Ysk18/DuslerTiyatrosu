//! Invite codes of private rooms (FR-11.3, FR-11.4, design D3 and D4). Each test gets a fresh
//! database with every migration applied.

mod common;

use chat::{INVITE_VALID_DAYS, InviteEnd, RoomRole, testing};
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

// Earlier codes (BG-CHAT-08)

/// Ends `code` `ago` (an SQL interval) before now, as if it had expired then.
async fn expire(db: &PgPool, code: &str, ago: &str) {
    sqlx::query("UPDATE chat.invites SET expires_at = now() - $2::interval WHERE code = $1")
        .bind(code)
        .bind(ago)
        .execute(db)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn revoked_and_expired_codes_are_listed_newest_first(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&moderator]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;
    let expired = h.chat.create_invite(&owner, room).await.unwrap().code;
    let revoked = h.chat.create_invite(&owner, room).await.unwrap().code;
    let revoked_late = h.chat.create_invite(&owner, room).await.unwrap().code;
    expire(&db, &expired, "1 day").await;
    h.chat.revoke_invite(&owner, room, &revoked).await.unwrap();
    // Revoked now, but it had expired two days ago: it ended when it expired.
    h.chat
        .revoke_invite(&owner, room, &revoked_late)
        .await
        .unwrap();
    expire(&db, &revoked_late, "2 days").await;

    let earlier = h.chat.earlier_invites(&moderator, room).await.unwrap();

    let codes: Vec<_> = earlier
        .iter()
        .map(|invite| (invite.code.as_str(), invite.ended))
        .collect();
    assert_eq!(
        codes,
        [
            (revoked.as_str(), InviteEnd::Revoked),
            (expired.as_str(), InviteEnd::Expired),
            (revoked_late.as_str(), InviteEnd::Expired),
        ]
    );
    assert!(earlier.iter().all(|invite| invite.room == room));
    assert!(earlier.iter().all(|invite| invite.ended_at.ends_with('Z')));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn codes_ended_over_30_days_ago_are_left_out(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let recent = h.chat.create_invite(&owner, room).await.unwrap().code;
    let old = h.chat.create_invite(&owner, room).await.unwrap().code;
    expire(&db, &recent, "29 days").await;
    expire(&db, &old, "31 days").await;

    let earlier = h.chat.earlier_invites(&owner, room).await.unwrap();

    assert_eq!(earlier.len(), 1);
    assert_eq!(earlier[0].code, recent);
}

/// The list is bounded (design D13): a busy room shows its 20 newest earlier codes.
#[sqlx::test(migrations = "../../db/migrations")]
async fn at_most_20_earlier_codes_are_listed(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    sqlx::query(
        "INSERT INTO chat.invites (code, room_id, created_by, expires_at)
         SELECT 'ABCDEF' || substr('ABCDEFGHJKLMNPQRSTUVWXYZ', n, 1) || 'A', $1, $2,
                now() - make_interval(hours => n)
           FROM generate_series(1, 21) n",
    )
    .bind(room.0)
    .bind(owner.id.0)
    .execute(&db)
    .await
    .unwrap();

    let earlier = h.chat.earlier_invites(&owner, room).await.unwrap();

    assert_eq!(earlier.len(), 20);
    assert_eq!(earlier[0].code, "ABCDEFAA", "the newest is kept");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn active_codes_are_not_earlier_codes(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    h.chat.create_invite(&owner, room).await.unwrap();

    assert_eq!(h.chat.earlier_invites(&owner, room).await.unwrap(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_cannot_read_earlier_codes(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&member]).await;

    assert_forbidden(h.chat.earlier_invites(&member, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn non_members_get_not_found(db: PgPool) {
    let h = harness(&db);
    let room = private_room(&h.chat, &user(&db).await, &[]).await;

    assert_not_found(h.chat.earlier_invites(&user(&db).await, room).await);
}
