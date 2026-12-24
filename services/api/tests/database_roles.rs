//! The two database roles of a server (SEC-OPS-02, #306, ADR 0033): the SQL an operator runs
//! (`infra/deploy/database/`), the `migrate` program and what the running API may still do.
//! Every role really logs in, because `search_path` is a setting of the login.

use api::schema;
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection, PgPool, postgres::PgConnectOptions};

const NEW: &str = include_str!("../../../infra/deploy/database/new.sql");
const SPLIT_BEFORE: &str = include_str!("../../../infra/deploy/database/split-1-before.sql");
const SPLIT_AFTER: &str = include_str!("../../../infra/deploy/database/split-2-after.sql");

/// Only for roles that live as long as one test.
const PASSWORD: &str = "only-in-a-test-database";

/// A database as Supabase gives it: its owner `postgres` may create roles but is not a superuser,
/// and extensions have a schema of their own. Roles belong to the whole server, so each test
/// gets its own names.
struct Server {
    superuser: PgPool,
    options: PgConnectOptions,
    admin: String,
    migrator: String,
    api: String,
}

impl Server {
    async fn new(superuser: PgPool) -> Self {
        let id = uuid::Uuid::now_v7().simple().to_string();
        let server = Self {
            options: (*superuser.connect_options()).clone(),
            superuser,
            admin: format!("admin_{id}"),
            migrator: format!("solaris_migrator_{id}"),
            api: format!("solaris_api_{id}"),
        };
        let database = server.options.get_database().unwrap();
        server
            .as_superuser(&format!(
                "CREATE ROLE {0} LOGIN CREATEROLE PASSWORD '{PASSWORD}';
                 ALTER DATABASE \"{database}\" OWNER TO {0};
                 CREATE SCHEMA extensions AUTHORIZATION {0}",
                server.admin
            ))
            .await;
        server
    }

    async fn as_superuser(&self, sql: &str) {
        self.superuser
            .execute(AssertSqlSafe(sql.to_owned()))
            .await
            .unwrap();
    }

    async fn login(&self, role: &str) -> PgConnection {
        let options = self.options.clone().username(role).password(PASSWORD);
        PgConnection::connect_with(&options).await.unwrap()
    }

    /// Runs one of the operator's files as `postgres` does, then sets the passwords.
    async fn run(&self, file: &str) {
        let sql = file
            .replace("solaris_migrator", &self.migrator)
            .replace("solaris_api", &self.api);
        let mut admin = self.login(&self.admin).await;
        admin.execute(AssertSqlSafe(sql)).await.unwrap();
        self.as_superuser(&format!(
            "ALTER ROLE {} PASSWORD '{PASSWORD}'; ALTER ROLE {} PASSWORD '{PASSWORD}'",
            self.migrator, self.api
        ))
        .await;
    }

    async fn migrate(&self) -> anyhow::Result<()> {
        schema::migrate(&mut self.login(&self.migrator).await, &self.api).await
    }

    /// The running API reads and writes every table, and that is all it can do.
    async fn assert_api_only_reads_and_writes(&self) {
        let mut api = self.login(&self.api).await;
        schema::check(&mut api).await.unwrap();

        // Every table of every schema that is not PostgreSQL's own, so a new area is not forgotten.
        let tables: Vec<(String, bool, bool)> = sqlx::query_as(
            "SELECT c.oid::regclass::text,
                    has_schema_privilege(n.oid, 'USAGE')
                      AND has_table_privilege(c.oid, 'SELECT') AND has_table_privilege(c.oid, 'INSERT')
                      AND has_table_privilege(c.oid, 'UPDATE') AND has_table_privilege(c.oid, 'DELETE'),
                    has_table_privilege(c.oid, 'TRUNCATE') OR has_table_privilege(c.oid, 'TRIGGER')
             FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE c.relkind IN ('r', 'p', 'v', 'm') AND c.relname <> '_sqlx_migrations'
               AND n.nspname !~ '^pg_' AND n.nspname NOT IN ('information_schema', 'extensions')",
        )
        .fetch_all(&mut api)
        .await
        .unwrap();
        assert!(tables.len() > 40, "{}", tables.len());
        for (table, reads_and_writes, more) in tables {
            assert!(reads_and_writes, "no rights on {table}");
            assert!(!more, "too many rights on {table}");
        }

        let sequences: Vec<(String,)> = sqlx::query_as(
            "SELECT c.oid::regclass::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE c.relkind = 'S' AND n.nspname !~ '^pg_'
               AND CASE WHEN c.relkind = 'S' THEN NOT has_sequence_privilege(c.oid, 'USAGE') END",
        )
        .fetch_all(&mut api)
        .await
        .unwrap();
        assert_eq!(sequences, []);

        let owned: i64 = sqlx::query_scalar(
            "SELECT (SELECT count(*) FROM pg_class WHERE relowner = current_user::regrole)
                  + (SELECT count(*) FROM pg_namespace WHERE nspowner = current_user::regrole)
                  + (SELECT count(*) FROM pg_proc WHERE proowner = current_user::regrole)
                  + (SELECT count(*) FROM pg_type WHERE typowner = current_user::regrole)",
        )
        .fetch_one(&mut api)
        .await
        .unwrap();
        assert_eq!(owned, 0);

        for forbidden in [
            "DROP SCHEMA identity CASCADE",
            "DROP TABLE identity.users CASCADE",
            "TRUNCATE identity.users CASCADE",
            "ALTER TABLE identity.users ADD COLUMN stolen text",
            "CREATE SCHEMA mine",
            "CREATE TABLE identity.mine (id int)",
            "CREATE TABLE mine (id int)",
            "CREATE TABLE public.mine (id int)",
            "CREATE FUNCTION identity.mine() RETURNS int LANGUAGE sql AS 'SELECT 1'",
            "CREATE TRIGGER mine BEFORE UPDATE ON identity.users
             FOR EACH ROW EXECUTE FUNCTION suppress_redundant_updates_trigger()",
            "DELETE FROM _sqlx_migrations",
            "UPDATE _sqlx_migrations SET success = false",
        ] {
            let error = api.execute(forbidden).await.unwrap_err();
            let code = error.as_database_error().and_then(|e| e.code());
            assert_eq!(code.as_deref(), Some("42501"), "{forbidden}: {error}");
        }
    }

    /// Roles outlive the test's database: drop them.
    async fn clean_up(self) {
        for role in [&self.api, &self.migrator, &self.admin] {
            self.as_superuser(&format!(
                "REASSIGN OWNED BY {role} TO CURRENT_USER; DROP OWNED BY {role}; DROP ROLE {role}"
            ))
            .await;
        }
    }
}

#[sqlx::test(migrations = false)]
async fn on_a_new_server_the_api_only_reads_and_writes_rows(db: PgPool) {
    let server = Server::new(db).await;
    server.run(NEW).await;

    // Before the first migration the API does not start, and says what to do.
    let error = schema::check(&mut server.login(&server.api).await)
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("migrate"), "{error}");

    server.migrate().await.unwrap();
    server.assert_api_only_reads_and_writes().await;
    // Every deploy runs it again.
    server.migrate().await.unwrap();
    server.assert_api_only_reads_and_writes().await;
    server.clean_up().await;
}

#[sqlx::test(migrations = false)]
async fn a_server_with_one_role_is_split_while_the_old_version_can_still_restart(db: PgPool) {
    let server = Server::new(db).await;
    // As docs/deployment.md set staging up under ADR 0031.
    server
        .run(
            "CREATE EXTENSION citext WITH SCHEMA extensions;
             CREATE EXTENSION pg_trgm WITH SCHEMA extensions;
             CREATE ROLE solaris_api LOGIN;
             DO $$ BEGIN
               EXECUTE format('GRANT CREATE ON DATABASE %I TO solaris_api', current_database());
             END $$;
             GRANT USAGE ON SCHEMA extensions TO solaris_api;
             GRANT solaris_api TO CURRENT_USER;
             CREATE SCHEMA solaris_api AUTHORIZATION solaris_api;
             REVOKE solaris_api FROM CURRENT_USER;
             ALTER ROLE solaris_api SET search_path = solaris_api, extensions;
             CREATE ROLE solaris_migrator",
        )
        .await;
    server
        .as_superuser(&format!("DROP ROLE {}", server.migrator))
        .await;
    // The old version migrates itself when it starts.
    let old_version_starts = async || {
        let mut api = server.login(&server.api).await;
        api::MIGRATOR.run(&mut api).await
    };
    old_version_starts().await.unwrap();

    server.run(SPLIT_BEFORE).await;
    old_version_starts().await.unwrap();
    // The old version may still bring a migration: its table belongs to the API's role, and
    // `migrate` stops until the first file has run again.
    server
        .login(&server.api)
        .await
        .execute("CREATE TABLE profile.late (id int)")
        .await
        .unwrap();
    let error = server.migrate().await.unwrap_err();
    assert!(
        format!("{error:#}").contains("permission denied"),
        "{error:#}"
    );
    server.run(SPLIT_BEFORE).await;
    server.migrate().await.unwrap();
    old_version_starts().await.unwrap();

    server.run(SPLIT_AFTER).await;
    server.assert_api_only_reads_and_writes().await;
    assert!(old_version_starts().await.is_err());

    // The way back that split-2-after.sql names.
    server.run("GRANT solaris_migrator TO solaris_api").await;
    old_version_starts().await.unwrap();
    server.clean_up().await;
}

/// The API's own `DATABASE_URL` in the migration's place would leave one role that does both.
#[sqlx::test(migrations = false)]
async fn migrate_refuses_to_run_as_the_role_of_the_api(db: PgPool) {
    let server = Server::new(db).await;
    server.run(NEW).await;
    let mut api = server.login(&server.api).await;
    let error = schema::migrate(&mut api, &server.api).await.unwrap_err();
    assert!(error.to_string().contains("own role"), "{error}");
    server.clean_up().await;
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_api_starts_only_on_the_schema_it_was_built_for(db: PgPool) {
    let mut connection = db.acquire().await.unwrap();
    schema::check(&mut connection).await.unwrap();

    // A later version has migrated already: this one may still restart, as in a deploy.
    connection
        .execute(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES (99990101000000, 'later', true, '', 0)",
        )
        .await
        .unwrap();
    schema::check(&mut connection).await.unwrap();

    let last = api::MIGRATOR.iter().last().unwrap().version;
    for change in [
        "UPDATE _sqlx_migrations SET success = false WHERE version = $1",
        "UPDATE _sqlx_migrations SET success = true, checksum = 'other' WHERE version = $1",
        "DELETE FROM _sqlx_migrations WHERE version = $1",
    ] {
        sqlx::query(change)
            .bind(last)
            .execute(&mut *connection)
            .await
            .unwrap();
        let error = schema::check(&mut connection).await.unwrap_err();
        assert!(
            error.to_string().contains(&last.to_string()),
            "{change}: {error}"
        );
    }
}
