//! Blocks and suspensions hide notifications (FR-12.5, SEC-NOTIF-02). Blocks are identity's
//! (`IdentityService::block`, `AccessPolicy::is_blocked` and `blocked_with`): a notice is not
//! created while a block exists in either direction, and the ones created before are hidden on
//! read while it lasts.

mod common;

use common::*;
use identity::{AdminService, VerificationService};
use kernel::{Actor, AppError, DomainEvent, Role, SessionId};
use notification::Subject;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_user_causes_no_notification(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    h.identity.block(&ada, bob.id).await.unwrap();

    // The blocked user asks the blocker.
    h.handle(DomainEvent::MatchRequested {
        requester: bob.id,
        target: ada.id,
    })
    .await;
    h.message(room(), &bob, &ada).await;
    // The blocker writes to the blocked user.
    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    })
    .await;
    h.message(room(), &ada, &bob).await;

    for actor in [&ada, &bob] {
        assert!(h.list(actor).await.is_empty());
        assert_eq!(h.unread(actor).await, 0);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_block_hides_the_notifications_its_users_caused_before(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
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
    let to_ada = h.list(&ada).await[0].id;
    let to_bob = h.list(&bob).await[0].id;

    // The recipient of `to_ada` blocks its author, so both directions are covered: for bob the
    // author of `to_bob` is the blocker.
    h.identity.block(&ada, bob.id).await.unwrap();

    for (actor, id) in [(&ada, to_ada), (&bob, to_bob)] {
        assert!(h.list(actor).await.is_empty());
        assert_eq!(h.unread(actor).await, 0);
        let page = h.notifications.list(actor, 1).await.unwrap();
        assert_eq!((page.items.len(), page.unread), (0, 0));
        assert!(matches!(
            h.notifications.mark_read(actor, id).await,
            Err(AppError::NotFound)
        ));
    }

    // The rows are kept: they come back when the block ends, still unread.
    h.identity.unblock(&ada, bob.id).await.unwrap();
    assert_eq!(h.list(&ada).await[0].id, to_ada);
    assert_eq!(h.list(&bob).await[0].id, to_bob);
    assert_eq!((h.unread(&ada).await, h.unread(&bob).await), (1, 1));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_users_notifications_are_hidden_while_the_suspension_lasts(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    h.handle(DomainEvent::MatchRequested {
        requester: bob.id,
        target: ada.id,
    })
    .await;
    let from_bob = h.list(&ada).await[0].id;

    identity::testing::suspend(&db, bob.id).await;

    assert!(h.list(&ada).await.is_empty());
    assert_eq!(h.unread(&ada).await, 0);
    assert!(matches!(
        h.notifications.mark_read(&ada, from_bob).await,
        Err(AppError::NotFound)
    ));

    // The row is kept: when an Admin lifts the suspension, the notice comes back, still unread.
    let admin = Actor {
        id: identity::testing::user(&db).await,
        role: Role::Admin,
        session: SessionId(Uuid::now_v7()),
    };
    identity::testing::set_role(&db, admin.id, Role::Admin).await;
    AdminService::new(h.identity.clone(), VerificationService::new(db.clone()))
        .lift_suspension(&admin, bob.id, "Appeal accepted")
        .await
        .unwrap();
    assert_eq!(h.list(&ada).await[0].id, from_bob);
    assert_eq!(h.unread(&ada).await, 1);
}

/// SEC-NOTIF-04: an offending room name leaves the notifications with the room. Only its owner,
/// whose content it was, is told which room went.
#[sqlx::test(migrations = "../../db/migrations")]
async fn removing_a_room_deletes_notices_with_its_name(db: PgPool) {
    let mut h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let club = room();
    h.name_subjects(Some(Subject {
        room: Some("Offending name".into()),
        ..Subject::default()
    }));
    h.handle(DomainEvent::RoomModeratorAppointed {
        room: club,
        user: bob.id,
    })
    .await;
    h.notice("night_created", club, Uuid::now_v7(), &[&ada, &bob])
        .await;
    assert!(
        h.list(&bob)
            .await
            .iter()
            .all(|item| item.text.contains("Offending name"))
    );

    h.handle(DomainEvent::ContentRemoved {
        author: ada.id,
        kind: "room",
        id: club.0,
        reason: "Offensive name.".into(),
    })
    .await;

    assert!(h.list(&bob).await.is_empty());
    let items = h.list(&ada).await;
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].text,
        "Your room Offending name was removed because it broke the community rules. Offensive name."
    );
}

/// Reading a conversation (BG-CHAT-14) treats a hidden message notice as `mark_read` does: it is
/// left alone and its id is not pushed, so it comes back unread when the suspension ends.
#[sqlx::test(migrations = "../../db/migrations")]
async fn reading_a_conversation_leaves_a_hidden_message_notice_unread(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let conversation = room();
    h.message(conversation, &bob, &ada).await;
    let from_bob = h.list(&ada).await[0].id;
    identity::testing::suspend(&db, bob.id).await;
    let mut laptop = h.connect(&ada);

    h.notifications
        .mark_conversation_read(&ada, conversation)
        .await
        .unwrap();

    assert!(frames(&mut laptop).is_empty());
    let admin = Actor {
        id: identity::testing::user(&db).await,
        role: Role::Admin,
        session: SessionId(Uuid::now_v7()),
    };
    identity::testing::set_role(&db, admin.id, Role::Admin).await;
    AdminService::new(h.identity.clone(), VerificationService::new(db.clone()))
        .lift_suspension(&admin, bob.id, "Appeal accepted")
        .await
        .unwrap();
    let back = &h.list(&ada).await[0];
    assert_eq!((back.id, back.read), (from_bob, false));
    assert_eq!(h.unread(&ada).await, 1);
}
