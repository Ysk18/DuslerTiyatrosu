//! How moderation reads and removes chat content (moderation contract K5, FR-02.8, FR-15.6).
//! Each test gets a fresh database with every migration applied.

mod common;

use std::sync::Arc;

use chat::{ItemContent, MessageSource, RoomSource, testing};
use common::*;
use moderation::{ContentKind, ContentRef, ContentSource, NewReport, ReportReason};
use sqlx::PgPool;

// Messages

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_and_staff_see_a_message_and_strangers_do_not(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let sent = h
        .chat
        .send(&ada, room, text("see you Friday"))
        .await
        .unwrap();
    let source = MessageSource::new(&h.chat);

    for viewer in [&deniz, &staff(&db).await] {
        let snapshot = source.snapshot(viewer, sent.id.0).await.unwrap();
        assert_eq!(snapshot.author, ada.id);
        assert_eq!(snapshot.text, "see you Friday");
    }
    assert_not_found(source.snapshot(&user(&db).await, sent.id.0).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_message_cannot_be_reported(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let sent = h.chat.send(&ada, room, text("gone")).await.unwrap();
    h.chat.delete_message(&ada, room, sent.id).await.unwrap();

    assert_not_found(
        MessageSource::new(&h.chat)
            .snapshot(&staff(&db).await, sent.id.0)
            .await,
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_message_is_gone_for_members_and_kept_for_staff(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz, moderator) = (user(&db).await, user(&db).await, staff(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let sent = h.chat.send(&ada, room, text("spam spam")).await.unwrap();
    let mut phone = h.connect(&deniz);
    h.hub.join_room(deniz.id, room);
    let source = MessageSource::new(&h.chat);

    source.remove(sent.id.0).await.unwrap();
    source.remove(sent.id.0).await.unwrap();

    assert_eq!(h.chat.history(&deniz, room, None).await.unwrap(), vec![]);
    assert_eq!(kinds(&frames(&mut phone)), vec!["chat.message_removed"]);
    assert_not_found(source.snapshot(&moderator, sent.id.0).await);
    assert_not_found(h.chat.delete_message(&ada, room, sent.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn staff_who_are_members_see_removed_messages_marked_in_the_history(db: PgPool) {
    let h = harness(&db);
    let (ada, moderator) = (user(&db).await, staff(&db).await);
    let room = private_room(&h.chat, &ada, &[&moderator]).await;
    let sent = h.chat.send(&ada, room, text("spam spam")).await.unwrap();

    MessageSource::new(&h.chat).remove(sent.id.0).await.unwrap();

    let history = h.chat.history(&moderator, room, None).await.unwrap();
    assert_eq!(history.len(), 1);
    assert!(history[0].removed);
    assert!(matches!(history[0].content, ItemContent::Text { .. }));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_report_reads_the_message_as_the_reporter(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (h.account("ada").await, h.account("deniz").await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let sent = h.chat.send(&ada, room, text("rude words")).await.unwrap();
    h.moderation
        .set_source(ContentKind::Message, Arc::new(MessageSource::new(&h.chat)));
    let report = || NewReport {
        target: ContentRef {
            kind: ContentKind::Message,
            id: sent.id.0,
        },
        reason: ReportReason::Harassment,
        comment: None,
    };

    h.moderation.report(&deniz, report()).await.unwrap();
    assert_not_found(h.moderation.report(&h.account("cem").await, report()).await);
}

// Rooms

#[sqlx::test(migrations = "../../db/migrations")]
async fn anyone_sees_a_public_room_and_only_members_a_private_one(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let public = public_room(&h.chat, &owner, &[]).await;
    let private = private_room(&h.chat, &owner, &[&member]).await;
    h.chat
        .edit_room(&owner, private, "Secret Club", Some("Members only"))
        .await
        .unwrap();
    let source = RoomSource::new(&h.chat);

    let seen = source.snapshot(&user(&db).await, public.0).await.unwrap();
    assert_eq!(seen.author, owner.id);
    assert_eq!(seen.text, "Test room");

    let seen = source.snapshot(&member, private.0).await.unwrap();
    assert_eq!(seen.text, "Secret Club\nMembers only");
    source.snapshot(&staff(&db).await, private.0).await.unwrap();
    assert_not_found(source.snapshot(&user(&db).await, private.0).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_is_not_a_reportable_room(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;

    assert_not_found(RoomSource::new(&h.chat).snapshot(&ada, room.0).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_room_is_closed_for_everyone(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[&member]).await;
    let source = RoomSource::new(&h.chat);

    source.remove(room.0).await.unwrap();
    source.remove(room.0).await.unwrap();

    assert_not_found(h.chat.room(&member, room).await);
    assert_eq!(h.chat.public_rooms(None, 0).await.unwrap(), vec![]);
    assert_not_found(source.snapshot(&staff(&db).await, room.0).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_members_and_screenings_learn_once_that_a_room_was_removed(db: PgPool) {
    let mut h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let room = public_room(&h.chat, &owner, &[&member]).await;
    let mut phone = h.connect(&member);
    h.hub.join_room(member.id, room);
    let source = RoomSource::new(&h.chat);

    source.remove(room.0).await.unwrap();
    source.remove(room.0).await.unwrap();

    assert_eq!(kinds(&frames(&mut phone)), vec!["chat.room_closed"]);
    assert_eq!(
        h.published(),
        vec![kernel::DomainEvent::RoomClosed { room }]
    );
}
