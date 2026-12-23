//! Blocking (FR-02.5, FR-02.6, FR-02.7, UC-02.3): a block hides each user from the other in both
//! directions, answers `NotFound` (never `Forbidden`), and the blocked user is never told.

use std::time::Duration;

use identity::{
    BLOCKED_PAGE_SIZE, IdentityService, PrivacyLevel, Scope,
    testing::{self, subscribe, test_service},
};
use kernel::{Actor, AppError, DomainEvent, Role, SessionId, UserId};
use sqlx::PgPool;
use tokio::sync::broadcast::{Receiver, error::TryRecvError};
use uuid::Uuid;

fn actor(id: UserId) -> Actor {
    Actor {
        id,
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    }
}

async fn service(db: &PgPool) -> IdentityService {
    test_service(db.clone()).0
}

/// Every event published so far, without waiting.
fn drain(events: &mut Receiver<DomainEvent>) -> Vec<DomainEvent> {
    let mut seen = Vec::new();
    loop {
        match events.try_recv() {
            Ok(event) => seen.push(event),
            Err(TryRecvError::Empty | TryRecvError::Closed) => return seen,
            Err(TryRecvError::Lagged(_)) => continue,
        }
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn blocking_hides_both_ways(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    let cem = testing::user(&db).await;

    svc.block(&actor(ada), baran).await.unwrap();

    let policy = svc.policy();
    assert!(policy.is_blocked(ada, baran).await.unwrap());
    assert!(policy.is_blocked(baran, ada).await.unwrap());
    assert!(!policy.is_blocked(ada, cem).await.unwrap());
    for (a, b) in [(ada, baran), (baran, ada)] {
        assert!(matches!(
            policy.ensure_not_blocked(a, b).await,
            Err(AppError::NotFound)
        ));
    }
    policy.ensure_not_blocked(ada, cem).await.unwrap();
    assert_eq!(
        policy.blocked_with(ada).await.unwrap(),
        [baran].into_iter().collect()
    );
    assert_eq!(
        policy.blocked_with(baran).await.unwrap(),
        [ada].into_iter().collect()
    );
    assert!(policy.blocked_with(cem).await.unwrap().is_empty());
}

/// `blocks_of` is one direction: only the users `user` blocked, never who blocked them, so an
/// answer built on it cannot tell anyone that they were blocked (SR-16, SEC-WEB-05).
#[sqlx::test(migrations = "../../db/migrations")]
async fn blocks_of_names_only_the_users_one_blocked(db: PgPool) {
    let svc = service(&db).await;
    let (ada, baran, cem) = (
        testing::user(&db).await,
        testing::user(&db).await,
        testing::user(&db).await,
    );
    svc.block(&actor(ada), baran).await.unwrap();
    svc.block(&actor(cem), ada).await.unwrap();

    let policy = svc.policy();
    assert_eq!(
        policy.blocks_of(ada).await.unwrap(),
        [baran].into_iter().collect()
    );
    assert!(policy.blocks_of(baran).await.unwrap().is_empty());
    assert_eq!(
        policy.blocks_of(cem).await.unwrap(),
        [ada].into_iter().collect()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn blocking_yourself_is_invalid(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;

    assert!(matches!(
        svc.block(&actor(ada), ada).await,
        Err(AppError::Validation(_))
    ));
}

/// Only a user who does not exist (or never verified their e-mail) is `NotFound`; nothing is
/// stored.
#[sqlx::test(migrations = "../../db/migrations")]
async fn blocking_an_unknown_or_unverified_user_is_not_found(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let pending = UserId(Uuid::now_v7());
    sqlx::query(
        "INSERT INTO identity.users (id, email, username) VALUES ($1, 'p@solaris.test', 'pending')",
    )
    .bind(pending.0)
    .execute(&db)
    .await
    .unwrap();

    for target in [UserId(Uuid::now_v7()), pending] {
        assert!(matches!(
            svc.block(&actor(ada), target).await,
            Err(AppError::NotFound)
        ));
    }
    let mine: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.blocks WHERE blocker = $1")
        .bind(ada.0)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(mine, 0);
}

/// FR-02.5, FR-02.6: blocking never reveals a block. Any existing account other than myself
/// can be blocked, whatever it is to me (it blocked me, its profile is private, it is
/// suspended): the same `Ok` as for anyone, my own direction stored, the event published.
#[sqlx::test(migrations = "../../db/migrations")]
async fn blocking_a_user_who_blocked_me_private_or_suspended_is_ok(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let blocker = testing::user(&db).await;
    svc.block(&actor(blocker), ada).await.unwrap();
    let private = testing::user(&db).await;
    testing::set_privacy(&db, private, Scope::Profile, PrivacyLevel::Private).await;
    let suspended = testing::user(&db).await;
    testing::suspend(&db, suspended).await;
    let mut events = subscribe(&svc);

    for target in [blocker, private, suspended] {
        svc.block(&actor(ada), target).await.unwrap();
    }

    let mut mine: Vec<Uuid> =
        sqlx::query_scalar("SELECT blocked FROM identity.blocks WHERE blocker = $1")
            .bind(ada.0)
            .fetch_all(&db)
            .await
            .unwrap();
    mine.sort();
    let mut expected = vec![blocker.0, private.0, suspended.0];
    expected.sort();
    assert_eq!(mine, expected);
    assert_eq!(drain(&mut events).len(), 3);
}

/// Blocking back: both directions exist independently; each unblock removes only its own, and
/// the two stay hidden from each other until both are gone.
#[sqlx::test(migrations = "../../db/migrations")]
async fn blocking_back_keeps_two_independent_blocks(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    svc.block(&actor(baran), ada).await.unwrap();

    svc.block(&actor(ada), baran).await.unwrap();

    let directions = |db: PgPool| async move {
        let mut rows: Vec<(Uuid, Uuid)> =
            sqlx::query_as("SELECT blocker, blocked FROM identity.blocks")
                .fetch_all(&db)
                .await
                .unwrap();
        rows.sort();
        rows
    };
    let mut both = vec![(ada.0, baran.0), (baran.0, ada.0)];
    both.sort();
    assert_eq!(directions(db.clone()).await, both);

    svc.unblock(&actor(ada), baran).await.unwrap();
    assert_eq!(directions(db.clone()).await, vec![(baran.0, ada.0)]);
    assert!(svc.policy().is_blocked(ada, baran).await.unwrap());

    svc.block(&actor(ada), baran).await.unwrap();
    svc.unblock(&actor(baran), ada).await.unwrap();
    assert_eq!(directions(db.clone()).await, vec![(ada.0, baran.0)]);
    assert!(svc.policy().is_blocked(ada, baran).await.unwrap());

    svc.unblock(&actor(ada), baran).await.unwrap();
    assert!(directions(db).await.is_empty());
    assert!(!svc.policy().is_blocked(ada, baran).await.unwrap());
}

/// UC-02.3 A2: an existing block is kept and confirmed; the event goes out once.
#[sqlx::test(migrations = "../../db/migrations")]
async fn blocking_twice_keeps_one_block_and_one_event(db: PgPool) {
    let svc = service(&db).await;
    let mut events = subscribe(&svc);
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;

    svc.block(&actor(ada), baran).await.unwrap();
    svc.block(&actor(ada), baran).await.unwrap();

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.blocks")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 1);
    assert_eq!(
        drain(&mut events),
        vec![DomainEvent::UserBlocked {
            blocker: ada,
            blocked: baran
        }]
    );
}

/// Spec §25: `PUT` is idempotent. Blocking again a user I already blocked answers `204`, also
/// once they are suspended or have blocked me back (the block is my own data); no second event.
#[sqlx::test(migrations = "../../db/migrations")]
async fn blocking_again_is_ok_after_the_target_was_suspended_or_blocked_back(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    let cem = testing::user(&db).await;
    svc.block(&actor(ada), baran).await.unwrap();
    svc.block(&actor(ada), cem).await.unwrap();
    let mut events = subscribe(&svc);
    testing::suspend(&db, baran).await;
    testing::block(&db, cem, ada).await;

    svc.block(&actor(ada), baran).await.unwrap();
    svc.block(&actor(ada), cem).await.unwrap();

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.blocks WHERE blocker = $1")
        .bind(ada.0)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 2);
    assert_eq!(drain(&mut events), vec![]);
}

/// Both blocked each other: one unblock leaves the other direction, so they stay hidden.
#[sqlx::test(migrations = "../../db/migrations")]
async fn unblocking_removes_only_my_direction(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    svc.block(&actor(ada), baran).await.unwrap();
    testing::block(&db, baran, ada).await;

    svc.unblock(&actor(ada), baran).await.unwrap();

    assert!(svc.policy().is_blocked(ada, baran).await.unwrap());
    assert!(
        svc.blocked_users(&actor(ada), 1)
            .await
            .unwrap()
            .items
            .is_empty()
    );
    assert_eq!(
        svc.blocked_users(&actor(baran), 1).await.unwrap().items[0].id,
        ada
    );
}

/// FR-02.7: after unblocking, the normal rules apply again. Unblocking someone never blocked,
/// or an unknown id, is fine.
#[sqlx::test(migrations = "../../db/migrations")]
async fn unblocking_restores_visibility(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    svc.block(&actor(ada), baran).await.unwrap();
    let policy = svc.policy();
    assert!(matches!(
        policy
            .ensure_can_view(Some(&actor(baran)), ada, identity::Scope::Profile)
            .await,
        Err(AppError::NotFound)
    ));

    svc.unblock(&actor(ada), baran).await.unwrap();
    svc.unblock(&actor(ada), baran).await.unwrap();
    svc.unblock(&actor(ada), UserId(Uuid::now_v7()))
        .await
        .unwrap();

    assert!(!policy.is_blocked(ada, baran).await.unwrap());
    policy
        .ensure_can_view(Some(&actor(baran)), ada, identity::Scope::Profile)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_blocked_list_is_paged_newest_first(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let mut blocked = Vec::new();
    for _ in 0..=BLOCKED_PAGE_SIZE {
        let other = testing::user(&db).await;
        testing::block(&db, ada, other).await;
        blocked.push(other);
        // Distinct `created_at` values (microsecond resolution).
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    let names = svc.usernames(&blocked).await.unwrap();

    let first = svc.blocked_users(&actor(ada), 1).await.unwrap();
    assert_eq!(first.items.len(), BLOCKED_PAGE_SIZE);
    assert!(first.has_more);
    assert_eq!(first.items[0].id, *blocked.last().unwrap());
    assert_eq!(
        first.items[0].username,
        names[blocked.last().unwrap()].clone()
    );
    let second = svc.blocked_users(&actor(ada), 2).await.unwrap();
    assert_eq!(second.page, 2);
    assert_eq!(
        second.items.iter().map(|b| b.id).collect::<Vec<_>>(),
        vec![blocked[0]]
    );
    assert!(!second.has_more);
    for page in [0, 1001] {
        assert!(matches!(
            svc.blocked_users(&actor(ada), page).await,
            Err(AppError::Validation(_))
        ));
    }
}

/// A suspended user I blocked stays in my list, so I can unblock them later.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_user_stays_in_my_blocked_list(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    svc.block(&actor(ada), baran).await.unwrap();
    testing::suspend(&db, baran).await;

    let list = svc.blocked_users(&actor(ada), 1).await.unwrap();
    assert_eq!(
        list.items.iter().map(|b| b.id).collect::<Vec<_>>(),
        vec![baran]
    );
}

/// The block route is limited per user (30 an hour); unblocking is not.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_block_route_is_rate_limited(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    for _ in 0..30 {
        svc.block(&actor(ada), baran).await.unwrap();
    }
    assert!(matches!(
        svc.block(&actor(ada), baran).await,
        Err(AppError::RateLimited { .. })
    ));
    svc.unblock(&actor(ada), baran).await.unwrap();
    // Another user has their own budget.
    svc.block(&actor(baran), ada).await.unwrap();
}

/// Deleting either account removes the block (both keys cascade).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_account_takes_its_blocks_along(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    let cem = testing::user(&db).await;
    testing::block(&db, ada, baran).await;
    testing::block(&db, cem, ada).await;

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(ada.0)
        .execute(&db)
        .await
        .unwrap();

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.blocks")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    assert!(svc.policy().blocked_with(baran).await.unwrap().is_empty());
}
