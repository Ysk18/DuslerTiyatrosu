//! Deleting an account (ADR 0020, `db/CLAUDE.md`): the database removes the user's own chat
//! data with the `identity.users` row; rows shared with others stay, without the user.

mod common;

use chat::{ItemContent, RoomCard, RoomRole, testing};
use common::*;
use identity::DeleteAccountInput;
use kernel::{Actor, MovieNightId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

/// Deletes `actor`'s account the way `DELETE /api/auth/account` does. Test users have no
/// password, so the confirmation is the username.
async fn delete_account(db: &PgPool, actor: &Actor) {
    let (identity, _) = identity::testing::test_service(db.clone());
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

    delete_account(&db, &ada).await;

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

    delete_account(&db, &ada).await;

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

    delete_account(&db, &moderator).await;

    assert_eq!(
        h.chat.removed_users(&owner, room, 0).await.unwrap(),
        [troll.id],
        "the removal stays"
    );
    assert_invalid(
        h.chat.join_with_code(&troll, IP, &invite.code).await,
        "Invalid invite code",
    );
    let dana = user(&db).await;
    h.chat
        .join_with_code(&dana, IP, &invite.code)
        .await
        .unwrap();
    let history = h.chat.history(&owner, room, None).await.unwrap();
    assert!(matches!(history[0].content, ItemContent::Deleted));
}

#[sqlx::test(migrations = "../../db/migrations")]
#[ignore = "FR-11.7: needs identity's account deletion step (proposed on #67) to call chat \
            before the cascade"]
async fn the_owner_deleting_their_account_hands_the_room_over(db: PgPool) {
    let h = harness(&db);
    let (owner, first, second) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first, &second]).await;

    delete_account(&db, &owner).await;

    let membership = h.chat.ensure_member(first.id, room).await.unwrap();
    assert_eq!(
        membership.role,
        RoomRole::Owner,
        "the longest-standing member"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
#[ignore = "#67: a private conversation ends with one side's account; needs identity's account \
            deletion step to call chat"]
async fn a_conversation_ends_when_one_side_deletes_their_account(db: PgPool) {
    let h = harness(&db);
    let (ada, bora) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, bora.id).await;

    delete_account(&db, &ada).await;

    assert_not_found(h.chat.send(&bora, room, text("hello?")).await);
}
