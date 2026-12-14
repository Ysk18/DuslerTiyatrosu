//! Staging demo accounts (WBS-17.4, issue #228): the seed's 31 demo users (ada … gizem,
//! demo01–demo24) with their ratings, diary and watchlist, and a password the operator chooses.
//! No staff account is created; the seeded decisions name the real staging Admin.
//!
//! On the staging server, after `grant_admin` made the real Admin:
//!
//! ```text
//! docker compose run --rm -e DEMO_PASSWORD api staging_demo_seed <admin e-mail>
//! ```
//!
//! Reads `DATABASE_URL`, `DEMO_PASSWORD` (never logged; shared inside the team only) and
//! `SITE_ADDRESS`, which must name staging: the image is the same in production, where demo
//! accounts are never loaded. Safe to run again: a rerun only sets the new password and ends the
//! demo accounts' sessions. Exit code 0: loaded; 1: refused or failed, nothing changed.

use anyhow::{Context, bail};
use api::staging_demo::{self, StandInAdmin};
use identity::Operator;
use kernel::AppError;
use sqlx::postgres::PgPoolOptions;

/// The seed's public password: never the staging one.
const PUBLIC_SEED_PASSWORD: &str = "solaris-demo-2026";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let (Some(admin_email), None) = (args.next(), args.next()) else {
        bail!("usage: staging_demo_seed <e-mail of the staging Admin>");
    };
    let site = std::env::var("SITE_ADDRESS").unwrap_or_default();
    if !site.contains("staging") {
        bail!("refused: SITE_ADDRESS does not name staging; demo accounts are for staging only");
    }
    let password = std::env::var("DEMO_PASSWORD").context("DEMO_PASSWORD must be set")?;
    if password == PUBLIC_SEED_PASSWORD {
        bail!("refused: DEMO_PASSWORD is the seed's public password");
    }
    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let db = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .context("failed to connect to the database")?;

    let operator = Operator::new(db.clone());
    let (id, username) = match operator.admin_by_email(&admin_email).await {
        Ok(admin) => admin,
        Err(AppError::NotFound) => bail!("no Admin with the e-mail {admin_email}"),
        Err(error) => bail!("failed: {error}"),
    };
    let password_hash = match operator.demo_password_hash(&password).await {
        Ok(hash) => hash,
        Err(AppError::Validation(reason)) => bail!("refused: DEMO_PASSWORD is too weak: {reason}"),
        Err(error) => bail!("failed: {error}"),
    };
    let done = staging_demo::seed(&db, &StandInAdmin { id, username }, &password_hash).await?;
    println!(
        "loaded: {} demo accounts have the new password; their sessions ended",
        done.changed
    );
    if !done.staff.is_empty() {
        println!(
            "warning: these demo accounts hold a staff role and the shared password, demote them \
             after the demo: {}",
            done.staff.join(", ")
        );
    }
    Ok(())
}
