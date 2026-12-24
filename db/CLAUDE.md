# `db/`

Schema and sample data. Production database: PostgreSQL 17 on Supabase (see
`docs/decisions/0004-supabase.md`). Owner of schema integrity: @akifdundar.

## Migrations (`db/migrations/`)

- sqlx migrations. Locally the API applies them on startup (and `yarn db:migrate` / `yarn db:reset`);
  on a server the deploy does, before it starts the new version, with a role of its own (ADR 0033).
- The version that is running keeps serving while a deploy migrates: do not drop or rename what it
  uses in the same deploy. Add first, remove in a later one.
- A new schema goes into `AREAS` (`services/api/src/schema.rs`), or the API has no rights on it.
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

## Foreign keys

- **To `catalog.films(id)`: `ON DELETE RESTRICT`.** Catalog never deletes film rows, so an
  accidental delete fails instead of silently removing users' data (issue #49). One exception:
  catalog's upcoming clean-up deletes films its "Coming Soon" sync added and nobody uses (WBS-6.1,
  design `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md` §5). It relies on
  this rule: a film that a rating, watchlist, diary entry or night points at cannot be deleted,
  so it stays. Never use `CASCADE` or `SET NULL` for a film key, and give every column that
  stores a film id its key; a film id without one is not protected.
- **To `identity.users(id)` (ADR 0020):** deleting an account deletes the user row at once, so
  every user column gets its key in the migration that adds the column, and chooses one of:
  - `ON DELETE CASCADE` for the user's own data (ratings, watchlist, matches, taste vectors,
    chat messages): the database removes it with the account.
  - `ON DELETE SET NULL` on a nullable column, plus a `<column>_name` snapshot of the username,
    for records of what the user did to someone else (report snapshots, `decided_by`,
    `revoked_by`, `suspended_by`). The record stays and reads "<name> (deleted)", so nobody can
    erase evidence by deleting their account. Pair checks follow the name column, not the key:
    `CHECK ((decided_at IS NULL) = (decided_by IS NULL))` would block the delete. Examples:
    `identity.verification_requests`, `moderation.reports`.
    The snapshot is needed only when the name is shown on a screen or kept as evidence (admin
    and moderation decisions). A column that the app only writes and never shows takes
    `SET NULL` without it, and the migration that adds a screen showing the name adds the
    snapshot. Example: chat's `created_by` and `deleted_by` (#78); chat's `removed_by` began the
    same way and got `removed_by_name` with the removed users list that shows it (BG-CHAT-07).
  - `ON DELETE SET NULL` also for a row shared with others that must outlive its creator (a
    chat room, FR-11.7): `CASCADE` would delete it for everyone.
- **Index every user column that gets a foreign key**, in the same migration, unless it is the
  first column of an existing primary key or index. Deleting an account looks up every row that
  points at the user; without an index on, for example, `chat.messages (author_id)`, that is a
  scan of the whole table. This includes columns like `removed_by`, `created_by` and
  `deleted_by`.

## Functions

- Write `SET search_path = ''` on every function and name everything with its schema
  (`chat.rooms`, `pg_catalog.to_char`). Then no object created later in another schema can take
  the place of one the function uses, and Supabase's database linter stays quiet.
- Keep the default `SECURITY INVOKER`; `SECURITY DEFINER` needs a review by the `db/` owner.
- Mark volatility honestly (`IMMUTABLE` only when the result can never change for the same
  input). A wrong `IMMUTABLE` on a function used in an index can give wrong query results.

## Seed data (`db/seed/`)

Plain SQL loaded in file name order by `yarn db:reset` after all migrations, so every member has
the same data. Use numeric prefixes per area (`010_identity_users.sql`, `020_catalog_films.sql`).
Seed demo users with ratings so matching works in the demo (R-05). Demo accounts and their
fixed ids are defined in `010_identity_users.sql` (identity auth spec, section 15); reference
those ids from other seeds. Never put real personal data
here. The seeded accounts share a public password, so `scripts/db-seed.sh` loads only into a
local database; keep it that way (SEC-OPS-07, `db/seed/README.md`).
