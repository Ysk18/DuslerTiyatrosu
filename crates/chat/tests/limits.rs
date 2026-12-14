//! Rate limits of the chat use cases (design D12; `docs/security.md` SEC-CHAT-03): everything a
//! user can create again and again has a limit. A refusal is `RateLimited` (429 with
//! `Retry-After`) and is not counted.

mod common;

use std::net::{IpAddr, Ipv4Addr};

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

#[sqlx::test(migrations = "../../db/migrations")]
async fn one_address_tries_at_most_30_invite_codes_an_hour(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    let accounts = users(&db, 31).await;
    for account in &accounts[..30] {
        h.chat
            .join_with_code(account, IP, &invite.code)
            .await
            .unwrap();
    }

    assert_limited(h.chat.join_with_code(&accounts[30], IP, &invite.code).await);
    let elsewhere = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7));
    h.chat
        .join_with_code(&accounts[30], elsewhere, &invite.code)
        .await
        .unwrap();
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
