//! A user's history on their page in the admin panel (FR-04.5, W-ADMIN-03): every role change
//! and suspension, with who decided and when, newest first.

use std::sync::Arc;

use identity::{
    AccountType, AdminService, ApplicationForm, Confirmation, HistoryKind, Operator,
    SuspensionOrigin, UserRole, UserVerification, VerificationService,
    testing::{self, FixedClock, test_service},
};
use kernel::{Actor, AppError, Role, SessionId, UserId};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const LIFT_REASON: &str = "Appeal accepted";

fn actor(id: UserId, role: Role) -> Actor {
    Actor {
        id,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

/// The identity and admin services on a fixed clock, whole seconds so times compare exactly.
fn services(db: &PgPool) -> (identity::IdentityService, AdminService, FixedClock) {
    let start = OffsetDateTime::now_utc().replace_nanosecond(0).unwrap();
    let clock = FixedClock::new(start);
    let identity = test_service(db.clone())
        .0
        .with_clock(Arc::new(clock.clone()));
    let admin = AdminService::new(identity.clone(), VerificationService::new(db.clone()));
    (identity, admin, clock)
}

const PASSWORD: &str = "correct horse battery staple";

async fn staff(db: &PgPool, role: Role) -> Actor {
    let id = testing::user(db).await;
    testing::set_role(db, id, role).await;
    testing::set_password(db, id, PASSWORD).await;
    actor(id, role)
}

/// The acting Admin's password, which a role change needs (ADR 0037).
fn confirmed() -> Confirmation {
    Confirmation {
        password: Some(PASSWORD.to_owned()),
        google_id_token: None,
    }
}

async fn username_of(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user.0)
        .fetch_one(db)
        .await
        .unwrap()
}

fn now(clock: &FixedClock) -> OffsetDateTime {
    identity::config::Clock::now(clock)
}

/// FR-04.5 acceptance: after role changes, a suspension and its lift, the history lists them
/// all with the Admin and the time, newest first.
#[sqlx::test(migrations = "../../db/migrations")]
async fn history_lists_role_changes_and_suspensions_with_who_and_when(db: PgPool) {
    let (_, svc, clock) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let name = username_of(&db, admin.id).await;
    let ada = testing::user(&db).await;

    let promoted = now(&clock);
    svc.change_role(&admin, ada, Role::Moderator, confirmed())
        .await
        .unwrap();
    clock.advance(60);
    let demoted = now(&clock);
    svc.change_role(&admin, ada, Role::User, confirmed())
        .await
        .unwrap();
    clock.advance(60);
    let suspended = now(&clock);
    let ends = suspended + Duration::days(7);
    svc.suspend(&admin, ada, "Spam in six rooms.", Some(ends))
        .await
        .unwrap();
    clock.advance(60);
    let lifted = now(&clock);
    svc.lift_suspension(&admin, ada, LIFT_REASON).await.unwrap();

    let page = svc.history(&admin, ada, 1).await.unwrap();
    assert_eq!((page.page, page.page_size), (1, 50));
    let entries = page.entries;
    assert_eq!(
        entries.iter().map(|e| (e.kind, e.at)).collect::<Vec<_>>(),
        [
            (HistoryKind::SuspensionLifted, lifted),
            (HistoryKind::Suspended, suspended),
            (HistoryKind::RoleChanged, demoted),
            (HistoryKind::RoleChanged, promoted),
        ]
    );
    for entry in &entries {
        let by = entry.by.as_ref().unwrap();
        assert_eq!(by.id, Some(admin.id.0));
        assert_eq!(by.name, name);
        assert_eq!(by.role, Some(UserRole::Admin));
        assert!(!by.deleted);
    }
    let suspension = &entries[1];
    assert_eq!(suspension.reason.as_deref(), Some("Spam in six rooms."));
    assert_eq!(suspension.ends_at, Some(ends));
    assert_eq!(suspension.origin, Some(SuspensionOrigin::AdminPanel));
    assert_eq!(
        (entries[2].old_role, entries[2].new_role),
        (Some(UserRole::Moderator), Some(UserRole::User))
    );
    assert_eq!(
        (entries[3].old_role, entries[3].new_role),
        (Some(UserRole::User), Some(UserRole::Moderator))
    );
    // A lift carries the Admin's reason (W-ADMIN-03 "Reason: Appeal accepted").
    assert_eq!(entries[0].reason.as_deref(), Some(LIFT_REASON));
    assert_eq!(entries[0].ends_at, None);
    assert_eq!(entries[3].reason, None);
}

/// Identity auth spec §6.2: the first Admin's row has no decider: the operator made it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_operator_has_no_decider(db: PgPool) {
    let (_, svc, _) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let ada = testing::user(&db).await;
    let email: String = sqlx::query_scalar("SELECT email::text FROM identity.users WHERE id = $1")
        .bind(ada.0)
        .fetch_one(&db)
        .await
        .unwrap();
    Operator::new(db.clone()).grant_admin(&email).await.unwrap();

    let entries = svc.history(&admin, ada, 1).await.unwrap().entries;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].kind, HistoryKind::RoleChanged);
    assert_eq!(entries[0].by, None);
    assert_eq!(entries[0].new_role, Some(UserRole::Admin));
}

/// ADR 0020: a Moderator who suspended from the queue and then deleted their account is still
/// named, as deleted, with their role and the queue.
#[sqlx::test(migrations = "../../db/migrations")]
async fn deleted_deciders_read_deleted(db: PgPool) {
    let (identity, svc, clock) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let moderator = staff(&db, Role::Moderator).await;
    let name = username_of(&db, moderator.id).await;
    let ada = testing::user(&db).await;
    identity
        .suspend(
            &moderator,
            ada,
            "Harassment.",
            Some(now(&clock) + Duration::days(7)),
        )
        .await
        .unwrap();
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(moderator.id.0)
        .execute(&db)
        .await
        .unwrap();

    let entry = svc.history(&admin, ada, 1).await.unwrap().entries.remove(0);
    assert_eq!(entry.kind, HistoryKind::Suspended);
    assert_eq!(entry.origin, Some(SuspensionOrigin::ModerationQueue));
    let by = entry.by.unwrap();
    assert_eq!(by.id, None);
    assert_eq!(by.name, format!("{name} (deleted)"));
    assert_eq!(by.role, Some(UserRole::Moderator));
    assert!(by.deleted);
}

/// 50 entries a page, pages 1–1000.
#[sqlx::test(migrations = "../../db/migrations")]
async fn history_pages(db: PgPool) {
    let (_, svc, _) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let ada = testing::user(&db).await;
    for n in 0..55 {
        let (old, new) = if n % 2 == 0 {
            ("user", "moderator")
        } else {
            ("moderator", "user")
        };
        sqlx::query(
            "INSERT INTO identity.role_changes (id, user_id, old_role, new_role, changed_at)
             VALUES ($1, $2, $3::identity.role, $4::identity.role,
                     now() - make_interval(mins => $5::int))",
        )
        .bind(Uuid::now_v7())
        .bind(ada.0)
        .bind(old)
        .bind(new)
        .bind(n)
        .execute(&db)
        .await
        .unwrap();
    }
    let first = svc.history(&admin, ada, 1).await.unwrap().entries;
    assert_eq!(first.len(), 50);
    assert!(first.windows(2).all(|pair| pair[0].at >= pair[1].at));
    assert_eq!(svc.history(&admin, ada, 2).await.unwrap().entries.len(), 5);
    assert!(
        svc.history(&admin, ada, 3)
            .await
            .unwrap()
            .entries
            .is_empty()
    );
    for page in [0, 1001] {
        assert!(matches!(
            svc.history(&admin, ada, page).await,
            Err(AppError::Validation(_))
        ));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_users_and_non_admins(db: PgPool) {
    let (_, svc, _) = services(&db);
    let admin = staff(&db, Role::Admin).await;
    let ada = testing::user(&db).await;
    assert!(
        svc.history(&admin, ada, 1)
            .await
            .unwrap()
            .entries
            .is_empty()
    );
    assert!(matches!(
        svc.history(&admin, UserId(Uuid::now_v7()), 1).await,
        Err(AppError::NotFound)
    ));
    for role in [Role::User, Role::Moderator] {
        let caller = staff(&db, role).await;
        assert!(matches!(
            svc.history(&caller, ada, 1).await,
            Err(AppError::Forbidden)
        ));
    }
}

fn application_form() -> ApplicationForm {
    ApplicationForm {
        account_type: AccountType::FilmClub,
        description: "Kadraj Film Club, weekly screenings since 2019.".into(),
        link: "https://kadraj.org".into(),
    }
}

/// W-ADMIN-03: verification decisions are part of the history (FR-04.5, FR-03.3, FR-03.5):
/// an approval with the account type, a revocation and a rejection with its note, each with
/// the Admin who decided, newest first.
#[sqlx::test(migrations = "../../db/migrations")]
async fn verification_decisions_are_in_the_history(db: PgPool) {
    let (_, svc, _) = services(&db);
    let verification = VerificationService::new(db.clone());
    let admin = staff(&db, Role::Admin).await;
    let name = username_of(&db, admin.id).await;
    let club = testing::user(&db).await;
    let applicant = actor(club, Role::User);

    let first = verification
        .apply(&applicant, application_form())
        .await
        .unwrap();
    let approved = verification.approve(&admin, first.id).await.unwrap();
    verification
        .revoke(
            &admin,
            club,
            "The club website no longer links to this account.",
        )
        .await
        .unwrap();
    let second = verification
        .apply(&applicant, application_form())
        .await
        .unwrap();
    let rejected = verification
        .reject(
            &admin,
            second.id,
            Some("The link does not mention the club."),
        )
        .await
        .unwrap();

    let entries = svc.history(&admin, club, 1).await.unwrap().entries;
    let kinds: Vec<HistoryKind> = entries.iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        [
            HistoryKind::VerificationRejected,
            HistoryKind::VerificationRevoked,
            HistoryKind::VerificationApproved,
        ]
    );
    for entry in &entries {
        let by = entry.by.as_ref().expect("an Admin decided");
        assert_eq!(by.id, Some(admin.id.0));
        assert_eq!(by.name, name);
        assert_eq!(by.role, Some(UserRole::Admin));
    }
    assert_eq!(entries[0].at, rejected.decided_at.unwrap());
    assert_eq!(
        entries[0].reason.as_deref(),
        Some("The link does not mention the club.")
    );
    assert_eq!(entries[0].account_type, Some(AccountType::FilmClub));
    // The revocation's reason is in the history too (W-ADMIN-07).
    assert_eq!(
        entries[1].reason.as_deref(),
        Some("The club website no longer links to this account.")
    );
    assert_eq!(entries[2].at, approved.decided_at.unwrap());
    assert_eq!(entries[2].account_type, Some(AccountType::FilmClub));
}

/// W-ADMIN-03: a verified user's header says "Film club · since …"; a revoked or never
/// verified user has none.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_user_page_names_the_verified_type_and_since_when(db: PgPool) {
    let (_, svc, _) = services(&db);
    let verification = VerificationService::new(db.clone());
    let admin = staff(&db, Role::Admin).await;
    let club = testing::user(&db).await;
    assert_eq!(svc.user(&admin, club).await.unwrap().verification, None);

    let app = verification
        .apply(&actor(club, Role::User), application_form())
        .await
        .unwrap();
    let approved = verification.approve(&admin, app.id).await.unwrap();
    assert_eq!(
        svc.user(&admin, club).await.unwrap().verification,
        Some(UserVerification {
            account_type: AccountType::FilmClub,
            since: approved.decided_at.unwrap(),
        })
    );

    verification
        .revoke(
            &admin,
            club,
            "The club website no longer links to this account.",
        )
        .await
        .unwrap();
    assert_eq!(svc.user(&admin, club).await.unwrap().verification, None);
}
