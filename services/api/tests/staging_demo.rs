//! The staging demo accounts (WBS-17.4, issue #228): `staging_demo::seed` loads the 31 demo
//! users with the operator's password, no seeded staff account, and the real Admin in the seeded
//! decisions. A rerun changes only the password and ends the demo sessions, promoted demo
//! accounts included; a film missing from the catalogue leaves nothing behind.

mod common;

use std::net::IpAddr;
use std::path::Path;

use api::staging_demo::{self, StandInAdmin};
use common::TestApp;
use identity::{LoginInput, Operator};
use kernel::{AppError, Role};
use sqlx::PgPool;
use uuid::Uuid;

const FIRST: &str = "first staging demo phrase 4271";
const SECOND: &str = "second staging demo phrase 9384";
const PUBLIC: &str = "solaris-demo-2026";

const ADA: &str = "01900000-0000-7000-8000-000000000003";
const DENIZ: &str = "01900000-0000-7000-8000-000000000006";
const GIZEM: &str = "01900000-0000-7000-8000-000000000009";

/// The catalogue films the demo ratings use, as the TMDB import gives them on staging.
async fn load_films(db: &PgPool) {
    for name in ["020_catalog_films.sql", "040_catalog_demo_films.sql"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../db/seed")
            .join(name);
        let sql = std::fs::read_to_string(path).expect("readable seed file");
        // Fixed text from the repository, not input.
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(db)
            .await
            .unwrap();
    }
}

/// The real staging Admin, made as `grant_admin` would.
async fn admin(app: &TestApp) -> StandInAdmin {
    let boss = app.user_with_role("boss", Role::Admin).await;
    let (id, username) = Operator::new(app.db.clone())
        .admin_by_email("boss@solaris.test")
        .await
        .unwrap();
    assert_eq!(id, boss.id);
    StandInAdmin { id, username }
}

async fn hash(db: &PgPool, password: &str) -> String {
    Operator::new(db.clone())
        .demo_password_hash(password)
        .await
        .unwrap()
}

async fn log_in(app: &TestApp, email: &str, password: &str) -> Result<(), AppError> {
    app.state
        .identity
        .login(LoginInput {
            email: email.to_owned(),
            password: password.to_owned(),
            user_agent: None,
            ip: IpAddr::from([127, 0, 0, 1]),
        })
        .await
        .map(|_| ())
}

fn id(text: &str) -> Uuid {
    Uuid::parse_str(text).unwrap()
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_demo_accounts_get_the_operators_password_and_no_staff_account(db: PgPool) {
    let app = TestApp::new(db.clone());
    load_films(&db).await;
    let boss = admin(&app).await;

    let loaded = staging_demo::seed(&db, &boss, &hash(&db, FIRST).await)
        .await
        .unwrap();

    assert_eq!(loaded.changed, 31);
    assert!(loaded.staff.is_empty());
    let staff: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM identity.users
          WHERE email IN ('admin@solaris.test', 'moderator@solaris.test') OR username IN ('admin', 'moderator')",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(staff, 0, "no seeded staff account on staging");
    let admins: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM identity.users WHERE role <> 'user'")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(
        admins,
        vec![boss.id.0],
        "the real Admin is the only staff account"
    );

    log_in(&app, "ada@solaris.test", FIRST).await.unwrap();
    log_in(&app, "demo24@solaris.test", FIRST).await.unwrap();
    assert!(log_in(&app, "ada@solaris.test", PUBLIC).await.is_err());

    let ratings: i64 =
        sqlx::query_scalar("SELECT count(*) FROM profile.ratings WHERE user_id = $1")
            .bind(id(ADA))
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(ratings > 0, "ada's demo ratings are loaded");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_seeded_decisions_name_the_real_admin(db: PgPool) {
    let app = TestApp::new(db.clone());
    load_films(&db).await;
    let boss = admin(&app).await;

    staging_demo::seed(&db, &boss, &hash(&db, FIRST).await)
        .await
        .unwrap();

    let (decided_by, decided_by_name): (Option<Uuid>, Option<String>) = sqlx::query_as(
        "SELECT decided_by, decided_by_name FROM identity.verification_requests
          WHERE user_id = $1 AND status = 'approved'",
    )
    .bind(id(DENIZ))
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(decided_by, Some(boss.id.0));
    assert_eq!(decided_by_name.as_deref(), Some("boss"));

    let (suspended_by, suspended_by_name): (Option<Uuid>, Option<String>) = sqlx::query_as(
        "SELECT suspended_by, suspended_by_name FROM identity.suspensions WHERE user_id = $1",
    )
    .bind(id(GIZEM))
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(suspended_by, Some(boss.id.0));
    assert_eq!(suspended_by_name.as_deref(), Some("boss"));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_rerun_changes_the_password_and_ends_the_demo_sessions(db: PgPool) {
    let app = TestApp::new(db.clone());
    load_films(&db).await;
    let boss = admin(&app).await;
    staging_demo::seed(&db, &boss, &hash(&db, FIRST).await)
        .await
        .unwrap();
    log_in(&app, "ada@solaris.test", FIRST).await.unwrap();

    let loaded = staging_demo::seed(&db, &boss, &hash(&db, SECOND).await)
        .await
        .unwrap();

    assert_eq!(loaded.changed, 31);
    assert!(loaded.staff.is_empty());
    assert!(log_in(&app, "ada@solaris.test", FIRST).await.is_err());
    log_in(&app, "ada@solaris.test", SECOND).await.unwrap();
    let live: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM identity.sessions WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(id(ADA))
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(live, 1, "only the login after the rerun is live");
    // The real Admin keeps their own password and session.
    log_in(&app, "boss@solaris.test", common::PASSWORD)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_demo_account_promoted_on_staging_is_rotated_and_named(db: PgPool) {
    let app = TestApp::new(db.clone());
    load_films(&db).await;
    let boss = admin(&app).await;
    staging_demo::seed(&db, &boss, &hash(&db, FIRST).await)
        .await
        .unwrap();
    sqlx::query("UPDATE identity.users SET role = 'moderator' WHERE id = $1")
        .bind(id(ADA))
        .execute(&db)
        .await
        .unwrap();
    log_in(&app, "ada@solaris.test", FIRST).await.unwrap();

    let loaded = staging_demo::seed(&db, &boss, &hash(&db, SECOND).await)
        .await
        .unwrap();

    assert_eq!(loaded.changed, 31);
    assert_eq!(loaded.staff, ["ada"]);
    assert!(log_in(&app, "ada@solaris.test", FIRST).await.is_err());
    log_in(&app, "ada@solaris.test", SECOND).await.unwrap();
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_film_missing_from_the_catalogue_leaves_nothing_behind(db: PgPool) {
    let app = TestApp::new(db.clone());
    let boss = admin(&app).await;

    let failed = staging_demo::seed(&db, &boss, &hash(&db, FIRST).await).await;

    assert!(failed.is_err());
    let demo: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.users WHERE id = $1")
        .bind(id(ADA))
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(demo, 0, "the transaction rolled back");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_weak_password_or_a_non_admin_is_refused(db: PgPool) {
    let app = TestApp::new(db.clone());
    let operator = Operator::new(db.clone());

    assert!(matches!(
        operator.demo_password_hash("short").await,
        Err(AppError::Validation(_))
    ));
    app.user("plain").await;
    assert!(matches!(
        operator.admin_by_email("plain@solaris.test").await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        operator.admin_by_email("nobody@solaris.test").await,
        Err(AppError::NotFound)
    ));
}

/// The image is the same in production, which must never get the demo accounts.
#[test]
fn only_the_staging_server_is_a_target() {
    assert!(staging_demo::check_target(Some(staging_demo::STAGING_HOST)).is_ok());
    for site in [
        None,
        Some(""),
        Some("solaris.example.org"),
        // Naming staging is not enough.
        Some("not-staging.example.org"),
        Some("solaris-staging.swedencentral.cloudapp.azure.com.example.org"),
    ] {
        let error = staging_demo::check_target(site).unwrap_err().to_string();
        assert!(error.contains("SITE_ADDRESS"), "{site:?}: {error}");
    }
}

#[test]
fn the_public_seed_password_is_refused() {
    let error = staging_demo::check_password(PUBLIC)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("public") && !error.contains(PUBLIC),
        "{error}"
    );
    assert!(staging_demo::check_password(FIRST).is_ok());
}
