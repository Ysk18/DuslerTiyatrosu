//! Room roles and removals (FR-11.5, FR-11.6) and the events for their notifications
//! (FR-12.1). Each test gets a fresh database with every migration applied.

mod common;

use chat::{RoomRole, testing};
use common::*;
use kernel::{Actor, DomainEvent, RoomId};
use sqlx::PgPool;

// Removing members (FR-11.5)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_removes_a_member_who_cannot_come_back_until_it_is_lifted(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator, troll) = (user(&db).await, user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[&moderator, &troll]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;

    h.chat
        .remove_member(&moderator, room, troll.id)
        .await
        .unwrap();

    assert_not_found(h.chat.room(&troll, room).await);
    assert_forbidden(h.chat.join_public_room(&troll, room).await);
    assert_eq!(
        h.chat
            .removed_users(&moderator, room, 0)
            .await
            .unwrap()
            .into_iter()
            .map(|removal| removal.user)
            .collect::<Vec<_>>(),
        vec![troll.id]
    );

    h.chat.lift_removal(&owner, room, troll.id).await.unwrap();
    h.chat.join_public_room(&troll, room).await.unwrap();
    assert_eq!(h.chat.removed_users(&owner, room, 0).await.unwrap(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_owner_cannot_be_removed_and_moderators_cannot_remove_each_other(db: PgPool) {
    let h = harness(&db);
    let (owner, first, second) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first, &second]).await;
    testing::set_role(&h.chat, room, first.id, RoomRole::Moderator).await;
    testing::set_role(&h.chat, room, second.id, RoomRole::Moderator).await;

    assert_forbidden(h.chat.remove_member(&first, room, owner.id).await);
    assert_forbidden(h.chat.remove_member(&first, room, second.id).await);

    h.chat.remove_member(&owner, room, second.id).await.unwrap();
    assert_not_found(h.chat.ensure_member(second.id, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_plain_member_cannot_remove_anyone_and_a_stranger_finds_no_room(db: PgPool) {
    let h = harness(&db);
    let (owner, member, other) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&member, &other]).await;

    assert_forbidden(h.chat.remove_member(&member, room, other.id).await);
    assert_not_found(h.chat.remove_member(&user(&db).await, room, other.id).await);
    assert_not_found(h.chat.remove_member(&owner, room, user(&db).await.id).await);
    assert_invalid(h.chat.remove_member(&owner, room, owner.id).await, "Leave");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_member_stops_receiving_the_room_and_is_told(db: PgPool) {
    let mut h = harness(&db);
    let (owner, troll) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&troll]).await;
    let mut phone = h.connect(&troll);
    h.hub.join_room(troll.id, room);

    h.chat.remove_member(&owner, room, troll.id).await.unwrap();
    h.chat
        .send(&owner, room, text("after the removal"))
        .await
        .unwrap();

    let received = frames(&mut phone);
    assert_eq!(
        kinds(&received),
        vec!["chat.member_left"],
        "told before the sockets leave, then nothing more"
    );
    assert_eq!(received[0].data["user"], serde_json::json!(troll.id));
    assert!(h.published().contains(&DomainEvent::RoomMemberRemoved {
        room,
        user: troll.id
    }));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_owner_and_room_moderators_see_and_lift_removals(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&member]).await;

    assert_forbidden(h.chat.removed_users(&member, room, 0).await);
    assert_forbidden(h.chat.lift_removal(&member, room, user(&db).await.id).await);
    h.chat
        .lift_removal(&owner, room, user(&db).await.id)
        .await
        .unwrap();
}

// Room roles (FR-11.6)

#[sqlx::test(migrations = "../../db/migrations")]
async fn removals_show_when_and_by_whom(db: PgPool) {
    let h = harness(&db);
    let (owner, deniz) = (user(&db).await, h.account("deniz").await);
    let (first, second) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&deniz, &first, &second]).await;
    testing::set_role(&h.chat, room, deniz.id, RoomRole::Moderator).await;
    h.chat.remove_member(&deniz, room, first.id).await.unwrap();
    h.chat.remove_member(&owner, room, second.id).await.unwrap();

    let removals = h.chat.removed_users(&owner, room, 0).await.unwrap();

    let by: Vec<_> = removals.iter().map(|r| (r.user, r.removed_by)).collect();
    assert_eq!(
        by,
        [(second.id, Some(owner.id)), (first.id, Some(deniz.id))],
        "newest first"
    );
    assert_eq!(removals[1].removed_by_name.as_deref(), Some("deniz"));
    assert!(removals.iter().all(|r| r.removed_at.ends_with('Z')));
}

/// The record outlives the remover's account (ADR 0020): "deniz (deleted)".
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removal_keeps_the_removers_name_after_their_account_is_deleted(db: PgPool) {
    let h = harness(&db);
    let (owner, deniz, troll) = (user(&db).await, user(&db).await, user(&db).await);
    let names = h.identity.usernames(&[deniz.id]).await.unwrap();
    let room = private_room(&h.chat, &owner, &[&deniz, &troll]).await;
    testing::set_role(&h.chat, room, deniz.id, RoomRole::Moderator).await;
    h.chat.remove_member(&deniz, room, troll.id).await.unwrap();

    delete_account(&db, &h, &deniz).await;

    let removals = h.chat.removed_users(&owner, room, 0).await.unwrap();
    assert_eq!(removals.len(), 1);
    assert_eq!(removals[0].removed_by, None);
    assert_eq!(removals[0].removed_by_name.as_ref(), names.get(&deniz.id));
    assert!(removals[0].removed_by_name.is_some());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_owner_appoints_and_dismisses_room_moderators(db: PgPool) {
    let mut h = harness(&db);
    let (owner, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&deniz]).await;

    h.chat
        .set_room_role(&owner, room, deniz.id, RoomRole::Moderator)
        .await
        .unwrap();
    assert_eq!(
        h.chat.ensure_member(deniz.id, room).await.unwrap().role,
        RoomRole::Moderator
    );
    assert_eq!(
        h.published(),
        vec![DomainEvent::RoomModeratorAppointed {
            room,
            user: deniz.id
        }]
    );

    h.chat
        .set_room_role(&owner, room, deniz.id, RoomRole::Moderator)
        .await
        .unwrap();
    assert_eq!(h.published(), vec![], "appointing again tells nobody again");

    h.chat
        .set_room_role(&owner, room, deniz.id, RoomRole::Member)
        .await
        .unwrap();
    assert_eq!(
        h.chat.ensure_member(deniz.id, room).await.unwrap().role,
        RoomRole::Member
    );
    assert_eq!(h.published(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_owner_gives_room_roles_and_never_the_owner_role(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator, member) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&moderator, &member]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;

    assert_forbidden(
        h.chat
            .set_room_role(&moderator, room, member.id, RoomRole::Moderator)
            .await,
    );
    assert_invalid(
        h.chat
            .set_room_role(&owner, room, member.id, RoomRole::Owner)
            .await,
        "owner leaves",
    );
    assert_invalid(
        h.chat
            .set_room_role(&owner, room, owner.id, RoomRole::Member)
            .await,
        "keeps the owner role",
    );
    assert_not_found(
        h.chat
            .set_room_role(&owner, room, user(&db).await.id, RoomRole::Moderator)
            .await,
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_see_the_member_list_with_roles(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator, member) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&moderator, &member]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;

    assert_eq!(
        h.chat
            .member_list(&member, room)
            .await
            .unwrap()
            .into_iter()
            .map(|member| (member.user, member.role))
            .collect::<Vec<_>>(),
        vec![
            (owner.id, RoomRole::Owner),
            (moderator.id, RoomRole::Moderator),
            (member.id, RoomRole::Member),
        ]
    );
    assert_not_found(h.chat.member_list(&user(&db).await, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_come_with_their_join_dates_longest_standing_first(db: PgPool) {
    let h = harness(&db);
    let (owner, first, second) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first, &second]).await;
    for (member, joined) in [
        (&second, "2026-09-02T18:00:00Z"),
        (&owner, "2026-09-05T18:00:00Z"),
        (&first, "2026-10-01T18:00:00Z"),
    ] {
        sqlx::query(
            "UPDATE chat.members SET joined_at = $3::timestamptz
              WHERE room_id = $1 AND user_id = $2",
        )
        .bind(room.0)
        .bind(member.id.0)
        .bind(joined)
        .execute(&db)
        .await
        .unwrap();
    }

    let members = h.chat.member_list(&first, room).await.unwrap();

    let dates: Vec<_> = members
        .iter()
        .map(|member| (member.user, &member.joined_at[..19]))
        .collect();
    assert_eq!(
        dates,
        [
            (second.id, "2026-09-02T18:00:00"),
            (owner.id, "2026-09-05T18:00:00"),
            (first.id, "2026-10-01T18:00:00"),
        ]
    );
    assert!(members.iter().all(|member| member.joined_at.ends_with('Z')));
}

// An open room reads itself again after a join, a role change or a rename (#466)

/// `who`'s connection, subscribed to `room` like an open room page.
fn watching(h: &Harness, who: &Actor, room: RoomId) -> realtime::Connection {
    let phone = h.connect(who);
    h.hub.join_room(who.id, room);
    phone
}

/// The frames `phone` got are one `chat.room_changed` naming only `room`.
fn told_changed(phone: &mut realtime::Connection, room: RoomId) {
    let received = frames(phone);
    assert_eq!(kinds(&received), vec!["chat.room_changed"]);
    assert_eq!(received[0].data, serde_json::json!({ "room": room }));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn joining_a_public_room_tells_its_open_room_and_nobody_outside(db: PgPool) {
    let h = harness(&db);
    let (owner, member, newcomer, stranger) = (
        user(&db).await,
        user(&db).await,
        user(&db).await,
        user(&db).await,
    );
    let room = public_room(&h.chat, &owner, &[&member]).await;
    let (mut owners, mut members) = (watching(&h, &owner, room), watching(&h, &member, room));
    let mut outside = h.connect(&stranger);

    h.chat.join_public_room(&newcomer, room).await.unwrap();

    told_changed(&mut owners, room);
    told_changed(&mut members, room);
    assert!(frames(&mut outside).is_empty());

    // Joining again changes nothing, so nothing is sent.
    h.chat.join_public_room(&newcomer, room).await.unwrap();
    assert!(frames(&mut owners).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn joining_with_an_invite_code_tells_the_open_room(db: PgPool) {
    let h = harness(&db);
    let (owner, newcomer, stranger) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[]).await;
    let invite = h.chat.create_invite(&owner, room).await.unwrap();
    let mut owners = watching(&h, &owner, room);
    let mut outside = h.connect(&stranger);

    h.chat
        .join_with_code(&newcomer, IP, &invite.code)
        .await
        .unwrap();

    told_changed(&mut owners, room);
    assert!(frames(&mut outside).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn appointing_or_dismissing_a_room_moderator_tells_the_open_room(db: PgPool) {
    let h = harness(&db);
    let (owner, member, stranger) = (user(&db).await, user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[&member]).await;
    let mut members = watching(&h, &member, room);
    let mut outside = h.connect(&stranger);

    h.chat
        .set_room_role(&owner, room, member.id, RoomRole::Moderator)
        .await
        .unwrap();
    told_changed(&mut members, room);

    // The same role again changes nothing.
    h.chat
        .set_room_role(&owner, room, member.id, RoomRole::Moderator)
        .await
        .unwrap();
    assert!(frames(&mut members).is_empty());

    h.chat
        .set_room_role(&owner, room, member.id, RoomRole::Member)
        .await
        .unwrap();
    told_changed(&mut members, room);
    assert!(frames(&mut outside).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn editing_a_room_tells_the_open_room_unless_it_is_refused_or_changes_nothing(db: PgPool) {
    let h = harness(&db);
    let (owner, member, stranger) = (user(&db).await, user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[&member]).await;
    let mut members = watching(&h, &member, room);
    let mut outside = h.connect(&stranger);

    assert_forbidden(h.chat.edit_room(&member, room, "Mine now", None).await);
    assert!(frames(&mut members).is_empty());

    h.chat
        .edit_room(&owner, room, "Late shows", Some("After ten."))
        .await
        .unwrap();
    told_changed(&mut members, room);

    // The same name and description again change nothing.
    h.chat
        .edit_room(&owner, room, "Late shows", Some("After ten."))
        .await
        .unwrap();
    assert!(frames(&mut members).is_empty());

    // A new description alone is a change too.
    h.chat
        .edit_room(&owner, room, "Late shows", Some("After eleven."))
        .await
        .unwrap();
    told_changed(&mut members, room);
    assert!(frames(&mut outside).is_empty());
}
