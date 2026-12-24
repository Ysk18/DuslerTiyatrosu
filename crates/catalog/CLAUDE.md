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

- Schema `catalog` (tables: films, film_details, people, credits, genres, providers, film_providers, releases_tr, import_runs, upcoming_films, release_reminders, person_films). Migrations: `db/migrations/*_catalog_*.sql`.
- Routes: `/api/films/*`, `/api/people/*`, `/api/releases/*`
- Jobs: initial TMDB import (`initial_import`, run once with `yarn catalog:import`); upcoming
  sync (`upcoming_sync`, once a day through `CatalogService::sync_upcoming_if_due`, checked every
  hour by `services/api`): tonight's "Coming Soon" list (the 50 most popular Turkish theatrical
  releases and the world's 50 most popular films of the next 30 days), a refresh of every
  tracked film, then `upcoming_cleanup` (films it added and nobody uses: 7 days off the list
  before their release, or 30 days after it; SEC-CAT-04) (design
  `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md`);
  release reminders (`publish_release_reminders`, every hour → one `ReleaseUpcoming` per film
  on its release day, `catalog.release_reminders`); details clean-up
  (`evict_unviewed_details`, every hour through `CatalogService::evict_unviewed_details`;
  see "Film list and details"); general nightly TMDB sync (planned)
- Events: publishes `ReleaseUpcoming`

## Public API

- `popular(limit)`: the most popular released films (at least 100 votes, average 6.0 or more),
  most popular first; the fallback of recommendations (FR-10.4, NFR-22, R-05). `limit` is kept
  between 1 and 100. The thresholds are a product decision (accepted by the product owner in
  #48), not a requirement: change `POPULAR_MIN_VOTES` / `POPULAR_MIN_AVERAGE` in `domain.rs` if
  the catalogue turns out too small for the demo.
- `upcoming_release(FilmId, today)` → the release still ahead, or `None`; profile refuses a log or
  a rating of a film that is not released anywhere yet.
- `summaries(&[FilmId])` → `HashMap<FilmId, FilmSummary>`: the batch lookup other areas use
  instead of joining `catalog` tables (FR-05.12). Title, original title, year, poster and genre
  names for every known film; runtime and directors only while the film's details are stored
  (`None` / empty otherwise); `release_date` and `turkish_date` by `domain::release_date` (BG-CAT-01).
  Unknown ids are left out. It is not a page view: it does not touch `last_viewed_at`. The film
  page's `upcoming` (BG-CAT-01) is `domain::is_upcoming(release_date, today_in_istanbul())`,
  computed in `http.rs` only: a release today is not upcoming.
- `release_dates(&[FilmId])` → `HashMap<FilmId, ReleaseDate>` (BG-CAT-12, for profile's film
  cards and watchlist): the Turkish date when known, else TMDB's primary date, by
  `domain::release_date`, the one rule for it. Films with neither date and unknown ids are left
  out. At most 1000 ids per call (`domain::BATCH_MAX_FILMS`, `Validation` above). Whether a film
  is unreleased is the caller's comparison with `today_in_istanbul()`.
- `platform_links(&[FilmId], country)` → `HashMap<FilmId, Vec<PlatformLink>>` (BG-CAT-13, for
  screenings): "Where to watch" of many films in one query, the same entries as the film page.
  `None` is `TR`; the caller passes the viewer's country. Films with nothing to show there are left
  out. At most 1000 films per call. Never fetches from TMDB.
- Film API (WBS-5.2, design `docs/superpowers/specs/2026-11-21-catalog-film-api-design.md`):
  `search_films(query pairs)`, `search_people(text, role)`, `genres()`, `film_page(id, country, client)`,
  `person_page(id, client)`, behind the public routes `GET /api/films`, `/api/films/{id}`,
  `/api/people`, `/api/people/{id}`, `/api/genres`. "Where to watch" shows only Netflix, Prime
  Video, Disney+, Apple TV, HBO Max and MUBI, in that order (`domain::Platform`): one entry per
  platform with a search link, how it is offered (`kinds`: stream, rent, buy; TMDB's free and ads
  count as stream) and the logo of its main provider (`logo_path`, the lowest display priority;
  BG-CAT-08). The clients group by `kinds`. The country comes from the client (`?country=`, default
  `TR`); identity stores each user's country (#75).
  Film cards carry their directors from the stored credits (empty without details; BG-CAT-02).
  `GET /api/films` takes `sort` (`relevance` default, `newest`, `rating` = TMDB's average; the
  `ORDER BY` is picked from the closed `FilmSort`, `store::film_order`) and `genre_match` (`any`
  default, the design's any-of; `all`), and answers `total`, a `count(*)` with the same `WHERE`, run after the page in the same search place
  (BG-CAT-03, -04). `GET /api/people?role=director|actor` keeps people with such a credit
  (BG-CAT-05). The person page has TMDB's `known_for_department` (BG-CAT-06).
  The person page's filmography (BG-CAT-07) is every film of the list a stored credit or TMDB's
  `movie_credits` names: the one on-demand person fetch asks for both
  (`append_to_response=movie_credits`), keeps only films already in `films` (the list never grows
  from a person page) and replaces the person's `person_films` rows with the biography in one
  transaction (`store::save_person_page`, at most 1000 rows); it is fetched again after 30 days
  (`people.filmography_fetched_at`). The director/actor filters of both searches read
  `person_films` too.
- Searches (SR-26): one character matches a whole title or name, two the start of a word, more
  anywhere (`domain::search_patterns`). Run a search query through `CatalogService::search`: at
  most `MAX_CONCURRENT_SEARCHES` (3) at once, `429` after `SEARCH_WAIT` (2 s). The budget per
  address is in `services/api/src/limits.rs` (`SEARCH_ROUTES`).
- "Coming Soon" (WBS-6.1): `upcoming(query pairs, today)` behind the public route
  `GET /api/releases/upcoming?genre=&page=`: tonight's list from today (Istanbul,
  `today_in_istanbul()`) on, by the Turkish date when known (`turkish_date`), else the primary
  date, month by month (Turkish dates first in each, then nearest first), 20 per page;
  `upcoming_genres(today)` behind `GET /api/releases/upcoming/genres`: the genres it has films for. Reads only the database (NFR-21).
- `CatalogService::with_events(bus)`: `services/api` passes the shared `EventBus`, so other
  areas receive `ReleaseUpcoming`; catalog decides only when a reminder is due (FR-06.7), the
  watchlist (profile) and the notification (notification) are not catalog's.
- `CatalogService::with_text_screen(screen)`: the port `FilmTextScreen`, which `services/api`
  implements with moderation's filter. The upcoming sync neither lists a film it refuses nor
  stores the text (SEC-CAT-06); `AnyText`, the default, refuses nothing (tests).
- `CatalogService::with_tmdb(client, OnDemandFetch)` turns on the on-demand fetches;
  `services/api/src/main.rs` does it when `TMDB_ACCESS_TOKEN` is set.
- `FetchClient`: who opens a page, for their share of those fetches. `services/api/src/limits.rs`
  adds it to every request, keyed like the per-IP budget (catalog cannot use identity's
  `ClientIp`, same layer); without it every caller counts as one client.

## Rules for this area

- `FilmId` and `PersonId` are TMDB ids. `catalog.films(id)` is one of the two allowed foreign-key targets for other areas.
- The TMDB access token (`TMDB_ACCESS_TOKEN`, TMDB's API Read Access Token) is server-side
  only and sent as a bearer header, never in a URL. Throttle the importer to TMDB's rate limits and record each run.
- Pages must work from the cache when TMDB is down (NFR-21). The only TMDB calls inside a
  user request are the on-demand fetches of FR-05.14 (a film's details, a person's biography and
  filmography),
  for ids already in the catalogue, cut off after `OnDemandFetch::timeout` and limited to
  `OnDemandFetch::per_minute` (30) for all users together and `per_client` (10) for one client
  (SEC-CAT-01). When they fail the page
  shows what is stored, never an error, and does not repeat the fetch before
  `details_retry_at` (films and people): 10 minutes later, or a day later when TMDB does not
  know the id.
- Posters and images are served from TMDB's CDN, not stored by us (R-01).
- "Where to watch" defaults to Turkey; hide the section when there is no provider data (R-02).

## Film list and details

- `films` is the film list (~100k films: title, year, poster, genres, votes). It is never
  deleted, with one exception: a film the upcoming sync added (`upcoming_films.added_by_sync`)
  that left "Coming Soon" and that nobody uses (design
  `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md` §5). Every other
  area's key to `films` is `ON DELETE RESTRICT`, so a used film cannot be deleted. Search,
  genre and year filters and film cards read only this table.
- `film_details` holds full details; `credits` and `film_providers` hang off it and go with it
  (`ON DELETE CASCADE`). A film has details exactly when it has a `film_details` row.
- `permanent = true` for the top films, Turkish films and every film the nightly sync adds
  (new and upcoming releases). Any other film gets `permanent = false` details when its page
  is first opened.
- Write a film's details in one transaction and upsert (`ON CONFLICT (film_id) DO UPDATE`),
  so two users opening the same film at once cannot fail or leave half-written details.
- Rows shared by several writers (films, people, providers) are upserted in id order
  (`store::in_id_order`): the import, the upcoming sync and the detail saves run at once, and
  two writers locking the same rows in opposite orders deadlock (dev log 2026-12-09).
- Update `last_viewed_at` at most once a day per film.
- Details clean-up (`jobs::evict_unviewed_details`, every hour; SR-11): trim `film_details`
  rows with `NOT permanent` and `last_viewed_at` older than `DETAILS_KEEP_DAYS` (30), and the ones
  viewed longest ago while more than `MAX_ON_DEMAND_DETAILS` (10,000) are stored, 500 films
  per transaction, then delete the `people` rows those films' credits named that have no credits
  or `person_films` rows left (the upcoming clean-up does the same; `person_films` goes with its
  film). Trimming (`trimmed = true`) deletes the texts, providers and credits but keeps the runtime
  and the directors, which `summaries` gives other areas. The film row stays; its page fetches the details again when opened.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Film, person and release pages are public: take `Option<Actor>` only where the answer
  depends on the viewer.
