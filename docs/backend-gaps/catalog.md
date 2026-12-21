# Backend gaps: discovery (catalog, plus the profile and screenings rows of Discovery)

Source: section "Discovery (W-/M-HOME-01, SEARCH-01..02, FILM-01, PERSON-01, SOON-01)" of
the gap list (`backend-gaps-source.md`, kept with the frontend rebuild, not in this repository), plus the coordinator's scope update (more "Where to watch" countries and
the catalogue language UI-052/053 are in scope). Code base: `main` 160fb382
(this branch's base).

Owners:

- `catalog` items (BG-CAT-01 … BG-CAT-10, BG-CAT-12, BG-CAT-13): **@akifdundar**. Read
  `crates/catalog/CLAUDE.md` (TMDB only through `tmdb.rs`; pages work from the cache; on-demand fetches
  within `OnDemandFetch`; shared rows upserted in id order; never delete film rows except the upcoming
  clean-up).
- `screenings` item BG-CAT-11 (documentation only): **@itu-itis23-ciftcia22**.
- The Discovery rows whose data is profile's or screenings' are specified by the other writers (see
  "Rows of the Discovery section specified by other writers" near the end): BG-PROF-08, BG-PROF-09,
  BG-PROF-17, BG-PROF-18, BG-SCR-01.
- More "Where to watch" countries: specified as **BG-ID-07** in `identity.md` (the list is identity's;
  catalog already stores every country, one catalog test is added there).

> **Reconciled 2026-12-16 (coordinator).** Decision 4 accepts BG-CAT-08 (note it in §3 of the film-api
> design spec in the same PR). Decision 5 puts the one-off `catalog:relanguage` run into
> `docs/deployment.md`. BG-CAT-13 takes up to 1000 films (a Movie Night page can name 220) and its
> caller passes the viewer's country (plan decision R4; not a coordinator decision, as an earlier draft
> said). BG-CAT-07 also guards the existing people clean-up of `upcoming_cleanup`. Migrations have
> fixed names. Test paths: Coming Soon tests are in `upcoming_list.rs`, clean-up tests in
> `upcoming_cleanup.rs`.

> **Builder check 2026-12-16.** BG-CAT-09 is split: its migration, `LANGUAGE` and the writers'
> `text_language` come first; its relanguage job comes after BG-CAT-07, whose
> `people.filmography_fetched_at` it resets (step 5 is now in BG-CAT-07's PR order). The one contract
> diff allowed in catalog is BG-CAT-09's `PersonPageDto.biography` doc. After BG-CAT-07 the
> `director` / `actor` film filters also read `person_films` (BG-CAT-05/07). BG-ID-07's catalog test is
> on the catalog branch. Tests of parsing the contract stage already made real (`sort`, `genre_match`,
> `role`, the MUBI search URL) are "green by placeholder" (README test-first rule).

Commit types: every item is `feat(<crate>): …` except BG-CAT-10 (`fix(catalog): …`: the review found
Coming Soon burying Turkish releases, a defect against FR-06) and BG-CAT-11 (`docs(screenings): …`). Cite
frame and finding ids, e.g. `feat(catalog): release date and upcoming flag on the film page (UI-044,
W-FILM-01, M-FILM-01)`.

## Items

| Id        | What                                                      | Crate · owner                      | Frames                                                                     | Findings               |
| --------- | --------------------------------------------------------- | ---------------------------------- | -------------------------------------------------------------------------- | ---------------------- |
| BG-CAT-01 | Release date and `upcoming` on the film page              | catalog · @akifdundar              | W-FILM-01, M-FILM-01 `.upcoming`                                           | UI-044                 |
| BG-CAT-02 | Directors on film cards                                   | catalog · @akifdundar              | W-SEARCH-02, M-SEARCH-02 list rows                                         | none given             |
| BG-CAT-03 | Search sort and total count                               | catalog · @akifdundar              | W-SEARCH-02, M-SEARCH-01 ("Show 1,284 films")                              | none given             |
| BG-CAT-04 | Genre filter "any of"                                     | catalog · @akifdundar              | W-SEARCH-02 filter panel, M-SEARCH-01 sheet                                | UI-117                 |
| BG-CAT-05 | Role filter on `/api/people`                              | catalog · @akifdundar              | M-SEARCH-01 `.director-picker`, W-SEARCH-02 pickers                        | UI-047                 |
| BG-CAT-06 | Known-for department on the person page                   | catalog · @akifdundar              | W-PERSON-01, M-PERSON-01                                                   | UI-112 (part)          |
| BG-CAT-07 | Full filmography of a person                              | catalog · @akifdundar              | W-PERSON-01, M-PERSON-01                                                   | UI-113                 |
| BG-CAT-08 | Stream / rent / buy, logo, and MUBI                       | catalog · @akifdundar              | W-FILM-01, M-FILM-01 `.where-to-watch-tapped-mubi`, M-NIGHT-04, W-NIGHT-05 | none given             |
| BG-CAT-09 | Catalogue in English (title, overview, genres, biography) | catalog · @akifdundar              | W/M-FILM-01, PERSON-01, SOON-01, SEARCH-02                                 | UI-052                 |
| BG-CAT-10 | Coming Soon: Turkish dates first within a day             | catalog · @akifdundar              | W-SOON-01, M-SOON-01                                                       | UI-053                 |
| BG-CAT-11 | `MovieNight.ends_at` guarantee (documentation)            | screenings · @itu-itis23-ciftcia22 | W-HOME-01 `.day-of-the-event`, M-HOME-01                                   | none given             |
| BG-CAT-12 | `CatalogService::release_dates` for profile               | catalog · @akifdundar              | W-PROFILE-05, M-PROFILE-02 (via BG-PROF-04/05)                             | none of its own        |
| BG-CAT-13 | `CatalogService::platform_links` for many films           | catalog · @akifdundar              | M-NIGHT-04, W-NIGHT-04/05 (via BG-SCR-07)                                  | UI-021 (via BG-SCR-07) |

---

## BG-CAT-01 · Release date and `upcoming` on the film page

**Frames:** W-FILM-01, M-FILM-01 `.upcoming` ("Releases in Turkey on 12 Dec 2026"). **Findings:** UI-044.
**Owner:** @akifdundar.

**Contract.** `FilmInfoDto` (`crates/catalog/src/http.rs`) gets three fields; `FilmSummary` gets
`release_date: Option<time::Date>` and `turkish_date: bool` (the summary is the source of
`FilmInfoDto`; `summaries()` callers in other crates are unaffected by new fields):

```rust
/// `YYYY-MM-DD`: the Turkish release date when known, else TMDB's primary date; `null` when TMDB
/// has neither. Same rule as Coming Soon.
#[schema(format = Date)]
release_date: Option<String>,
/// `release_date` is the Turkish release date (else show "worldwide date").
turkish_date: bool,
/// `release_date` is after today in Istanbul: show the "Releases in Turkey on …" banner.
upcoming: bool,
```

**Behaviour.** `store::film_summaries` adds `coalesce(r.release_date, f.release_date)` and
`r.release_date IS NOT NULL` with `LEFT JOIN catalog.releases_tr r ON r.film_id = f.id`.
`upcoming = domain::is_upcoming(film.release_date, jobs::today_in_istanbul())` (a release today is not
upcoming: Coming Soon lists it, but it is out); `upcoming` is false for `null`. Compute it where the
placeholder is, in `From<FilmPage> for FilmPageDto` (`http.rs`); do not add a field to the public
`FilmPage` or `FilmSummary` for it (a shape change).
Logging an unreleased film stays allowed by the server (profile rule, not changed here); the client may
show the banner and still offer Log.

**Access.** Public.

**Data.** None (reads `releases_tr`).

**Tests.** `crates/catalog/tests/film_api.rs`: `film_page_uses_turkish_date_when_known`,
`film_page_falls_back_to_primary_date`, `upcoming_is_false_on_release_day_and_after`,
`no_date_is_null_and_not_upcoming`. Domain: a pure `pub fn is_upcoming(date: Option<Date>, today: Date) -> bool` with a unit test.

**Contract placeholder.** `release_date: None, turkish_date: false, upcoming: false`.

**Frontend use.** FILM-01 shows the banner under the title when `upcoming`, with `release_date`.

---

## BG-CAT-02 · Directors on film cards

**Frames:** W-SEARCH-02, M-SEARCH-02 list rows ("2023 · Nuri Bilge Ceylan"). **Findings:** none given.
**Owner:** @akifdundar.

**Contract.** `FilmCardDto` gets `directors: Vec<DirectorDto>` ("In credit order; empty when the film's
details are not stored"). `domain::FilmCard` gets `directors: Vec<Director>`. Every route that returns
`FilmCardDto` fills it: `GET /api/films`, `GET /api/people/{id}` (`directed`, `acted`).

**Behaviour.** Add to `CARD_COLUMNS` the same `LEFT JOIN LATERAL` director aggregate `film_summaries`
uses (`credits` with `kind = 'crew' AND job = 'Director'`, ordered by `position, p.id`), returning two
arrays. `store::CardRow` and `ActedRow` grow by those two columns; switch both to a
`#[derive(sqlx::FromRow)] struct CardRow` to stop the tuple growing. Bounded: ≤ 20 rows per search page,
≤ 300 per filmography group; the lateral uses `credits_film_idx (film_id, kind, position)`.

**Tests.** `film_api.rs`: `search_cards_carry_directors_when_details_stored`,
`search_cards_have_empty_directors_without_details`, `person_page_cards_carry_directors`.

**Contract placeholder.** `directors: vec![]`.

**Frontend use.** SEARCH-02 list view shows `year · first director's name`.

---

## BG-CAT-03 · Search sort and total count

**Frames:** W-SEARCH-02 (Sort: Relevance), M-SEARCH-01 filters sheet ("Show 1,284 films" updates live),
W-SEARCH-02 "12 FILMS". **Findings:** none given. **Owner:** @akifdundar.

**Contract.** `GET /api/films` gets `sort` and the answer a `total`:

```
("sort" = Option<String>, Query, description = "`relevance` (default), `newest` or `rating`")
```

```rust
// FilmCardsDto
/// Films matching the search and filters, all pages together (only the first 50 pages can be read).
total: u64,
```

`domain::FilmSearch` gets `sort: FilmSort` with `pub enum FilmSort { Relevance, Newest, Rating }`;
an unknown value → `Validation("sort must be relevance, newest or rating")`.

**Behaviour.**

- `relevance`: today's order (with text: substring match, then trigram similarity, then popularity;
  without text: popularity), then `f.id`.
- `newest`: `f.release_date DESC NULLS LAST, f.popularity DESC, f.id`.
- `rating`: TMDB's average, the only rating catalog holds (Solaris averages are profile's and per-film;
  sorting 100k films by them would need a join across areas): `f.vote_average DESC, f.vote_count DESC,
f.id`. The text filter still applies.
- `total`: a second query `SELECT count(*)` with the same `WHERE` (no `ORDER`/`LIMIT`) in
  `store::count_films(db, &FilmSearchRows)`. Run both in one `tokio::try_join!`. Computed on every page.
  The ORDER BY is chosen from a closed enum (`match` to a constant string), never from input text
  (keep `AssertSqlSafe` on constants only).

**Tests.** Domain: `film_search_reads_sort`, `unknown_sort_is_422`. `film_api.rs`:
`newest_orders_by_release_date`, `rating_orders_by_vote_average`, `total_counts_all_pages`
(25 matches → page 1 has 20 cards and `total` 25), `total_respects_filters`.

**Contract placeholder.** `total: 0`; `sort` parsed and ignored.

**Frontend use.** SEARCH-02 sort menu passes `sort`; the count line and "Show N films" read `total`.

---

## BG-CAT-04 · Genre filter "any of"

**Frames:** W-SEARCH-02 filter panel and M-SEARCH-01 sheet ("GENRE · ANY OF"). **Findings:** UI-117.
**Owner:** @akifdundar.

**Contract.** `GET /api/films` gets
`("genre_match" = Option<String>, Query, description = "`any`or`all` (default): how several genres combine")`.
`FilmSearch.genre_match: GenreMatch { Any, All }`. Default stays `all` so existing clients keep their
meaning; the rebuilt clients send `any`.

**Behaviour.** SQL: `(cardinality($3::integer[]) = 0 OR CASE WHEN $10 THEN f.genre_ids && $3 ELSE
f.genre_ids @> $3 END)` (`$10` = `genre_match == Any`). `films_genre_ids_idx` (GIN) serves both operators.

**Tests.** Domain: `genre_match_defaults_to_all`, `unknown_genre_match_is_422`. `film_api.rs`:
`any_returns_films_with_either_genre`, `all_returns_films_with_both`, `no_genre_means_no_filter_for_any`.

**Contract placeholder.** Parameter parsed, ignored.

**Frontend use.** The genre chips send `genre=…&genre_match=any`.

---

## BG-CAT-05 · Role filter on `/api/people`

**Frames:** M-SEARCH-01 `.director-picker`, W-SEARCH-02 Director / Actor pickers. **Findings:** UI-047
(server part: the pickers suggest any person). **Owner:** @akifdundar.

**Contract.** `GET /api/people` gets
`("role" = Option<String>, Query, description = "`director`or`actor`: only people with such a credit")`.
`service::search_people(text, role: Option<PersonRole>)`, `pub enum PersonRole { Director, Actor }`;
unknown → `Validation("role must be director or actor")`.

**Behaviour.** `director`: `EXISTS (SELECT 1 FROM catalog.credits c WHERE c.person_id = p.id AND c.kind =
'crew' AND c.job = 'Director')`, plus (after BG-CAT-07) `OR EXISTS (… catalog.person_films … role =
'director')`. `actor`: the same with `kind = 'cast'` / `role = 'cast'`. Ordering and the limit of 20 unchanged.
The `director` / `actor` filters of `GET /api/films` follow the same rule after BG-CAT-07 (see there),
so a person the picker suggests also finds their films.
`credits_person_idx (person_id, film_id)` serves the EXISTS.

**Tests.** `film_api.rs`: `director_role_leaves_out_actors`, `actor_role_leaves_out_directors`,
`no_role_lists_everyone`, `unknown_role_is_422`.

**Contract placeholder.** Parameter parsed, ignored.

**Frontend use.** The Director picker sends `role=director`, the Actor picker `role=actor`.

---

## BG-CAT-06 · Known-for department on the person page

**Frames:** W-PERSON-01, M-PERSON-01 (role line under the name). **Findings:** UI-112 (the part that is
catalog's). **Owner:** @akifdundar.

**Contract.** `PersonPageDto.known_for_department: Option<String>` ("TMDB's department, for example
`Directing` or `Acting`; `null` when TMDB gives none"). `PersonPage` gets the same field; `store::person`
selects `known_for_department` (the column exists).

**Tests.** `film_api.rs`: `person_page_has_known_for_department`.

**Contract placeholder.** `None`.

**Frontend use.** PERSON-01 shows "Director" / "Actor" from it instead of guessing from the credit lists.

---

## BG-CAT-07 · Full filmography of a person

**Frames:** W-PERSON-01, M-PERSON-01. **Findings:** UI-113. **Owner:** @akifdundar.

**Problem.** Credits are stored only with a film's details (`catalog.credits` hangs off `film_details`),
so the filmography lists only films whose details happen to be stored, although most of the person's
films are in the film list (`catalog.films`, ~100k).

**Decision.** Store each person's film credits from TMDB's `movie_credits`, fetched in the call the
person page already makes, and list every credited film **that is in the film list**. Films below the
catalogue's entry rule (FR-05.13) are not added: the film list does not grow from person pages.

**Contract.** No DTO change (the `directed` / `acted` lists get longer). Update the `PersonPageDto` doc:
"The filmography lists every film of the catalogue the person directed or acted in, newest first, at most
300 each".

**Behaviour.**

- `tmdb.rs`: `person()` asks `/person/{id}?append_to_response=movie_credits` (one request, as now).
  `PersonDetails` gets `movie_credits: MovieCredits { cast: Vec<{ id: i64, character: Option<String> }>,
crew: Vec<{ id: i64, job: String }> }` (`#[serde(default)]`).
- `fetch_person_details` stores biography and dates as now and, in the same transaction,
  `store::replace_person_films(tx, person, &[(film_id, role, character)])`: delete the person's rows,
  insert `cast` entries and `crew` entries with `job == "Director"` whose `film_id` exists in
  `catalog.films` (`INSERT … SELECT … FROM UNNEST(…) JOIN catalog.films f ON f.id = t.film_id ON CONFLICT
DO NOTHING`), at most 1000 rows per person (TMDB order). Sets `people.filmography_fetched_at = now()`.
- Refetch: the page fetches when `details_fetched_at IS NULL` **or** `filmography_fetched_at IS NULL` or
  older than 30 days, inside the existing `OnDemandFetch` budget and timeout. When the fetch is not
  possible, the page shows what is stored (NFR-21).
- `person_directed` / `person_acted`: films where a `credits` row **or** a `person_films` row says so
  (`EXISTS … UNION`-style `WHERE EXISTS (credits …) OR EXISTS (person_films …)`), character from credits
  first, else from `person_films`; order and limit unchanged. (`store::save_person_details` takes the
  pool today; give it a transaction so both writes commit together.)
- The `director` (`$6`) and `actor` (`$7`) filters of `store::search_films` (`GET /api/films`) read the
  same two sources: `EXISTS (credits …) OR EXISTS (SELECT 1 FROM catalog.person_films pf WHERE
pf.film_id = f.id AND pf.person_id = $6 AND pf.role = 'director')` (`'cast'` for `$7`), so a person
  BG-CAT-05's picker suggests also finds their films. Test in `film_api.rs`:
  `director_filter_finds_films_known_only_from_person_films`.
- The upcoming clean-up may delete a sync-added film: `person_films.film_id` is `ON DELETE CASCADE` inside
  catalog (like `film_details`), so the clean-up is not blocked; the next refetch adds it back if it
  returns to the catalogue. This is not against `db/CLAUDE.md`'s "never `CASCADE` for a film key": that
  rule protects other areas' data, and catalog's own tables already cascade from `catalog.films`
  (`film_details`, `releases_tr` in `20261109153903_catalog_create_tables.sql`).
- The existing people clean-up inside `store`'s upcoming clean-up (`DELETE FROM catalog.people p WHERE
p.id = ANY($1) AND NOT EXISTS (credits …)`, after a film is deleted) would now cascade away the
  person's other `person_films` rows. Add `AND NOT EXISTS (SELECT 1 FROM catalog.person_films pf WHERE
pf.person_id = p.id)` to it. The planned nightly people clean-up ("people without credits") follows
  the same rule; write it into `crates/catalog/CLAUDE.md`.

**Data.** Migration `db/migrations/20261216130200_catalog_create_person_films.sql` (fixed name, plan order 3):

```sql
-- A person's films from TMDB's movie_credits (person page, UI-113): every credited film that is in
-- catalog.films, not only films with stored details. Replaced on each person fetch.
CREATE TABLE catalog.person_films (
    person_id bigint NOT NULL REFERENCES catalog.people (id) ON DELETE CASCADE,
    film_id   bigint NOT NULL REFERENCES catalog.films (id) ON DELETE CASCADE,
    role      text   NOT NULL CHECK (role IN ('director', 'cast')),
    character text,
    CHECK (role = 'cast' OR character IS NULL),
    PRIMARY KEY (person_id, role, film_id)
);
-- The upcoming clean-up deletes films; the cascade looks rows up by film.
CREATE INDEX person_films_film_idx ON catalog.person_films (film_id);
-- NULL: not fetched yet; refetched after 30 days.
ALTER TABLE catalog.people ADD COLUMN filmography_fetched_at timestamptz;
```

Backfill: none needed; `filmography_fetched_at` is `NULL` for everyone, so each person page fetches its
filmography on its next opening (within the shared per-minute budget).

**Tests.** `crates/catalog/tests/person_page.rs` (wiremock TMDB): `filmography_lists_catalogue_films_without_details`;
`films_outside_the_catalogue_are_left_out`; `refetch_after_30_days`; `tmdb_down_shows_stored_filmography`;
`upcoming_cleanup_still_deletes_a_film_with_person_films`; `crates/catalog/tests/upcoming_cleanup.rs`:
`cleanup_keeps_a_person_who_still_has_person_films`. Schema test (`crates/catalog/tests/person_page.rs`,
a plain insert that must fail): `person_films_character_only_for_cast`.

**Then BG-CAT-09's relanguage job** (its "Relanguage job" part below), now that
`filmography_fetched_at` exists: step 5 resets it. Same PR as BG-CAT-07.

**Contract placeholder.** Nothing (no DTO change).

**Frontend use.** PERSON-01 lists the longer filmography; the "once one of them has been opened" copy goes.

---

## BG-CAT-08 · Stream / rent / buy, logo, and MUBI

**Frames:** W-FILM-01 (Where to watch grouped STREAM / RENT / BUY, logo tiles), M-FILM-01
`.where-to-watch-tapped-mubi`, M-NIGHT-04 ("on MUBI in Turkey"), W-NIGHT-05 (MUBI logo). **Findings:** none
given. **Owner:** @akifdundar. Commit type `feat(catalog)`.

**Note.** This reverses one decision of `docs/superpowers/specs/2026-11-21-catalog-film-api-design.md` §3
("no grouping into stream, rent and buy"). Accepted by decision 4: in the same PR, note in that §3 that the
grouping is back (FR-05.7 met again) and that MUBI joined the list. MUBI joins the platform list (decided
by the coordinator). Other providers in the frame (Google Play) stay out: no source row asks for them.

**Contract.**

- `domain::Platform` gets `Mubi`, appended last to `Platform::ALL` (icon order: Netflix, Prime Video,
  Disney+, Apple TV, HBO Max, MUBI); `key()` = `"mubi"`, `name()` = `"MUBI"`, `search_url` base
  `"https://mubi.com/search/films?query="` (check by hand on the website, as the Disney+ and HBO Max templates
  were). `from_provider_name`: `name == "mubi"` (after the existing lowercase/trim; "MUBI Amazon Channel" stays
  out through the existing `channel` rule). Update the `PlatformDto.key` doc to list `mubi`.
- `domain::PlatformLink` gets `kinds: Vec<WatchKind>` and `logo_path: Option<String>`; `pub enum WatchKind
{ Stream, Rent, Buy }` lives in `domain.rs` (derive `Serialize`, `ToSchema`, `snake_case`) and is
  re-exported from `lib.rs`.
- `PlatformDto` gets:

```rust
/// How the film is offered on this platform in the country, in the order stream, rent, buy; at
/// least one. Group the icons by it (a platform can appear in several groups).
kinds: Vec<WatchKind>,
/// TMDB logo path (`/abc.png`) of the platform's main provider in this country; `null`: use the
/// client's own icon for `key`.
logo_path: Option<String>,
```

**Behaviour.** `store::film_provider_names` becomes `film_providers(db, film, country) ->
Vec<ProviderOffer { name, kind, logo_path, display_priority, provider_id }>` (no `DISTINCT` on name).
`domain::platform_links(offers, title)` groups by `Platform`: `kinds` = the distinct kinds of the
providers that map to it, each `ProviderKind` mapped to the public `WatchKind` (same three variants;
`ProviderKind` stays the importer's internal type), ordered Stream, Rent, Buy; `logo_path` = the logo of the mapped provider with the
lowest `display_priority` (ties: lowest provider id). Platforms stay in `Platform::ALL` order. "free" and
"ads" already map to `stream` (`ProviderKind::from_tmdb`). MUBI rows are already stored wherever TMDB returns
them (the importer stores every provider of every country), so MUBI appears without a re-import; a film whose
details were stored before still shows it (no backfill needed).

**Data.** None (`film_providers.kind`, `providers.logo_path` exist). Logos are TMDB CDN paths like posters
(R-01: never stored as files); the web CSP already allows TMDB images (check with
`scripts/check-caddy-headers.sh` if the logo host differs from the poster host).

**Tests.** Domain: `platform_links_collect_kinds_in_order`, `logo_from_lowest_display_priority`,
`mubi_maps_and_its_channel_does_not`, `mubi_search_url_encodes_the_title`. `film_api.rs`:
`prime_video_offered_as_stream_and_rent_has_both_kinds`, `mubi_shows_last`.

**Contract placeholder.** `kinds: vec![WatchKind::Stream]`, `logo_path: None`; the `Mubi` variant and mapping
can land in the contract stage (pure domain), or with the logic.

**Frontend use.** FILM-01 renders three groups from `kinds`, the logo from `logo_path` (monogram when null),
and a MUBI tile; Movie Night cards say "on MUBI in Turkey" through BG-SCR-07.

---

## BG-CAT-09 · Catalogue in English

**Frames:** W-FILM-01, M-FILM-01, W/M-PERSON-01, W/M-SOON-01, W/M-SEARCH-02, cinema film cards.
**Findings:** UI-052. **Owner:** @akifdundar.

**Decision.** The UI is English (project decision), so titles, overviews, genre names and biographies are
fetched in English: `tmdb::LANGUAGE = "en-US"`. `original_title` stays as TMDB gives it (Turkish films
keep their Turkish original title, shown in the facts and still searched). Localised Turkish titles of
foreign films are not kept: that would need a second TMDB request per film (translations) for every film
in the list, and nothing in the design shows them.

**Contract.** No DTO change. Docs:

- `PersonPageDto.biography` ("…when TMDB has none in Turkish", `http.rs`) changes to English. This is
  the one regenerated contract diff the round allows in catalog: run `yarn api:generate` and commit
  the changed doc text in `contracts/`, `packages/api-types/` and the Dart client with BG-CAT-09, and
  nothing else there.
- The `films.title` comment ("Turkish title when TMDB has one") lives only in the old migration
  `20261109153903_catalog_create_tables.sql`, which must never be edited. Instead, migration 130100
  ends with `COMMENT ON COLUMN catalog.films.title IS 'English title (en-US) when TMDB has one, else the
original title (UI-052)';`.
- `crates/catalog/CLAUDE.md` gains a line "Catalogue text is English (`en-US`, UI-052)".

**Behaviour.**

- `tmdb.rs`: `LANGUAGE = "en-US"`; doc "Titles, overviews, genre names and biographies in English; TMDB
  falls back to the original". Every request already sends it (`get` adds `language`).
- Rows record their language, so the switch can be finished and resumed:
  `films.text_language`, `film_details.text_language`, `people.text_language` (see Data). Every writer sets
  it to `tmdb::LANGUAGE` (`upsert_films`, the upcoming insert, `save_details`, `save_person_details`).
  This part (migration, `LANGUAGE`, writers) comes first in the catalog work.
- **Relanguage job** (built after BG-CAT-07, in the same PR, because step 5 resets BG-CAT-07's
  `filmography_fetched_at`). One-off job `jobs::relanguage(db, tmdb) -> RelanguageReport`, recorded in
  `import_runs` as kind `language`, run by `cargo run -p api --bin catalog_import -- --relanguage` (new
  yarn script `catalog:relanguage`; `catalog_import` keeps its default behaviour without the flag).
  Steps:
  1. `tmdb.genres()` → `upsert_genres` (genre names; one request).
  2. The film list, **only while some `catalog.films` row is still not `en-US`** (one `EXISTS` query on
     `films_not_english_idx`; when none is left, skip the walk): the same year/month discover walk as
     `initial_import`'s `import_list`, with the years of `ImportOptions::default()` (`first_year ..=
last_year`), both the `MIN_VOTES` pass and the Turkish pass. It upserts title, original title and the
     other list columns in English (≈ 20 films per request). No partial resume inside the walk: an
     interrupted run repeats it.
  3. Films still not `en-US` after step 2 (added by the upcoming sync or by person pages, or below the
     discover rules today): `tmdb.movie(id)` per film, writing **only the film-list row** with
     `upsert_films` (as `refresh_film` does before its details), in batches of 500 ordered by id,
     `DETAILS_CONCURRENCY` at a time. It does not create details for films that have none, and it does
     not change `permanent`.
  4. Film details still not `en-US`: `import_details(db, tmdb, id, false)` for each; `save_details` keeps
     an already permanent film permanent, so `false` never demotes one (this rewrites the overview).
  5. People: `UPDATE catalog.people SET details_fetched_at = NULL, filmography_fetched_at = NULL WHERE
text_language <> 'en-US'` — the biography is refetched in English on the next page opening (no bulk
     person requests). The stored Turkish biography stays visible until then.
     The job is idempotent: a second run after a finished one makes only step 1's genre request (steps
     2–4 find nothing left, step 5 updates nothing); that is what
     `second_run_does_no_tmdb_requests_for_done_rows` asserts (only `/genre/movie/list` is requested). It
     respects the TMDB throttle (20 req/s); expected staging run time ≈ 10–20 minutes.
- Deployment (decision 5): the staging/production deploy runs `catalog:relanguage` once after the
  migrations; write the step into `docs/deployment.md` (runbook) in the same PR. Step 5 resets
  `filmography_fetched_at`, the column of BG-CAT-07: land BG-CAT-07 and BG-CAT-09 in the same PR, the
  job after BG-CAT-07.
- `services/api/src/bin/catalog_import.rs` gets the `--relanguage` flag and the root `package.json` the
  script `"catalog:relanguage": "cargo run -p api --bin catalog_import -- --relanguage"`; update the
  commands table of the root `CLAUDE.md` and `crates/catalog/CLAUDE.md` in the same PR.

**Data.** Migration `db/migrations/20261216130100_catalog_add_text_language.sql` (fixed name, plan order 2):

```sql
-- The language a row's text was fetched in (UI-052: the catalogue switches from tr-TR to en-US).
-- Existing rows were fetched in Turkish; new rows default to English.
ALTER TABLE catalog.films        ADD COLUMN text_language text NOT NULL DEFAULT 'tr-TR';
ALTER TABLE catalog.film_details ADD COLUMN text_language text NOT NULL DEFAULT 'tr-TR';
ALTER TABLE catalog.people       ADD COLUMN text_language text NOT NULL DEFAULT 'tr-TR';
ALTER TABLE catalog.films        ALTER COLUMN text_language SET DEFAULT 'en-US';
ALTER TABLE catalog.film_details ALTER COLUMN text_language SET DEFAULT 'en-US';
ALTER TABLE catalog.people       ALTER COLUMN text_language SET DEFAULT 'en-US';
-- The relanguage job finds what is left.
CREATE INDEX films_not_english_idx ON catalog.films (id) WHERE text_language <> 'en-US';
CREATE INDEX film_details_not_english_idx ON catalog.film_details (film_id)
    WHERE text_language <> 'en-US';
ALTER TABLE catalog.import_runs DROP CONSTRAINT import_runs_kind_check,
    ADD CONSTRAINT import_runs_kind_check
        CHECK (kind IN ('initial', 'nightly', 'upcoming', 'language'));
```

(Check the actual name of the `import_runs.kind` check constraint in the database first; the inline check
of the create migration is named `import_runs_kind_check` by PostgreSQL's default rule.) The local seed
(`db/seed/020_catalog_films.sql`, `040_catalog_demo_films.sql`, …) is English and is loaded after the
migrations by `yarn db:reset`, so its rows take the new default `en-US`; no seed change.

**Tests.** `crates/catalog/tests/relanguage.rs` (wiremock): `relanguage_rewrites_titles_overviews_genres`;
`second_run_does_no_tmdb_requests_for_done_rows`; `films_outside_discover_are_refreshed_one_by_one`;
`people_are_marked_for_refetch_not_fetched`; `run_is_recorded_as_language`. Existing import tests: assert
`language=en-US` is sent (wiremock matcher) and new rows have `text_language = 'en-US'`.

**Contract placeholder.** Nothing.

**Frontend use.** None (text simply arrives in English).

---

## BG-CAT-10 · Coming Soon: Turkish dates first within a day

**Frames:** W-SOON-01 `.wall-desktop`, M-SOON-01. **Findings:** UI-053 (the server half; the web subtitle is
a frontend fix). **Owner:** @akifdundar. Commit type `fix(catalog)`.

**Contract.** None. Update the `GET /api/releases/upcoming` description: "by date (Turkish when known,
else worldwide), nearest first; on one day Turkish-dated films first, then by popularity".

**Behaviour.** `store::upcoming_films`: `ORDER BY day, (r.release_date IS NOT NULL) DESC, f.popularity DESC,
f.id`. This also answers the source row "ordering within a day". Today the order is `day, popularity, id`,
so small worldwide-dated films can come before a Turkish release on the same day.

**Tests.** `crates/catalog/tests/upcoming_list.rs`: `turkish_dated_film_comes_first_on_its_day_even_when_less_popular`.

**Contract placeholder.** Nothing.

**Frontend use.** None beyond the subtitle.

---

## BG-CAT-11 · `MovieNight.ends_at` guarantee (screenings, documentation)

**Frames:** W-HOME-01 `.day-of-the-event`, M-HOME-01 ("Now playing · ends in 1 h 10"). **Findings:** none
given. **Owner:** @itu-itis23-ciftcia22.

**Finding.** No data gap: `screenings.movie_nights` has `CHECK ((winner_film_id IS NULL) = (ends_at IS
NULL))`, and a night can only be `scheduled` → `live` → `ended` with a winner (`domain::due_step`), so a
`live` night always has `ends_at` (start + runtime, or the default runtime). Only the generated type is
nullable.

**Contract.** Doc comment on `MovieNight.ends_at`: "Set exactly when `winner` is set, so always set in the
`scheduled`, `live` and `ended` states; `null` while voting or without a pick." No type change.

**Tests.** `crates/screenings/tests/schema.rs` already checks the pair; add
`live_night_view_always_has_ends_at` in the nights tests.

**Contract placeholder.** The doc comment only.

**Frontend use.** Home shows "ends in …" for every live night.

---

## BG-CAT-12 · `CatalogService::release_dates` (service method for profile)

**Asked by:** profile.md BG-PROF-04, BG-PROF-05 (release date on profile film cards; the watchlist's
Unreleased filter and release-date sort). **Frames:** W-PROFILE-05 / M-PROFILE-02 ("Coming soon · {date}",
"Worldwide date"), W/M-WATCHLIST. **Findings:** none of its own (serves the profile items). **Owner:**
@akifdundar. Commit type `feat(catalog)`.

**Contract.** No route. New public method and type (`crates/catalog/src/service.rs`, `domain.rs`,
re-exported from `lib.rs` next to `FilmSummary`):

```rust
/// The date "Coming Soon" and the film page use: the Turkish release date when catalog has one
/// (`catalog.releases_tr`), else TMDB's primary date (`films.release_date`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReleaseDate {
    pub date: time::Date,
    /// `date` is the Turkish release date.
    pub turkish: bool,
}

impl CatalogService {
    /// Release dates of `films` in one query. Films with neither date, and ids not in the
    /// catalogue, are left out; repeated ids give one entry. Not a page view. At most 1000 ids
    /// per call (`Validation` above; callers pass one page or one watchlist, which is bounded).
    pub async fn release_dates(&self, films: &[FilmId])
        -> Result<HashMap<FilmId, ReleaseDate>, AppError>;
}
```

**Behaviour.** `store::release_dates(db, ids)`: `SELECT f.id, coalesce(r.release_date, f.release_date),
r.release_date IS NOT NULL FROM catalog.films f LEFT JOIN catalog.releases_tr r ON r.film_id = f.id WHERE
f.id = ANY($1) AND coalesce(r.release_date, f.release_date) IS NOT NULL`. BG-CAT-01 uses the same rule (one
helper `domain::release_date(turkish: Option<Date>, primary: Option<Date>) -> Option<ReleaseDate>`, unit-tested,
so the film page, Coming Soon and profile cannot disagree). "Unreleased" stays the caller's comparison with
`catalog::today_in_istanbul()` (already public), as BG-CAT-01's `upcoming`.

**Also confirmed for notification (social.md BG-SOC-08):** `CatalogService::summaries` already returns
`poster_path` (`FilmSummary.poster_path: Option<String>`, the TMDB path; clients build the CDN URL). No change.

**Tests.** Domain: `release_date_prefers_turkish`, `release_date_falls_back_to_primary`, `none_without_dates`.
`crates/catalog/tests/summaries.rs` (or a new `release_dates.rs`): `release_dates_in_one_call`,
`unknown_and_dateless_films_left_out`, `over_1000_ids_is_validation`.

**Contract placeholder.** Returns an empty map (the contract stage adds the method so profile compiles).

**Frontend use.** None directly (profile's DTOs carry the date).

---

## BG-CAT-13 · `CatalogService::platform_links` for many films (service method for screenings)

**Asked by:** screenings.md BG-SCR-07 (directors and platforms on `ScreeningFilm`). **Frames:** M-NIGHT-04
("on MUBI in Turkey"), W-NIGHT-04, W-NIGHT-05 ("Where to watch · Turkey"). **Findings:** UI-021 (served by
BG-SCR-07), UI-011 (the viewer's region; decided below). **Owner:** @akifdundar. Commit type `feat(catalog)`.

**Contract.** No route. New public method:

```rust
impl CatalogService {
    /// "Where to watch" of many films in one country, as the film page shows it (BG-CAT-08: one
    /// entry per platform, `Platform::ALL` order, with kinds and logo). `country`: an ISO 3166-1
    /// code; `None` = the catalogue default (`TR`). Films without stored providers in that country
    /// (or without stored details) are left out. At most 1000 films (`Validation` above; a Movie
    /// Night page names at most 20 × (10 candidates + 1 winner) = 220).
    pub async fn platform_links(&self, films: &[FilmId], country: Option<&str>)
        -> Result<HashMap<FilmId, Vec<PlatformLink>>, AppError>;
}
```

`PlatformLink` (domain, already public) is the one BG-CAT-08 extends (`kinds`, `logo_path`).

**Behaviour.** `domain::country(country)` (same validation as the film page). One query:
`store::films_providers(db, ids, country)` → rows `(film_id, provider name, kind, logo_path,
display_priority)`; titles from `films.title` in the same query (the search URL needs the title); group by
film and run `domain::platform_links` per film. It never fetches from TMDB (pages and lists work from the
cache, NFR-21): films without stored details simply have no entry.

**Decided in reconciliation (plan decision R4):** screenings passes the viewer's own "Where to watch"
country (identity's `Me.country`, read by screenings through `IdentityService::me`; it is always set,
default `TR`). That is screenings' side (BG-SCR-07); catalog only takes the parameter.

**Tests.** `crates/catalog/tests/film_api.rs` (or `platform_links.rs`): `platform_links_for_many_films_one_query`,
`country_none_is_turkey`, `films_without_providers_left_out`, `invalid_country_is_validation`,
`over_1000_films_is_validation`,
`same_answer_as_the_film_page` (for one film, equal to `film_page(..).details.platforms`).

**Contract placeholder.** Empty map.

**Frontend use.** None directly (screenings' DTOs carry it).

---

## Rows of the Discovery section specified by other writers

So that each value has one spec, these Discovery rows are **not** specified here; implement them from the
named items:

| Source row (Discovery)                                                                                         | Spec                                                          | Owner                 |
| -------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- | --------------------- |
| FILM-01 rating distribution (ten half-star bars)                                                               | profile.md **BG-PROF-17** (on the profile reviews answer)     | @cigdemahmet27        |
| FILM-01 `FilmReviewDto` has no author id (Block from a review)                                                 | profile.md **BG-PROF-18** (author id, display name, tick)     | @cigdemahmet27        |
| FILM-01 per-film diary entries for the viewer ("You watched this 2 times, last on 3 Nov")                      | profile.md **BG-PROF-08**                                     | @cigdemahmet27        |
| SOON-01 `on_watchlist` on upcoming films; PERSON-01 watched flags ("You've watched 4 of her 10 films", UI-112) | profile.md **BG-PROF-09** (`GET /api/profiles/me/films?ids=`) | @cigdemahmet27        |
| HOME-01 "my Movie Nights"                                                                                      | screenings.md **BG-SCR-01** (`GET /api/movie-nights/mine`)    | @itu-itis23-ciftcia22 |

Why the client composes them: catalog is layer 1 and cannot ask profile (layer 2), and catalog's routes are
anonymous and cacheable, so per-viewer values come from the owning area's endpoint.

---

## Order of work and estimate

Catalog (@akifdundar):

1. BG-CAT-09's first part (migration 130100, `LANGUAGE`, writers' `text_language`, the biography doc;
   every later test fixture is English) — 2 h
2. BG-CAT-01 and BG-CAT-12 together (one release-date rule; profile waits for BG-CAT-12) — 2 h
3. BG-CAT-02, BG-CAT-03, BG-CAT-04 together (all in the card/search SQL) — 4 h
4. BG-CAT-05, BG-CAT-06 — 1.5 h
5. BG-CAT-07 (after 05: the role filter and the `director` / `actor` film filters also read
   `person_films`) — 4 h
6. BG-CAT-09's relanguage job (needs 07's `filmography_fetched_at`; runbook, yarn script) — 3.25 h
7. BG-CAT-08 (kinds, logo, MUBI) then BG-CAT-13 (screenings waits for it) — 3 h
8. BG-CAT-10 — 0.5 h

BG-CAT-12, -08 and -13 may go first on `feat/backend-gaps--catalog-providers` (README); BG-ID-07's
catalog test `film_page_shows_platforms_of_any_stored_country` goes on the catalog branch.

Catalog total about **20.5 h** (0.5 h added for the people clean-up guard and the runbook). Screenings (@itu-itis23-ciftcia22): BG-CAT-11 — 0.5 h.

## Not in this round

- The city in the Home greeting kicker (HOME-01): would need new personal data.
- Google Play and other stores in the W-FILM-01 frame beyond the six platforms (five + MUBI): each needs a
  search URL template and a `key`, and no source row or coordinator decision asks for them.
- Localised Turkish titles of foreign films (see BG-CAT-09): a second TMDB request per film; the UI is English.
- User search (M-VERIFIED-05): out this round by the coordinator (design question 27: search is films and
  people only).

## Docs in the same PR

- `crates/catalog/CLAUDE.md`: "Catalogue text is English (`en-US`, UI-052)" and the `text_language`
  columns (BG-CAT-09); the `catalog:relanguage` command and when to run it (BG-CAT-09); `person_films`,
  its 30-day refetch and the people clean-up rule "a person with `credits` or `person_films` rows
  stays" (BG-CAT-07); the role filter and the `director` / `actor` filters reading both sources
  (BG-CAT-05, -07); MUBI and the stream / rent / buy kinds (BG-CAT-08); `release_dates` and
  `platform_links` among the service methods for other areas (BG-CAT-12, -13).
- Root `CLAUDE.md` commands table and root `package.json`: `yarn catalog:relanguage` (BG-CAT-09).
- `docs/deployment.md`: the one-off `catalog:relanguage` run after the migrations (BG-CAT-09,
  decision 5).
- `docs/superpowers/specs/2026-11-21-catalog-film-api-design.md` §3: the stream / rent / buy grouping
  is back and MUBI joined (BG-CAT-08, decision 4).
- `contracts/`, `packages/api-types/`, the Dart client: only BG-CAT-09's regenerated biography doc.

## Needs the coordinator

- Resolved. BG-CAT-08: accepted (decision 4). BG-CAT-09: the one-off run goes into `docs/deployment.md`
  (decision 5).

## Cross-crate calls this spec relies on

- **Provided by catalog (new):** `CatalogService::release_dates(&[FilmId]) -> Result<HashMap<FilmId,
ReleaseDate>, AppError>` (profile BG-PROF-04/05; at most 1000 ids per call, profile calls it in chunks of
  1000); `CatalogService::platform_links(&[FilmId], Option<&str>) -> Result<HashMap<FilmId,
Vec<PlatformLink>>, AppError>` (screenings BG-SCR-07; at most 1000 films). `catalog::WatchKind` is public
  (screenings' `ScreeningPlatform.kinds` uses it).
- **Provided by catalog (exists, confirmed):** `CatalogService::summaries` with `poster_path` (notification
  BG-SOC-08); `catalog::today_in_istanbul()` (profile BG-PROF-05).
- **Used by catalog:** none. Catalog asks no other area (layer 1, only `kernel`).
- **Identity:** the country list grows in identity.md BG-ID-07; catalog already accepts and stores every country.
