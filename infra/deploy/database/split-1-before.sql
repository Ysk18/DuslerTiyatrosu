-- For a server set up with one role (staging before ADR 0033), step 1 of 2: run it in the Supabase
-- SQL Editor before the first deploy that has the `migrate` step. docs/deployment.md, "Database
-- roles". Tested by services/api/tests/database_roles.rs.
--
-- Moves everything solaris_api owns to a new role, solaris_migrator. Until step 2, solaris_api is
-- a member of it, so the version that is running keeps working and can restart.
BEGIN;
CREATE ROLE solaris_migrator LOGIN;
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
