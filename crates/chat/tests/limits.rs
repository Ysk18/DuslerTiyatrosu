//! Rate limits of the chat use cases (design D12; `docs/security.md` SEC-CHAT-03): everything a
//! user can create again and again has a limit. A refusal is `RateLimited` (429 with
//! `Retry-After`) and is not counted.

mod common;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use chat::testing;
use common::*;
use kernel::AppError;
use sqlx::PgPool;

fn assert_limited<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::RateLimited { retry_after_secs }) if retry_after_secs > 0),
        "expected RateLimited, got {result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_sends_at_most_30_messages_a_minute(db: PgPool) {
    let h = harness(&db);
    let (ada, bora) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bora]).await;
    for n in 0..30 {
        h.chat
            .send(&ada, room, text(&format!("#{n}")))
            .await
            .unwrap();
    }

    assert_limited(h.chat.send(&ada, room, text("one more")).await);
    h.chat.send(&bora, room, text("my turn")).await.unwrap();
    assert_eq!(
        count(&db, "SELECT count(*) FROM chat.messages").await,
        31,
        "the refused message is not stored"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_creates_at_most_10_rooms_a_day(db: PgPool) {
    let h = harness(&db);
    let (ada, bora) = (user(&db).await, user(&db).await);
    for n in 0..10 {
        h.chat
            .create_room(&ada, new_private_room(&format!("Room {n}")))
            .await
            .unwrap();
    }

    assert_limited(h.chat.create_room(&ada, new_private_room("Room 10")).await);
    h.chat
        .create_room(&bora, new_private_room("Bora's room"))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_creates_at_most_20_invite_codes_a_day(db: PgPool) {
    let h = harness(&db);
    let (ada, bora) = (user(&db).await, user(&db).await);
    // Three rooms: a room has at most 10 active codes (tests/caps.rs).
    let rooms = [
        private_room(&h.chat, &ada, &[]).await,
        private_room(&h.chat, &ada, &[]).await,
        private_room(&h.chat, &ada, &[]).await,
    ];
    let other = private_room(&h.chat, &bora, &[]).await;
    for n in 0..20 {
        h.chat.create_invite(&ada, rooms[n / 10]).await.unwrap();
    }

    assert_limited(h.chat.create_invite(&ada, rooms[2]).await);
    h.chat.create_invite(&bora, other).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_joins_public_rooms_at_most_30_times_an_hour(db: PgPool) {
    let h = harness(&db);
    let (ada, bora, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &ada, &[]).await;
    // A loop of join and leave: every leave would announce the change to the room.
    for _ in 0..30 {
        h.chat.join_public_room(&bora, room).await.unwrap();
        h.chat.leave_room(&bora, room).await.unwrap();
    }

    assert_limited(h.chat.join_public_room(&bora, room).await);
    h.chat.join_public_room(&cem, room).await.unwrap();
    assert_eq!(
        count(&db, "SELECT count(*) FROM chat.members").await,
        2,
        "the refused join adds no member"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ten_wrong_invite_codes_an_hour_stop_a_user_from_trying_more(db: PgPool) {
    let h = harness(&db);
    let (owner, ada, bora) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    for _ in 0..10 {
        assert_invalid(
            h.chat.join_with_code(&ada, IP, "WRONGCOD").await,
            "Invalid invite code",
        );
    }

    assert_limited(h.chat.join_with_code(&ada, IP, &invite.code).await);
    h.chat
        .join_with_code(&bora, IP, &invite.code)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn valid_invite_codes_do_not_count_as_wrong_ones(db: PgPool) {
    let h = harness(&db);
    let (owner, ada) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    for _ in 0..9 {
        let _ = h.chat.join_with_code(&ada, IP, "WRONGCOD").await;
    }
    for _ in 0..5 {
        h.chat.join_with_code(&ada, IP, &invite.code).await.unwrap();
    }

    assert_invalid(
        h.chat.join_with_code(&ada, IP, "WRONGCOD").await,
        "Invalid invite code",
    );
    assert_limited(h.chat.join_with_code(&ada, IP, &invite.code).await);
}

/// SR-17: every mark and every removal brings the author a notice and the room a frame, so a
/// loop of the two would flood them.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_changes_spoiler_marks_at_most_30_times_an_hour(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator, author) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&moderator, &author]).await;
    testing::set_role(&h.chat, room, moderator.id, chat::RoomRole::Moderator).await;
    let message = h
        .chat
        .send(&author, room, text("he dies"))
        .await
        .unwrap()
        .id;
    for _ in 0..15 {
        h.chat.mark_spoiler(&owner, room, message).await.unwrap();
        h.chat.unmark_spoiler(&owner, room, message).await.unwrap();
    }

    assert_limited(h.chat.mark_spoiler(&owner, room, message).await);
    assert_limited(h.chat.unmark_spoiler(&owner, room, message).await);
    assert_eq!(
        count(&db, "SELECT count(*) FROM chat.spoiler_marks").await,
        0,
        "the refused mark is not stored"
    );
    h.chat
        .mark_spoiler(&moderator, room, message)
        .await
        .unwrap();
}

/// Every edit of a room makes each member with the room open read it again (#466), so a loop of
/// edits is limited. Every call counts, also one that changes nothing.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_owner_edits_rooms_at_most_20_times_an_hour(db: PgPool) {
    let h = harness(&db);
    let (ada, bora) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &ada, &[]).await;
    let other = public_room(&h.chat, &bora, &[]).await;
    for round in 0..20 {
        h.chat
            .edit_room(&ada, room, &format!("Late shows {round}"), None)
            .await
            .unwrap();
    }

    assert_limited(h.chat.edit_room(&ada, room, "One more", None).await);
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM chat.rooms WHERE name = 'One more'"
        )
        .await,
        0,
        "the refused edit is not stored"
    );
    h.chat
        .edit_room(&bora, other, "Early shows", None)
        .await
        .unwrap();
}

/// Appointing and dismissing a room moderator tells the open room each time (#466), so a loop
/// of the two is limited like spoiler marks (SR-17).
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_owner_changes_room_roles_at_most_30_times_an_hour(db: PgPool) {
    let h = harness(&db);
    let (ada, member, bora, other_member) = (
        user(&db).await,
        user(&db).await,
        user(&db).await,
        user(&db).await,
    );
    let room = public_room(&h.chat, &ada, &[&member]).await;
    let other = public_room(&h.chat, &bora, &[&other_member]).await;
    for _ in 0..15 {
        h.chat
            .set_room_role(&ada, room, member.id, chat::RoomRole::Moderator)
            .await
            .unwrap();
        h.chat
            .set_room_role(&ada, room, member.id, chat::RoomRole::Member)
            .await
            .unwrap();
    }

    assert_limited(
        h.chat
            .set_room_role(&ada, room, member.id, chat::RoomRole::Moderator)
            .await,
    );
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM chat.members WHERE role = 'moderator'"
        )
        .await,
        0,
        "the refused appointment is not stored"
    );
    h.chat
        .set_room_role(&bora, other, other_member.id, chat::RoomRole::Moderator)
        .await
        .unwrap();
}

/// SR-46: every attempt is counted before the code is looked up, so attempts that run at the
/// same time cannot all pass a check that only counts them after the lookup.
#[sqlx::test(migrations = "../../db/migrations")]
async fn parallel_wrong_invite_codes_never_exceed_the_failure_limit(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let mut attempts = tokio::task::JoinSet::new();
    for n in 0..15u8 {
        let chat = h.chat.clone();
        // A different address each, so only the limit per user can refuse.
        let ip = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 100 + n));
        // Well formed, so it is looked up: the lookup is where the attempts overlap.
        attempts.spawn(async move { chat.join_with_code(&ada, ip, "WRNGCDE2").await });
    }
    let (mut looked_up, mut limited) = (0, 0);
    while let Some(result) = attempts.join_next().await {
        match result.unwrap() {
            Err(AppError::Validation(_)) => looked_up += 1,
            Err(AppError::RateLimited { .. }) => limited += 1,
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!((looked_up, limited), (10, 5));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn one_address_tries_at_most_30_wrong_invite_codes_an_hour(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    // Three accounts with 10 wrong codes each, the most each may try.
    let accounts = users(&db, 4).await;
    for account in &accounts[..3] {
        for _ in 0..10 {
            assert_invalid(
                h.chat.join_with_code(account, IP, "WRONGCOD").await,
                "Invalid invite code",
            );
        }
    }

    assert_limited(h.chat.join_with_code(&accounts[3], IP, &invite.code).await);
    let elsewhere = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7));
    h.chat
        .join_with_code(&accounts[3], elsewhere, &invite.code)
        .await
        .unwrap();
}

/// SR-35 (#288, promised in the #435 review): the per-address limit counts by the same key as
/// identity's per-IP rules. One host usually owns a whole IPv6 /64, so its addresses share the 30
/// wrong codes; another /64 has its own.
#[sqlx::test(migrations = "../../db/migrations")]
async fn one_ipv6_64_shares_the_30_wrong_invite_codes(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    let host = |last: u16| IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 7, 1, 0, 0, 0, last));
    let accounts = users(&db, 4).await;
    for (n, account) in accounts[..3].iter().enumerate() {
        for k in 0..10u16 {
            // A new address of the same /64 for every attempt.
            let ip = host(n as u16 * 100 + k + 1);
            assert_invalid(
                h.chat.join_with_code(account, ip, "WRONGCOD").await,
                "Invalid invite code",
            );
        }
    }

    assert_limited(
        h.chat
            .join_with_code(&accounts[3], host(999), &invite.code)
            .await,
    );
    let other_64 = IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 7, 2, 0, 0, 0, 1));
    h.chat
        .join_with_code(&accounts[3], other_64, &invite.code)
        .await
        .unwrap();
}

/// SR-48: users behind one shared address (a campus network) all join with a valid code; only
/// wrong codes use up the address's attempts.
#[sqlx::test(migrations = "../../db/migrations")]
async fn valid_invite_codes_do_not_use_up_the_address(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    let accounts = users(&db, 35).await;
    for account in &accounts {
        h.chat
            .join_with_code(account, IP, &invite.code)
            .await
            .unwrap();
    }
    // A member who uses the code again gets the membership; that is not a wrong code either.
    for _ in 0..5 {
        h.chat
            .join_with_code(&accounts[0], IP, &invite.code)
            .await
            .unwrap();
    }

    assert_invalid(
        h.chat.join_with_code(&owner, IP, "WRONGCOD").await,
        "Invalid invite code",
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn idle_limit_keys_are_forgotten(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = testing::room(&h.chat, chat::RoomKind::Private, ada.id, &[]).await;
    h.chat.send(&ada, room, text("hi")).await.unwrap();

    // Keys with an attempt inside the window stay; the hourly job calls this.
    h.chat.retain_recent_limits();
    for _ in 0..29 {
        h.chat.send(&ada, room, text("again")).await.unwrap();
    }
    assert_limited(h.chat.send(&ada, room, text("over")).await);
}
