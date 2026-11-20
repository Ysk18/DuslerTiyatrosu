//! Verified accounts (T-03): use cases against a fresh database per test.
//!
//! Actors are built here: identity's auth-core (users, tokens) is not on `develop` yet, and the
//! verification table has no foreign key to `identity.users` until it is.

use identity::{
    AccountType, ApplicationForm, ApplicationId, VerificationService, VerificationStatus,
};
use kernel::{Actor, AppError, Role, UserId};
use sqlx::PgPool;
use uuid::Uuid;

fn actor(role: Role) -> Actor {
    Actor {
        id: UserId(Uuid::now_v7()),
        role,
    }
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
    let service = VerificationService::new(db);
    let (user, admin) = (actor(Role::User), actor(Role::Admin));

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
    let service = VerificationService::new(db);
    assert_eq!(service.my_status(&actor(Role::User)).await.unwrap(), None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_invalid_form_stores_nothing(db: PgPool) {
    let service = VerificationService::new(db);
    let user = actor(Role::User);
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
    let service = VerificationService::new(db);
    let user = actor(Role::User);
    service.apply(&user, form()).await.unwrap();
    assert!(matches!(
        service.apply(&user, form()).await,
        Err(AppError::Conflict(_))
    ));
    assert_eq!(
        service.pending(&actor(Role::Admin), 0).await.unwrap().len(),
        1
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn approval_makes_the_user_verified(db: PgPool) {
    let service = VerificationService::new(db);
    let (user, admin) = (actor(Role::User), actor(Role::Admin));
    let app = service.apply(&user, form()).await.unwrap();

    let approved = service.approve(&admin, app.id).await.unwrap();
    assert_eq!(approved.status, VerificationStatus::Approved);
    assert!(approved.decided_at.is_some());
    assert_eq!(approved.decided_by, Some(admin.id));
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
    let service = VerificationService::new(db);
    let (user, admin) = (actor(Role::User), actor(Role::Admin));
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
    let service = VerificationService::new(db);
    let (user, admin) = (actor(Role::User), actor(Role::Admin));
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
    let service = VerificationService::new(db);
    let (user, admin) = (actor(Role::User), actor(Role::Admin));
    let app = service.apply(&user, form()).await.unwrap();
    service.approve(&admin, app.id).await.unwrap();

    service.revoke(&admin, user.id).await.unwrap();
    assert!(!verified(&service, user.id).await);
    assert_eq!(
        status(&service.my_status(&user).await.unwrap()),
        Some(VerificationStatus::Revoked)
    );
    assert!(matches!(
        service.revoke(&admin, user.id).await,
        Err(AppError::NotFound)
    ));

    let again = service.apply(&user, form()).await.unwrap();
    service.approve(&admin, again.id).await.unwrap();
    assert!(verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_admins_decide_list_and_revoke(db: PgPool) {
    let service = VerificationService::new(db);
    let (user, admin) = (actor(Role::User), actor(Role::Admin));
    let app = service.apply(&user, form()).await.unwrap();

    for role in [Role::User, Role::Moderator] {
        let other = actor(role);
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
            service.revoke(&other, user.id).await,
            Err(AppError::Forbidden)
        ));
    }
    assert_eq!(
        status(&service.my_status(&user).await.unwrap()),
        Some(VerificationStatus::Pending)
    );

    service.approve(&admin, app.id).await.unwrap();
    assert!(matches!(
        service.revoke(&user, user.id).await,
        Err(AppError::Forbidden)
    ));
    assert!(verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_admin_cannot_decide_on_their_own_application(db: PgPool) {
    let service = VerificationService::new(db);
    let admin = actor(Role::Admin);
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
    service.approve(&actor(Role::Admin), app.id).await.unwrap();
    assert!(verified(&service, admin.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_second_decision_changes_nothing(db: PgPool) {
    let service = VerificationService::new(db);
    let (user, first, second) = (actor(Role::User), actor(Role::Admin), actor(Role::Admin));
    let app = service.apply(&user, form()).await.unwrap();
    service.approve(&first, app.id).await.unwrap();

    match service.reject(&second, app.id, None).await {
        // Names the first admin, as the admin screen shows (W-ADMIN-08).
        Err(AppError::Conflict(message)) => {
            assert!(message.contains("approved"), "{message}");
            assert!(message.contains(&first.id.0.to_string()), "{message}");
        }
        other => panic!("expected a conflict, got {other:?}"),
    }
    assert!(verified(&service, user.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_application_is_not_found(db: PgPool) {
    let service = VerificationService::new(db);
    let admin = actor(Role::Admin);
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
        service.revoke(&admin, actor(Role::User).id).await,
        Err(AppError::NotFound)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn is_verified_answers_for_many_users_at_once(db: PgPool) {
    let service = VerificationService::new(db);
    let admin = actor(Role::Admin);
    let users: Vec<Actor> = (0..4).map(|_| actor(Role::User)).collect();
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
    let service = VerificationService::new(db);
    let admin = actor(Role::Admin);
    let total = identity::PENDING_PAGE_SIZE as usize + 3;
    let mut sent = Vec::new();
    for _ in 0..total {
        sent.push(service.apply(&actor(Role::User), form()).await.unwrap().id);
    }
    let first = service.pending(&admin, 0).await.unwrap();
    let second = service.pending(&admin, 1).await.unwrap();
    assert_eq!(first.len(), identity::PENDING_PAGE_SIZE as usize);
    assert_eq!(second.len(), 3);
    let listed: Vec<ApplicationId> = first.iter().chain(&second).map(|a| a.id).collect();
    assert_eq!(listed, sent);
}
