# The first staging catalogue import: deadlocks and a full pooler

**Where:** `crates/catalog/src/store.rs`, `services/api/src/lib.rs` (`catalog_import_pool`),
`services/api/src/bin/catalog_import.rs`, `docs/deployment.md` step 7 (#207).

## Deadlocks only showed up against Supabase

The first `catalog_import` on staging lost film details with `deadlock detected`. Each film's
details are saved in one transaction, eight at a time (`DETAILS_CONCURRENCY`), and every
transaction upserts the people and providers the film shares with others. They were written in
TMDB's order, so two films with providers `[8, 2]` and `[2, 8]` locked the same rows in opposite
orders. Locally a save takes about a millisecond and the windows never overlapped; over the
network to Supabase they do. `upsert_people` and `upsert_providers` now write in id order
(`in_id_order`), and `tests/initial_import.rs` holds a lock from a second transaction to force the
overlap.

**Rule:** a transaction that upserts rows other transactions also touch writes them in key
order. The film list followed in #217: `upsert_films` (the import) and `save_upcoming_list`
(the hourly upcoming sync) write `catalog.films` in id order too.

## Supabase's Session pooler allows 15 connections

The same run also failed with `EMAXCONNSESSION`: the free plan's Session pooler allows 15
client connections, the running API keeps up to 10, and the import asked for 10 more. The import
now has 4 (`catalog_import_pool`). Eight saves share those 4, so a save can wait for another
film's transaction; the pool waits `CATALOG_IMPORT_ACQUIRE_TIMEOUT` (2 minutes) instead of
sqlx's 30 s, so a slow moment is not counted as a failed film.

**Rule:** a second program on the staging database (an import, `grant_admin`, `psql`) counts
against the same 15, and the API may use up to 10 of them. The sizes are named constants in
`services/api/src/lib.rs`, and `tests/catalog_import_pool.rs` checks that they fit.

## Running it on the server

`/opt/solaris` belongs to `deploy`, so the admin's `cd` fails without `sudo`; and a foreground
`docker compose run` ignores `Ctrl+C` (the program is PID 1 in the container). Step 7 now runs
the import detached with `--name solaris-import`; stop it with `docker stop`, then `docker rm`.
