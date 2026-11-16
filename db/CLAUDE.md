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

## Foreign keys

- **To `catalog.films(id)`: `ON DELETE RESTRICT`.** Catalog never deletes film rows, so an
  accidental delete fails instead of silently removing users' data (issue #49).
- **To `identity.users(id)`:** every user column gets one as soon as identity's tables are on
  `develop`. Until then, list the column in the area's pending follow-up (as in #44, #49) and
  seed only the fixed demo user ids, or adding the key later fails.
  - `ON DELETE CASCADE` for data that belongs to the user (ratings, watchlist, matches, taste
    vectors): deleting the account removes it.
  - `ON DELETE SET NULL` on a nullable column for content other people still see (chat
    messages, removals done by a moderator): the content stays and is shown as written by
    "Deleted user".
  - Whether account deletion removes the `identity.users` row or only marks it is identity's
    decision. If it only marks it, the area cleans up on an event instead (#44).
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
here.
