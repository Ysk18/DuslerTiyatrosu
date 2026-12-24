//! Verified accounts (T-03): use cases against a fresh database per test.
//!
//! Users are inserted straight into `identity.users` (the table has foreign keys to it); the
//! service never looks at the session, so the actor's session id is just a fresh one.

use identity::{
    AccountType, ApplicationForm, ApplicationId, ProfileCard, ProfileCards, VerificationService,
    VerificationStatus,
};
use kernel::{
    Actor, AppError, DomainEvent, EventBus, Role, SessionId, UserId, VerificationDecision,
};
use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

/// A stored user with `role`, as the actor of a request.
async fn actor(db: &PgPool, role: Role) -> Actor {
    let id = Uuid::now_v7();
    let name = format!("u{}", &id.simple().to_string()[20..]);
    let role_name = match role {
        Role::User => "user",
        Role::Moderator => "moderator",
        Role::Admin => "admin",
    };
    sqlx::query(
        "INSERT INTO identity.users (id, email, username, role, email_verified_at)
         VALUES ($1, $2, $3, $4::identity.role, now())",
    )
    .bind(id)
    .bind(format!("{name}@solaris.test"))
    .bind(&name)
    .bind(role_name)
    .execute(db)
    .await
    .expect("insert a user");
    Actor {
        id: UserId(id),
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

async fn username(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user.0)
        .fetch_one(db)
        .await
        .expect("the user exists")
}

async fn delete_user(db: &PgPool, user: UserId) {
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(user.0)
        .execute(db)
        .await
        .expect("delete the user");
}

fn form() -> ApplicationForm {
    ApplicationForm {
        account_type: AccountType::FilmClub,
        description: "Kadraj Film Club, weekly screenings since 2019.".into(),
        link: "https://kadraj.org".into(),
    }
}

fn status(app: &Option<identity::Application>) -> Option<VerificationStatus> {
    app.as_ref().map(|a| a.status)
}

async fn verified(service: &VerificationService, user: UserId) -> bool {
    service.is_verified(&[user]).await.unwrap().contains(&user)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_application_is_stored_as_pending_and_listed_for_admins(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);

    let app = service.apply(&user, form()).await.unwrap();
    assert_eq!(app.status, VerificationStatus::Pending);
    assert_eq!(app.user, user.id);
    assert_eq!(app.decided_at, None);
    assert_eq!(app.decided_by, None);
    assert_eq!(app.rejection_reason, None);

    assert_eq!(
        status(&service.my_status(&user).await.unwrap()),
        Some(VerificationStatus::Pending)
    );
    let pending = service.pending(&admin, 0).await.unwrap();
    assert_eq!(pending, vec![app.clone()]);
    assert_eq!(service.application(&admin, app.id).await.unwrap(), app);
    assert!(!verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_who_never_applied_has_no_status(db: PgPool) {
    let service = VerificationService::new(db.clone());
    assert_eq!(
        service
            .my_status(&actor(&db, Role::User).await)
            .await
            .unwrap(),
        None
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_invalid_form_stores_nothing(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let user = actor(&db, Role::User).await;
    let bad = ApplicationForm {
        link: "javascript:alert(1)".into(),
        ..form()
    };
    assert!(matches!(
        service.apply(&user, bad).await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(service.my_status(&user).await.unwrap(), None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_second_application_while_one_is_pending_is_refused(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let user = actor(&db, Role::User).await;
    service.apply(&user, form()).await.unwrap();
    assert!(matches!(
        service.apply(&user, form()).await,
        Err(AppError::Conflict(_))
    ));
    assert_eq!(
        service
            .pending(&actor(&db, Role::Admin).await, 0)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn approval_makes_the_user_verified(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();

    let approved = service.approve(&admin, app.id).await.unwrap();
    assert_eq!(approved.status, VerificationStatus::Approved);
    assert!(approved.decided_at.is_some());
    assert_eq!(approved.decided_by, Some(admin.id));
    assert_eq!(
        approved.decided_by_name,
        Some(username(&db, admin.id).await)
    );
    assert_eq!(
        service
            .application(&admin, app.id)
            .await
            .unwrap()
            .decided_by,
        Some(admin.id)
    );
    assert!(verified(&service, user.id).await);

    // The applicant sees the decision and its time, not which admin made it.
    let mine = service.my_status(&user).await.unwrap().unwrap();
    assert_eq!(mine.status, VerificationStatus::Approved);
    assert_eq!(mine.decided_at, approved.decided_at);
    assert_eq!(mine.decided_by, None);
    assert_eq!(mine.decided_by_name, None);
    assert!(
        service.pending(&admin, 0).await.unwrap().is_empty(),
        "leaves the pending list"
    );

    // Verified users do not apply again.
    assert!(matches!(
        service.apply(&user, form()).await,
        Err(AppError::Conflict(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn rejection_leaves_the_user_unverified_and_they_may_apply_again(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();

    let reason = "The link does not mention the club.";
    let rejected = service
        .reject(&admin, app.id, Some(&format!("  {reason} ")))
        .await
        .unwrap();
    assert_eq!(rejected.status, VerificationStatus::Rejected);
    assert_eq!(rejected.rejection_reason.as_deref(), Some(reason));
    assert!(!verified(&service, user.id).await);

    // The applicant sees the reason.
    let mine = service.my_status(&user).await.unwrap().unwrap();
    assert_eq!(mine.status, VerificationStatus::Rejected);
    assert_eq!(mine.rejection_reason.as_deref(), Some(reason));

    let again = service.apply(&user, form()).await.unwrap();
    assert_eq!(
        status(&service.my_status(&user).await.unwrap()),
        Some(VerificationStatus::Pending)
    );
    assert_ne!(again.id, app.id);
    assert_eq!(
        again.rejection_reason, None,
        "a new application starts without a reason"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_rejection_needs_no_reason_and_a_too_long_one_changes_nothing(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();

    let too_long = "a".repeat(501);
    assert!(matches!(
        service.reject(&admin, app.id, Some(&too_long)).await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(
        status(&service.my_status(&user).await.unwrap()),
        Some(VerificationStatus::Pending)
    );

    let rejected = service.reject(&admin, app.id, Some("   ")).await.unwrap();
    assert_eq!(rejected.status, VerificationStatus::Rejected);
    assert_eq!(rejected.rejection_reason, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn revocation_removes_the_tick_and_the_user_may_apply_again(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();
    service.approve(&admin, app.id).await.unwrap();

    service
        .revoke(
            &admin,
            user.id,
            "The club website no longer links to this account.",
        )
        .await
        .unwrap();
    assert!(!verified(&service, user.id).await);
    assert_eq!(
        status(&service.my_status(&user).await.unwrap()),
        Some(VerificationStatus::Revoked)
    );
    assert!(matches!(
        service
            .revoke(
                &admin,
                user.id,
                "The club website no longer links to this account."
            )
            .await,
        Err(AppError::NotFound)
    ));

    let again = service.apply(&user, form()).await.unwrap();
    service.approve(&admin, again.id).await.unwrap();
    assert!(verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_admins_decide_list_and_revoke(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();

    for role in [Role::User, Role::Moderator] {
        let other = actor(&db, role).await;
        assert!(matches!(
            service.approve(&other, app.id).await,
            Err(AppError::Forbidden)
        ));
        assert!(matches!(
            service.reject(&other, app.id, None).await,
            Err(AppError::Forbidden)
        ));
        assert!(matches!(
            service.pending(&other, 0).await,
            Err(AppError::Forbidden)
        ));
        assert!(matches!(
            service.application(&other, app.id).await,
            Err(AppError::Forbidden)
        ));
        assert!(matches!(
            service
                .revoke(
                    &other,
                    user.id,
                    "The club website no longer links to this account."
                )
                .await,
            Err(AppError::Forbidden)
        ));
    }
    assert_eq!(
        status(&service.my_status(&user).await.unwrap()),
        Some(VerificationStatus::Pending)
    );

    service.approve(&admin, app.id).await.unwrap();
    assert!(matches!(
        service
            .revoke(
                &user,
                user.id,
                "The club website no longer links to this account."
            )
            .await,
        Err(AppError::Forbidden)
    ));
    assert!(verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_admin_cannot_decide_on_their_own_application(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let admin = actor(&db, Role::Admin).await;
    let app = service.apply(&admin, form()).await.unwrap();

    assert!(matches!(
        service.approve(&admin, app.id).await,
        Err(AppError::Forbidden)
    ));
    assert!(matches!(
        service.reject(&admin, app.id, None).await,
        Err(AppError::Forbidden)
    ));
    assert!(!verified(&service, admin.id).await);

    // Another admin can.
    service
        .approve(&actor(&db, Role::Admin).await, app.id)
        .await
        .unwrap();
    assert!(verified(&service, admin.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_second_decision_changes_nothing(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, first, second) = (
        actor(&db, Role::User).await,
        actor(&db, Role::Admin).await,
        actor(&db, Role::Admin).await,
    );
    let app = service.apply(&user, form()).await.unwrap();
    service.approve(&first, app.id).await.unwrap();

    match service.reject(&second, app.id, None).await {
        // Names the first admin, as the admin screen shows (W-ADMIN-08).
        Err(AppError::Conflict(message)) => {
            assert!(message.contains("approved"), "{message}");
            assert!(
                message.contains(&username(&db, first.id).await),
                "{message}"
            );
        }
        other => panic!("expected a conflict, got {other:?}"),
    }
    assert!(verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_application_is_not_found(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let admin = actor(&db, Role::Admin).await;
    let unknown = ApplicationId(Uuid::now_v7());
    assert!(matches!(
        service.application(&admin, unknown).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.approve(&admin, unknown).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service
            .revoke(
                &admin,
                actor(&db, Role::User).await.id,
                "The club website no longer links to this account."
            )
            .await,
        Err(AppError::NotFound)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn is_verified_answers_for_many_users_at_once(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let admin = actor(&db, Role::Admin).await;
    let mut users = Vec::new();
    for _ in 0..4 {
        users.push(actor(&db, Role::User).await);
    }
    for user in &users[..2] {
        let app = service.apply(user, form()).await.unwrap();
        service.approve(&admin, app.id).await.unwrap();
    }
    service.apply(&users[2], form()).await.unwrap();

    let ids: Vec<UserId> = users.iter().map(|u| u.id).collect();
    let got = service.is_verified(&ids).await.unwrap();
    assert_eq!(got, ids[..2].iter().copied().collect());
    assert!(service.is_verified(&[]).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn pending_applications_are_listed_oldest_first_page_by_page(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let admin = actor(&db, Role::Admin).await;
    let total = identity::PENDING_PAGE_SIZE as usize + 3;
    let mut sent = Vec::new();
    for _ in 0..total {
        sent.push(
            service
                .apply(&actor(&db, Role::User).await, form())
                .await
                .unwrap()
                .id,
        );
    }
    let first = service.pending(&admin, 0).await.unwrap();
    let second = service.pending(&admin, 1).await.unwrap();
    assert_eq!(first.len(), identity::PENDING_PAGE_SIZE as usize);
    assert_eq!(second.len(), 3);
    let listed: Vec<ApplicationId> = first.iter().chain(&second).map(|a| a.id).collect();
    assert_eq!(listed, sent);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_admin_s_decision_keeps_their_name(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();
    service.approve(&admin, app.id).await.unwrap();
    let name = username(&db, admin.id).await;

    delete_user(&db, admin.id).await;

    let now = service
        .application(&actor(&db, Role::Admin).await, app.id)
        .await
        .unwrap();
    assert_eq!(now.decided_by, None, "the key is cleared");
    assert_eq!(now.decided_by_name, Some(name), "the name stays");
    assert!(verified(&service, user.id).await, "the tick stays");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleting_an_account_deletes_its_applications(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();
    service.approve(&admin, app.id).await.unwrap();

    delete_user(&db, user.id).await;

    assert!(matches!(
        service.application(&admin, app.id).await,
        Err(AppError::NotFound)
    ));
    assert!(!verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_revocation_by_a_deleted_admin_stays_revoked(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();
    service.approve(&admin, app.id).await.unwrap();
    service
        .revoke(
            &admin,
            user.id,
            "The club website no longer links to this account.",
        )
        .await
        .unwrap();

    delete_user(&db, admin.id).await;

    assert_eq!(
        status(&service.my_status(&user).await.unwrap()),
        Some(VerificationStatus::Revoked)
    );
    assert!(!verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_may_apply_three_times_a_day(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);

    // An invalid form is refused before it counts.
    let bad = ApplicationForm {
        link: "http://kadraj.org".into(),
        ..form()
    };
    assert!(matches!(
        service.apply(&user, bad).await,
        Err(AppError::Validation(_))
    ));
    for _ in 0..3 {
        let app = service.apply(&user, form()).await.unwrap();
        service.reject(&admin, app.id, None).await.unwrap();
    }
    assert!(matches!(
        service.apply(&user, form()).await,
        Err(AppError::RateLimited { .. })
    ));

    // The limit is per user.
    service
        .apply(&actor(&db, Role::User).await, form())
        .await
        .unwrap();
}

/// W-ADMIN-08 lists applicants by name and shows when they joined, so every admin answer names
/// the applicant: current username and the account's creation time.
#[sqlx::test(migrations = "../../db/migrations")]
async fn admin_answers_name_the_applicant_and_when_they_joined(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let name = username(&db, user.id).await;
    let joined: time::OffsetDateTime =
        sqlx::query_scalar("SELECT created_at FROM identity.users WHERE id = $1")
            .bind(user.id.0)
            .fetch_one(&db)
            .await
            .unwrap();

    let app = service.apply(&user, form()).await.unwrap();
    assert_eq!(app.username, name);
    assert_eq!(app.registered_at, joined);
    let pending = service.pending(&admin, 0).await.unwrap();
    assert_eq!(pending[0].username, name);
    assert_eq!(pending[0].registered_at, joined);

    // A renamed applicant shows their new name.
    sqlx::query("UPDATE identity.users SET username = 'renamed_club' WHERE id = $1")
        .bind(user.id.0)
        .execute(&db)
        .await
        .unwrap();
    let one = service.application(&admin, app.id).await.unwrap();
    assert_eq!(one.username, "renamed_club");
    let approved = service.approve(&admin, app.id).await.unwrap();
    assert_eq!(approved.username, "renamed_club");
}

/// W-ADMIN-07: a revocation needs a reason (product owner, 2026-12-06): blank, too long or with
/// control characters it changes nothing; the applicant sees the reason and the time.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_revocation_needs_a_reason_and_the_applicant_sees_it(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();
    service.approve(&admin, app.id).await.unwrap();

    for reason in ["", "   \n ", &"ç".repeat(501), "No link\u{7}"] {
        assert!(
            matches!(
                service.revoke(&admin, user.id, reason).await,
                Err(AppError::Validation(_))
            ),
            "{reason:?}"
        );
        assert!(
            verified(&service, user.id).await,
            "{reason:?} changed nothing"
        );
    }

    service
        .revoke(
            &admin,
            user.id,
            "  The club website no longer links to this account.\n",
        )
        .await
        .unwrap();
    let mine = service.my_status(&user).await.unwrap().unwrap();
    assert_eq!(mine.status, VerificationStatus::Revoked);
    assert_eq!(
        mine.revocation_reason.as_deref(),
        Some("The club website no longer links to this account.")
    );
    assert!(mine.revoked_at.is_some());
    // 500 characters is a valid reason: the answer is about the tick, which is already gone.
    assert!(matches!(
        service.revoke(&admin, user.id, &"ç".repeat(500)).await,
        Err(AppError::NotFound)
    ));

    // An application that was never revoked has neither.
    let again = service.apply(&user, form()).await.unwrap();
    assert_eq!((again.revocation_reason, again.revoked_at), (None, None));
}

/// Every event published so far (the bus delivers at once, so nothing is still on its way).
fn published(receiver: &mut tokio::sync::broadcast::Receiver<DomainEvent>) -> Vec<DomainEvent> {
    std::iter::from_fn(|| receiver.try_recv().ok()).collect()
}

/// The service with a bus, and a receiver subscribed before anything happens.
fn with_bus(
    db: &PgPool,
) -> (
    VerificationService,
    tokio::sync::broadcast::Receiver<DomainEvent>,
) {
    let bus = EventBus::default();
    let receiver = bus.subscribe();
    (
        VerificationService::new(db.clone()).with_events(bus),
        receiver,
    )
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn each_decision_publishes_one_event_for_the_applicant(db: PgPool) {
    let (service, mut events) = with_bus(&db);
    let (ada, deniz, admin) = (
        actor(&db, Role::User).await,
        actor(&db, Role::User).await,
        actor(&db, Role::Admin).await,
    );

    // Applying is not a decision.
    let approved = service.apply(&ada, form()).await.unwrap();
    let rejected = service.apply(&deniz, form()).await.unwrap();
    assert_eq!(published(&mut events), vec![]);

    service.approve(&admin, approved.id).await.unwrap();
    assert_eq!(
        published(&mut events),
        vec![DomainEvent::VerificationDecided {
            user: ada.id,
            application: approved.id.0,
            decision: VerificationDecision::Approved,
            reason: None,
        }]
    );

    // The note as the applicant sees it: trimmed.
    service
        .reject(&admin, rejected.id, Some("  The link does not open.  "))
        .await
        .unwrap();
    assert_eq!(
        published(&mut events),
        vec![DomainEvent::VerificationDecided {
            user: deniz.id,
            application: rejected.id.0,
            decision: VerificationDecision::Rejected,
            reason: Some("The link does not open.".into()),
        }]
    );

    // A rejection without a note.
    let again = service.apply(&deniz, form()).await.unwrap();
    service.reject(&admin, again.id, None).await.unwrap();
    assert_eq!(
        published(&mut events),
        vec![DomainEvent::VerificationDecided {
            user: deniz.id,
            application: again.id.0,
            decision: VerificationDecision::Rejected,
            reason: None,
        }]
    );

    // Revoking names the approved application and carries the reason.
    service
        .revoke(&admin, ada.id, " The club closed. ")
        .await
        .unwrap();
    assert_eq!(
        published(&mut events),
        vec![DomainEvent::VerificationDecided {
            user: ada.id,
            application: approved.id.0,
            decision: VerificationDecision::Revoked,
            reason: Some("The club closed.".into()),
        }]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_refused_or_lost_decision_publishes_nothing(db: PgPool) {
    let (service, mut events) = with_bus(&db);
    let (user, other, moderator, admin, second_admin) = (
        actor(&db, Role::User).await,
        actor(&db, Role::User).await,
        actor(&db, Role::Moderator).await,
        actor(&db, Role::Admin).await,
        actor(&db, Role::Admin).await,
    );
    let app = service.apply(&user, form()).await.unwrap();
    let own = service.apply(&admin, form()).await.unwrap();
    let unknown = ApplicationId(Uuid::now_v7());

    // 403: not an Admin, or the Admin's own application.
    assert!(service.approve(&moderator, app.id).await.is_err());
    assert!(service.reject(&moderator, app.id, None).await.is_err());
    assert!(service.revoke(&moderator, user.id, "No.").await.is_err());
    assert!(service.approve(&admin, own.id).await.is_err());
    // 404: no such application, or a user who is not verified.
    assert!(service.approve(&admin, unknown).await.is_err());
    assert!(
        service
            .revoke(&admin, other.id, "Not verified.")
            .await
            .is_err()
    );
    // 422: a note that is too long, a revocation without a reason.
    let long = "x".repeat(501);
    assert!(service.reject(&admin, app.id, Some(&long)).await.is_err());
    assert_eq!(published(&mut events), vec![]);

    service.approve(&admin, app.id).await.unwrap();
    assert!(service.revoke(&admin, user.id, "   ").await.is_err());
    assert_eq!(published(&mut events).len(), 1, "only the approval");

    // 409: another Admin decided first; a tick already removed.
    assert!(service.reject(&second_admin, app.id, None).await.is_err());
    service
        .revoke(&admin, user.id, "The club closed.")
        .await
        .unwrap();
    assert_eq!(published(&mut events).len(), 1, "only the revocation");
    assert!(
        service
            .revoke(&second_admin, user.id, "Again.")
            .await
            .is_err()
    );
    assert_eq!(published(&mut events), vec![]);
}

/// BG-SOC-01: only users with an approved, unrevoked application have an account type.
#[sqlx::test(migrations = "../../db/migrations")]
async fn account_types_name_only_verified_users(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let admin = actor(&db, Role::Admin).await;
    let [approved, pending, rejected, revoked, never] = [
        actor(&db, Role::User).await,
        actor(&db, Role::User).await,
        actor(&db, Role::User).await,
        actor(&db, Role::User).await,
        actor(&db, Role::User).await,
    ];
    let app = service.apply(&approved, form()).await.unwrap();
    service.approve(&admin, app.id).await.unwrap();
    service.apply(&pending, form()).await.unwrap();
    let app = service.apply(&rejected, form()).await.unwrap();
    service.reject(&admin, app.id, None).await.unwrap();
    let app = service.apply(&revoked, form()).await.unwrap();
    service.approve(&admin, app.id).await.unwrap();
    service
        .revoke(&admin, revoked.id, "No longer a club")
        .await
        .unwrap();

    let ids = [approved.id, pending.id, rejected.id, revoked.id, never.id];
    let types = service.account_types(&ids).await.unwrap();
    assert_eq!(
        types,
        HashMap::from([(approved.id, AccountType::FilmClub)]),
        "{types:?}"
    );
    assert!(service.account_types(&[]).await.unwrap().is_empty());
}

/// BG-SOC-01: `account_types` and `is_verified` follow the same rule.
#[sqlx::test(migrations = "../../db/migrations")]
async fn account_types_agree_with_is_verified(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let admin = actor(&db, Role::Admin).await;
    let mut ids = Vec::new();
    for n in 0..4 {
        let user = actor(&db, Role::User).await;
        let mut form = form();
        form.account_type = [
            AccountType::FilmClub,
            AccountType::IndependentCinema,
            AccountType::Festival,
            AccountType::Critic,
        ][n];
        let app = service.apply(&user, form).await.unwrap();
        if n % 2 == 0 {
            service.approve(&admin, app.id).await.unwrap();
        }
        ids.push(user.id);
    }

    let types = service.account_types(&ids).await.unwrap();
    let verified = service.is_verified(&ids).await.unwrap();
    assert_eq!(types.len(), 2, "{types:?}");
    for id in &ids {
        assert_eq!(types.contains_key(id), verified.contains(id), "{id:?}");
    }
    assert_eq!(types[&ids[2]], AccountType::Festival);
}

/// BG-STAFF-01: the total counts pending applications only, across all pages.
#[sqlx::test(migrations = "../../db/migrations")]
async fn pending_count_counts_only_pending(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let admin = actor(&db, Role::Admin).await;
    assert_eq!(service.pending_count(&admin).await.unwrap(), 0);
    let mut apps = Vec::new();
    for _ in 0..4 {
        let user = actor(&db, Role::User).await;
        apps.push(service.apply(&user, form()).await.unwrap());
    }
    service.approve(&admin, apps[0].id).await.unwrap();
    service.reject(&admin, apps[1].id, None).await.unwrap();

    assert_eq!(service.pending_count(&admin).await.unwrap(), 2);
}

/// BG-STAFF-01: like the pending list, the total is for Admins only.
#[sqlx::test(migrations = "../../db/migrations")]
async fn pending_count_is_admin_only(db: PgPool) {
    let service = VerificationService::new(db.clone());
    for role in [Role::User, Role::Moderator] {
        let staff = actor(&db, role).await;
        assert!(matches!(
            service.pending_count(&staff).await,
            Err(AppError::Forbidden)
        ));
    }
}

/// A `ProfileCards` that knows one card and remembers who asked.
struct FakeCards {
    user: UserId,
    viewers: std::sync::Mutex<Vec<UserId>>,
}

#[async_trait::async_trait]
impl ProfileCards for FakeCards {
    async fn cards(
        &self,
        viewer: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, ProfileCard>, AppError> {
        self.viewers.lock().unwrap().push(viewer.id);
        Ok(users
            .iter()
            .filter(|&&u| u == self.user)
            .map(|&u| {
                (
                    u,
                    ProfileCard {
                        display_name: Some("Moda Film Club".into()),
                        photo_version: Some("v1".into()),
                    },
                )
            })
            .collect())
    }
}

/// BG-STAFF-02 (W-ADMIN-08): the Admin's answers carry the applicant's card, asked for as that
/// Admin; the applicant's own answers do not.
#[sqlx::test(migrations = "../../db/migrations")]
async fn pending_applications_carry_profile_cards(db: PgPool) {
    let (user, other, admin) = (
        actor(&db, Role::User).await,
        actor(&db, Role::User).await,
        actor(&db, Role::Admin).await,
    );
    let cards = std::sync::Arc::new(FakeCards {
        user: user.id,
        viewers: Default::default(),
    });
    let service = VerificationService::new(db.clone()).with_profile_cards(cards.clone());
    let card = |app: &identity::Application| (app.display_name.clone(), app.photo_version.clone());
    let filled = (Some("Moda Film Club".to_owned()), Some("v1".to_owned()));
    let empty = (None, None);

    let mine = service.apply(&user, form()).await.unwrap();
    assert_eq!(card(&mine), empty);
    let theirs = service.apply(&other, form()).await.unwrap();

    let page = service.pending(&admin, 0).await.unwrap();
    let by_user: HashMap<UserId, _> = page.iter().map(|a| (a.user, card(a))).collect();
    assert_eq!(by_user[&user.id], filled);
    assert_eq!(by_user[&other.id], empty, "no card for this applicant");
    assert_eq!(
        card(&service.application(&admin, mine.id).await.unwrap()),
        filled
    );
    assert_eq!(
        card(&service.approve(&admin, mine.id).await.unwrap()),
        filled
    );
    assert_eq!(
        card(&service.reject(&admin, theirs.id, None).await.unwrap()),
        empty
    );
    let status = service.my_status(&user).await.unwrap().unwrap();
    assert_eq!(card(&status), empty);
    let viewers = cards.viewers.lock().unwrap().clone();
    assert!(!viewers.is_empty());
    assert!(viewers.iter().all(|&v| v == admin.id), "{viewers:?}");
}

/// BG-STAFF-02: without a bound lookup (crate tests) the fields stay `null`.
#[sqlx::test(migrations = "../../db/migrations")]
async fn unbound_cards_give_null(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    service.apply(&user, form()).await.unwrap();

    let page = service.pending(&admin, 0).await.unwrap();
    assert_eq!(page.len(), 1);
    assert_eq!(
        (page[0].display_name.clone(), page[0].photo_version.clone()),
        (None, None)
    );
}

/// BG-SOC-06 (UI-151, W-VERIFIED-02, M-VERIFIED-03): descriptions are 20–500 characters
/// everywhere; a longer one is `422` and stores nothing.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_501_character_description_is_refused(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let user = actor(&db, Role::User).await;
    let mut long = form();
    long.description = "a".repeat(501);

    let refused = service.apply(&user, long).await;
    assert!(
        matches!(&refused, Err(AppError::Validation(m)) if m == "Description must be 20–500 characters."),
        "{refused:?}"
    );
    assert!(service.my_status(&user).await.unwrap().is_none());

    let mut longest = form();
    longest.description = "a".repeat(500);
    service.apply(&user, longest).await.unwrap();
}

/// A card lookup that always fails, as a database error would.
struct BrokenCards;

#[async_trait::async_trait]
impl ProfileCards for BrokenCards {
    async fn cards(
        &self,
        _viewer: &Actor,
        _users: &[UserId],
    ) -> Result<HashMap<UserId, ProfileCard>, AppError> {
        Err(AppError::Internal("profile cards unavailable".into()))
    }
}

/// Review of #361: the decision is stored and announced before the card is looked up, so a
/// failed lookup must not answer an error for it (a retry would then get a conflict). The
/// answer comes without the card.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_card_lookup_still_answers_the_stored_decision(db: PgPool) {
    let service =
        VerificationService::new(db.clone()).with_profile_cards(std::sync::Arc::new(BrokenCards));
    let (admin, user, other) = (
        actor(&db, Role::Admin).await,
        actor(&db, Role::User).await,
        actor(&db, Role::User).await,
    );

    let app = service.apply(&user, form()).await.unwrap();
    let approved = service.approve(&admin, app.id).await.unwrap();
    assert_eq!(approved.status, VerificationStatus::Approved);
    assert_eq!(approved.display_name, None);
    assert!(verified(&service, user.id).await);

    let app = service.apply(&other, form()).await.unwrap();
    let rejected = service.reject(&admin, app.id, None).await.unwrap();
    assert_eq!(rejected.status, VerificationStatus::Rejected);
    assert_eq!(rejected.photo_version, None);
}

/// SR-34 (#287), product owner 2026-12-16: the blue tick was approved for the account under its
/// name, so a verified account keeps that name. A rename is refused (`Forbidden`, its own code
/// `403 forbidden` since #407; nothing changes)
/// until an Admin revokes the tick; a pending application does not block it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_verified_account_cannot_change_its_username(db: PgPool) {
    let service = VerificationService::new(db.clone());
    let (identity, _) = identity::testing::test_service(db.clone());
    let (user, admin) = (actor(&db, Role::User).await, actor(&db, Role::Admin).await);
    let app = service.apply(&user, form()).await.unwrap();

    identity
        .change_username(&user, "kadraj_club")
        .await
        .unwrap();
    service.approve(&admin, app.id).await.unwrap();

    let renamed = identity.change_username(&user, "festival_official").await;
    assert!(matches!(renamed, Err(AppError::Forbidden)), "{renamed:?}");
    assert_eq!(username(&db, user.id).await, "kadraj_club");

    service
        .revoke(&admin, user.id, "Asked to rename")
        .await
        .unwrap();
    identity
        .change_username(&user, "festival_official")
        .await
        .unwrap();
    assert_eq!(username(&db, user.id).await, "festival_official");
}
