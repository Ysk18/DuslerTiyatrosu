# `db/`

Schema and sample data. Production database: PostgreSQL 17 on Supabase (see
`docs/decisions/0004-supabase.md`). Owner of schema integrity: @akifdundar.

## Migrations (`db/migrations/`)

- sqlx migrations, applied by the API on startup (and by `yarn db:migrate` / `yarn db:reset`).
- File name: `<UTC timestamp>_<area>_<description>.sql`, e.g.
  `20261110120000_identity_create_users.sql`. The area makes CODEOWNERS route the review.
  Create the timestamp with `date -u +%Y%m%d%H%M%S`.
- Never edit or delete a migration that is on `develop`: other databases already ran it. Fix
  forward with a new migration.
- Each area's tables live in its schema (`CREATE TABLE chat.messages ...`). Schemas are created
  in `20261106000000_kernel_create_schemas.sql`. Never create tables in `public`: on Supabase
  `public` is the schema exposed by the Data API.
- Foreign keys across areas only to `identity.users(id)` and `catalog.films(id)`.
- Prefer `uuid` primary keys generated in Rust (`Uuid::now_v7()`), `timestamptz` for time,
  `citext` for e-mails and usernames, explicit `ON DELETE` behaviour.
- Add the indexes the area's queries need in the same migration.

## Seed data (`db/seed/`)

Plain SQL loaded in file name order by `yarn db:reset` after all migrations, so every member has
the same data. Use numeric prefixes per area (`010_identity_users.sql`, `020_catalog_films.sql`).
Seed demo users with ratings so matching works in the demo (R-05). Demo accounts and their
fixed ids are defined in `010_identity_users.sql` (identity auth spec, section 15); reference
those ids from other seeds. Never put real personal data
here. The seeded accounts share a public password, so `scripts/db-seed.sh` loads only into a
local database; keep it that way (SEC-OPS-07, `db/seed/README.md`).
