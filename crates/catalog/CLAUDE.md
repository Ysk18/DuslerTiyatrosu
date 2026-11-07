# `catalog` crate

Films, people, credits, watch providers and Turkish release dates, imported from TMDB and cached.

- **Plan:** T-05 Film Database & Where to Watch, T-06 Upcoming Releases
- **Owner:** @akifdundar
- **Layer:** 1 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** `profile`, `recommender`, `screenings`

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `catalog` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `catalog` (planned tables: films, people, credits, genres, film_genres, providers, film_providers, releases_tr, import_runs). Migrations: `db/migrations/*_catalog_*.sql`.
- Routes: `/api/films/*`, `/api/people/*`, `/api/releases/*`
- Jobs: TMDB sync (nightly), release reminders (daily → `ReleaseUpcoming`)
- Events: publishes `ReleaseUpcoming`

## Public API (planned)

- `CatalogService::film(id)`, `person(id)`, `search(query, filters)`
- `summaries(&[FilmId])`: batch lookup other areas use instead of joining `catalog` tables
- `popular(limit)`: fallback for recommendations (R-05)

## Rules for this area

- `FilmId` and `PersonId` are TMDB ids. `catalog.films(id)` is one of the two allowed foreign-key targets for other areas.
- The TMDB key (`TMDB_API_KEY`) is server-side only. Throttle the importer to TMDB's rate limits and record each run.
- Pages must work from the cache when TMDB is down (reliability NFR): never call TMDB inside a user request.
- Posters and images are served from TMDB's CDN, not stored by us (R-01).
- "Where to watch" defaults to Turkey; hide the section when there is no provider data (R-02).

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Film, person and release pages are public: take `Option<Actor>` only where the answer
  depends on the viewer.
