//! Deleting an account (ADR 0020, `db/CLAUDE.md`): the database removes the user's own chat
//! data with the `identity.users` row; rows shared with others stay, without the user. Chat's
//! deletion step (ADR 0023) hands over the rooms the user owned (FR-01.19, FR-11.7) and closes
//! their private conversations, inside the deletion's transaction.

mod common;

use std::sync::Arc;

use async_trait::async_trait;
use chat::{ItemContent, MessageSource, RoomCard, RoomRole, RoomSource, testing};
use common::*;
use identity::{AccountDeletionStep, AfterCommit, DeleteAccountInput, IdentityService};
use kernel::{Actor, AppError, DomainEvent, MovieNightId, UserId};
use moderation::ContentSource;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// Identity as `services/api` builds it: with chat's deletion step registered.
fn identity_with_chat(db: &PgPool, h: &Harness) -> IdentityService {
    let (identity, _) = identity::testing::test_service(db.clone());
    identity.with_deletion_step(Arc::new(chat::AccountDeletion::new(&h.chat)))
}

/// Deletes `actor`'s account the way `DELETE /api/auth/account` does. Test users have no
/// password, so the confirmation is the username.
async fn delete_with(identity: &IdentityService, actor: &Actor) -> Result<(), AppError> {
    let me = identity.me(actor).await.unwrap();
    identity
        .delete_account(
            actor,
            DeleteAccountInput {
                password: None,
                username: Some(me.username),
            },
        )
        .await
}

async fn delete_account(db: &PgPool, h: &Harness, actor: &Actor) {
    delete_with(&identity_with_chat(db, h), actor)
        .await
        .unwrap();
}

/// Rows of `table` whose `column` is `user`.
async fn rows_of(db: &PgPool, table: &str, column: &str, user: UserId) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM chat.{table} WHERE {column} = $1"
    )))
    .bind(user.0)
    .fetch_one(db)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_users_own_chat_data_goes_with_the_account(db: PgPool) {
    let h = harness(&db);
    let (owner, ada, bora) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&ada, &bora]).await;
    let other = private_room(&h.chat, &owner, &[&ada]).await;
    let ada_says = h.chat.send(&ada, room, text("hi")).await.unwrap();
    let bora_says = h.chat.send(&bora, room, text("hello")).await.unwrap();
    h.chat.mark_read(&ada, room).await.unwrap();
    h.chat.remove_member(&owner, other, ada.id).await.unwrap();
    testing::conversation(&h.chat, ada.id, bora.id).await;

    delete_account(&db, &h, &ada).await;

    assert_eq!(rows_of(&db, "members", "user_id", ada.id).await, 0);
    assert_eq!(rows_of(&db, "read_marks", "user_id", ada.id).await, 0);
    assert_eq!(rows_of(&db, "removals", "user_id", ada.id).await, 0);
    assert_eq!(rows_of(&db, "conversations", "user_low", ada.id).await, 0);
    assert_eq!(rows_of(&db, "conversations", "user_high", ada.id).await, 0);
    let history = h.chat.history(&bora, room, None).await.unwrap();
    let ids: Vec<_> = history.iter().map(|item| item.id).collect();
    assert_eq!(
        ids,
        [bora_says.id],
        "her text messages go, the others' stay"
    );
    assert!(!ids.contains(&ada_says.id));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_card_outlives_the_account_of_its_creator(db: PgPool) {
    let h = harness(&db);
    let (owner, ada) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&ada]).await;
    let night = RoomCard::MovieNight(MovieNightId(Uuid::now_v7()));
    let card = h.chat.post_card(ada.id, room, night).await.unwrap();

    delete_account(&db, &h, &ada).await;

    // The night stays in screenings for the other participants (screenings design), so its
    // card stays in the timeline, without an author.
    let history = h.chat.history(&owner, room, None).await.unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, card);
    assert_eq!(history[0].author, None);
    assert!(matches!(history[0].content, ItemContent::Card { .. }));
    let mine = h.chat.my_rooms(&owner).await.unwrap();
    assert_eq!(
        mine[0].unread, 1,
        "a card without an author still counts as unread"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn what_a_room_moderator_did_stays_after_their_account_goes(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator, troll, bora) = (
        user(&db).await,
        user(&db).await,
        user(&db).await,
        user(&db).await,
    );
    let room = private_room(&h.chat, &owner, &[&moderator, &troll, &bora]).await;
    h.chat
        .set_room_role(&owner, room, moderator.id, RoomRole::Moderator)
        .await
        .unwrap();
    let invite = h.chat.create_invite(&moderator, room).await.unwrap();
    h.chat
        .remove_member(&moderator, room, troll.id)
        .await
        .unwrap();
    let message = h.chat.send(&bora, room, text("spoiler!")).await.unwrap();
    h.chat
        .delete_message(&moderator, room, message.id)
        .await
        .unwrap();

    delete_account(&db, &h, &moderator).await;

    assert_eq!(
        h.chat.removed_users(&owner, room).await.unwrap(),
        [troll.id],
        "the removal stays"
    );
    assert_invalid(
        h.chat.join_with_code(&troll, &invite.code).await,
        "Invalid invite code",
    );
    let dana = user(&db).await;
    h.chat.join_with_code(&dana, &invite.code).await.unwrap();
    let history = h.chat.history(&owner, room, None).await.unwrap();
    assert!(matches!(history[0].content, ItemContent::Deleted));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_owner_deleting_their_account_hands_the_room_over(db: PgPool) {
    let mut h = harness(&db);
    let (owner, first, second) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first, &second]).await;
    let other = private_room(&h.chat, &owner, &[&second]).await;
    let mut phone = h.connect(&first);
    h.hub.join_room(first.id, room);

    delete_account(&db, &h, &owner).await;

    let membership = h.chat.ensure_member(first.id, room).await.unwrap();
    assert_eq!(
        membership.role,
        RoomRole::Owner,
        "the longest-standing member"
    );
    let membership = h.chat.ensure_member(second.id, other).await.unwrap();
    assert_eq!(
        membership.role,
        RoomRole::Owner,
        "every room the user owned"
    );
    assert_eq!(h.chat.members(room).await.unwrap(), [first.id, second.id]);
    // As when the owner leaves: the members see them go, screenings learns it.
    let received = frames(&mut phone);
    assert_eq!(kinds(&received), ["chat.member_left"]);
    assert_eq!(received[0].data["user"], serde_json::json!(owner.id));
    let events = h.published();
    for room in [room, other] {
        assert!(events.contains(&DomainEvent::RoomMemberLeft {
            room,
            user: owner.id
        }));
    }
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, DomainEvent::RoomClosed { .. }))
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_ends_when_one_side_deletes_their_account(db: PgPool) {
    let mut h = harness(&db);
    let (ada, bora) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, bora.id).await;
    let mine = h
        .chat
        .send(&bora, room, text("see you Friday"))
        .await
        .unwrap();
    h.chat.send(&ada, room, text("sure")).await.unwrap();
    let mut phone = h.connect(&bora);
    h.hub.join_room(bora.id, room);
    h.published();

    delete_account(&db, &h, &ada).await;

    // The conversation disappears entirely for the other side (decided for #67).
    let listed = h.chat.my_rooms(&bora).await.unwrap();
    assert!(listed.iter().all(|listed| listed.id != room), "{listed:?}");
    assert_not_found(h.chat.send(&bora, room, text("hello?")).await);
    assert_not_found(h.chat.history(&bora, room, None).await);
    assert_not_found(h.chat.mark_read(&bora, room).await);
    assert_not_found(h.chat.room(&bora, room).await);
    assert_not_found(h.chat.ensure_member(bora.id, room).await);
    assert_not_found(MessageSource::new(&h.chat).snapshot(&bora, mine.id.0).await);
    assert_not_found(RoomSource::new(&h.chat).snapshot(&bora, room.0).await);
    // Bora's open screen closes it.
    assert_eq!(kinds(&frames(&mut phone)), ["chat.room_closed"]);
    assert_eq!(h.published(), [DomainEvent::RoomClosed { room }]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_takes_over_from_a_deleted_owner(db: PgPool) {
    let h = harness(&db);
    let (owner, first, moderator) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first, &moderator]).await;
    h.chat
        .set_room_role(&owner, room, moderator.id, RoomRole::Moderator)
        .await
        .unwrap();

    delete_account(&db, &h, &owner).await;

    let membership = h.chat.ensure_member(moderator.id, room).await.unwrap();
    assert_eq!(membership.role, RoomRole::Owner, "a room moderator first");
    let membership = h.chat.ensure_member(first.id, room).await.unwrap();
    assert_eq!(membership.role, RoomRole::Member);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleting_the_last_member_closes_the_room(db: PgPool) {
    let mut h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;

    delete_account(&db, &h, &owner).await;

    assert_not_found(h.chat.members(room).await);
    assert_eq!(
        h.published(),
        [
            DomainEvent::RoomMemberLeft {
                room,
                user: owner.id
            },
            DomainEvent::RoomClosed { room },
        ]
    );
}

/// A step of another area that fails after chat's step ran.
struct Failing;

#[async_trait]
impl AccountDeletionStep for Failing {
    fn name(&self) -> &'static str {
        "failing"
    }

    async fn before_delete(
        &self,
        _conn: &mut PgConnection,
        _user: UserId,
    ) -> Result<AfterCommit, AppError> {
        Err(AppError::internal("refused"))
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_deletion_hands_nothing_over_and_announces_nothing(db: PgPool) {
    let mut h = harness(&db);
    let (owner, first, bora) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first]).await;
    let conversation = testing::conversation(&h.chat, owner.id, bora.id).await;
    let alone = private_room(&h.chat, &owner, &[]).await;
    let mut phone = h.connect(&first);
    h.hub.join_room(first.id, room);
    h.published();
    let identity = identity_with_chat(&db, &h).with_deletion_step(Arc::new(Failing));

    let result = delete_with(&identity, &owner).await;

    assert!(matches!(result, Err(AppError::Internal(_))), "{result:?}");
    let membership = h.chat.ensure_member(owner.id, room).await.unwrap();
    assert_eq!(
        membership.role,
        RoomRole::Owner,
        "chat's writes rolled back"
    );
    h.chat.ensure_member(bora.id, conversation).await.unwrap();
    h.chat.ensure_member(owner.id, alone).await.unwrap();
    assert!(frames(&mut phone).is_empty(), "no frame before a commit");
    assert!(h.published().is_empty(), "no event before a commit");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_whose_owner_deleted_their_account_can_still_be_reported(db: PgPool) {
    // @itu-itis23-ciftcia22 on #78: an ownerless room made `RoomSource::snapshot` answer
    // `NotFound`, so it could not be reported.
    let h = harness(&db);
    let (owner, ada) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&ada]).await;

    delete_account(&db, &h, &owner).await;

    let snapshot = RoomSource::new(&h.chat)
        .snapshot(&ada, room.0)
        .await
        .unwrap();
    assert_eq!(snapshot.author, ada.id, "the new owner");
    let staff = staff(&db).await;
    RoomSource::new(&h.chat)
        .snapshot(&staff, room.0)
        .await
        .unwrap();
}
