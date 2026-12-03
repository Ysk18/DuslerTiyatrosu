//! `IdentityService::suspend` (FR-02.10, FR-04.4, FR-15.7; the rules of Emre's review on #124):
//! Moderators suspend for at most 30 days, only Admins indefinitely; staff, oneself and an
//! already suspended user are refused; the target's row is locked first, so a concurrent
//! promotion cannot end with a suspended Moderator; the next request answers
//! `account_suspended`.

mod common;

use std::sync::Arc;

use common::{PASSWORD, ip, wait_for_lock_waiters};
use identity::{
    IdentityService, LoginInput,
    testing::{self, FixedClock, register_and_verify, subscribe, test_service},
};
use kernel::{Actor, ActorResolver, AppError, DomainEvent, Role, SessionId, UserId};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use tokio::sync::broadcast::error::TryRecvError;
use uuid::Uuid;

const REASON: &str = "Spam in three rooms.";

fn actor(id: UserId, role: Role) -> Actor {
    Actor {
        id,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

/// A service on a fixed clock, and the clock.
fn service(db: &PgPool) -> (IdentityService, FixedClock) {
    let clock = FixedClock::default();
    let svc = test_service(db.clone())
        .0
        .with_clock(Arc::new(clock.clone()));
    (svc, clock)
}

async fn staff(db: &PgPool, role: Role) -> Actor {
    let id = testing::user(db).await;
    testing::set_role(db, id, role).await;
    actor(id, role)
}

async fn suspensions_of(db: &PgPool, user: UserId) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM identity.suspensions WHERE user_id = $1")
        .bind(user.0)
        .fetch_one(db)
        .await
        .unwrap()
}

fn now(clock: &FixedClock) -> OffsetDateTime {
    identity::config::Clock::now(clock)
}

/// FR-15.7: a Moderator gives an end at most 30 days ahead; 30 days and a second more, or no
/// end, is refused.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_moderator_suspends_for_at_most_thirty_days(db: PgPool) {
    let (svc, clock) = service(&db);
    let moderator = staff(&db, Role::Moderator).await;
    let (ada, baran, cem) = (
        testing::user(&db).await,
        testing::user(&db).await,
        testing::user(&db).await,
    );

    svc.suspend(
        &moderator,
        ada,
        REASON,
        Some(now(&clock) + Duration::days(30)),
    )
    .await
    .unwrap();
    assert!(matches!(
        svc.suspend(
            &moderator,
            baran,
            REASON,
            Some(now(&clock) + Duration::days(30) + Duration::seconds(1))
        )
        .await,
        Err(AppError::Forbidden)
    ));
    assert!(matches!(
        svc.suspend(&moderator, cem, REASON, None).await,
        Err(AppError::Forbidden)
    ));
    assert_eq!(suspensions_of(&db, baran).await, 0);
    assert_eq!(suspensions_of(&db, cem).await, 0);
}

/// FR-04.4: only an Admin leaves the end open, and an Admin may go past 30 days.
#[sqlx::test(migrations = "../../db/migrations")]
async fn only_an_admin_suspends_indefinitely(db: PgPool) {
    let (svc, clock) = service(&db);
    let admin = staff(&db, Role::Admin).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;

    svc.suspend(&admin, ada, REASON, None).await.unwrap();
    svc.suspend(
        &admin,
        baran,
        REASON,
        Some(now(&clock) + Duration::days(365)),
    )
    .await
    .unwrap();

    let ends: Option<OffsetDateTime> =
        sqlx::query_scalar("SELECT ends_at FROM identity.suspensions WHERE user_id = $1")
            .bind(ada.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(ends, None);
    assert!(svc.policy().is_suspended(baran).await.unwrap());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_cannot_suspend(db: PgPool) {
    let (svc, clock) = service(&db);
    let user = actor(testing::user(&db).await, Role::User);
    let ada = testing::user(&db).await;

    assert!(matches!(
        svc.suspend(&user, ada, REASON, Some(now(&clock) + Duration::days(1)))
            .await,
        Err(AppError::Forbidden)
    ));
    assert_eq!(suspensions_of(&db, ada).await, 0);
}

/// Staff targets are refused for every caller: an Admin demotes them first.
#[sqlx::test(migrations = "../../db/migrations")]
async fn staff_cannot_be_suspended(db: PgPool) {
    let (svc, clock) = service(&db);
    let admin = staff(&db, Role::Admin).await;
    let moderator = staff(&db, Role::Moderator).await;
    let other_admin = staff(&db, Role::Admin).await;
    let end = Some(now(&clock) + Duration::days(7));

    for (by, target) in [
        (&admin, moderator.id),
        (&admin, other_admin.id),
        (&moderator, other_admin.id),
    ] {
        assert!(matches!(
            svc.suspend(by, target, REASON, end).await,
            Err(AppError::Forbidden)
        ));
    }
    let moderator_2 = staff(&db, Role::Moderator).await;
    assert!(matches!(
        svc.suspend(&moderator, moderator_2.id, REASON, end).await,
        Err(AppError::Forbidden)
    ));
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.suspensions")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn nobody_suspends_themselves(db: PgPool) {
    let (svc, clock) = service(&db);
    let admin = staff(&db, Role::Admin).await;
    let moderator = staff(&db, Role::Moderator).await;

    assert!(matches!(
        svc.suspend(&admin, admin.id, REASON, None).await,
        Err(AppError::Forbidden)
    ));
    assert!(matches!(
        svc.suspend(
            &moderator,
            moderator.id,
            REASON,
            Some(now(&clock) + Duration::days(1))
        )
        .await,
        Err(AppError::Forbidden)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_user_is_not_found(db: PgPool) {
    let (svc, _) = service(&db);
    let admin = staff(&db, Role::Admin).await;

    assert!(matches!(
        svc.suspend(&admin, UserId(Uuid::now_v7()), REASON, None)
            .await,
        Err(AppError::NotFound)
    ));
}

/// A second suspension while one is active is a `Conflict`, and the first stays as it was.
/// Once it ended, a new one is possible.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_user_cannot_be_suspended_again(db: PgPool) {
    let (svc, clock) = service(&db);
    let moderator = staff(&db, Role::Moderator).await;
    let admin = staff(&db, Role::Admin).await;
    let ada = testing::user(&db).await;
    // At the database's precision (microseconds), so the stored end compares equal.
    let end = now(&clock) + Duration::days(3);
    let end = end
        .replace_nanosecond(end.nanosecond() / 1000 * 1000)
        .unwrap();
    svc.suspend(&moderator, ada, REASON, Some(end))
        .await
        .unwrap();

    assert!(matches!(
        svc.suspend(&admin, ada, "Another reason.", None).await,
        Err(AppError::Conflict(_))
    ));
    let (reason, ends_at): (String, Option<OffsetDateTime>) =
        sqlx::query_as("SELECT reason, ends_at FROM identity.suspensions WHERE user_id = $1")
            .bind(ada.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!((reason.as_str(), ends_at), (REASON, Some(end)));

    clock.advance(Duration::days(3).whole_seconds() + 1);
    svc.suspend(&admin, ada, "Again.", None).await.unwrap();
    assert_eq!(suspensions_of(&db, ada).await, 2);
}

/// The reason is 1–1000 characters after surrounding spaces are removed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_reason_is_one_to_a_thousand_characters(db: PgPool) {
    let (svc, _) = service(&db);
    let admin = staff(&db, Role::Admin).await;
    let ada = testing::user(&db).await;

    for reason in [String::new(), "   ".to_owned(), "é".repeat(1001)] {
        assert!(matches!(
            svc.suspend(&admin, ada, &reason, None).await,
            Err(AppError::Validation(_))
        ));
    }
    svc.suspend(&admin, ada, &format!("  {}  ", "é".repeat(1000)), None)
        .await
        .unwrap();
    let stored: String =
        sqlx::query_scalar("SELECT reason FROM identity.suspensions WHERE user_id = $1")
            .bind(ada.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(stored, "é".repeat(1000));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_end_must_be_in_the_future(db: PgPool) {
    let (svc, clock) = service(&db);
    let admin = staff(&db, Role::Admin).await;
    let ada = testing::user(&db).await;

    for end in [now(&clock), now(&clock) - Duration::hours(1)] {
        assert!(matches!(
            svc.suspend(&admin, ada, REASON, Some(end)).await,
            Err(AppError::Validation(_))
        ));
    }
    assert_eq!(suspensions_of(&db, ada).await, 0);
}

/// The target's row is locked before the role check: a promotion that holds the row when the
/// suspension starts wins, and the new Moderator is not suspended.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_concurrent_promotion_wins_over_a_suspension(db: PgPool) {
    let (svc, _) = service(&db);
    let admin = staff(&db, Role::Admin).await;
    let ada = testing::user(&db).await;

    let mut promotion = db.begin().await.unwrap();
    sqlx::query("UPDATE identity.users SET role = 'moderator' WHERE id = $1")
        .bind(ada.0)
        .execute(&mut *promotion)
        .await
        .unwrap();
    let suspending = {
        let svc = svc.clone();
        tokio::spawn(async move { svc.suspend(&admin, ada, REASON, None).await })
    };
    wait_for_lock_waiters(&db, 1).await;
    promotion.commit().await.unwrap();

    let result = suspending.await.unwrap();
    assert!(matches!(result, Err(AppError::Forbidden)), "{result:?}");
    assert_eq!(suspensions_of(&db, ada).await, 0);
}

/// FR-02.2, FR-02.10: no session is deleted, yet the next request and the next refresh answer
/// `account_suspended`; `UserSuspended` closes the sockets (realtime); the record keeps who
/// suspended, with the name (ADR 0020).
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_next_request_answers_account_suspended(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    let ada = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let tokens = svc
        .login(LoginInput {
            email: "ada@solaris.test".to_owned(),
            password: PASSWORD.to_owned(),
            user_agent: None,
            ip: ip(1),
        })
        .await
        .unwrap();
    svc.resolve(&tokens.access_token).await.unwrap();
    let moderator = staff(&db, Role::Moderator).await;
    let moderator_name = svc.usernames(&[moderator.id]).await.unwrap()[&moderator.id].clone();
    let mut events = subscribe(&svc);

    svc.suspend(
        &moderator,
        ada,
        REASON,
        Some(OffsetDateTime::now_utc() + Duration::days(7)),
    )
    .await
    .unwrap();

    assert!(matches!(
        svc.resolve(&tokens.access_token).await,
        Err(AppError::AccountSuspended)
    ));
    assert!(matches!(
        svc.refresh(&tokens.refresh_token, ip(1)).await,
        Err(AppError::AccountSuspended)
    ));
    assert_eq!(
        events.try_recv(),
        Ok(DomainEvent::UserSuspended { user: ada })
    );
    assert!(matches!(events.try_recv(), Err(TryRecvError::Empty)));
    let (by, by_name, revoked): (Option<Uuid>, Option<String>, i64) = sqlx::query_as(
        "SELECT s.suspended_by, s.suspended_by_name,
                (SELECT count(*) FROM identity.sessions WHERE user_id = $1 AND revoked_at IS NOT NULL)
           FROM identity.suspensions s WHERE s.user_id = $1",
    )
    .bind(ada.0)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(by, Some(moderator.id.0));
    assert_eq!(by_name, Some(moderator_name));
    assert_eq!(revoked, 0, "no session is deleted or revoked");
}

/// FR-04.4: a suspension ends by itself at its end date; access comes back.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspension_ends_by_itself(db: PgPool) {
    let (svc, clock) = service(&db);
    let moderator = staff(&db, Role::Moderator).await;
    let ada = testing::user(&db).await;
    svc.suspend(
        &moderator,
        ada,
        REASON,
        Some(now(&clock) + Duration::days(1)),
    )
    .await
    .unwrap();
    assert!(svc.policy().is_suspended(ada).await.unwrap());

    clock.advance(Duration::days(1).whole_seconds());

    assert!(!svc.policy().is_suspended(ada).await.unwrap());
}
