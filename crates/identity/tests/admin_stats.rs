//! The platform statistics (FR-04.7, UC-04.4; ADR 0026): identity counts the users, and each
//! area counts its own records through `identity::StatsSource`.

use std::sync::Arc;

use async_trait::async_trait;
use identity::{
    AdminService, PlatformCount, PlatformStatistics, StatsSource, VerificationService, testing,
};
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

/// A source answering fixed counts.
struct Fixed(Vec<(PlatformCount, u64)>);

#[async_trait]
impl StatsSource for Fixed {
    async fn counts(&self) -> Result<Vec<(PlatformCount, u64)>, AppError> {
        Ok(self.0.clone())
    }
}

/// A source whose database is down.
struct Broken;

#[async_trait]
impl StatsSource for Broken {
    async fn counts(&self) -> Result<Vec<(PlatformCount, u64)>, AppError> {
        Err(AppError::internal("connection refused"))
    }
}

fn admin_service(db: &PgPool) -> AdminService {
    let (identity, _) = testing::test_service(db.clone());
    AdminService::new(identity, VerificationService::new(db.clone()))
}

/// The six other counts, split over three sources as the areas own them.
fn wired(db: &PgPool) -> AdminService {
    admin_service(db)
        .with_stats_source(Arc::new(Fixed(vec![
            (PlatformCount::LoggedFilms, 7),
            (PlatformCount::Reviews, 3),
        ])))
        .with_stats_source(Arc::new(Fixed(vec![(PlatformCount::Rooms, 2)])))
        .with_stats_source(Arc::new(Fixed(vec![
            (PlatformCount::MovieNights, 5),
            (PlatformCount::FilmEvents, 0),
            (PlatformCount::Reports, 11),
        ])))
}

async fn admin(db: &PgPool) -> Actor {
    let id = testing::user(db).await;
    testing::set_role(db, id, Role::Admin).await;
    actor(id, Role::Admin)
}

/// Users are verified accounts of any role, suspended ones included; a pending registration
/// is not a user yet.
#[sqlx::test(migrations = "../../db/migrations")]
async fn statistics_add_up_every_source(db: PgPool) {
    let svc = wired(&db);
    let admin = admin(&db).await;
    let suspended = testing::user(&db).await;
    testing::suspend(&db, suspended).await;
    let pending = testing::user(&db).await;
    sqlx::query("UPDATE identity.users SET email_verified_at = NULL WHERE id = $1")
        .bind(pending.0)
        .execute(&db)
        .await
        .unwrap();

    assert_eq!(
        svc.statistics(&admin).await.unwrap(),
        PlatformStatistics {
            users: 2,
            logged_films: 7,
            reviews: 3,
            rooms: 2,
            movie_nights: 5,
            film_events: 0,
            reports: 11,
        }
    );
}

/// UC-04.4 E1: no partial numbers. A count nobody gives, or two areas give, is a wiring error;
/// a failing source fails the page.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_missing_doubled_or_failing_count_is_an_error(db: PgPool) {
    let admin = admin(&db).await;
    let missing =
        admin_service(&db).with_stats_source(Arc::new(Fixed(vec![(PlatformCount::Rooms, 2)])));
    assert!(matches!(
        missing.statistics(&admin).await,
        Err(AppError::Internal(_))
    ));
    let doubled = wired(&db).with_stats_source(Arc::new(Fixed(vec![(PlatformCount::Rooms, 1)])));
    assert!(matches!(
        doubled.statistics(&admin).await,
        Err(AppError::Internal(_))
    ));
    let failing = wired(&db).with_stats_source(Arc::new(Broken));
    assert!(matches!(
        failing.statistics(&admin).await,
        Err(AppError::Internal(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_admins_see_statistics(db: PgPool) {
    let svc = wired(&db);
    for role in [Role::User, Role::Moderator] {
        let id = testing::user(&db).await;
        testing::set_role(&db, id, role).await;
        assert!(matches!(
            svc.statistics(&actor(id, role)).await,
            Err(AppError::Forbidden)
        ));
    }
}
