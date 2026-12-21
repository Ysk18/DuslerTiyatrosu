# 0033. The migrations have their own database role; the API only reads and writes rows

- **Status:** Proposed
- **Date:** 2026-12-21
- **Deciders:** @akifdundar (deployment owner, issue #306)
- **Amends:** [0031](0031-staging-size-and-region.md) (its "Database role"); the size, region
  and host name stay
- **Register:** `docs/security.md` SEC-OPS-02

## Context

Under ADR 0031 the API ran the migrations when it started, so its role `solaris_api` owned every
table. The security review (SR-53) pointed out what that means: someone who gets SQL or code to
run inside the API can drop all of our data, or leave a trigger behind that survives the fix. We
keep no backups of staging (SEC-OPS-03).

## Decision

- **Two roles.** `solaris_migrator` owns the schemas and tables. `solaris_api`, the running API and
  the operator commands, can only `SELECT`, `INSERT`, `UPDATE` and `DELETE`.
- **The deploy migrates.** `docker compose run --rm migrate` runs before `up -d`. The program
  `migrate` applies the migrations and then gives `solaris_api` its rights on every area schema, so
  a new table needs no extra step. If it fails, the deploy stops and the running version stays.
- **The migrator's password is not in the API.** It is in `/opt/solaris/.env.migrate`, which only the
  `migrate` service reads, as `MIGRATION_DATABASE_URL`.
- **On a server the API only checks the schema** when it starts, and stops when one of its migrations
  is missing. A local database (the dev container, CI) has one role and is migrated at the start as
  before: nothing changes for development.
- The SQL for the roles is in `infra/deploy/database/` and a test runs those files.

## Consequences

- A flaw in the API can still read and change rows. It can no longer drop or alter tables, or add
  functions and triggers.
- The old version keeps serving while the migrations run, instead of being stopped first. A migration
  that removes or renames something the running version uses breaks it until the new one is up: add
  first, remove in a later deploy.
- An older image still starts on a newer schema, so going back is `docker compose up -d` with the
  older tag, without `migrate`. Images from before this record need
  `GRANT solaris_migrator TO solaris_api` first.
- A new area schema must be added to `AREAS` in `services/api/src/schema.rs`; the test fails until
  it is.
- One more password to keep and to rotate.

## Alternatives considered

- **Both URLs in `.env`:** one file less, but the API process would hold the migrator's password, and
  the split would protect nothing.
- **A Compose dependency (`api` waits for `migrate`):** no change to the workflow, but Compose
  replaces the running API before the migration has succeeded.
- **`ALTER DEFAULT PRIVILEGES` instead of grants in `migrate`:** has to be set up by hand on every
  server, and would also cover the table of applied migrations, which the API must not write.
- **Accept the risk:** the change is small, and production would need it anyway.
