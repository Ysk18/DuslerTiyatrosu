//! Rooms: create, edit, list, join and leave (FR-11.1, FR-11.2, FR-11.4, FR-11.6, FR-11.7,
//! FR-11.14). Each test gets a fresh database with every migration applied.

mod common;

use chat::{NewRoom, RoomKind, RoomRole, RoomSource, testing};
use common::*;
use kernel::{Actor, DomainEvent, RoomId, UserId};
use moderation::ContentSource;
use sqlx::PgPool;
use uuid::Uuid;

// Creating and editing (FR-11.1, FR-11.6)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_creator_of_a_private_room_is_its_owner_and_first_member(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;

    let room = h
        .chat
        .create_room(
            &ada,
            NewRoom {
                kind: RoomKind::Private,
                name: "  Friday Film Club ".into(),
                description: Some("Fridays at nine".into()),
            },
        )
        .await
        .unwrap();

    let details = h.chat.room(&ada, room).await.unwrap();
    assert_eq!(details.name.as_deref(), Some("Friday Film Club"));
    assert_eq!(details.description.as_deref(), Some("Fridays at nine"));
    assert_eq!(details.kind, RoomKind::Private);
    assert_eq!(details.role, RoomRole::Owner);
    assert_eq!(details.members, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn room_names_and_descriptions_are_checked(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;

    assert_invalid(
        h.chat.create_room(&ada, new_private_room("ab")).await,
        "3 to 50",
    );
    let long_description = NewRoom {
        description: Some("a".repeat(301)),
        ..new_private_room("Film Club")
    };
    assert_invalid(
        h.chat.create_room(&ada, long_description).await,
        "at most 300",
    );
    assert_eq!(h.chat.my_rooms(&ada).await.unwrap(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_name_with_an_insecure_link_is_refused_and_nothing_is_stored(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;

    let result = h
        .chat
        .create_room(&ada, new_private_room("Club http://cheap.example"))
        .await;

    assert_invalid(result, "https");
    assert_eq!(count(&db, "SELECT count(*) FROM chat.rooms").await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_verified_users_create_public_rooms(db: PgPool) {
    // FR-03.6: the blue tick (T-03) is what lets a user open a room to everyone.
    let h = harness(&db);
    let (club, ada) = (user(&db).await, user(&db).await);
    verify(&db, &club).await;
    let public = || NewRoom {
        kind: RoomKind::Public,
        ..new_private_room("Kadraj Screenings")
    };

    assert_forbidden(h.chat.create_room(&ada, public()).await);
    let room = h.chat.create_room(&club, public()).await.unwrap();

    let listed = h.chat.public_rooms(None, 0).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].id, listed[0].owner), (room, club.id));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_conversation_is_not_created_as_a_room(db: PgPool) {
    let h = harness(&db);
    let direct = NewRoom {
        kind: RoomKind::Direct,
        ..new_private_room("Ada and Deniz")
    };

    assert_invalid(h.chat.create_room(&user(&db).await, direct).await, "match");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_owner_edits_the_room(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&member]).await;

    assert_forbidden(h.chat.edit_room(&member, room, "Renamed", None).await);
    assert_not_found(
        h.chat
            .edit_room(&user(&db).await, room, "Renamed", None)
            .await,
    );
    assert_invalid(h.chat.edit_room(&owner, room, "x", None).await, "3 to 50");

    h.chat
        .edit_room(&owner, room, "Kadraj Club", Some("New nights"))
        .await
        .unwrap();
    let details = h.chat.room(&member, room).await.unwrap();
    assert_eq!(details.name.as_deref(), Some("Kadraj Club"));
    assert_eq!(details.description.as_deref(), Some("New nights"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_does_not_exist_for_a_non_member(db: PgPool) {
    let h = harness(&db);
    let room = private_room(&h.chat, &user(&db).await, &[]).await;

    assert_not_found(h.chat.room(&user(&db).await, room).await);
}

// The public room list (FR-11.2)

#[sqlx::test(migrations = "../../db/migrations")]
async fn public_rooms_are_listed_most_members_first_and_private_rooms_never(db: PgPool) {
    let h = harness(&db);
    let (owner, a, b) = (user(&db).await, user(&db).await, user(&db).await);
    let small = public_room(&h.chat, &owner, &[]).await;
    let big = public_room(&h.chat, &owner, &[&a, &b]).await;
    let _private = private_room(&h.chat, &owner, &[&a, &b]).await;

    let listed = h.chat.public_rooms(None, 0).await.unwrap();

    let ids: Vec<_> = listed.iter().map(|room| room.id).collect();
    assert_eq!(ids, vec![big, small]);
    assert_eq!(listed[0].members, 3);
    assert_eq!(listed[0].owner, owner.id);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn public_rooms_are_searched_by_name_ignoring_case_and_wildcards(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let club = public_room(&h.chat, &owner, &[]).await;
    let sale = public_room(&h.chat, &owner, &[]).await;
    h.chat
        .edit_room(&owner, club, "Kadraj Film Club", None)
        .await
        .unwrap();
    h.chat
        .edit_room(&owner, sale, "Tickets 50% off", None)
        .await
        .unwrap();

    let found = |search: &'static str| {
        let chat = h.chat.clone();
        async move {
            chat.public_rooms(Some(search), 0)
                .await
                .unwrap()
                .into_iter()
                .map(|room| room.id)
                .collect::<Vec<_>>()
        }
    };
    assert_eq!(found("film club").await, vec![club]);
    assert_eq!(found("50%").await, vec![sale]);
    assert_eq!(found("%").await, vec![sale], "a % is taken literally");
    assert_eq!(
        found("   ").await.len(),
        2,
        "a blank search lists every room"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_public_room_list_has_pages_of_20(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    for _ in 0..21 {
        public_room(&h.chat, &owner, &[]).await;
    }

    assert_eq!(h.chat.public_rooms(None, 0).await.unwrap().len(), 20);
    assert_eq!(h.chat.public_rooms(None, 1).await.unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_search_has_at_most_100_characters(db: PgPool) {
    // As the catalogue's search (SEC-CAT-02): the text goes into an ILIKE pattern.
    let h = harness(&db);
    let long = "a".repeat(101);

    assert_invalid(h.chat.public_rooms(Some(&long), 0).await, "100 characters");
    h.chat
        .public_rooms(Some(&"a".repeat(100)), 0)
        .await
        .unwrap();
}

// Joining (FR-11.2, FR-11.4)

// The preview of one public room (BG-CHAT-09, SEC-CHAT-12)

#[sqlx::test(migrations = "../../db/migrations")]
async fn anyone_can_preview_an_open_public_room(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[&member]).await;
    public_room(&h.chat, &member, &[]).await;

    let preview = h.chat.public_room(room).await.unwrap();

    assert_eq!((preview.id, preview.owner), (room, owner.id));
    assert_eq!(preview.members, 2);
    let listed = h.chat.public_rooms(None, 0).await.unwrap();
    assert!(listed.contains(&preview), "the same as its Discover row");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_room_has_no_preview(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;

    assert_not_found(h.chat.public_room(room).await);
    assert!(h.chat.room(&owner, room).await.is_ok(), "members read it");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_and_a_closed_room_have_no_preview(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let conversation = testing::conversation(&h.chat, ada.id, deniz.id).await;
    let closed = public_room(&h.chat, &ada, &[]).await;
    testing::close(&h.chat, closed).await;
    let removed = public_room(&h.chat, &ada, &[]).await;
    RoomSource::new(&h.chat).remove(removed.0).await.unwrap();

    for room in [conversation, closed, removed, RoomId(Uuid::now_v7())] {
        assert_not_found(h.chat.public_room(room).await);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn anyone_joins_a_public_room_and_joining_again_changes_nothing(db: PgPool) {
    let h = harness(&db);
    let (owner, deniz) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[]).await;

    let joined = h.chat.join_public_room(&deniz, room).await.unwrap();
    let again = h.chat.join_public_room(&deniz, room).await.unwrap();

    assert_eq!(joined.role, RoomRole::Member);
    assert_eq!(joined, again);
    assert_eq!(
        h.chat.members(room).await.unwrap(),
        vec![owner.id, deniz.id]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_room_cannot_be_joined_from_outside(db: PgPool) {
    let h = harness(&db);
    let room = private_room(&h.chat, &user(&db).await, &[]).await;

    assert_not_found(h.chat.join_public_room(&user(&db).await, room).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_101st_member_is_refused_until_someone_leaves(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let members = users(&db, 99).await;
    let refs: Vec<_> = members.iter().collect();
    let room = public_room(&h.chat, &owner, &refs).await;
    let late = user(&db).await;

    assert_conflict(h.chat.join_public_room(&late, room).await, "room is full");

    h.chat.leave_room(&members[0], room).await.unwrap();
    h.chat.join_public_room(&late, room).await.unwrap();
    assert_eq!(h.chat.members(room).await.unwrap().len(), 100);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn joins_at_the_same_time_never_pass_the_limit(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let members = users(&db, 97).await;
    let refs: Vec<_> = members.iter().collect();
    let room = public_room(&h.chat, &owner, &refs).await;

    // The users exist before the joins start, so the six joins really race.
    let joins = users(&db, 6).await.into_iter().map(|joiner| {
        let chat = h.chat.clone();
        tokio::spawn(async move { chat.join_public_room(&joiner, room).await })
    });
    let results = futures_join(joins).await;

    let joined = results.iter().filter(|result| result.is_ok()).count();
    assert_eq!(joined, 2, "98 + 2 = 100 members");
    assert_eq!(h.chat.members(room).await.unwrap().len(), 100);
}

async fn futures_join<T>(handles: impl Iterator<Item = tokio::task::JoinHandle<T>>) -> Vec<T> {
    let mut results = Vec::new();
    for handle in handles.collect::<Vec<_>>() {
        results.push(handle.await.unwrap());
    }
    results
}

// Leaving (FR-11.5, FR-11.7)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_who_leaves_loses_the_room(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&member]).await;

    h.chat.leave_room(&member, room).await.unwrap();

    assert_not_found(h.chat.room(&member, room).await);
    assert_not_found(h.chat.leave_room(&member, room).await);
    assert_eq!(h.chat.members(room).await.unwrap(), vec![owner.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_longest_standing_room_moderator_takes_over_from_a_leaving_owner(db: PgPool) {
    let h = harness(&db);
    let (owner, first, moderator, later_moderator) = (
        user(&db).await,
        user(&db).await,
        user(&db).await,
        user(&db).await,
    );
    let room = private_room(&h.chat, &owner, &[&first, &moderator, &later_moderator]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;
    testing::set_role(&h.chat, room, later_moderator.id, RoomRole::Moderator).await;

    h.chat.leave_room(&owner, room).await.unwrap();

    assert_eq!(
        h.chat.ensure_member(moderator.id, room).await.unwrap().role,
        RoomRole::Owner
    );
    assert_eq!(
        h.chat.ensure_member(first.id, room).await.unwrap().role,
        RoomRole::Member
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn without_room_moderators_the_longest_standing_member_takes_over(db: PgPool) {
    let h = harness(&db);
    let (owner, first, second) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first, &second]).await;

    h.chat.leave_room(&owner, room).await.unwrap();

    assert_eq!(
        h.chat.ensure_member(first.id, room).await.unwrap().role,
        RoomRole::Owner
    );
}

/// Whom `actor` is shown as the next owner, if any (BG-CHAT-05).
async fn successor(h: &Harness, actor: &Actor, room: RoomId) -> Option<UserId> {
    let details = h.chat.room(actor, room).await.unwrap();
    details.successor.map(|user| user.id)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_owner_sees_the_longest_standing_room_moderator_as_successor(db: PgPool) {
    let h = harness(&db);
    let people = users(&db, 4).await;
    let (owner, member, first, second) = (&people[0], &people[1], &people[2], &people[3]);
    let room = private_room(&h.chat, owner, &[member, first, second]).await;
    testing::set_role(&h.chat, room, second.id, RoomRole::Moderator).await;
    testing::set_role(&h.chat, room, first.id, RoomRole::Moderator).await;

    assert_eq!(successor(&h, owner, room).await, Some(first.id));

    // The confirmation names exactly who gets the room.
    h.chat.leave_room(owner, room).await.unwrap();
    let details = h.chat.room(first, room).await.unwrap();
    assert_eq!(details.role, RoomRole::Owner);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn without_room_moderators_the_successor_is_the_longest_standing_member(db: PgPool) {
    let h = harness(&db);
    let (owner, first, second) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first, &second]).await;

    assert_eq!(successor(&h, &owner, room).await, Some(first.id));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_owner_sees_a_successor(db: PgPool) {
    let h = harness(&db);
    let (owner, moderator, member) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&moderator, &member]).await;
    testing::set_role(&h.chat, room, moderator.id, RoomRole::Moderator).await;

    assert_eq!(successor(&h, &moderator, room).await, None);
    assert_eq!(successor(&h, &member, room).await, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_lone_owner_has_no_successor(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;

    assert_eq!(successor(&h, &owner, room).await, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_closes_when_its_last_member_leaves(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = public_room(&h.chat, &owner, &[]).await;

    h.chat.leave_room(&owner, room).await.unwrap();

    assert_not_found(h.chat.members(room).await);
    assert_not_found(h.chat.join_public_room(&user(&db).await, room).await);
    assert_eq!(h.chat.public_rooms(None, 0).await.unwrap(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_conversation_cannot_be_left(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;

    assert_invalid(h.chat.leave_room(&ada, room).await, "cannot be left");
}

// Live delivery follows membership (FR-11.5, FR-11.13)

#[sqlx::test(migrations = "../../db/migrations")]
async fn joining_starts_and_leaving_stops_the_room_frames(db: PgPool) {
    let h = harness(&db);
    let (owner, deniz) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[]).await;
    let mut phone = h.connect(&deniz);

    h.chat.join_public_room(&deniz, room).await.unwrap();
    h.chat.send(&owner, room, text("welcome")).await.unwrap();
    assert_eq!(kinds(&frames(&mut phone)), vec!["chat.message"]);

    h.chat.leave_room(&deniz, room).await.unwrap();
    h.chat
        .send(&owner, room, text("still there?"))
        .await
        .unwrap();
    let received = frames(&mut phone);
    assert_eq!(
        kinds(&received),
        vec!["chat.member_left"],
        "the leaver's devices are told first (design D17), then hear nothing more"
    );
    assert_eq!(received[0].data["user"], serde_json::json!(deniz.id));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_others_are_told_who_left(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&member]).await;
    let mut laptop = h.connect(&owner);
    h.hub.join_room(owner.id, room);

    h.chat.leave_room(&member, room).await.unwrap();

    let received = frames(&mut laptop);
    assert_eq!(kinds(&received), vec!["chat.member_left"]);
    assert_eq!(
        received[0].data["user"],
        serde_json::json!(member.id),
        "the frame names who left"
    );
}

// "My rooms" and unread counters (FR-11.14, FR-11.16)

#[sqlx::test(migrations = "../../db/migrations")]
async fn my_rooms_count_the_other_members_unread_messages_until_opened(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    h.chat.send(&deniz, room, text("one")).await.unwrap();
    h.chat.send(&deniz, room, text("two")).await.unwrap();
    h.chat.send(&ada, room, text("my own")).await.unwrap();

    let listed = h.chat.my_rooms(&ada).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].unread, 2);
    assert_eq!(listed[0].role, RoomRole::Owner);

    h.chat.mark_read(&ada, room).await.unwrap();
    assert_eq!(h.chat.my_rooms(&ada).await.unwrap()[0].unread, 0);

    h.chat.send(&deniz, room, text("three")).await.unwrap();
    assert_eq!(h.chat.my_rooms(&ada).await.unwrap()[0].unread, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_member_does_not_count_older_messages_as_unread(db: PgPool) {
    let h = harness(&db);
    let (owner, late) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[]).await;
    h.chat
        .send(&owner, room, text("before you came"))
        .await
        .unwrap();

    h.chat.join_public_room(&late, room).await.unwrap();

    assert_eq!(h.chat.my_rooms(&late).await.unwrap()[0].unread, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn my_rooms_show_the_other_user_of_a_conversation_and_hide_closed_rooms(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let conversation = testing::conversation(&h.chat, ada.id, deniz.id).await;
    let closed = private_room(&h.chat, &ada, &[]).await;
    testing::close(&h.chat, closed).await;

    let listed = h.chat.my_rooms(&ada).await.unwrap();

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, conversation);
    assert_eq!(listed[0].kind, RoomKind::Direct);
    assert_eq!(listed[0].other, Some(deniz.id));
    assert_eq!(listed[0].name, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_most_recently_active_room_comes_first(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let quiet = private_room(&h.chat, &ada, &[]).await;
    let busy = private_room(&h.chat, &ada, &[]).await;
    h.chat.send(&ada, quiet, text("old news")).await.unwrap();
    h.chat.send(&ada, busy, text("latest")).await.unwrap();

    let order: Vec<_> = h
        .chat
        .my_rooms(&ada)
        .await
        .unwrap()
        .into_iter()
        .map(|room| room.id)
        .collect();

    assert_eq!(order, vec![busy, quiet]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn marking_read_needs_membership(db: PgPool) {
    let h = harness(&db);
    let room = private_room(&h.chat, &user(&db).await, &[]).await;

    assert_not_found(h.chat.mark_read(&user(&db).await, room).await);
}

// Events for screenings (screenings design A3)

#[sqlx::test(migrations = "../../db/migrations")]
async fn leaving_is_announced_and_the_last_leave_closes_the_room(db: PgPool) {
    let mut h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&member]).await;

    h.chat.leave_room(&member, room).await.unwrap();
    assert_eq!(
        h.published(),
        vec![kernel::DomainEvent::RoomMemberLeft {
            room,
            user: member.id
        }]
    );

    h.chat.leave_room(&owner, room).await.unwrap();
    assert_eq!(
        h.published(),
        vec![
            kernel::DomainEvent::RoomMemberLeft {
                room,
                user: owner.id
            },
            kernel::DomainEvent::RoomClosed { room },
        ]
    );
}

// The database refuses what the rules refuse (FR-11.1, FR-11.8)

/// The read mark is stored: a bell that cannot be updated must not fail the request, the next
/// read repairs it (BG-CHAT-14).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_is_read_even_if_its_notice_cannot_be(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let closed = PgPool::connect_lazy_with((*db.connect_options()).clone());
    closed.close().await;
    let notifications = notification::NotificationService::new(
        closed,
        h.identity.clone(),
        identity::VerificationService::new(db.clone()),
        h.hub.clone(),
    );
    let chat = h.chat.clone().with_notifications(notifications);
    let room = testing::conversation(&chat, ada.id, deniz.id).await;
    chat.send(&deniz, room, text("hello")).await.unwrap();
    assert_eq!(chat.my_rooms(&ada).await.unwrap()[0].unread, 1);

    chat.mark_read(&ada, room).await.unwrap();

    assert_eq!(chat.my_rooms(&ada).await.unwrap()[0].unread, 0);
}

// The new owner (BG-CHAT-13, FR-11.7)

/// The new owners announced so far.
fn new_owners(h: &mut Harness) -> Vec<(RoomId, UserId)> {
    let events = h.published().into_iter();
    events
        .filter_map(|event| match event {
            DomainEvent::RoomOwnerChanged { room, owner } => Some((room, owner)),
            _ => None,
        })
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_owner_leaving_announces_the_new_owner(db: PgPool) {
    let mut h = harness(&db);
    let (owner, first, second) = (user(&db).await, user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&first, &second]).await;
    let mut phone = h.connect(&second);
    h.hub.join_room(second.id, room);

    h.chat.leave_room(&owner, room).await.unwrap();

    let received = frames(&mut phone);
    assert_eq!(kinds(&received), ["chat.member_left"]);
    assert_eq!(received[0].data["user"], serde_json::json!(owner.id));
    assert_eq!(received[0].data["owner"], serde_json::json!(first.id));
    assert_eq!(new_owners(&mut h), [(room, first.id)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_leaving_announces_no_owner(db: PgPool) {
    let mut h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &owner, &[&member]).await;
    let mut phone = h.connect(&owner);
    h.hub.join_room(owner.id, room);

    h.chat.leave_room(&member, room).await.unwrap();

    let received = frames(&mut phone);
    assert_eq!(received[0].data["owner"], serde_json::Value::Null);
    assert_eq!(new_owners(&mut h), []);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_last_member_leaving_announces_no_owner(db: PgPool) {
    let mut h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;

    h.chat.leave_room(&owner, room).await.unwrap();

    assert_eq!(new_owners(&mut h), []);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_database_refuses_names_and_messages_of_the_wrong_length(db: PgPool) {
    let h = harness(&db);
    let owner = user(&db).await;
    let room = private_room(&h.chat, &owner, &[]).await;

    let name = sqlx::query("UPDATE chat.rooms SET name = $2 WHERE id = $1")
        .bind(room.0)
        .bind("x".repeat(51))
        .execute(&db)
        .await;
    assert!(name.is_err(), "a 51-character name is refused");

    let description = sqlx::query("UPDATE chat.rooms SET description = $2 WHERE id = $1")
        .bind(room.0)
        .bind("x".repeat(301))
        .execute(&db)
        .await;
    assert!(
        description.is_err(),
        "a 301-character description is refused"
    );

    for body in [String::new(), "x".repeat(2_001)] {
        let message = sqlx::query(
            "INSERT INTO chat.messages (id, room_id, author_id, body) VALUES ($1, $2, $3, $4)",
        )
        .bind(uuid::Uuid::now_v7())
        .bind(room.0)
        .bind(owner.id.0)
        .bind(&body)
        .execute(&db)
        .await;
        assert!(
            message.is_err(),
            "a body of {} characters is refused",
            body.len()
        );
    }
}
