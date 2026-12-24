# Catalog upcoming releases design

- **Date:** 2026-11-25
- **Author:** @akifdundar (catalog owner)
- **Plan:** T-06, WBS-6.1; FR-06.1–FR-06.8; NFR-21, NFR-27
- **Reviewers:** @tahacali (the `ReleaseUpcoming` event, notifications), @cigdemahmet27
  (watchlist, FR-06.6 and the reminder recipients), @Ysk18 (Product Owner: list size)

## 1. Scope

The backend of "Coming Soon": a nightly sync that brings upcoming films from TMDB, the public
list route, the daily release reminder event, and the clean-up of upcoming films nobody uses.

Not in this part: the screens (WBS-6.2, WBS-6.3); who receives a reminder and the notification
itself (T-08 watchlist, T-12 notifications, see §6).

**Still open after this part:** the general nightly sync of FR-05.2 (new releases, changed votes
of the whole catalogue) and the 30-day clean-up of film details nobody opens (FR-05.14). The
film API design (#76) left them to WBS-6.1; they are not built yet and get their own part after
this one (`feat/catalog-nightly-sync`). Until then the details of normal catalogue films do not
expire. This part only deletes the upcoming films it added (§5) and the people left without
credits by those deletes.

## 2. Why upcoming films need their own sync

The initial import takes films with at least 20 votes (`MIN_VOTES`) and a runtime, so films that
are not out yet are mostly missing: they have almost no votes and often no runtime. The list
must come from TMDB separately (FR-06.1).

## 3. Which films are listed (decision)

Every night the sync builds the list from two TMDB queries (`/discover/movie`, no vote or
runtime filter, `include_adult=false`):

| Part                     | Query                                                                                                                     | Size         |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------- | ------------ |
| Turkish releases         | `region=TR`, `with_release_type=2\|3` (theatrical), `release_date` from today to 30 days ahead, `sort_by=popularity.desc` | the first 50 |
| The world's most awaited | `primary_release_date` from today to 30 days ahead, `sort_by=popularity.desc`                                             | the first 50 |

A film in both parts counts once. The numbers are constants in `domain.rs`
(`UPCOMING_TR_TOP = 50`, `UPCOMING_WORLD_TOP = 50`, `UPCOMING_WINDOW_DAYS = 30`); 50, 50 and 30 days
were chosen by the catalog owner to start small and can be raised after the demo data is
checked. So the list has at most 100 films.
TMDB's `popularity` comes from page views, watchlist adds and trailers, so it ranks unreleased
films too.

"Today" is the date in Istanbul (UTC+3 all year, as in `identity::mail`).

## 4. Storage

### 4.1 Films stay in `catalog.films`

Listed films are written to `catalog.films` like every other film (upsert with the same columns
as the importer), because:

- the watchlist (FR-06.6), ratings and diary entries reference `catalog.films(id)`, so a film
  outside it could not be added to a watchlist or rated on its release day;
- the film page, search and `summaries` already read `catalog.films`.

The sync calls `/movie/{id}` for **every tracked film** (§4.2), listed or not (details, credits,
providers and release dates in one request, as the importer does). So a date that changes is
picked up every night, also for a film that left the list but is still on someone's watchlist
(FR-06.8), and `catalog.releases_tr` stays current. The same answer also refreshes the film's
row in `catalog.films` (title, poster, release date, popularity, vote average and count), so
the clean-up (§5) sees the votes a film gets after its release. Today `store::save_details`
writes only the details tables; this part adds the film-row update.

The details of a film the sync added are written with `permanent = true`; a film that was
already in the catalogue keeps its own `permanent` value (or `false` when it had no details).

### 4.2 New tables

```sql
-- Films on "Coming Soon" and films the upcoming sync added to the catalogue (WBS-6.1).
CREATE TABLE catalog.upcoming_films (
    film_id         bigint  PRIMARY KEY REFERENCES catalog.films (id) ON DELETE CASCADE,
    -- On tonight's list.
    listed          boolean NOT NULL,
    -- The sync inserted the catalog.films row; only these rows may be deleted (§5).
    added_by_sync   boolean NOT NULL,
    last_listed_on  date    NOT NULL
);
CREATE INDEX upcoming_films_listed_idx ON catalog.upcoming_films (film_id) WHERE listed;

-- One release reminder per film (FR-06.7, FR-06.8).
CREATE TABLE catalog.release_reminders (
    film_id      bigint      PRIMARY KEY REFERENCES catalog.films (id) ON DELETE CASCADE,
    release_date date        NOT NULL,
    published_at timestamptz NOT NULL DEFAULT now()
);
```

No column is added to `catalog.films`. A row in `upcoming_films` means the film is
**tracked**: refreshed from TMDB every night. After each sync, in one transaction:

- every row gets `listed = false`; tonight's films get `listed = true, last_listed_on = today`
  (inserted with `added_by_sync = true` when the sync created the film row);
- a film the sync did not add stays tracked until its date (Turkish, else primary) has passed,
  so its reminder follows a moved date; then its row is deleted;
- a film the sync added stays tracked until the clean-up decides (§5).

At most 100 listed films plus the ones waiting for the clean-up, so a few hundred `/movie/{id}`
requests a night.

**Why a list table:** "Coming Soon" shows only tonight's list. Reading "every film with a future
date" instead would keep every film that was ever in the top 50, and the list would grow every
night.

## 5. Clean-up of upcoming films nobody uses (decision)

The catalogue never deletes film rows (issue #49), with one exception added to
`db/CLAUDE.md`: a film the upcoming sync added (`added_by_sync`) that is no longer listed and
that nobody uses. After each sync, for every such film:

| Situation                                                                                         | Action                                                                      |
| ------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| Not released yet, off the list for 7 days (`UPCOMING_DROP_DAYS`)                                  | delete the film                                                             |
| Released more than 30 days ago (`UPCOMING_KEEP_AFTER_RELEASE_DAYS`), fewer than `MIN_VOTES` votes | delete the film                                                             |
| Released more than 30 days ago, at least `MIN_VOTES` votes                                        | keep it: it is a normal catalogue film now; delete its `upcoming_films` row |
| Otherwise                                                                                         | wait                                                                        |

"Delete the film" is `DELETE FROM catalog.films WHERE id = $1` in its own savepoint. Its
details, credits, providers, Turkish date and `upcoming_films` row go with it (`CASCADE`); people
left without credits go in the people clean-up.

**A used film is not deleted:** every key from another area to `catalog.films` is
`ON DELETE RESTRICT` (`db/CLAUDE.md`). On 2026-11-25, on every branch, that covers profile's
ratings, watchlist and diary (#54) and favourites (#55), screenings' night candidates (with their votes through
them) and Film Events, and chat's spoiler marks. When someone uses the film, the delete fails
with a foreign-key error (`23503`); the job keeps the film and tries again the next night, so a
film that is later removed from every watchlist is cleaned up then. Catalog never reads another
area's tables.

The only film ids stored without a key are recommender's `film_vectors` and `also_liked`
(#81): they are rebuilt at every fit, and `summaries` leaves unknown ids out. A new table that
stores film ids without a key would not be protected; `db/CLAUDE.md` already asks for the key.

The 30 days after the release give people time to rate a film they saw in the cinema. The
nightly refresh (§4.1) keeps its vote count current, so a film that reaches `MIN_VOTES` (20) in
that time stays as a normal catalogue film.

**Example:** film A enters the top 50 on 1 December and is added. On 4 December it drops to
60th: it leaves "Coming Soon" that night, and on 11 December it is deleted, unless someone put it
on their watchlist; then it stays until it is no longer used.

## 6. Release reminders (FR-06.7, FR-06.8)

A job every hour (idempotent, so "once a day" holds even after a restart):

1. Films released today: `catalog.releases_tr.release_date = today`, plus films without a
   Turkish date whose `films.release_date = today` (FR-06.3). Both columns are indexed.
2. `INSERT INTO catalog.release_reminders ... ON CONFLICT (film_id) DO NOTHING RETURNING film_id`.
3. After the commit, publish `DomainEvent::ReleaseUpcoming { film }` for each returned film.

A film gets at most one event (FR-06.8). A date that moves before the release day simply moves
the event; a date that moves after the event does not send a second one.

This covers every film released today, not only listed ones: a film can be on a watchlist
without being on "Coming Soon". Catalog does not know who has the film on a watchlist; that
needs:

- **profile** (@cigdemahmet27): a lookup "users with film X on their watchlist" (after #54);
- **notification** (@tahacali): a `ReleaseUpcoming` handler that creates one in-app reminder per
  user and film, idempotent.

Until both exist, the event is published but nobody is reminded.

**Known gap:** `kernel::EventBus` is in memory. An event is lost when the server stops between
the commit and the publish, or when a handler lags and the bus drops events
(`services/api/src/jobs.rs`). The `release_reminders` row is already written, so that film's
reminder is not sent again. Accepted for now; recorded in `docs/security.md` as a planned item
(a reliable delivery would need an outbox table).

## 7. Route

`GET /api/releases/upcoming` (public, like every catalogue route; anonymous answer):

| Parameter | Meaning                                                            |
| --------- | ------------------------------------------------------------------ |
| `genre`   | Optional TMDB genre id, validated as in `GET /api/films` (FR-06.4) |
| `page`    | 1 to 50, default 1. 20 films per page                              |

Answer `{ films: [UpcomingFilm], page, has_more }`. `UpcomingFilm`: `id`, `title`,
`original_title`, `poster_path`, `genres` (names), `release_date`, `turkish_date` (`true` when
the date is the Turkish release date, `false` when it is the primary date, FR-06.3).

Only listed films whose date (Turkish date, else primary date) is today or later (FR-06.5: a
film is listed on its release day and gone the next day), month by month. In a month the films
with a Turkish date come first, so worldwide releases do not bury them (UI-053, 2026-12-15); then
nearest first, then the most popular. The films without a poster yet come after all the others,
in the same order, so the page and the Home shelf open on posters; the clients show them in a
last "Posters to come" group (#501, 2026-12-24).
It reads only the database, so it works while TMDB is down (NFR-21).

`GET /api/releases/upcoming/genres` answers `[{ id, name }]`: only the genres this list has films
for, for the genre chips (UI-115, UI-118).

## 8. Running the jobs

`services/api/src/jobs.rs` schedules both jobs (`services/api/CLAUDE.md`, "New background
job") when `TMDB_ACCESS_TOKEN` is set:

- **Upcoming sync:** checked every hour; runs when the last successful `catalog.import_runs` row
  of kind `upcoming` is older than 24 hours (the kind already exists). A few hundred
  `/movie/{id}` requests (§4.2) plus at most 6 discover pages, throttled by `TmdbClient` (20 per second). A film that
  fails is logged and skipped; the run fails only when the discover queries fail, and then the
  previous list stays.
- **Reminders:** every hour, no TMDB call.

`DiscoverQuery` gets optional `region`, `with_release_type` and release-date bounds; the
importer's existing queries are unchanged. Before the `--sync` part, check these parameter
names and their meaning against TMDB's `/discover/movie` reference: the wiremock tests answer
whatever we send, so they cannot catch a wrong name.

## 9. Security pass

- **Input:** `genre` and `page` validated in `domain.rs` like the search; SQL only with bound
  parameters.
- **Access:** public catalogue data; nothing depends on the viewer.
- **Abuse:** pages capped (50 × 20); TMDB is called only from the
  jobs, through `tmdb.rs` with the bearer token (SEC-82). The route has the same missing per-IP
  limit as the other catalogue routes (SEC-CAT-03, planned for WBS-16.2).
- **Untrusted text (amended 2026-12-15, SR-36):** anyone with a TMDB account can add a film and
  a Turkish date, and the Turkish list has no vote threshold. So the sync checks titles and
  overviews with moderation's filter (`FilmTextScreen`, SEC-CAT-06). A film it blocks is not
  listed and its text is not stored; a flagged word lets it pass, since there is no author to
  review.
- **Data integrity:** the clean-up can delete only rows the sync created, and the database
  refuses to delete a film another area uses (`RESTRICT`), proven by a test.
- **Data:** no personal data; the event carries only the film id.

Register: `SEC-CAT-04` (the clean-up cannot delete a used film, done with `--cleanup`) and
`SEC-CAT-05` (a release reminder lost with an event the in-memory bus drops, §6, planned).

## 10. Tests (written before the code)

`crates/catalog/tests/upcoming.rs`, TMDB mocked with `wiremock`, a fixed "today":

- the sync stores Turkish releases and the world's top `UPCOMING_WORLD_TOP`, each once, with
  their Turkish dates (FR-06.1);
- a changed release date is updated on the next run (FR-06.8), also for a film that left the
  list but is still tracked;
- the refresh updates the film row's votes and popularity;
- a film that leaves the top list is no longer listed; a film already in the catalogue is never
  marked `added_by_sync`, and stops being tracked once its date has passed;
- a failed discover query keeps the previous list; a failed `/movie/{id}` skips only that film;
- clean-up: deleted after 7 days off the list; kept while a row in a test table with
  `REFERENCES catalog.films ON DELETE RESTRICT` points at it, deleted after that row is removed;
  kept as a normal film when the refresh brought it to `MIN_VOTES` 30 days after the release;
  never deletes a film it did not add; people left without credits are deleted with it.

`crates/catalog/tests/release_reminders.rs`:

- one event per film released today, by Turkish date or by primary date without a Turkish date;
- a second run on the same day publishes nothing;
- a film whose date moved is announced on the new date, not the old one.

`services/api/tests/catalog_http.rs`:

- `GET /api/releases/upcoming` lists only listed films from today on, in date order; a film is
  listed on its release day and not the day after (FR-06.5); the genre filter (FR-06.4);
  `turkish_date` true and false (FR-06.3); invalid `genre` / `page` are refused; no token needed.

## 11. Parts

1. `--schema`: the migration, `store.rs` functions, the `db/CLAUDE.md` exception.
2. `--sync`: `DiscoverQuery` options, the upcoming sync, scheduling.
3. `--route`: `GET /api/releases/upcoming`, `yarn api:generate`.
4. `--reminders`: the reminder job.
5. `--cleanup`: the clean-up of unused upcoming films and of people left without credits,
   `SEC-CAT-04`, `SEC-CAT-05`.

The task branch `feat/catalog-upcoming` starts from `feat/catalog-film-api` (#76), because it
changes the same catalog files; its PR targets `develop` once #76 is merged.
