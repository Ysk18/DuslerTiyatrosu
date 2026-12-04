//! An Admin suspends and lifts directly from the admin panel (FR-04.4, UC-04.2); the history
//! keeps where a suspension came from and the decider's role (FR-04.5); a suspension ends by
//! itself at its end date.

mod common;

use std::sync::Arc;

use common::{PASSWORD, login_input};
use identity::{
    AdminService, IdentityService, VerificationService,
    testing::{self, FixedClock, register_and_verify, test_service},
};
use kernel::{Actor, ActorResolver, AppError, Role, SessionId, UserId};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const REASON: &str = "Spam: repeated links to a betting site.";
const LIFT_REASON: &str = "Appeal accepted";

fn actor(id: UserId, role: Role) -> Actor {
    Actor {
        id,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

/// An identity service and the admin service over it, on a fixed clock.
fn services(db: &PgPool) -> (IdentityService, AdminService, FixedClock) {
    let clock = FixedClock::default();
    let identity = test_service(db.clone())
        .0
        .with_clock(Arc::new(clock.clone()));
    let admin = AdminService::new(identity.clone(), VerificationService::new(db.clone()));
    (identity, admin, clock)
}

async fn staff(db: &PgPool, role: Role) -> Actor {
    let id = testing::user(db).await;
    testing::set_role(db, id, role).await;
    actor(id, role)
}

fn now(clock: &FixedClock) -> OffsetDateTime {
    identity::config::Clock::now(clock)
}

/// `(ends_at, origin, suspended_by_role, lifted_by, lifted_by_name)` of the user's only row.
type Row = (
    Option<OffsetDateTime>,
    Option<String>,
    Option<String>,
    Option<Uuid>,
    Option<String>,
);

async fn row_of(db: &PgPool, user: UserId) -> Row {
    sqlx::query_as(
        "SELECT ends_at, origin, suspended_by_role::text, lifted_by, lifted_by_name
           FROM identity.suspensions WHERE user_id = $1",
    )
    .bind(user.0)
    .fetch_one(db)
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

/// FR-04.4: without an end date the suspension lasts until it is lifted.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_admin_suspends_without_an_end(db: PgPool) {
    let (identity, svc, _) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;

    svc.suspend(&admin, user, REASON, None).await.unwrap();

    assert!(identity.policy().is_suspended(user).await.unwrap());
    let (ends_at, origin, role, _, _) = row_of(&db, user).await;
    assert_eq!(ends_at, None);
    assert_eq!(origin.as_deref(), Some("admin_panel"));
    assert_eq!(role.as_deref(), Some("admin"));
}

/// W-ADMIN-03: the history says "from the moderation queue" for a queue suspension.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_queue_records_the_queue_and_the_moderator(db: PgPool) {
    let (identity, _, clock) = services(&db);
    let moderator = staff(&db, Role::Moderator).await;
    let user = testing::user(&db).await;

    identity
        .suspend(
            &moderator,
            user,
            REASON,
            Some(now(&clock) + Duration::days(7)),
        )
        .await
        .unwrap();

    let (_, origin, role, _, _) = row_of(&db, user).await;
    assert_eq!(origin.as_deref(), Some("moderation_queue"));
    assert_eq!(role.as_deref(), Some("moderator"));
}

/// UC-04.2 A1: lifting gives access back from the next request and names the Admin.
#[sqlx::test(migrations = "../../db/migrations")]
async fn lifting_restores_access_and_names_the_admin(db: PgPool) {
    let mailer = Arc::new(identity::mail::MemoryMailer::default());
    let identity = testing::service_with_mailer(db.clone(), mailer.clone());
    let svc = AdminService::new(identity.clone(), VerificationService::new(db.clone()));
    let admin = staff(&db, Role::Admin).await;
    let ada = register_and_verify(&identity, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let token = identity
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap()
        .access_token;

    svc.suspend(&admin, ada, REASON, None).await.unwrap();
    assert!(matches!(
        identity.resolve(&token).await,
        Err(AppError::AccountSuspended)
    ));

    svc.lift_suspension(&admin, ada, LIFT_REASON).await.unwrap();
    assert_eq!(identity.resolve(&token).await.unwrap().id, ada);
    assert!(!identity.policy().is_suspended(ada).await.unwrap());
    let (_, _, _, lifted_by, lifted_by_name) = row_of(&db, ada).await;
    assert_eq!(lifted_by, Some(admin.id.0));
    assert_eq!(lifted_by_name, Some(username_of(&db, admin.id).await));
    // A new suspension is possible again.
    svc.suspend(&admin, ada, REASON, None).await.unwrap();
}

/// W-ADMIN-06: the lift stores the Admin's reason, trimmed, for the user's history.
#[sqlx::test(migrations = "../../db/migrations")]
async fn lifting_stores_the_reason(db: PgPool) {
    let (identity, svc, _) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;
    svc.suspend(&admin, user, REASON, None).await.unwrap();

    svc.lift_suspension(&admin, user, "  Appeal accepted \n")
        .await
        .unwrap();

    assert!(!identity.policy().is_suspended(user).await.unwrap());
    let reason: Option<String> =
        sqlx::query_scalar("SELECT lift_reason FROM identity.suspensions WHERE user_id = $1")
            .bind(user.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(reason.as_deref(), Some("Appeal accepted"));
}

/// W-ADMIN-06: the lift reason follows the suspend reason's rule (1–1000 characters after
/// surrounding spaces); a refused lift changes nothing and is checked before the conflict.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_lift_needs_a_reason_of_one_to_a_thousand_characters(db: PgPool) {
    let (identity, svc, _) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;
    svc.suspend(&admin, user, REASON, None).await.unwrap();

    for reason in ["", "   \n\t ", &"a".repeat(1001)] {
        assert!(
            matches!(
                svc.lift_suspension(&admin, user, reason).await,
                Err(AppError::Validation(_))
            ),
            "{} characters",
            reason.len()
        );
    }
    assert!(identity.policy().is_suspended(user).await.unwrap());
    let (_, _, _, lifted_by, _) = row_of(&db, user).await;
    assert_eq!(lifted_by, None);

    svc.lift_suspension(&admin, user, &"ş".repeat(1000))
        .await
        .unwrap();
    assert!(!identity.policy().is_suspended(user).await.unwrap());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn lifting_without_an_active_suspension_conflicts(db: PgPool) {
    let (_, svc, _) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;
    assert!(matches!(
        svc.lift_suspension(&admin, user, LIFT_REASON).await,
        Err(AppError::Conflict(_))
    ));
    assert!(matches!(
        svc.lift_suspension(&admin, UserId(Uuid::now_v7()), LIFT_REASON)
            .await,
        Err(AppError::NotFound)
    ));
}

/// FR-04.4, UC-04.2 A2: the suspension stops applying at its end date, with no Admin action;
/// lifting it afterwards is a conflict, and a new one can be given.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspension_ends_by_itself(db: PgPool) {
    let clock = FixedClock::default();
    let mailer = Arc::new(identity::mail::MemoryMailer::default());
    let identity = testing::service_with_mailer(db.clone(), mailer.clone())
        .with_clock(Arc::new(clock.clone()));
    let svc = AdminService::new(identity.clone(), VerificationService::new(db.clone()));
    let admin = staff(&db, Role::Admin).await;
    let ada = register_and_verify(&identity, &mailer, "ada@solaris.test", "ada", PASSWORD).await;

    svc.suspend(&admin, ada, REASON, Some(now(&clock) + Duration::days(1)))
        .await
        .unwrap();
    assert!(identity.policy().is_suspended(ada).await.unwrap());
    assert!(matches!(
        identity
            .login(login_input("ada@solaris.test", PASSWORD))
            .await,
        Err(AppError::AccountSuspended)
    ));

    clock.advance(Duration::days(1).whole_seconds() + 1);

    assert!(!identity.policy().is_suspended(ada).await.unwrap());
    let token = identity
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap()
        .access_token;
    assert_eq!(identity.resolve(&token).await.unwrap().id, ada);
    assert!(matches!(
        svc.lift_suspension(&admin, ada, LIFT_REASON).await,
        Err(AppError::Conflict(_))
    ));
    svc.suspend(&admin, ada, REASON, None).await.unwrap();
}

/// FR-04.4: an Admin cannot suspend themselves; staff, an empty reason, a past end, an unknown
/// or unverified account and a second suspension are refused and store nothing.
#[sqlx::test(migrations = "../../db/migrations")]
async fn admin_suspension_rules(db: PgPool) {
    let (_, svc, clock) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let moderator = staff(&db, Role::Moderator).await;
    let other_admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;

    assert!(matches!(
        svc.suspend(&admin, admin.id, REASON, None).await,
        Err(AppError::Forbidden)
    ));
    for target in [moderator.id, other_admin.id] {
        assert!(matches!(
            svc.suspend(&admin, target, REASON, None).await,
            Err(AppError::Forbidden)
        ));
    }
    assert!(matches!(
        svc.suspend(&admin, user, "   ", None).await,
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        svc.suspend(
            &admin,
            user,
            REASON,
            Some(now(&clock) - Duration::minutes(1))
        )
        .await,
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        svc.suspend(&admin, UserId(Uuid::now_v7()), REASON, None)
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
        svc.suspend(&admin, pending, REASON, None).await,
        Err(AppError::NotFound)
    ));
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.suspensions")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(count, 0);

    svc.suspend(&admin, user, REASON, None).await.unwrap();
    assert!(matches!(
        svc.suspend(&admin, user, REASON, None).await,
        Err(AppError::Conflict(_))
    ));
}

/// FR-04.4 gives Moderators the queue only (FR-15.7): the admin panel's suspend and lift are
/// for Admins, even for a 7-day suspension a Moderator could give from the queue.
#[sqlx::test(migrations = "../../db/migrations")]
async fn moderators_and_users_neither_suspend_nor_lift_here(db: PgPool) {
    let (identity, svc, clock) = services(&db);
    let user = testing::user(&db).await;
    for role in [Role::User, Role::Moderator] {
        let caller = staff(&db, role).await;
        assert!(matches!(
            svc.suspend(&caller, user, REASON, Some(now(&clock) + Duration::days(7)))
                .await,
            Err(AppError::Forbidden)
        ));
    }
    testing::suspend(&db, user).await;
    for role in [Role::User, Role::Moderator] {
        let caller = staff(&db, role).await;
        assert!(matches!(
            svc.lift_suspension(&caller, user, LIFT_REASON).await,
            Err(AppError::Forbidden)
        ));
    }
    assert!(identity.policy().is_suspended(user).await.unwrap());
}

/// Like role changes, suspend and lift read the Admin's role again under the lock: an Admin
/// demoted a moment ago cannot suspend (indefinitely) or lift with the `Actor` of a request
/// resolved before, and the record names the role the decider has now.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_demoted_admin_cannot_suspend_or_lift_with_an_old_actor(db: PgPool) {
    let (identity, svc, clock) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;
    let suspended = testing::user(&db).await;
    testing::suspend(&db, suspended).await;
    testing::set_role(&db, admin.id, Role::User).await;

    assert!(matches!(
        svc.suspend(&admin, user, REASON, None).await,
        Err(AppError::Forbidden)
    ));
    assert!(matches!(
        svc.lift_suspension(&admin, suspended, LIFT_REASON).await,
        Err(AppError::Forbidden)
    ));
    assert!(!identity.policy().is_suspended(user).await.unwrap());
    assert!(identity.policy().is_suspended(suspended).await.unwrap());

    // The moderation queue's door too: a Moderator demoted to User suspends nobody.
    let moderator = staff(&db, Role::Moderator).await;
    testing::set_role(&db, moderator.id, Role::User).await;
    assert!(matches!(
        identity
            .suspend(
                &moderator,
                user,
                REASON,
                Some(now(&clock) + Duration::days(1))
            )
            .await,
        Err(AppError::Forbidden)
    ));
    assert!(!identity.policy().is_suspended(user).await.unwrap());
}

/// 60 suspensions and lifts per hour per Admin, refused ones included.
#[sqlx::test(migrations = "../../db/migrations")]
async fn suspensions_and_lifts_are_rate_limited(db: PgPool) {
    let (_, svc, _) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;
    for _ in 0..60 {
        assert!(matches!(
            svc.lift_suspension(&admin, user, LIFT_REASON).await,
            Err(AppError::Conflict(_))
        ));
    }
    assert!(matches!(
        svc.suspend(&admin, user, REASON, None).await,
        Err(AppError::RateLimited { .. })
    ));
}
