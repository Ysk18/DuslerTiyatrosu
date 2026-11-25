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
file into a folder (`store/`, `http/`) when it grows; keep the four roles. In addition:
`tmdb.rs` is the only code that calls TMDB (throttled to 20 requests/s, retries "too many
requests" and server errors, never logs the key) and `jobs.rs` holds the background jobs.
Tests of the jobs mock TMDB with `wiremock` (`tests/initial_import.rs`).

## Owns

- Schema `catalog` (tables: films, film_details, people, credits, genres, providers, film_providers, releases_tr, import_runs). Migrations: `db/migrations/*_catalog_*.sql`.
- Routes: `/api/films/*`, `/api/people/*`, `/api/releases/*`
- Jobs: initial TMDB import (`initial_import`, run once with `yarn catalog:import`), TMDB sync
  (nightly), release reminders (daily → `ReleaseUpcoming`)
- Events: publishes `ReleaseUpcoming`

## Public API

- `popular(limit)`: the most popular released films (at least 100 votes, average 6.0 or more),
  most popular first; the fallback of recommendations (FR-10.4, NFR-22, R-05). `limit` is kept
  between 1 and 100. The thresholds are a product decision (accepted by the product owner in
  #48), not a requirement: change `POPULAR_MIN_VOTES` / `POPULAR_MIN_AVERAGE` in `domain.rs` if
  the catalogue turns out too small for the demo.
- `summaries(&[FilmId])` → `HashMap<FilmId, FilmSummary>`: the batch lookup other areas use
  instead of joining `catalog` tables (FR-05.12). Title, original title, year, poster and genre
  names for every known film; runtime and directors only while the film's details are stored
  (`None` / empty otherwise). Unknown ids are left out. It is not a page view: it does not
  touch `last_viewed_at`.
- Planned: `film(id)`, `person(id)`, `search(query, filters)`.

## Rules for this area

- `FilmId` and `PersonId` are TMDB ids. `catalog.films(id)` is one of the two allowed foreign-key targets for other areas.
- The TMDB access token (`TMDB_ACCESS_TOKEN`, TMDB's API Read Access Token) is server-side
  only and sent as a bearer header, never in a URL. Throttle the importer to TMDB's rate limits and record each run.
- Pages must work from the cache when TMDB is down (reliability NFR): never call TMDB inside a user request.
- Posters and images are served from TMDB's CDN, not stored by us (R-01).
- "Where to watch" defaults to Turkey; hide the section when there is no provider data (R-02).

## Film list and details

- `films` is the film list (~100k films: title, year, poster, genres, votes). It is never
  deleted; search, genre and year filters and film cards read only this table.
- `film_details` holds full details; `credits` and `film_providers` hang off it and go with it
  (`ON DELETE CASCADE`). A film has details exactly when it has a `film_details` row.
- `permanent = true` for the top films, Turkish films and every film the nightly sync adds
  (new and upcoming releases). Any other film gets `permanent = false` details when its page
  is first opened.
- Write a film's details in one transaction and upsert (`ON CONFLICT (film_id) DO UPDATE`),
  so two users opening the same film at once cannot fail or leave half-written details.
- Update `last_viewed_at` at most once a day per film.
- Nightly clean-up: delete `film_details` rows with `NOT permanent` and `last_viewed_at`
  older than 30 days, then delete `people` rows that no longer have any credits.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Film, person and release pages are public: take `Option<Actor>` only where the answer
  depends on the viewer.
