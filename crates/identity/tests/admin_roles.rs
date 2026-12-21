//! An Admin changes another user's role (FR-04.3, UC-04.1), with the audit row of FR-04.5;
//! the operator's `grant_admin` writes its row with no decider (identity auth spec §6.2). Every
//! change needs the acting Admin's password, or a fresh Google ID token for an Admin without one,
//! in the same request, and tells every Admin and the user by e-mail (ADR 0037, SR-08).

mod common;

use std::sync::Arc;

use common::{PASSWORD, wait_for_lock_waiters};
use identity::{
    AdminService, Confirmation, IdentityService, RoleChange, VerificationService,
    mail::{Mail, MemoryMailer},
    testing,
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

fn admin_service(db: &PgPool) -> AdminService {
    admin_service_and_mailer(db).0
}

fn admin_service_and_mailer(db: &PgPool) -> (AdminService, Arc<MemoryMailer>) {
    let (identity, mailer) = testing::test_service(db.clone());
    (admin_from(identity, db), mailer)
}

fn admin_from(identity: IdentityService, db: &PgPool) -> AdminService {
    AdminService::new(identity, VerificationService::new(db.clone()))
}

/// A verified account with `role` and the password [`PASSWORD`].
async fn staff(db: &PgPool, role: Role) -> Actor {
    let id = testing::user(db).await;
    testing::set_role(db, id, role).await;
    testing::set_password(db, id, PASSWORD).await;
    actor(id, role)
}

/// The acting Admin's password, as the dialog sends it.
fn confirmed() -> Confirmation {
    password(PASSWORD)
}

fn password(password: &str) -> Confirmation {
    Confirmation {
        password: Some(password.to_owned()),
        google_id_token: None,
    }
}

/// The role-change notices sent so far, as `(to, text)`.
fn notices(mailer: &MemoryMailer) -> Vec<Mail> {
    mailer
        .sent()
        .into_iter()
        .filter(|mail| mail.template == "role-changed")
        .collect()
}

async fn email_of(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT email::text FROM identity.users WHERE id = $1")
        .bind(user.0)
        .fetch_one(db)
        .await
        .unwrap()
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
        .change_role(&admin, user, Role::Moderator, confirmed())
        .await
        .unwrap();
    assert_eq!(outcome, RoleChange::Changed);
    assert_eq!(role_of(&db, user).await, "moderator");
    svc.change_role(&admin, user, Role::Admin, confirmed())
        .await
        .unwrap();
    assert_eq!(role_of(&db, user).await, "admin");
    svc.change_role(&admin, user, Role::User, confirmed())
        .await
        .unwrap();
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
        svc.change_role(&admin, user, Role::User, confirmed())
            .await
            .unwrap(),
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
            svc.change_role(&admin, admin.id, role, confirmed()).await,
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
    svc.change_role(&ada, bob.id, Role::User, confirmed())
        .await
        .unwrap();
    // `bob` still carries `Role::Admin` from before.
    assert!(matches!(
        svc.change_role(&bob, ada.id, Role::User, confirmed()).await,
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
        tokio::spawn(async move { svc.change_role(&by, user, Role::User, confirmed()).await })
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
            svc.change_role(&admin, user, role, confirmed()).await,
            Err(AppError::Conflict(_))
        ));
    }
    assert_eq!(role_of(&db, user).await, "user");
    assert_eq!(
        svc.change_role(&admin, user, Role::User, confirmed())
            .await
            .unwrap(),
        RoleChange::Unchanged
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_and_unverified_users_are_not_found(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    assert!(matches!(
        svc.change_role(&admin, UserId(Uuid::now_v7()), Role::Moderator, confirmed())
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
        svc.change_role(&admin, pending, Role::Moderator, confirmed())
            .await,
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
            svc.change_role(&caller, target, Role::Moderator, confirmed())
                .await,
            Err(AppError::Forbidden)
        ));
    }
    assert_eq!(role_of(&db, target).await, "user");
}

/// 30 role changes per hour per Admin; unchanged ones count too (each still confirmed).
#[sqlx::test(migrations = "../../db/migrations")]
async fn role_changes_are_rate_limited(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;
    for _ in 0..30 {
        svc.change_role(&admin, user, Role::User, confirmed())
            .await
            .unwrap();
    }
    assert!(matches!(
        svc.change_role(&admin, user, Role::Moderator, confirmed())
            .await,
        Err(AppError::RateLimited { .. })
    ));
    assert_eq!(role_of(&db, user).await, "user");
    // Another Admin has their own budget.
    let other = staff(&db, Role::Admin).await;
    svc.change_role(&other, user, Role::Moderator, confirmed())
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
            svc.change_role(&admin, admin.id, Role::User, confirmed())
                .await,
            Err(AppError::Forbidden)
        ));
    }
    assert!(matches!(
        svc.change_role(&admin, user, Role::Moderator, confirmed())
            .await,
        Err(AppError::RateLimited { .. })
    ));
}

/// Deleting the deciding Admin keeps the row and the name (ADR 0020).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_admin_keeps_their_name_on_the_row(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;
    svc.change_role(&admin, user, Role::Moderator, confirmed())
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

// --- the confirmation in the same request and the notice e-mails (ADR 0037, SR-08) ---

/// Every direction of a staff change (to or from Moderator or Admin), and a plain one.
const CHANGES: [(Role, Role); 6] = [
    (Role::User, Role::Moderator),
    (Role::User, Role::Admin),
    (Role::Moderator, Role::Admin),
    (Role::Moderator, Role::User),
    (Role::Admin, Role::Moderator),
    (Role::Admin, Role::User),
];

/// A stolen access token alone changes no role: without the Admin's password nothing is written
/// and nobody is mailed, whatever the direction.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_role_change_without_confirmation_changes_nothing(db: PgPool) {
    let (svc, mailer) = admin_service_and_mailer(&db);
    for (from, to) in CHANGES {
        // Each with their own Admin: five wrong confirmations use up an Admin's 15 minutes.
        let admin = staff(&db, Role::Admin).await;
        let user = staff(&db, from).await.id;
        let result = svc
            .change_role(&admin, user, to, Confirmation::default())
            .await;
        assert!(
            matches!(&result, Err(AppError::Validation(message)) if message == "wrong password"),
            "{from:?} -> {to:?}: {result:?}"
        );
        assert_eq!(role_of(&db, user).await, format!("{from:?}").to_lowercase());
        assert!(changes_of(&db, user).await.is_empty());
    }
    assert!(mailer.sent().is_empty());
}

/// A wrong password is refused with deletion's answer, and the role stays.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_wrong_password_changes_nothing(db: PgPool) {
    let (svc, mailer) = admin_service_and_mailer(&db);
    for (from, to) in CHANGES {
        // Each with their own Admin: five wrong confirmations use up an Admin's 15 minutes.
        let admin = staff(&db, Role::Admin).await;
        let user = staff(&db, from).await.id;
        let result = svc
            .change_role(&admin, user, to, password("not the password at all"))
            .await;
        assert!(
            matches!(&result, Err(AppError::Validation(message)) if message == "wrong password"),
            "{from:?} -> {to:?}: {result:?}"
        );
        assert!(changes_of(&db, user).await.is_empty());
    }
    // A Google token does not stand in for the password of an account that has one.
    let admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;
    let google = Confirmation {
        password: None,
        google_id_token: Some("a.google.token".to_owned()),
    };
    assert!(matches!(
        svc.change_role(&admin, user, Role::Admin, google).await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(role_of(&db, user).await, "user");
    assert!(mailer.sent().is_empty());
}

/// With the password, every direction is written.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_admins_password_confirms_every_direction(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    for (from, to) in CHANGES {
        let user = staff(&db, from).await.id;
        assert_eq!(
            svc.change_role(&admin, user, to, confirmed())
                .await
                .unwrap(),
            RoleChange::Changed,
            "{from:?} -> {to:?}"
        );
        assert_eq!(role_of(&db, user).await, format!("{to:?}").to_lowercase());
    }
}

/// Wrong confirmations are counted like deletion's: five in 15 minutes per session, then even
/// the right password waits there. A right one does not count. Another session of the same Admin
/// has its own budget, so a session someone else holds cannot block the Admin's (SR-01).
#[sqlx::test(migrations = "../../db/migrations")]
async fn wrong_confirmations_are_limited(db: PgPool) {
    let admin = staff(&db, Role::Admin).await;
    let svc = admin_service(&db);
    let user = testing::user(&db).await;
    for _ in 0..3 {
        svc.change_role(&admin, user, Role::User, confirmed())
            .await
            .unwrap();
    }
    for _ in 0..5 {
        assert!(matches!(
            svc.change_role(&admin, user, Role::Moderator, password("wrong guess 123"))
                .await,
            Err(AppError::Validation(_))
        ));
    }
    assert!(matches!(
        svc.change_role(&admin, user, Role::Moderator, confirmed())
            .await,
        Err(AppError::RateLimited { .. })
    ));
    assert_eq!(role_of(&db, user).await, "user");
    let other_session = Actor {
        session: SessionId(Uuid::now_v7()),
        ..admin
    };
    svc.change_role(&other_session, user, Role::Moderator, confirmed())
        .await
        .unwrap();
    // Another Admin has their own budget.
    let other = staff(&db, Role::Admin).await;
    svc.change_role(&other, user, Role::User, confirmed())
        .await
        .unwrap();
}

/// An Admin without a password (made with Google) confirms with a fresh ID token of their own
/// Google account, as account deletion does; a password or a token of another Google account
/// is refused.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_google_only_admin_confirms_with_google(db: PgPool) {
    let (identity, mailer, keys) = testing::google_test_service(db.clone());
    let svc = admin_from(identity.clone(), &db);
    let id = testing::user(&db).await;
    testing::set_role(&db, id, Role::Admin).await;
    let admin = actor(id, Role::Admin);
    let user = testing::user(&db).await;

    assert!(matches!(
        svc.change_role(&admin, user, Role::Moderator, confirmed())
            .await,
        Err(AppError::Validation(_))
    ));
    let stranger = Confirmation {
        password: None,
        google_id_token: Some(testing::google_token(
            &keys,
            "someone-else",
            "someone@gmail.com",
        )),
    };
    assert!(matches!(
        svc.change_role(&admin, user, Role::Moderator, stranger)
            .await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(role_of(&db, user).await, "user");
    assert!(notices(&mailer).is_empty());

    let own = testing::google_only_confirmation(&identity, &admin).await;
    let own = Confirmation {
        password: own.password,
        google_id_token: own.google_id_token,
    };
    assert_eq!(
        svc.change_role(&admin, user, Role::Moderator, own)
            .await
            .unwrap(),
        RoleChange::Changed
    );
    assert_eq!(role_of(&db, user).await, "moderator");
    assert_eq!(notices(&mailer).len(), 2, "the Admin and the user");
}

/// After the commit, every Admin and the user get the notice E-06 naming the user, both roles and
/// the deciding Admin; a Moderator who is not involved gets nothing.
#[sqlx::test(migrations = "../../db/migrations")]
async fn every_admin_and_the_user_are_told(db: PgPool) {
    let (svc, mailer) = admin_service_and_mailer(&db);
    let boss = staff(&db, Role::Admin).await;
    let other_admin = staff(&db, Role::Admin).await;
    let bystander = staff(&db, Role::Moderator).await;
    let user = testing::user(&db).await;
    let (boss_name, user_name) = (
        username_of(&db, boss.id).await,
        username_of(&db, user).await,
    );

    svc.change_role(&boss, user, Role::Admin, confirmed())
        .await
        .unwrap();

    let sent = notices(&mailer);
    let mut to: Vec<String> = sent.iter().map(|mail| mail.to.clone()).collect();
    to.sort();
    let mut expected = vec![
        email_of(&db, boss.id).await,
        email_of(&db, other_admin.id).await,
        email_of(&db, user).await,
    ];
    expected.sort();
    assert_eq!(to, expected, "every Admin (the new one once) and the user");
    assert!(!to.contains(&email_of(&db, bystander.id).await));
    for mail in &sent {
        assert_eq!(mail.subject, "A staff role changed on Solaris");
        let html = mail.html.clone().unwrap();
        for body in [&mail.text, &html] {
            assert!(body.contains(&format!("@{user_name}")), "{body}");
            assert!(body.contains(&format!("@{boss_name}")), "{body}");
            assert!(body.contains("User"), "{body}");
            assert!(body.contains("Admin"), "{body}");
            assert!(!body.contains("{{"), "{body}");
            assert!(!body.contains("token"), "no link with a token: {body}");
        }
    }

    // A demoted Admin is told as the user, and is no longer mailed as an Admin.
    let before = notices(&mailer).len();
    svc.change_role(&boss, other_admin.id, Role::User, confirmed())
        .await
        .unwrap();
    let mut to: Vec<String> = notices(&mailer)[before..]
        .iter()
        .map(|mail| mail.to.clone())
        .collect();
    to.sort();
    let mut expected = vec![
        email_of(&db, boss.id).await,
        email_of(&db, user).await,
        email_of(&db, other_admin.id).await,
    ];
    expected.sort();
    assert_eq!(to, expected);
}

/// No mail when nothing changed: the same role, a refused change (suspended user, wrong
/// password, own role, unknown user).
#[sqlx::test(migrations = "../../db/migrations")]
async fn nothing_changed_sends_nothing(db: PgPool) {
    let (svc, mailer) = admin_service_and_mailer(&db);
    let admin = staff(&db, Role::Admin).await;
    let user = testing::user(&db).await;
    let suspended = testing::user(&db).await;
    testing::suspend(&db, suspended).await;

    svc.change_role(&admin, user, Role::User, confirmed())
        .await
        .unwrap();
    let _ = svc
        .change_role(&admin, suspended, Role::Moderator, confirmed())
        .await
        .unwrap_err();
    let _ = svc
        .change_role(&admin, user, Role::Moderator, password("wrong guess 123"))
        .await
        .unwrap_err();
    let _ = svc
        .change_role(&admin, admin.id, Role::User, confirmed())
        .await
        .unwrap_err();
    let _ = svc
        .change_role(&admin, UserId(Uuid::now_v7()), Role::Admin, confirmed())
        .await
        .unwrap_err();
    assert!(mailer.sent().is_empty(), "{:?}", mailer.sent());
}
