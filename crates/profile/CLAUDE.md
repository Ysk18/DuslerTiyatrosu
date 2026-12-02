# `profile` crate

Cinema profile (lobby, Coming Soon wall, shelves, custom lists, photo) and the watch diary (logs, ratings, reviews, watchlist, yearly statistics).

- **Plan:** T-07 Cinema Profile, T-08 Watch Diary & Reviews
- **Owner:** @cigdemahmet27
- **Layer:** 2 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity`, `catalog` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** `recommender`

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `profile` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `profile`. Tables: `favorites` (films per user by position from 1; the limit of four is `domain::MAX_FAVORITES`, not a table check), `ratings` (one current rating per user and film, in half stars 1–10), `watchlist` (films a user wants to watch, with the time they were added), `diary_entries` (one row per viewing: date, optional rating, rewatch mark). Every `user_id` references `identity.users` with `ON DELETE CASCADE` (ADR 0020), so deleting an account removes the profile. Planned: lobby_items, lists, list_items, reviews, photos. Migrations: `db/migrations/*_profile_*.sql`.
- Routes: `/api/profiles/*`, `/api/diary/*`, `/api/lists/*`, `/api/watchlist/*`
- Jobs: none
- Events: publishes `RatingLogged` (after commit) whenever a user's rating of a film is set, replaced or removed; nothing is published when nothing changed

## Public API

- `ProfileService::set_favorites(user, &[film])` replaces the ordered list (add, reorder and remove all send the whole list; at most four, no film twice), `favorites(user)` (FR-07.2)
- `ProfileService::rate(user, film, stars)`, `remove_rating`, `rating_of` (FR-08.2)
- `ProfileService::all_ratings()`: every user's ratings in stars, the bulk read for the recommender's matrix
- `ProfileService::ratings_of(&[user])`: the ratings of those users only, for the recommender's fold-in of changed users (an empty slice reads nothing)
- `ProfileService::add_to_watchlist`, `remove_from_watchlist` (both harmless when repeated), `watchlist(user)` newest first (FR-07.5, FR-08.6), `is_on_watchlist`
- `ProfileService::log_film(user, LogFilm)` → entry id (FR-08.1): the rating becomes the current rating unless a newer viewing of the film has a rating (the same rule for `edit_entry`), the film leaves the watchlist, all or nothing; `edit_entry`, `delete_entry` (own entries only, otherwise `NotFound`); `diary(user, year, month)` newest first (FR-08.5). Watch dates are `YYYY-MM-DD` text checked in SQL (no date crate): a real day, at most tomorrow in UTC.
- `ProfileService::watchers(&[film])`: every `(user, film)` pair waiting for those films, for catalog's release reminders (FR-06.7)

Planned:

- Reviews on diary entries (5000 characters, spoiler mark, through `TextScreen`)
- `ProfileService::lobby(viewer, owner)`, shelves and lists
- `stats(user, year)`: top genre, favourite director, total watch time
- `PhotoStore` trait: S3 API, Supabase Storage in production

## Rules for this area

- Every read of another user's data calls `identity` `AccessPolicy::ensure_can_view` first (with its `Scope`).
- Statistics need film metadata: get it with `catalog::CatalogService::summaries`, never by querying `catalog` tables.
- Photos are compressed on the client and size-limited on the server; store only the object key, not the file.
- Display name, bio and reviews go through the `TextScreen` port (`screen.rs`) before they are
  stored. `profile` cannot depend on `moderation` (same layer); `services/api` implements the port
  with the moderation filter (`adapters.rs`). Tests use a fake.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: every profile row needs a real account. `tests/common::new_user(&db)` inserts one
  (switch to `identity::testing::user` once #78 is on `develop`); a test that must log in uses
  `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- Every read of another user's data: `policy.ensure_can_view(viewer, owner, Scope::…)`
  (`Profile`, `Diary`, `Reviews`, `Lists`, `Stats`); lists and feeds use `visible_owners`.
  Confirm with @eemreyazc that these sections match the T-07/T-08 screens (spec §16).
