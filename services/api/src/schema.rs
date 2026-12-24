//! Who changes the database schema (SEC-OPS-02, ADR 0033). On a server the `migrate` program does,
//! with a role of its own, before a deploy starts the new version; the running API's role can only
//! read and write rows, so the API just checks that the schema is there. A local database has one
//! role: there every program migrates when it starts.

use std::collections::HashMap;

use anyhow::{Context, bail};
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection, postgres::PgConnectOptions};

use crate::{MIGRATOR, config::is_local_database};

/// The role of the running API on a server (`infra/deploy/database/`).
pub const API_ROLE: &str = "solaris_api";

/// The schemas the running API reads and writes, one per area.
const AREAS: &str =
    "identity, catalog, profile, moderation, recommender, notification, chat, screenings";

/// Makes the schema ready for a program that is starting: migrates a local database, checks any
/// other. On a connection of its own: a migration may take longer than the API's pool lets a
/// query run.
pub async fn prepare(database: &PgConnectOptions) -> anyhow::Result<()> {
    let mut connection = PgConnection::connect_with(database)
        .await
        .context("failed to connect to the database")?;
    if is_local_database(database) {
        MIGRATOR
            .run(&mut connection)
            .await
            .context("failed to run database migrations")?;
    } else {
        check(&mut connection).await?;
    }
    connection.close().await.ok();
    Ok(())
}

/// Runs the migrations and gives `api_role` the rights to read and write rows in every area, and
/// nothing more. `connection` is logged in as the role that owns the schemas.
pub async fn migrate(connection: &mut PgConnection, api_role: &str) -> anyhow::Result<()> {
    let role: String = sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(&mut *connection)
        .await?;
    if role == api_role {
        bail!("the migrations need their own role, not the API's ({api_role})");
    }
    MIGRATOR
        .run(&mut *connection)
        .await
        .context("failed to run database migrations")?;

    // A role is a name, which cannot be a bound parameter: PostgreSQL quotes it.
    let (api_role, own_schema): (String, String) =
        sqlx::query_as("SELECT quote_ident($1), quote_ident(current_schema())")
            .bind(api_role)
            .fetch_one(&mut *connection)
            .await?;
    let mut tx = connection.begin().await?;
    tx.execute(AssertSqlSafe(format!(
        "GRANT USAGE ON SCHEMA {AREAS}, {own_schema} TO {api_role};
         GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA {AREAS} TO {api_role};
         GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA {AREAS} TO {api_role};
         GRANT SELECT ON _sqlx_migrations TO {api_role}"
    )))
    .await
    .context("failed to give the API's role its rights")?;
    tx.commit().await?;
    Ok(())
}

/// Refuses a schema that lacks one of this version's migrations. Later ones are fine: the version
/// that is running may restart while a deploy has already migrated.
pub async fn check(connection: &mut PgConnection) -> anyhow::Result<()> {
    let table: Option<String> = sqlx::query_scalar("SELECT to_regclass('_sqlx_migrations')::text")
        .fetch_one(&mut *connection)
        .await?;
    let applied: HashMap<i64, Vec<u8>> = match table {
        None => HashMap::new(),
        Some(_) => sqlx::query_as("SELECT version, checksum FROM _sqlx_migrations WHERE success")
            .fetch_all(&mut *connection)
            .await
            .context("failed to read the applied migrations")?
            .into_iter()
            .collect(),
    };
    for migration in MIGRATOR.iter() {
        let version = migration.version;
        match applied.get(&version) {
            None => bail!(
                "migration {version} is not applied: run the `migrate` program before this version \
                 (docs/deployment.md)"
            ),
            Some(checksum) if checksum[..] != migration.checksum[..] => {
                bail!("migration {version} was applied with other contents")
            }
            Some(_) => {}
        }
    }
    Ok(())
}
