-- The two database roles of a new server (SEC-OPS-02, ADR 0033). Run it once in the Supabase SQL
-- Editor (as postgres), before the first deploy; docs/deployment.md, "Database roles", has the
-- steps around it. Tested by services/api/tests/database_roles.rs.
--
--   solaris_migrator  owns the schemas and tables; only the `migrate` step of a deploy uses it
--   solaris_api       the running API: reads and writes rows, nothing else

-- Extensions the migrations use. postgres installs them; the migrations' CREATE EXTENSION
-- IF NOT EXISTS then does nothing.
CREATE EXTENSION IF NOT EXISTS citext  WITH SCHEMA extensions;
CREATE EXTENSION IF NOT EXISTS pg_trgm WITH SCHEMA extensions;

CREATE ROLE solaris_migrator LOGIN;
CREATE ROLE solaris_api LOGIN;
GRANT USAGE ON SCHEMA extensions TO solaris_migrator, solaris_api;

-- The migrations create the area schemas.
DO $$ BEGIN
  EXECUTE format('GRANT CREATE ON DATABASE %I TO solaris_migrator', current_database());
END $$;

-- sqlx keeps _sqlx_migrations in the first schema of the search path: a schema of its own, so
-- nothing lands in public (the schema the Data API serves). postgres is not a superuser, so it
-- joins the role for the moment it takes to make the schema.
GRANT solaris_migrator TO CURRENT_USER;
CREATE SCHEMA solaris_api AUTHORIZATION solaris_migrator;
REVOKE solaris_migrator FROM CURRENT_USER;
ALTER ROLE solaris_migrator SET search_path = solaris_api, extensions;
ALTER ROLE solaris_api SET search_path = solaris_api, extensions;
