-- For a server set up with one role, step 2 of 2: run it in the Supabase SQL Editor once the
-- deploy with the `migrate` step has succeeded. From here on solaris_api can read and write rows
-- and nothing else. An image from before ADR 0033 no longer starts; to go back to one, run
-- GRANT solaris_migrator TO solaris_api first.
BEGIN;
REVOKE solaris_migrator FROM solaris_api;
DO $$ BEGIN
  EXECUTE format('REVOKE CREATE ON DATABASE %I FROM solaris_api', current_database());
END $$;
COMMIT;
