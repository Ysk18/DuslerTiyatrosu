//! Notifications: one per recipient and event, combined messages, hiding, the list, read
//! marks, live delivery and the clean-up (FR-12.1–FR-12.8, UC-12.1, UC-12.2). Design:
//! `docs/superpowers/specs/2026-11-28-notification-backend-design.md`.

mod common;

use common::*;
use identity::AccountType;
use kernel::{
    Actor, AppError, DomainEvent, FilmEventId, MessageId, MovieNightId, VerificationDecision,
};
use notification::{NotificationKind, Subject, SubjectOf};
use serde_json::json;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

// Who gets which notification (FR-12.1, FR-12.2)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_match_request_notifies_only_its_target(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );

    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    })
    .await;

    let items = h.list(&bob).await;
    assert_eq!(items.len(), 1);
    let item = &items[0];
    assert_eq!(item.kind, NotificationKind::MatchRequested);
    assert_eq!(item.text, "Match request from ada");
    let actor = item.actor.as_ref().unwrap();
    assert_eq!((actor.id, actor.username.as_str()), (ada.id, "ada"));
    assert!(!actor.verified);
    assert_eq!(
        (item.target_kind.as_str(), item.target_id),
        ("user", ada.id.0)
    );
    assert_eq!(item.room, None);
    assert_eq!(item.count, 1);
    assert!(!item.read);
    assert!(h.list(&ada).await.is_empty());
    assert!(h.list(&cem).await.is_empty());
}

/// BG-SOC-09: the actor's blue tick names its account type; an actor without the tick has none.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_verified_actor_carries_the_account_type(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );
    h.verify(&ada, AccountType::Critic).await;

    for requester in [&ada, &bob] {
        h.handle(DomainEvent::MatchRequested {
            requester: requester.id,
            target: cem.id,
        })
        .await;
    }

    let actors: Vec<_> = h
        .list(&cem)
        .await
        .into_iter()
        .map(|item| item.actor.unwrap())
        .map(|actor| (actor.username, actor.verified, actor.account_type))
        .collect();
    assert_eq!(
        actors,
        vec![
            ("bob".to_owned(), false, None),
            ("ada".to_owned(), true, Some(AccountType::Critic)),
        ]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_approved_match_notifies_the_user_who_asked_first(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);

    h.handle(DomainEvent::MatchApproved {
        a: ada.id,
        b: bob.id,
    })
    .await;

    let items = h.list(&ada).await;
    assert_eq!(kinds(&items), vec![NotificationKind::MatchApproved]);
    assert_eq!(items[0].text, "bob accepted your match request");
    assert_eq!(items[0].target_id, bob.id.0);
    assert!(h.list(&bob).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_message_notifies_its_recipient_with_a_link_to_the_conversation(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let conversation = room();

    h.message(conversation, &ada, &bob).await;

    let items = h.list(&bob).await;
    assert_eq!(kinds(&items), vec![NotificationKind::DirectMessage]);
    assert_eq!(items[0].text, "New message from ada");
    assert_eq!(items[0].target_kind, "conversation");
    assert_eq!(items[0].target_id, conversation.0);
    assert_eq!(items[0].room, Some(conversation.0));
    assert!(h.list(&ada).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn room_moderator_and_removal_notices_link_to_the_room(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let (club, other) = (room(), room());

    h.handle(DomainEvent::RoomModeratorAppointed {
        room: club,
        user: ada.id,
    })
    .await;
    h.handle(DomainEvent::RoomMemberRemoved {
        room: other,
        user: ada.id,
    })
    .await;

    let items = h.list(&ada).await;
    assert_eq!(
        kinds(&items),
        vec![
            NotificationKind::RemovedFromRoom,
            NotificationKind::RoomModerator
        ]
    );
    assert_eq!(items[0].text, "You were removed from a room");
    assert_eq!(items[1].text, "You're now a room moderator in a room");
    assert_eq!(
        (items[1].target_kind.as_str(), items[1].target_id),
        ("room", club.0)
    );
    assert!(items.iter().all(|item| item.actor.is_none()));
}

/// BG-CHAT-13: the owner left, so the room has a new one; only they hear of it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_new_owner_hears_that_they_own_the_room(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let club = room();
    let event = DomainEvent::RoomOwnerChanged {
        room: club,
        owner: ada.id,
    };

    h.handle(event.clone()).await;
    h.handle(event).await;

    let items = h.list(&ada).await;
    assert_eq!(kinds(&items), vec![NotificationKind::RoomOwner]);
    assert_eq!(items[0].text, "You're now the owner of a room");
    assert_eq!(
        (items[0].target_kind.as_str(), items[0].target_id),
        ("room", club.0)
    );
    assert_eq!(items[0].room, Some(club.0));
    assert_eq!(items[0].actor, None);
    assert!(h.list(&bob).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removed_content_notifies_its_author_with_the_reason(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let review = Uuid::now_v7();

    h.handle(DomainEvent::ContentRemoved {
        author: ada.id,
        kind: "review",
        id: review,
        reason: "Spoilers without a warning.".into(),
    })
    .await;

    let items = h.list(&ada).await;
    assert_eq!(kinds(&items), vec![NotificationKind::ContentRemoved]);
    assert_eq!(
        items[0].text,
        "Your review was removed because it broke the community rules. Spoilers without a warning."
    );
    assert_eq!(
        (items[0].target_kind.as_str(), items[0].target_id),
        ("review", review)
    );
}

/// `ContentRemoved` of `ada`'s list `id` with `reason`.
fn list_removed(ada: &Actor, id: Uuid, reason: &str) -> DomainEvent {
    DomainEvent::ContentRemoved {
        author: ada.id,
        kind: "list",
        id,
        reason: reason.into(),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_second_removal_while_the_first_notice_is_unread_tells_the_new_reason(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let list = Uuid::now_v7();
    h.handle(list_removed(&ada, list, "Spam.")).await;
    let first = h.list(&ada).await.remove(0);
    let mut phone = h.connect(&ada);

    // An Admin restored it; it was reported and removed again, for another reason.
    h.handle(list_removed(&ada, list, "Hate speech.")).await;

    let items = h.list(&ada).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].id, first.id);
    assert_eq!(
        items[0].text,
        "Your list was removed because it broke the community rules. Hate speech."
    );
    assert!(!items[0].read);
    assert_eq!(items[0].count, 1);
    assert!(items[0].time > first.time);
    assert_eq!(h.unread(&ada).await, 1);
    let received = frames(&mut phone);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].kind, "notification.updated");
    assert_eq!(received[0].data["notification"]["text"], items[0].text);
    assert_eq!(received[0].data["unread"], 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_removal_delivered_twice_changes_nothing(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let list = Uuid::now_v7();
    h.handle(list_removed(&ada, list, "Spam.")).await;
    let first = h.list(&ada).await;
    let mut phone = h.connect(&ada);

    h.handle(list_removed(&ada, list, "Spam.")).await;

    let items = h.list(&ada).await;
    assert_eq!(items.len(), 1);
    assert_eq!(
        (items[0].id, &items[0].text, items[0].time),
        (first[0].id, &first[0].text, first[0].time)
    );
    assert!(frames(&mut phone).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_screening_notice_reaches_each_recipient_once(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );
    let (club, night, event) = (room(), Uuid::now_v7(), Uuid::now_v7());

    h.notice("vote_reminder", club, night, &[&ada, &bob]).await;
    h.notice("event_reminder", club, event, &[&ada]).await;

    let ada_items = h.list(&ada).await;
    assert_eq!(
        kinds(&ada_items),
        vec![
            NotificationKind::EventReminder,
            NotificationKind::VoteReminder
        ]
    );
    assert_eq!(ada_items[1].text, "Voting closes in 1 hour");
    assert_eq!(
        (ada_items[1].target_kind.as_str(), ada_items[1].target_id),
        ("movie_night", night)
    );
    assert_eq!(
        (ada_items[0].target_kind.as_str(), ada_items[0].target_id),
        ("film_event", event)
    );
    assert_eq!(ada_items[0].room, Some(club.0));
    assert_eq!(
        kinds(&h.list(&bob).await),
        vec![NotificationKind::VoteReminder]
    );
    assert!(h.list(&cem).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_screening_notice_is_ignored(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;

    h.notice("night_exploded", room(), Uuid::now_v7(), &[&ada])
        .await;

    assert!(h.list(&ada).await.is_empty());
}

/// An Admin's decision on `user`'s application `application` (identity `VerificationDecided`).
fn decided(
    user: &kernel::Actor,
    application: Uuid,
    decision: VerificationDecision,
    reason: Option<&str>,
) -> DomainEvent {
    DomainEvent::VerificationDecided {
        user: user.id,
        application,
        decision,
        reason: reason.map(str::to_owned),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_verification_decision_notifies_only_the_applicant(db: PgPool) {
    let h = harness(&db);
    let (deniz, bob) = (h.account("deniz").await, h.account("bob").await);
    let application = Uuid::now_v7();

    h.handle(decided(
        &deniz,
        application,
        VerificationDecision::Approved,
        None,
    ))
    .await;

    let items = h.list(&deniz).await;
    assert_eq!(kinds(&items), vec![NotificationKind::VerificationApproved]);
    let item = &items[0];
    assert_eq!(item.text, "Your application was approved");
    // From the platform: no user is named, not even the deciding Admin (plan stage 3).
    assert_eq!(item.actor, None);
    assert_eq!(
        (item.target_kind.as_str(), item.target_id),
        ("verification", application)
    );
    assert!(h.list(&bob).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_rejection_and_a_revocation_carry_the_reason_the_applicant_sees(db: PgPool) {
    let h = harness(&db);
    let (deniz, ece) = (h.account("deniz").await, h.account("ece").await);
    let (first, second) = (Uuid::now_v7(), Uuid::now_v7());

    h.handle(decided(
        &deniz,
        first,
        VerificationDecision::Rejected,
        Some("The link does not show the club yet."),
    ))
    .await;
    h.handle(decided(&ece, second, VerificationDecision::Approved, None))
        .await;
    h.handle(decided(
        &ece,
        second,
        VerificationDecision::Revoked,
        Some("  The newsletter link no longer shows the reviews.  "),
    ))
    .await;

    let rejected = h.list(&deniz).await;
    assert_eq!(
        kinds(&rejected),
        vec![NotificationKind::VerificationRejected]
    );
    assert_eq!(
        rejected[0].text,
        "Your application was not approved. The link does not show the club yet."
    );
    // Approved, then revoked on the same application: two notices, the newest first.
    let revoked = h.list(&ece).await;
    assert_eq!(
        kinds(&revoked),
        vec![
            NotificationKind::VerificationRevoked,
            NotificationKind::VerificationApproved
        ]
    );
    assert_eq!(
        revoked[0].text,
        "Your blue tick was removed. The newsletter link no longer shows the reviews."
    );
    assert_eq!(revoked[0].target_id, second);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_verification_decision_twice_gives_one_notice(db: PgPool) {
    let h = harness(&db);
    let deniz = h.account("deniz").await;
    let event = decided(
        &deniz,
        Uuid::now_v7(),
        VerificationDecision::Rejected,
        Some("No link."),
    );

    h.handle(event.clone()).await;
    h.handle(event).await;

    assert_eq!(h.list(&deniz).await.len(), 1);
    assert_eq!(h.unread(&deniz).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reviewed_report_tells_each_reporter_and_nobody_else(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );
    let item = Uuid::now_v7();

    // bob and cem reported ada's content; staff closed the queue item (FR-15.8).
    h.handle(DomainEvent::ReportsReviewed {
        item,
        reporters: vec![bob.id, cem.id],
    })
    .await;

    for reporter in [&bob, &cem] {
        let items = h.list(reporter).await;
        assert_eq!(kinds(&items), vec![NotificationKind::ReportReviewed]);
        let item_view = &items[0];
        assert_eq!(
            item_view.text,
            "Your report was reviewed. Thanks for helping keep Solaris kind."
        );
        assert_eq!(item_view.actor, None);
        // The queue item, never the reported content (D7).
        assert_eq!(
            (item_view.target_kind.as_str(), item_view.target_id),
            ("report", item)
        );
        assert_eq!(item_view.film, None);
        assert_eq!(h.unread(reporter).await, 1);
    }
    // The author learns about a removal from `ContentRemoved`, not from this.
    assert!(h.list(&ada).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_review_twice_gives_one_notice_per_reporter(db: PgPool) {
    let h = harness(&db);
    let bob = h.account("bob").await;
    let event = DomainEvent::ReportsReviewed {
        item: Uuid::now_v7(),
        reporters: vec![bob.id, bob.id],
    };

    h.handle(event.clone()).await;
    h.handle(event).await;

    assert_eq!(h.list(&bob).await.len(), 1);
    assert_eq!(h.unread(&bob).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn two_reviewed_items_are_two_notices(db: PgPool) {
    let h = harness(&db);
    let bob = h.account("bob").await;
    for _ in 0..2 {
        h.handle(DomainEvent::ReportsReviewed {
            item: Uuid::now_v7(),
            reporters: vec![bob.id],
        })
        .await;
    }

    assert_eq!(
        kinds(&h.list(&bob).await),
        vec![NotificationKind::ReportReviewed; 2]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_reporter_does_not_stop_the_others(db: PgPool) {
    let h = harness(&db);
    let bob = h.account("bob").await;

    h.handle(DomainEvent::ReportsReviewed {
        item: Uuid::now_v7(),
        reporters: vec![kernel::UserId(Uuid::now_v7()), bob.id],
    })
    .await;

    assert_eq!(h.list(&bob).await.len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removal_leaves_the_reporters_notice_alone(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let (item, review) = (Uuid::now_v7(), Uuid::now_v7());
    h.handle(DomainEvent::ReportsReviewed {
        item,
        reporters: vec![bob.id],
    })
    .await;

    h.handle(DomainEvent::ContentRemoved {
        author: ada.id,
        kind: "review",
        id: review,
        reason: "Spam.".into(),
    })
    .await;

    assert_eq!(
        kinds(&h.list(&bob).await),
        vec![NotificationKind::ReportReviewed]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_withdrawn_match_request_takes_back_its_unread_notice(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );
    for requester in [&ada, &cem] {
        h.handle(DomainEvent::MatchRequested {
            requester: requester.id,
            target: bob.id,
        })
        .await;
    }
    // ada also asked cem, who keeps that notice.
    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: cem.id,
    })
    .await;

    h.handle(DomainEvent::MatchRequestWithdrawn {
        requester: ada.id,
        target: bob.id,
    })
    .await;

    // Only ada's request to bob goes (#136); cem's request to bob and ada's to cem stay.
    let items = h.list(&bob).await;
    assert_eq!(kinds(&items), vec![NotificationKind::MatchRequested]);
    assert_eq!(items[0].actor.as_ref().unwrap().id, cem.id);
    assert_eq!(h.unread(&bob).await, 1);
    assert_eq!(h.list(&cem).await.len(), 1);
    // Withdrawing again (the event repeated) changes nothing.
    h.handle(DomainEvent::MatchRequestWithdrawn {
        requester: ada.id,
        target: bob.id,
    })
    .await;
    assert_eq!(h.list(&bob).await.len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_read_match_request_notice_stays_after_the_withdrawal(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    })
    .await;
    let id = h.list(&bob).await[0].id;
    h.notifications.mark_read(&bob, id).await.unwrap();
    let mut phone = h.connect(&bob);

    h.handle(DomainEvent::MatchRequestWithdrawn {
        requester: ada.id,
        target: bob.id,
    })
    .await;

    // Already seen: it stays in the history, as read notices of other kinds do.
    assert_eq!(h.list(&bob).await.len(), 1);
    assert_eq!(h.unread(&bob).await, 0);
    assert!(
        frames(&mut phone).is_empty(),
        "nothing went, so nothing is sent"
    );
}

// Spoiler marks (FR-11.17)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_spoiler_mark_tells_the_author_once_without_naming_the_marker(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let (club, message) = (room(), kernel::MessageId(Uuid::now_v7()));
    let event = DomainEvent::SpoilerMarked {
        room: club,
        message,
        author: ada.id,
    };

    h.handle(event.clone()).await;
    h.handle(event).await;

    let items = h.list(&ada).await;
    assert_eq!(kinds(&items), vec![NotificationKind::SpoilerMarked]);
    assert_eq!(
        items[0].text,
        "A room moderator marked your message as a spoiler"
    );
    assert_eq!(
        (items[0].target_kind.as_str(), items[0].target_id),
        ("room", club.0)
    );
    assert!(items[0].actor.is_none());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_spoiler_mark_takes_its_unread_notice_with_it(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let club = room();
    let (first, second) = (
        kernel::MessageId(Uuid::now_v7()),
        kernel::MessageId(Uuid::now_v7()),
    );
    for message in [first, second] {
        h.handle(DomainEvent::SpoilerMarked {
            room: club,
            message,
            author: ada.id,
        })
        .await;
    }

    h.handle(DomainEvent::SpoilerMarkRemoved {
        room: club,
        message: first,
        author: ada.id,
    })
    .await;

    // Only the first message's notice goes.
    assert_eq!(h.list(&ada).await.len(), 1);
    assert_eq!(h.unread(&ada).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_read_spoiler_mark_notice_stays_after_the_mark_is_removed(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let (club, message) = (room(), kernel::MessageId(Uuid::now_v7()));
    h.handle(DomainEvent::SpoilerMarked {
        room: club,
        message,
        author: ada.id,
    })
    .await;
    let id = h.list(&ada).await[0].id;
    h.notifications.mark_read(&ada, id).await.unwrap();

    h.handle(DomainEvent::SpoilerMarkRemoved {
        room: club,
        message,
        author: ada.id,
    })
    .await;

    assert_eq!(h.list(&ada).await.len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn other_events_create_nothing(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;

    h.handle(DomainEvent::MessageSent {
        room: room(),
        message: kernel::MessageId(Uuid::now_v7()),
        author: ada.id,
    })
    .await;
    h.handle(DomainEvent::RatingLogged {
        user: ada.id,
        film: kernel::FilmId(1),
    })
    .await;

    assert!(h.list(&ada).await.is_empty());
}

// Who may cause one (FR-12.5)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_user_causes_no_notification(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    identity::testing::suspend(&db, ada.id).await;

    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    })
    .await;
    h.message(room(), &ada, &bob).await;

    assert!(h.list(&bob).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_recipient_or_actor_is_skipped(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let ghost = kernel::UserId(Uuid::now_v7());

    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: ghost,
    })
    .await;
    h.handle(DomainEvent::MatchRequested {
        requester: ghost,
        target: ada.id,
    })
    .await;

    assert!(h.list(&ada).await.is_empty());
}

// The same event twice (FR-12.6) and combined messages (FR-12.7)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_event_twice_creates_one_notification(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let night = Uuid::now_v7();
    let request = DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    };

    h.handle(request.clone()).await;
    h.handle(request).await;
    h.notice("night_live", room(), night, &[&bob]).await;
    h.notice("night_live", room(), night, &[&bob]).await;

    assert_eq!(h.list(&bob).await.len(), 2);
    assert_eq!(h.unread(&bob).await, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn messages_from_one_sender_are_combined_while_unread(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );
    let (with_ada, with_cem) = (room(), room());

    for _ in 0..3 {
        h.message(with_ada, &ada, &bob).await;
    }
    h.message(with_cem, &cem, &bob).await;

    let items = h.list(&bob).await;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].text, "New message from cem");
    assert_eq!(items[1].text, "3 new messages from ada");
    assert_eq!(items[1].count, 3);
    assert_eq!(h.unread(&bob).await, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_message_twice_counts_once(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let conversation = room();
    let message = h.message(conversation, &ada, &bob).await;
    let again = DomainEvent::DirectMessageSent {
        room: conversation,
        message,
        author: ada.id,
        recipient: bob.id,
    };

    h.handle(again).await;

    assert_eq!(h.list(&bob).await[0].count, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_message_after_the_notification_was_read_starts_a_new_one(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let conversation = room();
    h.message(conversation, &ada, &bob).await;
    h.message(conversation, &ada, &bob).await;
    let first = h.list(&bob).await[0].id;
    h.notifications.mark_read(&bob, first).await.unwrap();

    h.message(conversation, &ada, &bob).await;

    let items = h.list(&bob).await;
    assert_eq!(items.len(), 2);
    assert_eq!((items[0].count, items[0].read), (1, false));
    assert_eq!((items[1].count, items[1].read), (2, true));
}

// Hiding (FR-12.5): rooms and removed content

#[sqlx::test(migrations = "../../db/migrations")]
async fn leaving_a_room_hides_its_notifications_for_that_user_only(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let (club, other) = (room(), room());
    h.notice("night_created", club, Uuid::now_v7(), &[&ada, &bob])
        .await;
    h.notice("night_created", other, Uuid::now_v7(), &[&ada])
        .await;

    h.handle(DomainEvent::RoomMemberLeft {
        room: club,
        user: ada.id,
    })
    .await;

    let items = h.list(&ada).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].room, Some(other.0));
    assert_eq!(h.list(&bob).await.len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removal_hides_the_rooms_notifications_but_keeps_the_removal_notice(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let club = room();
    h.handle(DomainEvent::RoomModeratorAppointed {
        room: club,
        user: ada.id,
    })
    .await;
    h.notice("night_created", club, Uuid::now_v7(), &[&ada])
        .await;

    h.handle(DomainEvent::RoomMemberRemoved {
        room: club,
        user: ada.id,
    })
    .await;

    assert_eq!(
        kinds(&h.list(&ada).await),
        vec![NotificationKind::RemovedFromRoom]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_closed_room_hides_its_notifications_for_everyone(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let club = room();
    h.notice("night_cancelled", club, Uuid::now_v7(), &[&ada, &bob])
        .await;

    h.handle(DomainEvent::RoomClosed { room: club }).await;

    assert!(h.list(&ada).await.is_empty());
    assert!(h.list(&bob).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removed_content_hides_the_notifications_that_link_to_it(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let (night, kept) = (Uuid::now_v7(), Uuid::now_v7());
    h.notice("night_created", room(), night, &[&bob]).await;
    h.notice("night_created", room(), kept, &[&bob]).await;

    h.handle(DomainEvent::ContentRemoved {
        author: ada.id,
        kind: "movie_night",
        id: night,
        reason: "Spam.".into(),
    })
    .await;

    let items = h.list(&bob).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].target_id, kept);
    assert_eq!(
        kinds(&h.list(&ada).await),
        vec![NotificationKind::ContentRemoved]
    );
}

// Live deletes (FR-12.9): a notice that goes leaves the open lists and the bell at once

#[sqlx::test(migrations = "../../db/migrations")]
async fn leaving_a_room_takes_its_notifications_off_the_users_open_lists(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let (club, other) = (room(), room());
    h.notice("night_created", club, Uuid::now_v7(), &[&ada, &bob])
        .await;
    h.notice("night_created", other, Uuid::now_v7(), &[&ada])
        .await;
    let gone = h.list(&ada).await[1].id;
    let (mut laptop, mut bobs) = (h.connect(&ada), h.connect(&bob));

    h.handle(DomainEvent::RoomMemberLeft {
        room: club,
        user: ada.id,
    })
    .await;

    let received = frames(&mut laptop);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].kind, "notification.deleted");
    assert_eq!(received[0].data, json!({ "ids": [gone], "unread": 1 }));
    assert!(frames(&mut bobs).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_closed_room_takes_its_notifications_off_every_members_lists(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let club = room();
    h.notice("night_cancelled", club, Uuid::now_v7(), &[&ada, &bob])
        .await;
    let (adas, bobs) = (h.list(&ada).await[0].id, h.list(&bob).await[0].id);
    h.notifications.mark_read(&bob, bobs).await.unwrap();
    let (mut laptop, mut phone) = (h.connect(&ada), h.connect(&bob));

    h.handle(DomainEvent::RoomClosed { room: club }).await;

    let (ada_frames, bob_frames) = (frames(&mut laptop), frames(&mut phone));
    assert_eq!(ada_frames.len(), 1);
    assert_eq!(ada_frames[0].data, json!({ "ids": [adas], "unread": 0 }));
    // A read notice leaves the list too; the counter was already right.
    assert_eq!(bob_frames.len(), 1);
    assert_eq!(bob_frames[0].data, json!({ "ids": [bobs], "unread": 0 }));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removal_takes_the_rooms_notices_off_before_the_removal_notice_arrives(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let club = room();
    h.notice("night_created", club, Uuid::now_v7(), &[&ada])
        .await;
    let gone = h.list(&ada).await[0].id;
    let mut laptop = h.connect(&ada);

    h.handle(DomainEvent::RoomMemberRemoved {
        room: club,
        user: ada.id,
    })
    .await;

    let received = frames(&mut laptop);
    let types: Vec<&str> = received.iter().map(|f| f.kind.as_str()).collect();
    assert_eq!(types, vec!["notification.deleted", "notification.created"]);
    assert_eq!(received[0].data, json!({ "ids": [gone], "unread": 0 }));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removed_content_takes_its_notifications_off_the_open_lists(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let night = Uuid::now_v7();
    h.notice("night_created", room(), night, &[&bob]).await;
    h.notice("night_created", room(), Uuid::now_v7(), &[&bob])
        .await;
    let gone = h
        .list(&bob)
        .await
        .into_iter()
        .find(|item| item.target_id == night)
        .unwrap()
        .id;
    let mut phone = h.connect(&bob);

    h.handle(DomainEvent::ContentRemoved {
        author: ada.id,
        kind: "movie_night",
        id: night,
        reason: "Spam.".into(),
    })
    .await;

    let received = frames(&mut phone);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].kind, "notification.deleted");
    assert_eq!(received[0].data, json!({ "ids": [gone], "unread": 1 }));
}

// Answered match requests (BG-SOC-05): the target's "Match request" notice is read with the answer

/// `requester` asks, then `answer` arrives: `target`'s notice is read on all their devices.
async fn answered(h: &Harness, requester: &Actor, target: &Actor, answer: DomainEvent) {
    h.handle(DomainEvent::MatchRequested {
        requester: requester.id,
        target: target.id,
    })
    .await;
    let notice = h.list(target).await[0].id;
    assert_eq!(h.unread(target).await, 1);
    let mut phone = h.connect(target);

    h.handle(answer).await;

    let items = h.list(target).await;
    assert_eq!(
        kinds(&items),
        vec![NotificationKind::MatchRequested],
        "it stays in the history"
    );
    assert!(items[0].read);
    assert_eq!(h.unread(target).await, 0);
    let received = frames(&mut phone);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].kind, "notification.read");
    assert_eq!(received[0].data, json!({ "id": notice, "unread": 0 }));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn approving_marks_the_request_notice_read(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );

    answered(
        &h,
        &ada,
        &bob,
        DomainEvent::MatchApproved {
            a: ada.id,
            b: bob.id,
        },
    )
    .await;
    assert_eq!(
        kinds(&h.list(&ada).await),
        vec![NotificationKind::MatchApproved],
        "the one who asked still hears of the match"
    );

    // Another pending request keeps its place in the counter.
    h.handle(DomainEvent::MatchRequested {
        requester: cem.id,
        target: bob.id,
    })
    .await;
    h.handle(DomainEvent::MatchApproved {
        a: ada.id,
        b: bob.id,
    })
    .await;
    assert_eq!(h.unread(&bob).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn declining_marks_the_request_notice_read(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);

    answered(
        &h,
        &ada,
        &bob,
        DomainEvent::MatchRequestDeclined {
            requester: ada.id,
            target: bob.id,
        },
    )
    .await;
}

/// SEC-REC-03: a decline stays hidden from the one who asked.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_requester_gets_nothing_on_a_decline(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    // bob's own request to ada: her notice of it is not touched by his decline.
    h.handle(DomainEvent::MatchRequested {
        requester: bob.id,
        target: ada.id,
    })
    .await;
    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    })
    .await;
    let mut phone = h.connect(&ada);

    h.handle(DomainEvent::MatchRequestDeclined {
        requester: ada.id,
        target: bob.id,
    })
    .await;

    assert_eq!(h.unread(&bob).await, 0);
    assert!(frames(&mut phone).is_empty());
    assert_eq!(
        kinds(&h.list(&ada).await),
        vec![NotificationKind::MatchRequested]
    );
    assert_eq!(h.unread(&ada).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn handling_the_decline_twice_is_harmless(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let decline = DomainEvent::MatchRequestDeclined {
        requester: ada.id,
        target: bob.id,
    };
    answered(&h, &ada, &bob, decline.clone()).await;
    let mut phone = h.connect(&bob);

    h.handle(decline).await;

    assert!(frames(&mut phone).is_empty());
    assert_eq!(h.list(&bob).await.len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_withdrawn_match_request_leaves_the_targets_open_lists(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );
    for requester in [&ada, &cem] {
        h.handle(DomainEvent::MatchRequested {
            requester: requester.id,
            target: bob.id,
        })
        .await;
    }
    let gone = h
        .list(&bob)
        .await
        .into_iter()
        .find(|item| item.actor.as_ref().unwrap().id == ada.id)
        .unwrap()
        .id;
    let (mut phone, mut laptop) = (h.connect(&bob), h.connect(&ada));

    h.handle(DomainEvent::MatchRequestWithdrawn {
        requester: ada.id,
        target: bob.id,
    })
    .await;

    // bob's bell drops ada's request at once; cem's request is still unread.
    let received = frames(&mut phone);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].kind, "notification.deleted");
    assert_eq!(received[0].data, json!({ "ids": [gone], "unread": 1 }));
    assert!(frames(&mut laptop).is_empty(), "ada had no notice to lose");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn nothing_is_sent_when_nothing_was_deleted(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let mut laptop = h.connect(&ada);

    h.handle(DomainEvent::RoomMemberLeft {
        room: room(),
        user: ada.id,
    })
    .await;

    assert!(frames(&mut laptop).is_empty());
}

// Reading (FR-12.4)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_list_comes_newest_first_in_pages_of_20(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let mut targets = Vec::new();
    for _ in 0..25 {
        let target = Uuid::now_v7();
        h.notice("night_created", room(), target, &[&ada]).await;
        targets.push(target);
    }

    let first = h.notifications.list(&ada, 1).await.unwrap();
    let second = h.notifications.list(&ada, 2).await.unwrap();
    let third = h.notifications.list(&ada, 3).await.unwrap();

    let order: Vec<Uuid> = first
        .items
        .iter()
        .chain(&second.items)
        .map(|item| item.target_id)
        .collect();
    targets.reverse();
    assert_eq!(order, targets);
    assert_eq!((first.items.len(), second.items.len()), (20, 5));
    assert!(third.items.is_empty());
    assert_eq!((first.unread, second.unread), (25, 25));
    assert_eq!((first.page, second.page, third.page), (1, 2, 3));
    assert_eq!(
        (first.has_more, second.has_more, third.has_more),
        (true, false, false)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn exactly_one_full_page_has_no_more(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    for _ in 0..20 {
        h.notice("night_created", room(), Uuid::now_v7(), &[&ada])
            .await;
    }

    let first = h.notifications.list(&ada, 1).await.unwrap();

    assert_eq!(first.items.len(), 20);
    assert!(!first.has_more);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn pages_are_1_to_1000(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;

    for page in [0, 1001] {
        let refused = h.notifications.list(&ada, page).await.unwrap_err();
        assert!(matches!(refused, AppError::Validation(_)), "page {page}");
    }
    assert!(
        h.notifications
            .list(&ada, 1000)
            .await
            .unwrap()
            .items
            .is_empty()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn opening_a_notification_marks_it_read_and_lowers_the_counter(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    h.notice("night_created", room(), Uuid::now_v7(), &[&ada])
        .await;
    h.notice("night_live", room(), Uuid::now_v7(), &[&ada])
        .await;
    let newest = h.list(&ada).await[0].id;

    h.notifications.mark_read(&ada, newest).await.unwrap();
    h.notifications.mark_read(&ada, newest).await.unwrap();

    assert_eq!(h.unread(&ada).await, 1);
    assert!(h.list(&ada).await[0].read);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_unread_list_pages_only_unread_notifications(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem, dan) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
        h.account("dan").await,
    );
    for requester in [&bob, &cem, &dan] {
        h.handle(DomainEvent::MatchRequested {
            requester: requester.id,
            target: ada.id,
        })
        .await;
    }
    let items = h.list(&ada).await;
    h.notifications.mark_read(&ada, items[1].id).await.unwrap();

    let page = h.notifications.list_unread(&ada, 1).await.unwrap();

    let texts: Vec<&str> = page.items.iter().map(|item| item.text.as_str()).collect();
    assert_eq!(texts, ["Match request from dan", "Match request from bob"]);
    assert!(page.items.iter().all(|item| !item.read));
    assert_eq!(page.unread, 2);
    assert!(!page.has_more);
    assert!(
        h.notifications
            .list_unread(&ada, 2)
            .await
            .unwrap()
            .items
            .is_empty()
    );
    assert!(
        h.notifications
            .list_unread(&bob, 1)
            .await
            .unwrap()
            .items
            .is_empty()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn someone_elses_or_an_unknown_notification_is_not_found(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    h.notice("night_created", room(), Uuid::now_v7(), &[&ada])
        .await;
    let adas = h.list(&ada).await[0].id;

    assert!(matches!(
        h.notifications.mark_read(&bob, adas).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        h.notifications.mark_read(&bob, Uuid::now_v7()).await,
        Err(AppError::NotFound)
    ));
    assert_eq!(h.unread(&ada).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn mark_all_as_read_sets_the_counter_to_zero_for_that_user_only(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    for _ in 0..3 {
        h.notice("night_created", room(), Uuid::now_v7(), &[&ada, &bob])
            .await;
    }

    h.notifications.mark_all_read(&ada).await.unwrap();

    assert_eq!(h.unread(&ada).await, 0);
    assert!(h.list(&ada).await.iter().all(|item| item.read));
    assert_eq!(h.unread(&bob).await, 3);
}

// Reading a conversation (BG-CHAT-14, UI-091)

#[sqlx::test(migrations = "../../db/migrations")]
async fn reading_a_conversation_marks_its_message_notice_read(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let conversation = room();
    h.message(conversation, &bob, &ada).await;
    h.message(conversation, &bob, &ada).await;
    h.notice("night_created", room(), Uuid::now_v7(), &[&ada])
        .await;
    let notice = h.list(&ada).await[1].id;
    let (mut laptop, mut bobs) = (h.connect(&ada), h.connect(&bob));

    h.notifications
        .mark_conversation_read(&ada, conversation)
        .await
        .unwrap();

    assert_eq!(h.unread(&ada).await, 1);
    assert!(h.list(&ada).await[1].read);
    let received = frames(&mut laptop);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].kind, "notification.read");
    assert_eq!(received[0].data, json!({ "id": notice, "unread": 1 }));
    assert!(frames(&mut bobs).is_empty());
}

/// Only the reader's own message notice of that conversation: not another conversation's, not
/// the other person's, not another kind of notice with the same room.
#[sqlx::test(migrations = "../../db/migrations")]
async fn reading_marks_only_that_conversations_notice(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );
    let (with_bob, with_cem) = (room(), room());
    h.message(with_bob, &bob, &ada).await;
    h.message(with_bob, &ada, &bob).await;
    h.message(with_cem, &cem, &ada).await;
    h.notice("night_created", with_bob, Uuid::now_v7(), &[&ada])
        .await;

    h.notifications
        .mark_conversation_read(&ada, with_bob)
        .await
        .unwrap();

    let unread = h.notifications.list_unread(&ada, 1).await.unwrap();
    assert_eq!(
        kinds(&unread.items),
        vec![
            NotificationKind::NightCreated,
            NotificationKind::DirectMessage
        ]
    );
    assert_eq!(unread.items[1].room, Some(with_cem.0));
    assert_eq!(h.unread(&bob).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn nothing_to_mark_is_fine(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let conversation = room();
    h.message(conversation, &bob, &ada).await;
    h.notifications.mark_all_read(&ada).await.unwrap();
    let mut laptop = h.connect(&ada);

    for room in [conversation, room()] {
        h.notifications
            .mark_conversation_read(&ada, room)
            .await
            .unwrap();
    }

    assert_eq!(h.unread(&ada).await, 0);
    assert!(frames(&mut laptop).is_empty());
}

// Live delivery (FR-12.3)

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_online_recipient_gets_the_notification_and_the_counter_live(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let mut phone = h.connect(&bob);
    let mut other = h.connect(&ada);
    let conversation = room();

    h.message(conversation, &ada, &bob).await;
    h.message(conversation, &ada, &bob).await;

    let received = frames(&mut phone);
    let types: Vec<&str> = received.iter().map(|f| f.kind.as_str()).collect();
    assert_eq!(types, vec!["notification.created", "notification.updated"]);
    let item = h.list(&bob).await.remove(0);
    assert_eq!(
        received[1].data,
        json!({ "notification": serde_json::to_value(&item).unwrap(), "unread": 1 })
    );
    assert!(frames(&mut other).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reading_tells_the_users_other_connections(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    h.notice("night_created", room(), Uuid::now_v7(), &[&ada])
        .await;
    h.notice("night_live", room(), Uuid::now_v7(), &[&ada])
        .await;
    let newest = h.list(&ada).await[0].id;
    let mut laptop = h.connect(&ada);

    h.notifications.mark_read(&ada, newest).await.unwrap();
    h.notifications.mark_all_read(&ada).await.unwrap();

    let received = frames(&mut laptop);
    assert_eq!(received.len(), 2);
    assert_eq!(received[0].kind, "notification.read");
    assert_eq!(received[0].data, json!({ "id": newest, "unread": 1 }));
    assert_eq!(received[1].data, json!({ "id": null, "unread": 0 }));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_offline_recipient_finds_the_notification_later(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);

    h.handle(DomainEvent::MatchApproved {
        a: bob.id,
        b: ada.id,
    })
    .await;

    assert_eq!(h.unread(&bob).await, 1);
}

// Clean-up (FR-12.8)

#[sqlx::test(migrations = "../../db/migrations")]
async fn notifications_older_than_90_days_are_deleted(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    h.notice("night_created", room(), Uuid::now_v7(), &[&ada])
        .await;
    let now = OffsetDateTime::now_utc();

    let kept = h
        .notifications
        .delete_older_than(now + Duration::days(89))
        .await
        .unwrap();
    assert_eq!((kept, h.list(&ada).await.len()), (0, 1));

    let deleted = h
        .notifications
        .delete_older_than(now + Duration::days(91))
        .await
        .unwrap();
    assert_eq!((deleted, h.list(&ada).await.len()), (1, 0));
}

// The names of rooms, nights, events, reviews and lists (BG-SOC-07)

fn in_room(name: &str) -> Subject {
    Subject {
        room: Some(name.into()),
        ..Subject::default()
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn room_notices_name_the_room(db: PgPool) {
    let mut h = harness(&db);
    let ada = h.account("ada").await;
    let club = room();
    let subjects = h.name_subjects(Some(in_room("Moda Night Owls")));

    h.handle(DomainEvent::RoomModeratorAppointed {
        room: club,
        user: ada.id,
    })
    .await;
    h.handle(DomainEvent::RoomOwnerChanged {
        room: club,
        owner: ada.id,
    })
    .await;
    h.handle(DomainEvent::SpoilerMarked {
        room: club,
        message: MessageId(Uuid::now_v7()),
        author: ada.id,
    })
    .await;
    h.notice("night_created", club, Uuid::now_v7(), &[&ada])
        .await;

    let items = h.list(&ada).await;
    let texts: Vec<&str> = items.iter().map(|item| item.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "New Movie Night in Moda Night Owls",
            "A room moderator marked your message as a spoiler in Moda Night Owls",
            "You're now the owner of Moda Night Owls",
            "You're now a room moderator in Moda Night Owls",
        ]
    );
    assert_eq!(subjects.asked()[0], SubjectOf::Room(club));
    let key: Vec<&str> = items[3]
        .parts
        .iter()
        .filter(|part| part.strong)
        .map(|part| part.text.as_str())
        .collect();
    assert_eq!(key, ["You're now a room moderator"]);

    // Removal takes the room's notices along; its own notice still names the room.
    h.handle(DomainEvent::RoomMemberRemoved {
        room: club,
        user: ada.id,
    })
    .await;
    let items = h.list(&ada).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].text, "You were removed from Moda Night Owls");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn night_decided_names_the_winner(db: PgPool) {
    let mut h = harness(&db);
    let ada = h.account("ada").await;
    film(&db, 986_056, "Fallen Leaves").await;
    let subjects = h.name_subjects(Some(Subject {
        film: Some(subject_film(986_056, "Fallen Leaves")),
        ..in_room("Moda Night Owls")
    }));
    let night = Uuid::now_v7();

    h.notice("night_decided", room(), night, &[&ada]).await;
    h.notice("vote_reminder", room(), night, &[&ada]).await;

    let items = h.list(&ada).await;
    assert_eq!(items[1].text, "Fallen Leaves won the vote");
    // A night without its own title is called by its room.
    assert_eq!(
        items[0].text,
        "Voting closes in 1 hour: Movie Night in Moda Night Owls"
    );
    assert_eq!(
        subjects.asked(),
        vec![SubjectOf::MovieNight(MovieNightId(night)); 2]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn event_reminder_names_film_and_venue(db: PgPool) {
    let mut h = harness(&db);
    let ada = h.account("ada").await;
    film(&db, 965_150, "Aftersun").await;
    let subjects = h.name_subjects(Some(Subject {
        film: Some(subject_film(965_150, "Aftersun")),
        venue: Some("Kadıköy Sineması".into()),
        ..in_room("Moda Night Owls")
    }));
    let event = Uuid::now_v7();

    h.notice("event_reminder", room(), event, &[&ada]).await;

    assert_eq!(
        h.list(&ada).await[0].text,
        "Tomorrow: Aftersun at Kadıköy Sineması"
    );
    assert_eq!(
        subjects.asked(),
        vec![SubjectOf::FilmEvent(FilmEventId(event))]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn review_removal_names_the_film(db: PgPool) {
    let mut h = harness(&db);
    let ada = h.account("ada").await;
    film(&db, 965_150, "Aftersun").await;
    let subjects = h.name_subjects(Some(Subject {
        film: Some(subject_film(965_150, "Aftersun")),
        ..Subject::default()
    }));
    let (review, message) = (Uuid::now_v7(), Uuid::now_v7());

    for (kind, id) in [("review", review), ("message", message)] {
        h.handle(DomainEvent::ContentRemoved {
            author: ada.id,
            kind,
            id,
            reason: "Spam.".into(),
        })
        .await;
    }

    let items = h.list(&ada).await;
    assert_eq!(
        items[1].text,
        "Your review of Aftersun was removed because it broke the community rules. Spam."
    );
    assert_eq!(
        items[0].text,
        "Your message was removed because it broke the community rules. Spam."
    );
    assert_eq!(
        subjects.asked(),
        vec![SubjectOf::Review(review)],
        "a message has no name to ask for"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_subject_is_read_once_per_event(db: PgPool) {
    let mut h = harness(&db);
    let (ada, bob, cem) = (
        h.account("ada").await,
        h.account("bob").await,
        h.account("cem").await,
    );
    let subjects = h.name_subjects(Some(in_room("Moda Night Owls")));

    h.notice("night_created", room(), Uuid::now_v7(), &[&ada, &bob, &cem])
        .await;

    assert_eq!(subjects.asked().len(), 1);
    for reader in [&ada, &bob, &cem] {
        h.list(reader).await;
        assert_eq!(
            h.list(reader).await[0].text,
            "New Movie Night in Moda Night Owls"
        );
    }
    assert_eq!(subjects.asked().len(), 1, "reading asks nobody");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_lookup_still_notifies(db: PgPool) {
    let mut h = harness(&db);
    let ada = h.account("ada").await;
    let subjects = h.name_subjects(None);

    h.notice("night_created", room(), Uuid::now_v7(), &[&ada])
        .await;

    assert_eq!(subjects.asked().len(), 1);
    assert_eq!(h.list(&ada).await[0].text, "New Movie Night in your room");
}

// Posters (BG-SOC-08)

#[sqlx::test(migrations = "../../db/migrations")]
async fn night_live_carries_the_winners_poster(db: PgPool) {
    let mut h = harness(&db);
    let ada = h.account("ada").await;
    film(&db, 986_056, "Fallen Leaves").await;
    h.name_subjects(Some(in_room("Moda Night Owls")));
    h.notice("night_created", room(), Uuid::now_v7(), &[&ada])
        .await;
    h.name_subjects(Some(Subject {
        film: Some(subject_film(986_056, "Fallen Leaves")),
        ..in_room("Moda Night Owls")
    }));
    let night = Uuid::now_v7();

    h.notice("night_live", room(), night, &[&ada]).await;

    let items = h.list(&ada).await;
    assert_eq!(items[0].text, "Starting now: Fallen Leaves");
    assert_eq!(items[0].film, Some(986_056));
    assert_eq!(items[0].poster_path.as_deref(), Some("/986056.jpg"));
    // The film is for the poster; the notice still opens the night.
    assert_eq!(
        (items[0].target_kind.as_str(), items[0].target_id),
        ("movie_night", night)
    );
    // No winner yet, no film.
    assert_eq!((items[1].film, &items[1].poster_path), (None, &None));
}

/// Reminders from before the `film_id` column keep their film in the target only.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_old_release_reminder_still_names_its_film(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    sqlx::query(
        "INSERT INTO notification.notifications
                (id, recipient_id, kind, target_kind, target_id, detail, event_key, source)
         VALUES ($1, $2, 'release_reminder', 'film', $3, 'Inception', 'release:27205', 'r')",
    )
    .bind(Uuid::now_v7())
    .bind(ada.id.0)
    .bind(Uuid::from_u64_pair(0, 27205))
    .execute(&db)
    .await
    .unwrap();

    let items = h.list(&ada).await;
    assert_eq!(items[0].text, "Today in cinemas: Inception");
    assert_eq!((items[0].film, &items[0].poster_path), (Some(27205), &None));
}

/// A missing user means the account is gone, which is fine; a missing film is a defect and must
/// not drop the notice without a trace.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_missing_from_the_catalogue_is_an_error(db: PgPool) {
    let mut h = harness(&db);
    let ada = h.account("ada").await;
    h.name_subjects(Some(Subject {
        film: Some(subject_film(1, "Not stored")),
        ..Subject::default()
    }));

    let result = h
        .notifications
        .handle_event(&DomainEvent::ScreeningNotice {
            kind: "night_live",
            room: room(),
            target: Uuid::now_v7(),
            recipients: vec![ada.id],
        })
        .await;

    assert!(matches!(result, Err(AppError::Internal(_))), "{result:?}");
    assert!(h.list(&ada).await.is_empty());
}

// The actor's photo (#485)

/// The live notice carries the photo the reader may see, asked for the reader, as the list does.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_notice_carries_the_actors_photo_for_its_reader(db: PgPool) {
    let mut h = harness(&db);
    let photos = h.show_photos(Some("v7"));
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let mut phone = h.connect(&bob);

    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    })
    .await;

    let received = frames(&mut phone);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].kind, "notification.created");
    assert_eq!(
        received[0].data["notification"]["actor"]["photo_version"],
        json!("v7")
    );
    let items = h.list(&bob).await;
    assert_eq!(
        items[0].actor.as_ref().unwrap().photo_version.as_deref(),
        Some("v7")
    );
    assert!(photos.readers().iter().all(|reader| *reader == bob.id));
}

/// A photo is decoration: when the lookup fails, the notice still arrives, with initials.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_photo_lookup_still_delivers_the_notice(db: PgPool) {
    let mut h = harness(&db);
    h.show_photos(None);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let mut phone = h.connect(&bob);

    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    })
    .await;

    let received = frames(&mut phone);
    assert_eq!(received.len(), 1);
    assert_eq!(
        received[0].data["notification"]["actor"]["photo_version"],
        json!(null)
    );
    assert_eq!(
        h.list(&bob).await[0].actor.as_ref().unwrap().photo_version,
        None
    );
}
