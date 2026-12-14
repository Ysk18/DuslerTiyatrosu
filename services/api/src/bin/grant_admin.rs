//! First Admin (FR-04.9, identity auth spec §6.2): the operator makes a verified account Admin on
//! the server. There is no HTTP route for this; afterwards Admins appoint each other (FR-04.3).
//!
//! `yarn admin:grant <email>` (or `cargo run -p api --bin grant_admin -- <email>`). Needs only
//! `DATABASE_URL`; the API must have run its migrations once. Safe to run again.
//! Exit code 0: granted, or already an Admin. Exit code 1: unknown or unverified e-mail.

use anyhow::{Context, bail};
use identity::{GrantAdmin, Operator};
use kernel::AppError;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let (Some(email), None) = (args.next(), args.next()) else {
        bail!("usage: grant_admin <email>");
    };
    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let db = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .context("failed to connect to the database")?;

    match Operator::new(db).grant_admin(&email).await {
        Ok(GrantAdmin::Granted) => println!("granted: {email} is now an Admin"),
        Ok(GrantAdmin::AlreadyAdmin) => println!("unchanged: {email} is already an Admin"),
        Err(AppError::NotFound) => bail!("no account with the e-mail {email}"),
        Err(AppError::Validation(reason)) => bail!("refused: {reason}"),
        Err(error) => bail!("failed: {error}"),
    }
    Ok(())
}
