//! `IdentityService::staff_user_cards`: what the moderation tools show about authors (BG-STAFF-04,
//! BG-STAFF-07; SEC-MOD-09). Staff only; role, join date and suspension counts.

use std::sync::Arc;

use identity::{
    IdentityService, UserRole,
    testing::{self, FixedClock, test_service},
};
use kernel::{Actor, AppError, Role, SessionId, UserId};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

fn actor(id: UserId, role: Role) -> Actor {
    Actor {
        id,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

fn service(db: &PgPool) -> (IdentityService, OffsetDateTime) {
    let clock = FixedClock::default();
    let now = identity::config::Clock::now(&clock);
    let svc = test_service(db.clone()).0.with_clock(Arc::new(clock));
    (svc, now)
}

async fn moderator(db: &PgPool) -> Actor {
    let id = testing::user(db).await;
    testing::set_role(db, id, Role::Moderator).await;
    actor(id, Role::Moderator)
}

/// A suspension of `user` from `starts_at` to `ends_at`, lifted at `lifted_at`.
async fn suspension(
    db: &PgPool,
    user: UserId,
    starts_at: OffsetDateTime,
    ends_at: Option<OffsetDateTime>,
    lifted_at: Option<OffsetDateTime>,
) {
    sqlx::query(
        "INSERT INTO identity.suspensions (id, user_id, reason, starts_at, ends_at, lifted_at)
         VALUES ($1, $2, 'test', $3, $4, $5)",
    )
    .bind(Uuid::now_v7())
    .bind(user.0)
    .bind(starts_at)
    .bind(ends_at)
    .bind(lifted_at)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn staff_user_cards_need_moderator(db: PgPool) {
    let (svc, _) = service(&db);
    let user = testing::user(&db).await;
    let other = testing::user(&db).await;
    assert!(matches!(
        svc.staff_user_cards(&actor(user, Role::User), &[other])
            .await,
        Err(AppError::Forbidden)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn counts_lifted_and_ended_suspensions(db: PgPool) {
    let (svc, now) = service(&db);
    let staff = moderator(&db).await;
    let author = testing::user(&db).await;
    testing::set_role(&db, author, Role::Moderator).await;
    // Ended, lifted, and one still running.
    suspension(
        &db,
        author,
        now - Duration::days(40),
        Some(now - Duration::days(33)),
        None,
    )
    .await;
    suspension(
        &db,
        author,
        now - Duration::days(20),
        Some(now - Duration::days(5)),
        Some(now - Duration::days(18)),
    )
    .await;

    let cards = svc.staff_user_cards(&staff, &[author]).await.unwrap();
    let card = &cards[&author];
    assert_eq!(card.suspensions, 2);
    assert!(!card.suspended_now);
    assert_eq!(card.role, UserRole::Moderator);
    let (username, joined_at): (String, OffsetDateTime) =
        sqlx::query_as("SELECT username::text, created_at FROM identity.users WHERE id = $1")
            .bind(author.0)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(card.username, username);
    assert_eq!(card.joined_at, joined_at);

    // A user without suspensions: zero.
    let clean = testing::user(&db).await;
    let cards = svc.staff_user_cards(&staff, &[clean]).await.unwrap();
    assert_eq!(cards[&clean].suspensions, 0);
    assert_eq!(cards[&clean].role, UserRole::User);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_now_flag(db: PgPool) {
    let (svc, now) = service(&db);
    let staff = moderator(&db).await;
    let running = testing::user(&db).await;
    let indefinite = testing::user(&db).await;
    let future = testing::user(&db).await;
    let ended = testing::user(&db).await;
    suspension(
        &db,
        running,
        now - Duration::days(1),
        Some(now + Duration::days(1)),
        None,
    )
    .await;
    suspension(&db, indefinite, now - Duration::days(1), None, None).await;
    // Starts later: not suspended yet.
    suspension(&db, future, now + Duration::hours(1), None, None).await;
    suspension(
        &db,
        ended,
        now - Duration::days(2),
        Some(now - Duration::seconds(1)),
        None,
    )
    .await;

    let cards = svc
        .staff_user_cards(&staff, &[running, indefinite, future, ended])
        .await
        .unwrap();
    let now_flags: Vec<bool> = [running, indefinite, future, ended]
        .iter()
        .map(|user| cards[user].suspended_now)
        .collect();
    assert_eq!(now_flags, [true, true, false, false]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unverified_left_out(db: PgPool) {
    let (svc, _) = service(&db);
    let staff = moderator(&db).await;
    let verified = testing::user(&db).await;
    let pending = UserId(Uuid::now_v7());
    sqlx::query(
        "INSERT INTO identity.users (id, email, username) VALUES ($1, 'p@solaris.test', 'pending_user')",
    )
    .bind(pending.0)
    .execute(&db)
    .await
    .unwrap();

    let cards = svc
        .staff_user_cards(&staff, &[pending, verified, UserId(Uuid::now_v7())])
        .await
        .unwrap();
    assert_eq!(cards.keys().collect::<Vec<_>>(), [&verified]);
    assert!(svc.staff_user_cards(&staff, &[]).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn repeated_ids_count_once(db: PgPool) {
    let (svc, _) = service(&db);
    let staff = moderator(&db).await;
    let author = testing::user(&db).await;

    // 101 ids, but only one distinct: allowed.
    let ids = vec![author; 101];
    let cards = svc.staff_user_cards(&staff, &ids).await.unwrap();
    assert_eq!(cards.len(), 1);
    assert!(cards.contains_key(&author));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn more_than_100_ids_is_internal(db: PgPool) {
    let (svc, _) = service(&db);
    let staff = moderator(&db).await;
    let author = testing::user(&db).await;

    let mut ids: Vec<UserId> = (0..99).map(|_| UserId(Uuid::now_v7())).collect();
    ids.push(author);
    assert_eq!(svc.staff_user_cards(&staff, &ids).await.unwrap().len(), 1);

    ids.push(UserId(Uuid::now_v7()));
    assert!(matches!(
        svc.staff_user_cards(&staff, &ids).await,
        Err(AppError::Internal(_))
    ));
}
