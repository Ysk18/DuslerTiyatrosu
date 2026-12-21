//! Migrates a server's database (SEC-OPS-02, ADR 0033): the deploy runs it before it starts the
//! new version (`.github/workflows/deploy.yml`).
//!
//! Reads only `MIGRATION_DATABASE_URL`: the role that owns the schemas, which the running API never
//! gets. Afterwards the API's role (`schema::API_ROLE`) may read and write rows in every area. Safe
//! to run again. Exit code 0: the schema is up to date; 1: it is not, and the running version
//! stays as it is.

use anyhow::Context;
use api::{config, schema};
use sqlx::{Connection, PgConnection};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database = config::migration_database_from_env()?;
    let mut connection = PgConnection::connect_with(&database)
        .await
        .context("failed to connect to the database")?;
    schema::migrate(&mut connection, schema::API_ROLE).await?;
    connection.close().await.ok();
    println!("the database schema is up to date");
    Ok(())
}
