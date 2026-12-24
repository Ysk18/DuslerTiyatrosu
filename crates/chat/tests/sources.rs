//! How moderation reads and removes chat content (moderation contract K5, FR-02.8, FR-15.6).
//! Each test gets a fresh database with every migration applied.

mod common;

use std::sync::Arc;

use chat::{ItemContent, MessageSource, RoomCard, RoomSource, testing};
use common::*;
use kernel::{Actor, MessageId, MovieNightId, RoomId};
use moderation::{
    ContentContext, ContentKind, ContentRef, ContentSource, ContextRoom, ContextRoomKind,
    NewReport, ReportReason,
};
use sqlx::PgPool;
use uuid::Uuid;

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
        assert_eq!(snapshot.author, Some(ada.id));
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

/// SR-45 leaves reports out: a blocked conversation is hidden, but its messages stay reportable.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_message_of_a_blocked_conversation_can_still_be_reported(db: PgPool) {
    // A harasser who blocks the victim does not take the evidence away with them (SEC-MOD-10).
    let h = harness(&db);
    let (ada, deniz) = (h.account("ada").await, h.account("deniz").await);
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;
    let sent = h.chat.send(&ada, room, text("rude words")).await.unwrap();
    h.moderation
        .set_source(ContentKind::Message, Arc::new(MessageSource::new(&h.chat)));
    identity::testing::block(&db, ada.id, deniz.id).await;
    assert_not_found(h.chat.history(&deniz, room, None).await);

    let report = NewReport {
        target: ContentRef {
            kind: ContentKind::Message,
            id: sent.id.0,
        },
        reason: ReportReason::Harassment,
        comment: None,
    };
    h.moderation.report(&deniz, report).await.unwrap();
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
    assert_eq!(seen.author, Some(owner.id));
    assert_eq!(seen.text, "Test room");

    let seen = source.snapshot(&member, private.0).await.unwrap();
    assert_eq!(seen.text, "Secret Club\nMembers only");
    source.snapshot(&staff(&db).await, private.0).await.unwrap();
    assert_not_found(source.snapshot(&user(&db).await, private.0).await);
}

/// SEC-CHAT-15 (#516): the owner writes a description and leaves; a report of the room names
/// them, not the member who inherited it, until the new owner writes texts of their own.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_report_names_who_wrote_its_texts_not_the_new_owner(db: PgPool) {
    let h = harness(&db);
    let (writer, heir, moderator) = (user(&db).await, user(&db).await, staff(&db).await);
    let room = private_room(&h.chat, &writer, &[&heir]).await;
    h.chat
        .edit_room(
            &writer,
            room,
            "Night Owls",
            Some("Words nobody should read"),
        )
        .await
        .unwrap();
    h.chat.leave_room(&writer, room).await.unwrap();
    let source = RoomSource::new(&h.chat);

    let seen = source.snapshot(&moderator, room.0).await.unwrap();
    assert_eq!(
        seen.author,
        Some(writer.id),
        "who wrote the texts, not the owner now"
    );
    assert_eq!(seen.text, "Night Owls\nWords nobody should read");

    // Saving the same texts again writes nothing.
    h.chat
        .edit_room(&heir, room, "Night Owls", Some("Words nobody should read"))
        .await
        .unwrap();
    let seen = source.snapshot(&moderator, room.0).await.unwrap();
    assert_eq!(seen.author, Some(writer.id));

    h.chat
        .edit_room(&heir, room, "Night Owls", Some("A friendly club"))
        .await
        .unwrap();
    let seen = source.snapshot(&moderator, room.0).await.unwrap();
    assert_eq!(seen.author, Some(heir.id), "new texts have a new writer");

    let created = h
        .chat
        .create_room(&moderator, new_private_room("Staff Picks"))
        .await
        .unwrap();
    let seen = source.snapshot(&moderator, created.0).await.unwrap();
    assert_eq!(
        seen.author,
        Some(moderator.id),
        "the creator wrote a new room's texts"
    );
}

/// SEC-CHAT-15 (#516), ADR 0020: the writer deletes their account and the room passes on; the
/// report still names them, by the username they had, and nobody else.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_report_keeps_the_writers_name_after_their_account_is_deleted(db: PgPool) {
    let h = harness(&db);
    let (writer, heir) = (user(&db).await, user(&db).await);
    let name = h
        .identity
        .usernames(&[writer.id])
        .await
        .unwrap()
        .remove(&writer.id)
        .unwrap();
    let room = private_room(&h.chat, &writer, &[&heir]).await;
    h.chat
        .edit_room(
            &writer,
            room,
            "Night Owls",
            Some("Words nobody should read"),
        )
        .await
        .unwrap();

    delete_account(&db, &h, &writer).await;

    let seen = RoomSource::new(&h.chat)
        .snapshot(&staff(&db).await, room.0)
        .await
        .unwrap();
    assert_eq!(seen.author, None);
    assert_eq!(seen.author_name.as_deref(), Some(name.as_str()));
    assert_eq!(seen.text, "Night Owls\nWords nobody should read");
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

// The context a Moderator sees around an item (BG-CHAT-16, SEC-MOD-08)

/// The ids around `message`, oldest first, and the position of the message itself.
async fn around(
    source: &MessageSource,
    message: MessageId,
    n: u8,
) -> (ContentContext, Vec<MessageId>) {
    let context = source.context(message.0, n).await.unwrap();
    let context = context.expect("a message has a context");
    let targets: Vec<_> = context.around.iter().filter(|i| i.target).collect();
    assert_eq!(targets.len(), 1, "the message itself is marked once");
    assert_eq!(targets[0].id, message.0);
    let ids = context.around.iter().map(|i| MessageId(i.id)).collect();
    (context, ids)
}

/// `n` messages of `who` in `room`, oldest first.
async fn say(h: &Harness, who: &Actor, room: RoomId, n: usize) -> Vec<MessageId> {
    let mut sent = Vec::with_capacity(n);
    for i in 0..n {
        let message = h.chat.send(who, room, text(&format!("message {i}")));
        sent.push(message.await.unwrap().id);
    }
    sent
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_message_context_has_its_room_and_neighbours(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let other = private_room(&h.chat, &ada, &[]).await;
    let sent = say(&h, &ada, room, 7).await;
    say(&h, &ada, other, 1).await;
    let source = MessageSource::new(&h.chat);

    let (context, ids) = around(&source, sent[3], 2).await;

    let expected = ContextRoom {
        id: room.0,
        kind: ContextRoomKind::Private,
        name: Some("Test room".into()),
    };
    assert_eq!(context.room, Some(expected));
    assert_eq!(context.review, None);
    assert_eq!(ids, sent[1..=5], "two before and two after, oldest first");
    let target = &context.around[2];
    assert_eq!(target.author, Some(ada.id));
    assert_eq!(target.text.as_deref(), Some("message 3"));
    assert!(context.around.is_sorted_by_key(|item| item.created_at));

    let (_, first) = around(&source, sent[0], 2).await;
    assert_eq!(first, sent[..3], "nothing before the first message");
    let unknown = source.context(Uuid::now_v7(), 2).await.unwrap();
    assert_eq!(unknown, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn context_includes_deleted_and_removed_neighbours(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let sent = say(&h, &ada, room, 3).await;
    let card = RoomCard::MovieNight(MovieNightId(Uuid::now_v7()));
    let card = h.chat.post_card(ada.id, room, card).await.unwrap();
    let source = MessageSource::new(&h.chat);
    h.chat.delete_message(&ada, room, sent[0]).await.unwrap();
    source.remove(sent[1].0).await.unwrap();

    let (context, ids) = around(&source, sent[2], 3).await;

    assert_eq!(ids, [sent[0], sent[1], sent[2], card]);
    let items: Vec<_> = context
        .around
        .iter()
        .map(|item| (item.text.as_deref(), item.deleted, item.removed))
        .collect();
    assert_eq!(
        items,
        [
            (None, true, false),
            (Some("message 1"), false, true),
            (Some("message 2"), false, false),
            (None, false, false),
        ]
    );
    // The reported message itself may be gone by now; a closed room is still evidence.
    source.remove(sent[2].0).await.unwrap();
    testing::close(&h.chat, room).await;
    let (context, _) = around(&source, sent[2], 1).await;
    assert!(
        context
            .around
            .iter()
            .any(|item| item.target && item.removed)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn context_around_is_capped_at_10(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let sent = say(&h, &ada, room, 23).await;

    let (_, ids) = around(&MessageSource::new(&h.chat), sent[11], u8::MAX).await;

    assert_eq!(ids, sent[1..=21]);
}

/// Nobody reported the other messages of a private conversation, and staff cannot read it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_conversation_context_has_no_neighbours(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = testing::conversation(&h.chat, ada.id, deniz.id).await;
    let sent = say(&h, &ada, room, 3).await;

    let (context, ids) = around(&MessageSource::new(&h.chat), sent[1], 10).await;

    assert_eq!(ids, [sent[1]], "only the reported message");
    let expected = ContextRoom {
        id: room.0,
        kind: ContextRoomKind::Direct,
        name: None,
    };
    assert_eq!(context.room, Some(expected));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn around_zero_gives_only_the_room(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let public = public_room(&h.chat, &ada, &[]).await;
    let conversation = testing::conversation(&h.chat, ada.id, deniz.id).await;
    let source = MessageSource::new(&h.chat);

    for (room, kind) in [
        (public, ContextRoomKind::Public),
        (conversation, ContextRoomKind::Direct),
    ] {
        let message = say(&h, &ada, room, 1).await[0];
        let context = source.context(message.0, 0).await.unwrap().unwrap();
        assert_eq!(context.around, [], "a queue row carries no text");
        let shown = context.room.expect("the room");
        assert_eq!((shown.id, shown.kind), (room.0, kind));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_context_is_the_room(db: PgPool) {
    let h = harness(&db);
    let room = public_room(&h.chat, &user(&db).await, &[]).await;
    let source = RoomSource::new(&h.chat);
    source.remove(room.0).await.unwrap();

    let context = source.context(room.0, 3).await.unwrap().unwrap();

    let expected = ContextRoom {
        id: room.0,
        kind: ContextRoomKind::Public,
        name: Some("Test room".into()),
    };
    assert_eq!(context.room, Some(expected), "also after its removal");
    assert_eq!((context.around, context.review), (vec![], None));
    assert_eq!(source.context(Uuid::now_v7(), 3).await.unwrap(), None);
}

// SR-19 (#272): an Admin's restore shows removed content again.

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_restored_message_is_back_in_the_history(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let sent = h
        .chat
        .send(&ada, room, text("fine after all"))
        .await
        .unwrap();
    let source = MessageSource::new(&h.chat);
    source.remove(sent.id.0).await.unwrap();

    source.restore(sent.id.0).await.unwrap();
    // A message that is not removed has nothing to restore (#425 review).
    assert_not_found(source.restore(sent.id.0).await);

    let history = h.chat.history(&deniz, room, None).await.unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, sent.id);
}

/// A removed room opens again, unless it had been closed before the removal (by its last
/// member): `remove_room` closes it only when it was open.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_restored_room_opens_again_unless_it_was_closed_before(db: PgPool) {
    let h = harness(&db);
    let (owner, member) = (user(&db).await, user(&db).await);
    let open = public_room(&h.chat, &owner, &[&member]).await;
    let closed = public_room(&h.chat, &owner, &[&member]).await;
    testing::close(&h.chat, closed).await;
    let source = RoomSource::new(&h.chat);
    for room in [open, closed] {
        source.remove(room.0).await.unwrap();
    }

    for room in [open, closed] {
        source.restore(room.0).await.unwrap();
    }

    h.chat.room(&member, open).await.unwrap();
    assert_not_found(h.chat.room(&member, closed).await);
}

/// #425 review: a removed room whose owner deleted their account meanwhile (account deletion
/// passes on only open rooms) gets its next owner by the leave rule when it is restored, and
/// stays closed when nobody is left; it never opens without an owner.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_restored_room_gets_an_owner_or_stays_closed(db: PgPool) {
    let h = harness(&db);
    let (owner, member, alone) = (user(&db).await, user(&db).await, user(&db).await);
    let shared = public_room(&h.chat, &owner, &[&member]).await;
    let lonely = public_room(&h.chat, &alone, &[]).await;
    let source = RoomSource::new(&h.chat);
    for room in [shared, lonely] {
        source.remove(room.0).await.unwrap();
    }
    for gone in [&owner, &alone] {
        sqlx::query("DELETE FROM identity.users WHERE id = $1")
            .bind(gone.id.0)
            .execute(&db)
            .await
            .unwrap();
    }

    for room in [shared, lonely] {
        source.restore(room.0).await.unwrap();
    }

    let membership = h.chat.ensure_member(member.id, shared).await.unwrap();
    assert_eq!(
        membership.role,
        chat::RoomRole::Owner,
        "the next owner by the leave rule"
    );
    // The leave rule includes D18: no verified member was left, so the public room is private.
    assert_eq!(membership.kind, chat::RoomKind::Private);
    let closed: bool =
        sqlx::query_scalar("SELECT closed_at IS NOT NULL FROM chat.rooms WHERE id = $1")
            .bind(lonely.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(closed, "nobody is left, so the room stays closed");
}

/// #425 review: a message deleted with its author's account cannot come back, and the restore
/// says so instead of pretending it worked.
#[sqlx::test(migrations = "../../db/migrations")]
async fn restoring_a_message_that_is_gone_is_not_found(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let sent = h.chat.send(&ada, room, text("spam")).await.unwrap();
    let source = MessageSource::new(&h.chat);
    source.remove(sent.id.0).await.unwrap();
    sqlx::query("DELETE FROM chat.messages WHERE id = $1")
        .bind(sent.id.0)
        .execute(&db)
        .await
        .unwrap();

    assert_not_found(source.restore(sent.id.0).await);
}
