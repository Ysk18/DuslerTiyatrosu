# The deploy migrates the database, with a role of its own

**Where:** `.github/workflows/deploy.yml`, `infra/deploy/compose.yaml`, `services/api/src/schema.rs`
(ADR 0033, #306).

## What changed

The API used to run the migrations when it started, so its database role owned every table. Now a
deploy runs `docker compose run --rm -T migrate` before `up -d`, as `solaris_migrator`; the API on a
server only checks the schema and refuses to start when a migration is missing. In the dev container
and in CI nothing changes.

## Pitfalls

- `CREATE TABLE IF NOT EXISTS` needs the right to create in the schema even when the table is there.
  sqlx's `Migrator::run` starts with one, so it fails for a role that only reads and writes rows,
  also when nothing is left to migrate. That is why the API has its own check.
- `/opt/solaris/.env.migrate` must exist on the server: without it `docker compose run migrate`, and so
  the deploy, stops. The running version stays up.
- The running version keeps serving during the migrations: add first, remove or rename in a later
  deploy (`db/CLAUDE.md`).
- Roles belong to the whole PostgreSQL server, not to one database: tests give them unique names and
  drop them at the end.
