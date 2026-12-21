-- For a server set up with one role (staging before ADR 0033), step 1 of 2: run it in the Supabase
-- SQL Editor before the first deploy that has the `migrate` step. docs/deployment.md, "Database
-- roles". Tested by services/api/tests/database_roles.rs.
--
-- Moves everything solaris_api owns to a new role, solaris_migrator. Until step 2, solaris_api is
-- a member of it, so the version that is running keeps working and can restart.
--
-- Safe to run again. Do so when a version from before the `migrate` step was deployed after the
-- first run and brought a migration: its new tables belong to solaris_api, and `migrate` stops
-- with "permission denied" until they are moved too.
BEGIN;
DO $$ BEGIN
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'solaris_migrator') THEN
    CREATE ROLE solaris_migrator LOGIN;
  END IF;
END $$;
GRANT USAGE ON SCHEMA extensions TO solaris_migrator;
DO $$ BEGIN
  EXECUTE format('GRANT CREATE ON DATABASE %I TO solaris_migrator', current_database());
END $$;
ALTER ROLE solaris_migrator SET search_path = solaris_api, extensions;

-- postgres is not a superuser: it joins both roles for the moment the move takes.
GRANT solaris_api, solaris_migrator TO CURRENT_USER;
REASSIGN OWNED BY solaris_api TO solaris_migrator;
REVOKE solaris_api, solaris_migrator FROM CURRENT_USER;

GRANT solaris_migrator TO solaris_api;
COMMIT;
