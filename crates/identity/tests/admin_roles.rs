//! An Admin changes another user's role (FR-04.3, UC-04.1), with the audit row of FR-04.5;
//! the operator's `grant_admin` writes its row with no decider (identity auth spec §6.2).

mod common;

use common::wait_for_lock_waiters;
use identity::{AdminService, RoleChange, VerificationService, testing};
use kernel::{Actor, AppError, Role, SessionId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

fn actor(id: UserId, role: Role) -> Actor {
    Actor {
        id,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

fn admin_service(db: &PgPool) -> AdminService {
    let (identity, _) = testing::test_service(db.clone());
    AdminService::new(identity, VerificationService::new(db.clone()))
}

async fn staff(db: &PgPool, role: Role) -> Actor {
    let id = testing::user(db).await;
    testing::set_role(db, id, role).await;
    actor(id, role)
}

async fn role_of(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT role::text FROM identity.users WHERE id = $1")
        .bind(user.0)
        .fetch_one(db)
        .await
        .unwrap()
}

/// `(old_role, new_role, changed_by, changed_by_name)` of the user's rows, oldest first.
async fn changes_of(
    db: &PgPool,
    user: UserId,
) -> Vec<(String, String, Option<Uuid>, Option<String>)> {
    sqlx::query_as(
        "SELECT old_role::text, new_role::text, changed_by, changed_by_name
           FROM identity.role_changes WHERE user_id = $1 ORDER BY changed_at, id",
    )
    .bind(user.0)
    .fetch_all(db)
    .await
    .unwrap()
}

async fn username_of(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user.0)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_admin_promotes_and_demotes_with_a_history_row(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;

    let outcome = svc
        .change_role(&admin, user, Role::Moderator)
        .await
        .unwrap();
    assert_eq!(outcome, RoleChange::Changed);
    assert_eq!(role_of(&db, user).await, "moderator");
    svc.change_role(&admin, user, Role::Admin).await.unwrap();
    assert_eq!(role_of(&db, user).await, "admin");
    svc.change_role(&admin, user, Role::User).await.unwrap();
    assert_eq!(role_of(&db, user).await, "user");

    let name = username_of(&db, admin.id).await;
    let by = Some(admin.id.0);
    assert_eq!(
        changes_of(&db, user).await,
        vec![
            ("user".into(), "moderator".into(), by, Some(name.clone())),
            ("moderator".into(), "admin".into(), by, Some(name.clone())),
            ("admin".into(), "user".into(), by, Some(name)),
        ]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_role_changes_nothing_and_writes_no_row(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;
    assert_eq!(
        svc.change_role(&admin, user, Role::User).await.unwrap(),
        RoleChange::Unchanged
    );
    assert!(changes_of(&db, user).await.is_empty());
}

/// UC-04.1 E1: so the platform always keeps an Admin.
#[sqlx::test(migrations = "../../db/migrations")]
async fn own_role_is_forbidden(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    for role in [Role::User, Role::Moderator, Role::Admin] {
        assert!(matches!(
            svc.change_role(&admin, admin.id, role).await,
            Err(AppError::Forbidden)
        ));
    }
    assert_eq!(role_of(&db, admin.id).await, "admin");
    assert!(changes_of(&db, admin.id).await.is_empty());
}

/// Two Admins demoting each other at the same moment must not leave the platform without one:
/// the actor's own row is read again under the lock, so an Admin demoted a moment ago cannot
/// use the `Actor` of a request resolved before.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_demoted_admin_cannot_change_roles_with_an_old_actor(db: PgPool) {
    let ada = staff(&db, Role::Admin).await;
    let bob = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    svc.change_role(&ada, bob.id, Role::User).await.unwrap();
    // `bob` still carries `Role::Admin` from before.
    assert!(matches!(
        svc.change_role(&bob, ada.id, Role::User).await,
        Err(AppError::Forbidden)
    ));
    assert_eq!(role_of(&db, ada.id).await, "admin");
}

/// The same at the same moment: both requests wait on a held lock of the two rows and then run
/// together. Exactly one demotion wins; the other Admin is refused under the lock, so one Admin
/// remains.
#[sqlx::test(migrations = "../../db/migrations")]
async fn two_admins_demoting_each_other_at_once_leave_one(db: PgPool) {
    let ada = staff(&db, Role::Admin).await;
    let bob = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);

    let mut gate = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM identity.users WHERE id = ANY($1) FOR UPDATE")
        .bind(vec![ada.id.0, bob.id.0])
        .execute(&mut *gate)
        .await
        .unwrap();
    let demote = |by: Actor, user: UserId| {
        let svc = svc.clone();
        tokio::spawn(async move { svc.change_role(&by, user, Role::User).await })
    };
    let first = demote(ada, bob.id);
    let second = demote(bob, ada.id);
    wait_for_lock_waiters(&db, 2).await;
    gate.commit().await.unwrap();

    let results = [first.await.unwrap(), second.await.unwrap()];
    assert_eq!(
        results.iter().filter(|r| r.is_ok()).count(),
        1,
        "{results:?}"
    );
    assert!(
        results
            .iter()
            .any(|r| matches!(r, Err(AppError::Forbidden))),
        "{results:?}"
    );
    let admins: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM identity.users WHERE id = ANY($1) AND role = 'admin'",
    )
    .bind(vec![ada.id.0, bob.id.0])
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(admins, 1);
}

/// Promoting a suspended user would make a suspended Moderator, which `suspend` refuses to
/// create: lift the suspension first.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_user_cannot_be_made_staff(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;
    testing::suspend(&db, user).await;
    for role in [Role::Moderator, Role::Admin] {
        assert!(matches!(
            svc.change_role(&admin, user, role).await,
            Err(AppError::Conflict(_))
        ));
    }
    assert_eq!(role_of(&db, user).await, "user");
    assert_eq!(
        svc.change_role(&admin, user, Role::User).await.unwrap(),
        RoleChange::Unchanged
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_and_unverified_users_are_not_found(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    assert!(matches!(
        svc.change_role(&admin, UserId(Uuid::now_v7()), Role::Moderator)
            .await,
        Err(AppError::NotFound)
    ));
    let pending = testing::user(&db).await;
    sqlx::query("UPDATE identity.users SET email_verified_at = NULL WHERE id = $1")
        .bind(pending.0)
        .execute(&db)
        .await
        .unwrap();
    assert!(matches!(
        svc.change_role(&admin, pending, Role::Moderator).await,
        Err(AppError::NotFound)
    ));
    assert_eq!(role_of(&db, pending).await, "user");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn users_and_moderators_cannot_change_roles(db: PgPool) {
    let svc = admin_service(&db);
    let target = testing::user(&db).await;
    for role in [Role::User, Role::Moderator] {
        let caller = staff(&db, role).await;
        assert!(matches!(
            svc.change_role(&caller, target, Role::Moderator).await,
            Err(AppError::Forbidden)
        ));
    }
    assert_eq!(role_of(&db, target).await, "user");
}

/// 30 role changes per hour per Admin; unchanged ones count too.
#[sqlx::test(migrations = "../../db/migrations")]
async fn role_changes_are_rate_limited(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;
    for _ in 0..30 {
        svc.change_role(&admin, user, Role::User).await.unwrap();
    }
    assert!(matches!(
        svc.change_role(&admin, user, Role::Moderator).await,
        Err(AppError::RateLimited { .. })
    ));
    assert_eq!(role_of(&db, user).await, "user");
    // Another Admin has their own budget.
    let other = staff(&db, Role::Admin).await;
    svc.change_role(&other, user, Role::Moderator)
        .await
        .unwrap();
}

/// Refused requests count too (SEC-ID-18): trying one's own role 30 times uses the hour.
#[sqlx::test(migrations = "../../db/migrations")]
async fn own_role_refusals_count_towards_the_limit(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;
    for _ in 0..30 {
        assert!(matches!(
            svc.change_role(&admin, admin.id, Role::User).await,
            Err(AppError::Forbidden)
        ));
    }
    assert!(matches!(
        svc.change_role(&admin, user, Role::Moderator).await,
        Err(AppError::RateLimited { .. })
    ));
}

/// Deleting the deciding Admin keeps the row and the name (ADR 0020).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_admin_keeps_their_name_on_the_row(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;
    svc.change_role(&admin, user, Role::Moderator)
        .await
        .unwrap();
    let name = username_of(&db, admin.id).await;
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(admin.id.0)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        changes_of(&db, user).await,
        vec![("user".into(), "moderator".into(), None, Some(name))]
    );
}
