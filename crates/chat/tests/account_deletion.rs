//! Deleting an account (ADR 0020, `db/CLAUDE.md`): the database removes the user's own chat
//! data with the `identity.users` row; rows shared with others stay, without the user. Chat's
//! deletion step (ADR 0023) hands over the rooms the user owned (FR-01.19, FR-11.7) and closes
//! their private conversations, inside the deletion's transaction.

mod common;

use std::sync::Arc;

use async_trait::async_trait;
use chat::{ItemContent, MessageSource, RoomCard, RoomRole, RoomSource, testing};
use common::*;
use identity::{AccountDeletionStep, AfterCommit};
use kernel::{AppError, DomainEvent, MovieNightId, UserId};
use moderation::ContentSource;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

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
        h.chat
            .removed_users(&owner, room, 0)
            .await
            .unwrap()
            .into_iter()
            .map(|removal| removal.user)
            .collect::<Vec<_>>(),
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
async fn a_deleted_owners_room_announces_its_new_owner(db: PgPool) {
    let mut h = harness(&db);
    let (owner, first) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first]).await;
    let mut phone = h.connect(&first);
    h.hub.join_room(first.id, room);

    delete_account(&db, &h, &owner).await;

    let received = frames(&mut phone);
    assert_eq!(received[0].data["owner"], serde_json::json!(first.id));
    let handed_over = DomainEvent::RoomOwnerChanged {
        room,
        owner: first.id,
    };
    let events = h.published();
    assert!(events.contains(&handed_over), "{events:?}");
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
    // `NotFound`, so it could not be reported. Its texts stay the deleted owner's, by the
    // username they had, not the new owner's (SEC-CHAT-15, #516).
    let h = harness(&db);
    let (owner, ada) = (user(&db).await, user(&db).await);
    let name = h
        .identity
        .usernames(&[owner.id])
        .await
        .unwrap()
        .remove(&owner.id);
    let room = private_room(&h.chat, &owner, &[&ada]).await;

    delete_account(&db, &h, &owner).await;

    let snapshot = RoomSource::new(&h.chat)
        .snapshot(&ada, room.0)
        .await
        .unwrap();
    assert_eq!(snapshot.author, None, "not the new owner");
    assert_eq!(snapshot.author_name, name);
    let staff = staff(&db).await;
    RoomSource::new(&h.chat)
        .snapshot(&staff, room.0)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn a_failing_chat_step_says_why_without_personal_data(db: PgPool) {
    // Identity logs only the step's name (ADR 0023); chat logs its own error, so a deadlock
    // or a schema problem can be told apart (review of this PR).
    let h = harness(&db);
    let (owner, first) = (user(&db).await, user(&db).await);
    private_room(&h.chat, &owner, &[&first]).await;
    sqlx::query(
        "CREATE FUNCTION chat.refuse_member_delete() RETURNS trigger
         LANGUAGE plpgsql SET search_path = '' AS $$
         BEGIN RAISE EXCEPTION 'member delete refused'; END $$",
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TRIGGER refuse_member_delete BEFORE DELETE ON chat.members
         FOR EACH ROW EXECUTE FUNCTION chat.refuse_member_delete()",
    )
    .execute(&db)
    .await
    .unwrap();

    let result = delete_with(&identity_with_chat(&db, &h), &owner).await;

    assert!(matches!(result, Err(AppError::Internal(_))), "{result:?}");
    assert!(logs_contain("chat account deletion step failed"));
    assert!(logs_contain("member delete refused"), "the cause is logged");
    assert!(!logs_contain(&owner.id.0.to_string()), "no user id");
}

/// Holds the row lock of `room` in a transaction of its own, until it is committed.
async fn hold_room(
    db: &PgPool,
    room: kernel::RoomId,
) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut tx = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM chat.rooms WHERE id = $1 FOR UPDATE")
        .bind(room.0)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

/// Waits until a backend of this database waits for a lock (the deletion is parked).
async fn wait_for_lock_waiter(db: &PgPool) {
    for _ in 0..1000 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
              WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(db)
        .await
        .unwrap();
        if waiting > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("nothing waited for a lock");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_closed_while_the_deletion_waits_is_skipped(db: PgPool) {
    // The step lists the user's rooms, then locks each one. A room that a moderator removes
    // meanwhile must not be left, handed over or announced a second time.
    let mut h = harness(&db);
    let (owner, first) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first]).await;
    let identity = identity_with_chat(&db, &h);
    let mut held = hold_room(&db, room).await;
    let deletion = tokio::spawn(async move { delete_with(&identity, &owner).await });
    wait_for_lock_waiter(&db).await;

    sqlx::query("UPDATE chat.rooms SET closed_at = now(), removed_at = now() WHERE id = $1")
        .bind(room.0)
        .execute(&mut *held)
        .await
        .unwrap();
    held.commit().await.unwrap();

    deletion.await.unwrap().unwrap();
    let role: Option<String> =
        sqlx::query_scalar("SELECT role FROM chat.members WHERE room_id = $1 AND user_id = $2")
            .bind(room.0)
            .bind(first.id.0)
            .fetch_optional(&db)
            .await
            .unwrap();
    assert_eq!(
        role.as_deref(),
        Some("member"),
        "no hand-over in a closed room"
    );
    assert!(h.published().is_empty(), "{:?}", h.published());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_left_while_the_deletion_waits_is_skipped(db: PgPool) {
    // The owner's own leave commits first (the same rule ran there): the deletion finds no
    // membership and announces nothing for that room.
    let mut h = harness(&db);
    let (owner, first) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first]).await;
    let identity = identity_with_chat(&db, &h);
    let mut held = hold_room(&db, room).await;
    let deletion = tokio::spawn(async move { delete_with(&identity, &owner).await });
    wait_for_lock_waiter(&db).await;

    // What leave_room writes, inside the transaction that holds the room lock.
    sqlx::query("DELETE FROM chat.members WHERE room_id = $1 AND user_id = $2")
        .bind(room.0)
        .bind(owner.id.0)
        .execute(&mut *held)
        .await
        .unwrap();
    sqlx::query("UPDATE chat.members SET role = 'owner' WHERE room_id = $1 AND user_id = $2")
        .bind(room.0)
        .bind(first.id.0)
        .execute(&mut *held)
        .await
        .unwrap();
    held.commit().await.unwrap();

    deletion.await.unwrap().unwrap();
    let membership = h.chat.ensure_member(first.id, room).await.unwrap();
    assert_eq!(membership.role, RoomRole::Owner);
    assert!(h.published().is_empty(), "{:?}", h.published());
}
