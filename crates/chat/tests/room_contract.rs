//! The room contract `screenings` builds on: membership, members and timeline cards.
//! See `docs/superpowers/specs/2026-11-16-chat-room-contract-design.md`.
//! Each test gets a fresh database with every migration applied.

mod common;

use chat::{ChatService, Membership, RoomCard, RoomKind, RoomRole, testing};
use kernel::{AppError, FilmEventId, MovieNightId, RoomId, SessionId, UserId};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn new_user(db: &PgPool) -> UserId {
    identity::testing::user(db).await
}

fn night() -> RoomCard {
    RoomCard::MovieNight(MovieNightId(Uuid::now_v7()))
}

fn assert_not_found<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::NotFound)),
        "expected NotFound, got {result:?}"
    );
}

/// A private room of `owner` with `members`.
async fn private_room(chat: &ChatService, owner: UserId, members: &[UserId]) -> RoomId {
    testing::room(chat, RoomKind::Private, owner, members).await
}

// ensure_member (FR-02.5, FR-11.5, FR-11.6, FR-13.11, FR-14.7)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_owner_is_a_member_with_the_owner_role(db: PgPool) {
    let chat = testing::service(db.clone());
    let owner = new_user(&db).await;
    let room = private_room(&chat, owner, &[]).await;

    assert_eq!(
        chat.ensure_member(owner, room).await.unwrap(),
        Membership {
            room,
            kind: RoomKind::Private,
            role: RoomRole::Owner,
        }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_of_a_public_room_has_the_member_role(db: PgPool) {
    let chat = testing::service(db.clone());
    let member = new_user(&db).await;
    let room = testing::room(&chat, RoomKind::Public, new_user(&db).await, &[member]).await;

    let membership = chat.ensure_member(member, room).await.unwrap();

    assert_eq!(membership.kind, RoomKind::Public);
    assert_eq!(membership.role, RoomRole::Member);
    assert!(!membership.role.can_moderate());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_may_moderate(db: PgPool) {
    let chat = testing::service(db.clone());
    let moderator = new_user(&db).await;
    let room = private_room(&chat, new_user(&db).await, &[moderator]).await;
    testing::set_role(&chat, room, moderator, RoomRole::Moderator).await;

    let membership = chat.ensure_member(moderator, room).await.unwrap();

    assert_eq!(membership.role, RoomRole::Moderator);
    assert!(membership.role.can_moderate());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_room_does_not_exist_for_a_non_member(db: PgPool) {
    let chat = testing::service(db.clone());
    let room = private_room(&chat, new_user(&db).await, &[new_user(&db).await]).await;

    assert_not_found(chat.ensure_member(new_user(&db).await, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn room_access_answers_like_ensure_member(db: PgPool) {
    // For other areas' moderation sources, which must not hold a ChatService (dev log
    // 2026-11-22).
    let chat = testing::service(db.clone());
    let (owner, member) = (new_user(&db).await, new_user(&db).await);
    let room = private_room(&chat, owner, &[member]).await;
    let access = chat::RoomAccess::new(&chat);

    assert_eq!(
        access.ensure_member(member, room).await.unwrap(),
        chat.ensure_member(member, room).await.unwrap()
    );
    assert_not_found(access.ensure_member(new_user(&db).await, room).await);
    testing::close(&chat, room).await;
    assert_not_found(access.ensure_member(member, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn room_access_sends_another_areas_frame_and_refuses_chat_kinds(db: PgPool) {
    // Moderation sources hold `RoomAccess`, not a `ChatService`: removing a Movie Night must
    // still tell the open room. The same rule as `ChatService::broadcast`: `chat.*` is chat's.
    let h = common::harness(&db);
    let (owner, member) = (new_user(&db).await, new_user(&db).await);
    let room = private_room(&h.chat, owner, &[member]).await;
    let mut phone = h.hub.connect(member, SessionId(Uuid::now_v7()));
    h.hub.join_room(member, room);
    let access = chat::RoomAccess::new(&h.chat);
    let night = Uuid::now_v7();

    access.broadcast(room, "screenings.night_updated", &json!({ "id": night }));
    access.broadcast(room, "chat.message", &json!({ "id": night }));
    h.chat
        .broadcast(room, "chat.room_closed", &json!({ "id": night }));

    let frames = common::frames(&mut phone);
    assert_eq!(common::kinds(&frames), vec!["screenings.night_updated"]);
    assert_eq!(frames[0].data, json!({ "id": night }));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_public_room_is_not_joined_by_asking(db: PgPool) {
    let chat = testing::service(db.clone());
    let room = testing::room(&chat, RoomKind::Public, new_user(&db).await, &[]).await;

    assert_not_found(chat.ensure_member(new_user(&db).await, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_room_is_not_found(db: PgPool) {
    let chat = testing::service(db.clone());

    assert_not_found(
        chat.ensure_member(new_user(&db).await, RoomId(Uuid::now_v7()))
            .await,
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_who_left_or_was_removed_loses_access_at_once(db: PgPool) {
    let chat = testing::service(db.clone());
    let member = new_user(&db).await;
    let room = private_room(&chat, new_user(&db).await, &[member]).await;
    chat.ensure_member(member, room).await.unwrap();

    testing::remove(&chat, room, member).await;

    assert_not_found(chat.ensure_member(member, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_closed_room_does_not_exist_even_for_its_members(db: PgPool) {
    let chat = testing::service(db.clone());
    let owner = new_user(&db).await;
    let room = private_room(&chat, owner, &[]).await;

    testing::close(&chat, room).await;

    assert_not_found(chat.ensure_member(owner, room).await);
}

// Direct rooms: the private conversation of two matched users (C1, FR-11.12, FR-13.2)

#[sqlx::test(migrations = "../../db/migrations")]
async fn both_users_of_a_conversation_are_plain_members(db: PgPool) {
    let chat = testing::service(db.clone());
    let (a, b) = (new_user(&db).await, new_user(&db).await);
    let room = testing::conversation(&chat, a, b).await;

    for user in [a, b] {
        assert_eq!(
            chat.ensure_member(user, room).await.unwrap(),
            Membership {
                room,
                kind: RoomKind::Direct,
                role: RoomRole::Member,
            }
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_does_not_exist_for_a_third_user(db: PgPool) {
    let chat = testing::service(db.clone());
    let room = testing::conversation(&chat, new_user(&db).await, new_user(&db).await).await;

    assert_not_found(chat.ensure_member(new_user(&db).await, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn two_users_have_one_conversation_whoever_opens_it(db: PgPool) {
    let chat = testing::service(db.clone());
    let (a, b) = (new_user(&db).await, new_user(&db).await);

    let first = testing::conversation(&chat, a, b).await;
    let second = testing::conversation(&chat, b, a).await;

    assert_eq!(first, second);
}

// members (FR-13.12)

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_are_listed_longest_standing_first(db: PgPool) {
    let chat = testing::service(db.clone());
    let (owner, first, second) = (
        new_user(&db).await,
        new_user(&db).await,
        new_user(&db).await,
    );
    let room = private_room(&chat, owner, &[first, second]).await;

    assert_eq!(
        chat.members(room).await.unwrap(),
        vec![owner, first, second]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_who_left_is_not_listed(db: PgPool) {
    let chat = testing::service(db.clone());
    let (owner, gone) = (new_user(&db).await, new_user(&db).await);
    let room = private_room(&chat, owner, &[gone]).await;

    testing::remove(&chat, room, gone).await;

    assert_eq!(chat.members(room).await.unwrap(), vec![owner]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_of_an_unknown_or_closed_room_are_not_found(db: PgPool) {
    let chat = testing::service(db.clone());
    let room = private_room(&chat, new_user(&db).await, &[]).await;
    testing::close(&chat, room).await;

    assert_not_found(chat.members(room).await);
    assert_not_found(chat.members(RoomId(Uuid::now_v7())).await);
}

// post_card (C3, FR-11.15)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_posts_a_card_and_a_retry_adds_nothing(db: PgPool) {
    let chat = testing::service(db.clone());
    let member = new_user(&db).await;
    let room = private_room(&chat, new_user(&db).await, &[member]).await;
    let card = night();

    let first = chat.post_card(member, room, card).await.unwrap();
    let retry = chat.post_card(member, room, card).await.unwrap();

    assert_eq!(first, retry);
    let items: i64 = sqlx::query_scalar("SELECT count(*) FROM chat.messages WHERE room_id = $1")
        .bind(room)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(items, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn different_cards_are_different_timeline_items(db: PgPool) {
    let chat = testing::service(db.clone());
    let owner = new_user(&db).await;
    let room = private_room(&chat, owner, &[]).await;

    let night = chat.post_card(owner, room, night()).await.unwrap();
    let event = chat
        .post_card(
            owner,
            room,
            RoomCard::FilmEvent(FilmEventId(Uuid::now_v7())),
        )
        .await
        .unwrap();

    assert_ne!(night, event);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_card_can_be_posted_in_a_conversation(db: PgPool) {
    let chat = testing::service(db.clone());
    let (a, b) = (new_user(&db).await, new_user(&db).await);
    let room = testing::conversation(&chat, a, b).await;

    chat.post_card(a, room, night()).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_non_member_cannot_post_a_card(db: PgPool) {
    let chat = testing::service(db.clone());
    let room = private_room(&chat, new_user(&db).await, &[]).await;

    assert_not_found(chat.post_card(new_user(&db).await, room, night()).await);

    let items: i64 = sqlx::query_scalar("SELECT count(*) FROM chat.messages")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(items, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_card_belongs_to_one_room(db: PgPool) {
    let chat = testing::service(db.clone());
    let owner = new_user(&db).await;
    let (first, second) = (
        private_room(&chat, owner, &[]).await,
        private_room(&chat, owner, &[]).await,
    );
    let card = night();
    chat.post_card(owner, first, card).await.unwrap();

    assert!(matches!(
        chat.post_card(owner, second, card).await,
        Err(AppError::Conflict(_))
    ));
}

// rooms_of: the rooms of a user, for screenings' "my plans" (BG-CHAT-15)

fn sorted(mut rooms: Vec<RoomId>) -> Vec<RoomId> {
    rooms.sort_by_key(|room| room.0);
    rooms
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn rooms_of_lists_open_rooms_and_conversations(db: PgPool) {
    let chat = testing::service(db.clone());
    let (a, b, c) = (
        new_user(&db).await,
        new_user(&db).await,
        new_user(&db).await,
    );
    let own = private_room(&chat, a, &[]).await;
    let joined = testing::room(&chat, RoomKind::Public, b, &[a]).await;
    let conversation = testing::conversation(&chat, a, b).await;
    let _not_mine = private_room(&chat, c, &[b]).await;

    assert_eq!(
        sorted(chat.rooms_of(a).await.unwrap()),
        sorted(vec![own, joined, conversation])
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn rooms_of_leaves_out_closed_rooms(db: PgPool) {
    let chat = testing::service(db.clone());
    let a = new_user(&db).await;
    let open = private_room(&chat, a, &[]).await;
    let closed = private_room(&chat, a, &[]).await;
    testing::close(&chat, closed).await;

    assert_eq!(chat.rooms_of(a).await.unwrap(), vec![open]);
}

/// Hiding test (FR-11.12): a conversation hidden by a block is not one of the user's rooms, from
/// either side, while a group room shared with the blocked user stays.
#[sqlx::test(migrations = "../../db/migrations")]
async fn rooms_of_leaves_out_a_blocked_conversation(db: PgPool) {
    let chat = testing::service(db.clone());
    let (a, b) = (new_user(&db).await, new_user(&db).await);
    let shared = private_room(&chat, a, &[b]).await;
    let conversation = testing::conversation(&chat, a, b).await;
    assert_eq!(
        sorted(chat.rooms_of(b).await.unwrap()),
        sorted(vec![shared, conversation])
    );

    identity::testing::block(&db, a, b).await;

    assert_eq!(chat.rooms_of(a).await.unwrap(), vec![shared]);
    assert_eq!(chat.rooms_of(b).await.unwrap(), vec![shared]);
}

// RoomNames: room names for notification's subjects (BG-CHAT-17)

#[sqlx::test(migrations = "../../db/migrations")]
async fn room_name_reads_an_open_room(db: PgPool) {
    let chat = testing::service(db.clone());
    let owner = new_user(&db).await;
    let room = private_room(&chat, owner, &[]).await;
    let name: String = sqlx::query_scalar("SELECT name FROM chat.rooms WHERE id = $1")
        .bind(room.0)
        .fetch_one(&db)
        .await
        .unwrap();

    assert_eq!(
        chat::RoomNames::new(db.clone())
            .room_name(room)
            .await
            .unwrap(),
        Some(name)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn room_name_reads_a_closed_and_a_removed_room(db: PgPool) {
    let chat = testing::service(db.clone());
    let owner = new_user(&db).await;
    let closed = private_room(&chat, owner, &[]).await;
    let removed = private_room(&chat, owner, &[]).await;
    testing::close(&chat, closed).await;
    sqlx::query("UPDATE chat.rooms SET removed_at = now(), closed_at = now() WHERE id = $1")
        .bind(removed.0)
        .execute(&db)
        .await
        .unwrap();
    let names = chat::RoomNames::new(db.clone());

    for room in [closed, removed] {
        assert!(
            names.room_name(room).await.unwrap().is_some(),
            "{room} keeps its name"
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_has_no_room_name(db: PgPool) {
    let chat = testing::service(db.clone());
    let (a, b) = (new_user(&db).await, new_user(&db).await);
    let conversation = testing::conversation(&chat, a, b).await;

    assert_eq!(
        chat::RoomNames::new(db.clone())
            .room_name(conversation)
            .await
            .unwrap(),
        None
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_room_has_no_name(db: PgPool) {
    assert_eq!(
        chat::RoomNames::new(db)
            .room_name(RoomId(Uuid::now_v7()))
            .await
            .unwrap(),
        None
    );
}
