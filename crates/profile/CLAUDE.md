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

- Schema `profile` (planned tables: lobby_items, shelves, lists, list_items, diary_entries, ratings, reviews, watchlist, photos). Migrations: `db/migrations/*_profile_*.sql`.
- Routes: `/api/profiles/*`, `/api/diary/*`, `/api/lists/*`, `/api/watchlist/*`
- Jobs: none
- Events: publishes `RatingLogged` (after commit)

## Public API (planned)

- `DiaryService::log(actor, film, rating, review)`, watchlist add/remove
- `ProfileService::lobby(viewer, owner)`, shelves and lists
- `stats(user, year)`: top genre, favourite director, total watch time
- `RatingsReader::all()`: bulk read for the recommender's matrix
- `PhotoStore` trait: S3 API, Supabase Storage in production

## Rules for this area

- Every read of another user's data calls `identity` `AccessPolicy::ensure_can_view` first.
- Statistics need film metadata: get it with `catalog::CatalogService::summaries`, never by querying `catalog` tables.
- Photos are compressed on the client and size-limited on the server; store only the object key, not the file.
- Reviews go through `moderation`'s filter before they are stored.
