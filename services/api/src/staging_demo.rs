//! The staging demo accounts (WBS-17.4, issue #228): the development seed's demo users, their
//! ratings, diary and watchlist, with a password the operator chooses instead of the public one.
//!
//! Only the demo accounts are loaded: `admin` and `moderator` of `010_identity_users.sql` are left
//! out, so staging has no seeded staff account. The decisions in `035` (deniz's blue tick) and
//! `036` (gizem's suspension) name the real staging Admin instead of the seeded one. The films come
//! from the TMDB catalogue already on the server (no `040`); a film missing there fails the whole
//! run, since ratings, diary and watchlist rows reference `catalog.films`.
//!
//! Everything runs in one transaction: the demo accounts never exist with the seed's public
//! password, and a failed run leaves nothing behind. The seed's inserts skip rows that exist, so a
//! rerun changes only the password, which also ends the accounts' sessions (rotating a leaked
//! password: one rerun with a new `DEMO_PASSWORD`). A demo account promoted on staging is rotated
//! too and named in the result, so the operator can demote it; an open live connection (`/ws`)
//! lasts until it reconnects, since this process cannot reach the server's hub.

use anyhow::{Context, bail};
use identity::{DemoPasswords, Operator};
use kernel::UserId;
use sqlx::PgPool;
use uuid::Uuid;

const USERS: &str = include_str!("../../../db/seed/010_identity_users.sql");
const DEMO_USERS: &str = include_str!("../../../db/seed/030_identity_demo_users.sql");
const VERIFICATION: &str = include_str!("../../../db/seed/035_identity_demo_verification.sql");
const SUSPENSION: &str = include_str!("../../../db/seed/036_identity_demo_suspension.sql");
const RATINGS: &str = include_str!("../../../db/seed/050_profile_demo_ratings.sql");
const DIARY: &str = include_str!("../../../db/seed/060_profile_demo_diary.sql");
const WATCHLIST: &str = include_str!("../../../db/seed/070_profile_demo_watchlist.sql");

/// The staging server's `SITE_ADDRESS` (ADR 0025, ADR 0031). Change it here when staging moves.
pub const STAGING_HOST: &str = "solaris-staging.swedencentral.cloudapp.azure.com";

/// The seed's public password (`db/seed`): never the staging one.
const PUBLIC_SEED_PASSWORD: &str = "solaris-demo-2026";

/// Refuses every server but staging: the image is the same in production, where demo accounts
/// are never loaded. `site` is the server's `SITE_ADDRESS`.
pub fn check_target(site: Option<&str>) -> anyhow::Result<()> {
    if site.map(str::trim) != Some(STAGING_HOST) {
        bail!("refused: SITE_ADDRESS is not {STAGING_HOST}; demo accounts are for staging only");
    }
    Ok(())
}

/// Refuses the password that is in the repository. Its strength is checked by
/// [`Operator::demo_password_hash`].
pub fn check_password(password: &str) -> anyhow::Result<()> {
    if password == PUBLIC_SEED_PASSWORD {
        bail!("refused: DEMO_PASSWORD is the seed's public password");
    }
    Ok(())
}

/// The seeded staff accounts, never loaded on staging.
const SEEDED_ADMIN: &str = "01900000-0000-7000-8000-000000000001";
const SEEDED_MODERATOR: &str = "01900000-0000-7000-8000-000000000002";

/// Where `035` and `036` name the seeded Admin (id, then username).
const SEEDED_DECIDER: &str = "'01900000-0000-7000-8000-000000000001', 'admin'";

/// The real staging Admin who stands in for the seed's `admin` in the recorded decisions.
#[derive(Debug, Clone)]
pub struct StandInAdmin {
    pub id: UserId,
    pub username: String,
}

/// Loads the demo accounts with `password_hash` (from [`Operator::demo_password_hash`]) and
/// returns how many accounts have it, naming those that now hold a staff role on staging.
pub async fn seed(
    db: &PgPool,
    admin: &StandInAdmin,
    password_hash: &str,
) -> anyhow::Result<DemoPasswords> {
    let users = without_staff(USERS)?;
    let accounts: Vec<UserId> = account_ids(&users)
        .into_iter()
        .chain(account_ids(DEMO_USERS))
        .collect();

    let mut tx = db.begin().await?;
    sqlx::raw_sql(sqlx::AssertSqlSafe(users))
        .execute(&mut *tx)
        .await
        .context("demo users (010 without admin and moderator)")?;
    sqlx::raw_sql(DEMO_USERS)
        .execute(&mut *tx)
        .await
        .context("demo users (030)")?;
    for (name, sql) in [("035", VERIFICATION), ("036", SUSPENSION)] {
        sqlx::query(sqlx::AssertSqlSafe(with_decider(sql)?))
            .bind(admin.id.0)
            .bind(&admin.username)
            .execute(&mut *tx)
            .await
            .with_context(|| format!("demo decisions ({name})"))?;
    }
    for (name, sql) in [("050", RATINGS), ("060", DIARY), ("070", WATCHLIST)] {
        sqlx::raw_sql(sql)
            .execute(&mut *tx)
            .await
            .with_context(|| {
                format!("demo {name}: is every demo film in the catalogue (catalog_import)?")
            })?;
    }
    let done = Operator::set_demo_passwords(&mut tx, &accounts, password_hash).await?;
    if done.changed != accounts.len() as u64 {
        bail!(
            "{} of {} demo accounts got the password: a demo account is missing",
            done.changed,
            accounts.len()
        );
    }
    tx.commit().await?;
    Ok(done)
}

/// `010` without the rows of the seeded Admin and Moderator.
fn without_staff(sql: &str) -> anyhow::Result<String> {
    let kept: Vec<&str> = sql
        .lines()
        .filter(|line| !line.contains(SEEDED_ADMIN) && !line.contains(SEEDED_MODERATOR))
        .collect();
    if sql.lines().count() - kept.len() != 2 {
        bail!("010_identity_users.sql changed: expected one row each for admin and moderator");
    }
    Ok(kept.join("\n"))
}

/// The ids of the accounts a users seed inserts: the first value of each row.
fn account_ids(sql: &str) -> Vec<UserId> {
    sql.lines()
        .filter_map(|line| line.trim_start().strip_prefix("('"))
        .filter_map(|row| row.get(..36))
        .filter_map(|id| Uuid::parse_str(id).ok())
        .map(UserId)
        .collect()
}

/// `035` or `036` with the seeded Admin replaced by the bind parameters `$1` (id) and `$2`
/// (username).
fn with_decider(sql: &str) -> anyhow::Result<String> {
    if sql.matches(SEEDED_DECIDER).count() != 1 {
        bail!("a demo decision seed changed: expected the seeded admin exactly once");
    }
    Ok(sql.replace(SEEDED_DECIDER, "$1, $2"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_staff_rows_are_left_out_and_the_seven_demo_users_kept() {
        let users = without_staff(USERS).unwrap();
        assert!(!users.contains("admin@solaris.test"));
        assert!(!users.contains("moderator@solaris.test"));
        assert_eq!(account_ids(&users).len(), 7);
        assert_eq!(account_ids(DEMO_USERS).len(), 24);
    }

    #[test]
    fn the_decisions_take_the_stand_in_admin_as_parameters() {
        for sql in [VERIFICATION, SUSPENSION] {
            let replaced = with_decider(sql).unwrap();
            assert!(replaced.contains("$1, $2"));
            assert!(!replaced.contains(SEEDED_ADMIN));
        }
    }
}
