//! The admin panel's user list and user page (FR-04.2, UC-04.1 steps 1–2, W-ADMIN-02/03):
//! search by part of a username or e-mail, filters, paging, and who suspended a user.

use std::sync::Arc;

use identity::{
    AccountType, AdminService, ApplicationForm, RegisteredSort, UserQuery, UserRole, UserStatus,
    VerificationService,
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

fn services(db: &PgPool) -> (identity::IdentityService, VerificationService, AdminService) {
    let (identity, _) = test_service(db.clone());
    let verification = VerificationService::new(db.clone());
    let admin = AdminService::new(identity.clone(), verification.clone());
    (identity, verification, admin)
}

async fn staff(db: &PgPool, role: Role) -> Actor {
    let id = testing::user(db).await;
    testing::set_role(db, id, role).await;
    actor(id, role)
}

/// A verified account registered `days_ago` days ago.
async fn account(db: &PgPool, username: &str, email: &str, days_ago: i64) -> UserId {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO identity.users (id, email, username, email_verified_at, created_at)
         VALUES ($1, $2, $3, now(), now() - make_interval(days => $4::int))",
    )
    .bind(id)
    .bind(email)
    .bind(username)
    .bind(days_ago as i32)
    .execute(db)
    .await
    .unwrap();
    UserId(id)
}

fn search(q: &str) -> UserQuery {
    UserQuery {
        q: Some(q.to_owned()),
        ..UserQuery::default()
    }
}

/// The usernames of a page, in order.
async fn names(svc: &AdminService, admin: &Actor, query: UserQuery) -> Vec<String> {
    svc.users(admin, query)
        .await
        .unwrap()
        .users
        .into_iter()
        .map(|user| user.username)
        .collect()
}

/// FR-04.2 acceptance: part of a username or of an e-mail, any case.
#[sqlx::test(migrations = "../../db/migrations")]
async fn search_by_part_of_a_username_or_email(db: PgPool) {
    let (_, _, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    account(&db, "joanna", "jo@example.org", 3).await;
    account(&db, "annie", "annie@mail.test", 2).await;
    account(&db, "bob", "bob@example.org", 1).await;

    assert_eq!(
        names(&svc, &admin, search("ann")).await,
        ["annie", "joanna"]
    );
    assert_eq!(
        names(&svc, &admin, search(" ANN ")).await,
        ["annie", "joanna"]
    );
    assert_eq!(
        names(&svc, &admin, search("@EXAMPLE.org")).await,
        ["bob", "joanna"]
    );
    assert_eq!(names(&svc, &admin, search("mail.test")).await, ["annie"]);
    let none = svc.users(&admin, search("kemal@")).await.unwrap();
    assert!(none.users.is_empty());
    assert_eq!(none.total, 0);
}

/// `%`, `_` and `\` are matched as themselves, never as patterns.
#[sqlx::test(migrations = "../../db/migrations")]
async fn wildcards_are_literal(db: PgPool) {
    let (_, _, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    account(&db, "ab_cd", "one@solaris.test", 2).await;
    account(&db, "abxcd", "two@solaris.test", 1).await;

    assert_eq!(names(&svc, &admin, search("b_c")).await, ["ab_cd"]);
    for pattern in ["%", "a%d", "\\", "_____"] {
        assert!(
            names(&svc, &admin, search(pattern)).await.is_empty(),
            "{pattern} matches nothing"
        );
    }
}

/// W-ADMIN-02: role, verified and status filters; newest or oldest first.
#[sqlx::test(migrations = "../../db/migrations")]
async fn filters_and_sort(db: PgPool) {
    let (_, verification, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    sqlx::query("UPDATE identity.users SET username = 'zz_admin' WHERE id = $1")
        .bind(admin.id.0)
        .execute(&db)
        .await
        .unwrap();
    let old = account(&db, "old_mod", "old@solaris.test", 30).await;
    testing::set_role(&db, old, Role::Moderator).await;
    let mid = account(&db, "mid_user", "mid@solaris.test", 20).await;
    let new = account(&db, "new_user", "new@solaris.test", 10).await;
    testing::suspend(&db, new).await;
    // `mid_user` gets the blue tick.
    let application = verification
        .apply(
            &actor(mid, Role::User),
            ApplicationForm {
                account_type: AccountType::Critic,
                description: "I write about films for a weekly paper.".to_owned(),
                link: "https://example.org/reviews".to_owned(),
            },
        )
        .await
        .unwrap();
    verification.approve(&admin, application.id).await.unwrap();

    let query = |f: fn(&mut UserQuery)| {
        let mut query = UserQuery::default();
        f(&mut query);
        query
    };
    assert_eq!(
        names(&svc, &admin, query(|q| q.sort = RegisteredSort::Oldest)).await,
        ["old_mod", "mid_user", "new_user", "zz_admin"]
    );
    assert_eq!(
        names(&svc, &admin, UserQuery::default()).await,
        ["zz_admin", "new_user", "mid_user", "old_mod"]
    );
    assert_eq!(
        names(&svc, &admin, query(|q| q.role = Some(UserRole::Moderator))).await,
        ["old_mod"]
    );
    assert_eq!(
        names(
            &svc,
            &admin,
            query(|q| q.status = Some(UserStatus::Suspended))
        )
        .await,
        ["new_user"]
    );
    assert_eq!(
        names(&svc, &admin, query(|q| q.status = Some(UserStatus::Active))).await,
        ["zz_admin", "mid_user", "old_mod"]
    );
    assert_eq!(
        names(&svc, &admin, query(|q| q.verified = Some(true))).await,
        ["mid_user"]
    );
    assert_eq!(
        names(&svc, &admin, query(|q| q.verified = Some(false))).await,
        ["zz_admin", "new_user", "old_mod"]
    );

    let page = svc.users(&admin, UserQuery::default()).await.unwrap();
    let by_name = |name: &str| page.users.iter().find(|u| u.username == name).unwrap();
    assert!(by_name("mid_user").verified);
    assert!(!by_name("old_mod").verified);
    assert_eq!(by_name("old_mod").role, UserRole::Moderator);
    assert_eq!(by_name("old_mod").email, "old@solaris.test");
    let suspended = by_name("new_user").suspension.as_ref().unwrap();
    assert_eq!(suspended.ends_at, None);
    assert!(by_name("mid_user").suspension.is_none());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn pages_and_total(db: PgPool) {
    let (_, _, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    for (n, name) in ["u_one", "u_two", "u_three", "u_four", "u_five"]
        .into_iter()
        .enumerate()
    {
        account(&db, name, &format!("{name}@solaris.test"), 10 - n as i64).await;
    }
    let page = |page: u32| UserQuery {
        q: Some("u_".to_owned()),
        page,
        per_page: 2,
        ..UserQuery::default()
    };
    let first = svc.users(&admin, page(1)).await.unwrap();
    assert_eq!(first.total, 5);
    assert_eq!((first.page, first.per_page), (1, 2));
    assert_eq!(
        first
            .users
            .iter()
            .map(|u| u.username.as_str())
            .collect::<Vec<_>>(),
        ["u_five", "u_four"]
    );
    assert_eq!(names(&svc, &admin, page(2)).await, ["u_three", "u_two"]);
    assert_eq!(names(&svc, &admin, page(3)).await, ["u_one"]);
    let past = svc.users(&admin, page(4)).await.unwrap();
    assert!(past.users.is_empty());
    assert_eq!(past.total, 5);
}

/// Page 1–10 000, 1–100 per page (25 by default), a search of at most 254 characters; a blank
/// search lists everyone.
#[sqlx::test(migrations = "../../db/migrations")]
async fn bounds_are_validation(db: PgPool) {
    let (_, _, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    assert_eq!(UserQuery::default().per_page, 25);
    assert_eq!(UserQuery::default().page, 1);
    for query in [
        UserQuery {
            page: 0,
            ..UserQuery::default()
        },
        UserQuery {
            page: 10_001,
            ..UserQuery::default()
        },
        UserQuery {
            per_page: 0,
            ..UserQuery::default()
        },
        UserQuery {
            per_page: 101,
            ..UserQuery::default()
        },
        search(&"a".repeat(255)),
    ] {
        assert!(matches!(
            svc.users(&admin, query).await,
            Err(AppError::Validation(_))
        ));
    }
    svc.users(&admin, search(&"a".repeat(254))).await.unwrap();
    svc.users(
        &admin,
        UserQuery {
            page: 10_000,
            per_page: 100,
            ..UserQuery::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(svc.users(&admin, search("   ")).await.unwrap().total, 1);
}

/// Pending registrations are not accounts yet (the policy's rule): not listed, not found.
#[sqlx::test(migrations = "../../db/migrations")]
async fn unverified_accounts_are_not_listed(db: PgPool) {
    let (_, _, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let pending = account(&db, "pending", "pending@solaris.test", 1).await;
    sqlx::query("UPDATE identity.users SET email_verified_at = NULL WHERE id = $1")
        .bind(pending.0)
        .execute(&db)
        .await
        .unwrap();
    assert!(names(&svc, &admin, search("pending")).await.is_empty());
    assert!(matches!(
        svc.user(&admin, pending).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        svc.user(&admin, UserId(Uuid::now_v7())).await,
        Err(AppError::NotFound)
    ));
}

/// The `verified` filter and the shown tick follow `VerificationService` (V1): approved and
/// not revoked.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_verified_filter_agrees_with_verification(db: PgPool) {
    let (_, verification, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let critic = account(&db, "critic", "critic@solaris.test", 1).await;
    let application = verification
        .apply(
            &actor(critic, Role::User),
            ApplicationForm {
                account_type: AccountType::Critic,
                description: "I write about films for a weekly paper.".to_owned(),
                link: "https://example.org/reviews".to_owned(),
            },
        )
        .await
        .unwrap();
    let verified = || UserQuery {
        verified: Some(true),
        ..UserQuery::default()
    };
    assert!(names(&svc, &admin, verified()).await.is_empty());
    verification.approve(&admin, application.id).await.unwrap();
    assert_eq!(names(&svc, &admin, verified()).await, ["critic"]);
    assert!(svc.user(&admin, critic).await.unwrap().user.verified);
    verification
        .revoke(
            &admin,
            critic,
            "The club website no longer links to this account.",
        )
        .await
        .unwrap();
    assert!(names(&svc, &admin, verified()).await.is_empty());
    assert!(!svc.user(&admin, critic).await.unwrap().user.verified);
}

/// W-ADMIN-03: the user page shows the active suspension, its reason, end and who gave it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn detail_shows_the_active_suspension_and_who(db: PgPool) {
    let (_, _, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let admin_name: String =
        sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
            .bind(admin.id.0)
            .fetch_one(&db)
            .await
            .unwrap();
    let ada = account(&db, "ada", "ada@solaris.test", 5).await;
    let ends = OffsetDateTime::now_utc() + Duration::days(7);
    svc.suspend(&admin, ada, "Spam in six rooms.", Some(ends))
        .await
        .unwrap();

    let detail = svc.user(&admin, ada).await.unwrap();
    assert_eq!(detail.user.username, "ada");
    assert_eq!(detail.user.role, UserRole::User);
    let summary = detail.user.suspension.as_ref().unwrap();
    assert_eq!(
        summary.ends_at.map(|t| t.unix_timestamp()),
        Some(ends.unix_timestamp())
    );
    let suspension = detail.suspension.unwrap();
    assert_eq!(suspension.reason, "Spam in six rooms.");
    assert_eq!(
        suspension.origin,
        Some(identity::SuspensionOrigin::AdminPanel)
    );
    let by = suspension.by.unwrap();
    assert_eq!(by.id, Some(admin.id.0));
    assert_eq!(by.name, admin_name);
    assert_eq!(by.role, Some(UserRole::Admin));
    assert!(!by.deleted);

    let active = svc.user(&admin, admin.id).await.unwrap();
    assert!(active.user.suspension.is_none());
    assert!(active.suspension.is_none());
}

/// ADR 0020: a decider whose account is gone reads "<name> (deleted)".
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_decider_reads_deleted(db: PgPool) {
    let (identity, _, svc) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let moderator = account(&db, "deniz", "deniz@solaris.test", 9).await;
    testing::set_role(&db, moderator, Role::Moderator).await;
    let ada = account(&db, "ada", "ada@solaris.test", 5).await;
    identity
        .suspend(
            &actor(moderator, Role::Moderator),
            ada,
            "Harassment.",
            Some(OffsetDateTime::now_utc() + Duration::days(7)),
        )
        .await
        .unwrap();
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(moderator.0)
        .execute(&db)
        .await
        .unwrap();

    let by = svc
        .user(&admin, ada)
        .await
        .unwrap()
        .suspension
        .unwrap()
        .by
        .unwrap();
    assert_eq!(by.id, None);
    assert_eq!(by.name, "deniz (deleted)");
    assert_eq!(by.role, Some(UserRole::Moderator));
    assert!(by.deleted);
}

/// A suspension past its end is not shown as active, nor matched by the status filter.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_ended_suspension_is_not_active(db: PgPool) {
    let clock = FixedClock::default();
    let identity = test_service(db.clone())
        .0
        .with_clock(Arc::new(clock.clone()));
    let svc = AdminService::new(identity, VerificationService::new(db.clone()));
    let admin = staff(&db, Role::Admin).await;
    let ada = account(&db, "ada", "ada@solaris.test", 5).await;
    let now = identity::config::Clock::now(&clock);
    svc.suspend(&admin, ada, "Spam.", Some(now + Duration::hours(1)))
        .await
        .unwrap();
    let suspended = || UserQuery {
        status: Some(UserStatus::Suspended),
        ..UserQuery::default()
    };
    assert_eq!(names(&svc, &admin, suspended()).await, ["ada"]);

    clock.advance(Duration::hours(1).whole_seconds());

    assert!(names(&svc, &admin, suspended()).await.is_empty());
    let detail = svc.user(&admin, ada).await.unwrap();
    assert!(detail.user.suspension.is_none());
    assert!(detail.suspension.is_none());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_admins_list_users(db: PgPool) {
    let (_, _, svc) = services(&db);
    let target = testing::user(&db).await;
    for role in [Role::User, Role::Moderator] {
        let caller = staff(&db, role).await;
        assert!(matches!(
            svc.users(&caller, UserQuery::default()).await,
            Err(AppError::Forbidden)
        ));
        assert!(matches!(
            svc.user(&caller, target).await,
            Err(AppError::Forbidden)
        ));
    }
}
