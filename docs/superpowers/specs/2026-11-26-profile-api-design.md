# Profile API: routes for ratings, watchlist, diary, favorites and visiting (design)

- **Plan:** T-07 (WBS-7.1), T-08 (WBS-8.1)
- **Requirements:** FR-07.1, FR-07.2, FR-07.3, FR-07.8, FR-08.1, FR-08.2, FR-08.4, FR-08.5, FR-08.6, FR-08.7, FR-08.8
- **Owner:** @cigdemahmet27
- **Builds on:** #54 (ratings, watchlist, diary) and #55 (favorites), merged into this task branch
- **Later parts of this task:** reviews (FR-08.3), shelves (FR-07.6), lists (FR-07.7), display
  name and bio (FR-07.3), photo (FR-07.4), statistics (FR-08.8)

## 1. Goal

The use cases of #54 and #55 have no routes yet, so neither app can call them. This part adds the
HTTP routes for a user's own data and the read routes for visiting another user's cinema, with
the privacy checks of FR-07.8 and FR-08.5.

## 2. Decisions

| #   | Decision                                                                                                                                                                                                                                                                                                                                                                                                                            |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| D1  | **Visited cinemas are addressed by username** (`/api/profiles/{username}`), as the web and mobile links are. Identity gets `IdentityService::user_id_by_username` (verified accounts only, case-insensitive). This is a change to identity's public service: @eemreyazc reviews it. `me` is a reserved username, so `/api/profiles/me/...` cannot hide a user.                                                                      |
| D2  | **Own writes take `Actor`**; the user is always the caller, never an id from the body. Entries of another user answer `NotFound` (already the rule of `edit_entry` and `delete_entry`).                                                                                                                                                                                                                                             |
| D3  | **Visitor reads take `Option<Actor>`** and call `AccessPolicy::ensure_can_view(viewer, owner, scope)` before reading: lobby `Scope::Profile`, diary `Scope::Diary`, watchlist `Scope::Watchlist`. Hidden or unknown → `404 not_found`, never `403`. The owner always sees everything; staff only in the moderation tools (identity spec §11.2 rules 1 and 2; since authz-policy staff browsing follow privacy and blocks, FR-02.4). |
| D4  | **Lists carry film cards** (`id`, `title`, `release_year`, `poster_path`) read with `catalog::CatalogService::summaries`, so a screen needs one request, not one per film.                                                                                                                                                                                                                                                          |
| D5  | **Every list is paged:** 30 items per page, pages 1–100 (`page` query, default 1), with `has_more`. Favorites are at most four, so they are not paged.                                                                                                                                                                                                                                                                              |
| D6  | **Write rate limit** (SEC-PROF-01): one `KeyedLimit` `profile_write_per_user`, 60 writes per minute per user, shared by every profile write route; over it → `429 rate_limited`. Forgotten hourly like the other keyed limits.                                                                                                                                                                                                      |
| D7  | Ratings are sent and answered in stars (`0.5`–`5`), as the domain keeps them; watch dates are `YYYY-MM-DD` strings (FR-08.1, checked as in #54).                                                                                                                                                                                                                                                                                    |

## 3. Routes

All under `/api`. "Bearer" routes declare `security(("bearer" = []))`.

| Method and path                      | Auth     | Body / query                              | Answer                                | Errors                    |
| ------------------------------------ | -------- | ----------------------------------------- | ------------------------------------- | ------------------------- |
| `PUT /ratings/{film_id}`             | Bearer   | `{stars}`                                 | `204`                                 | `404` film, `422`, `429`  |
| `DELETE /ratings/{film_id}`          | Bearer   |                                           | `204`                                 | `429`                     |
| `PUT /watchlist/{film_id}`           | Bearer   |                                           | `204`                                 | `404` film, `429`         |
| `DELETE /watchlist/{film_id}`        | Bearer   |                                           | `204`                                 | `429`                     |
| `POST /diary`                        | Bearer   | `{film_id, watched_on, rating?, rewatch}` | `201 {id}`                            | `404` film, `422`, `429`  |
| `PUT /diary/{entry_id}`              | Bearer   | `{watched_on, rating?, rewatch}`          | `204`                                 | `404` entry, `422`, `429` |
| `DELETE /diary/{entry_id}`           | Bearer   |                                           | `204`                                 | `404` entry, `429`        |
| `PUT /profiles/me/favorites`         | Bearer   | `{films: [film_id]}`                      | `204`                                 | `404` film, `422`, `429`  |
| `GET /profiles/me/films/{film_id}`   | Bearer   |                                           | `{rating, on_watchlist}`              |                           |
| `GET /profiles/{username}`           | optional |                                           | `{username, favorites: [FilmCard]}`   | `404`                     |
| `GET /profiles/{username}/diary`     | optional | `year?`, `month?`, `page?`                | `{entries, page, has_more}`           | `404`, `422`              |
| `GET /profiles/{username}/watchlist` | optional | `page?`                                   | `{films: [FilmCard], page, has_more}` | `404`, `422`              |

A diary entry in an answer: `{id, film: FilmCard, watched_on, rating, rewatch}`.
`GET /profiles/me/films/{film_id}` feeds the rating stars and the watchlist button of a film page.

## 4. Tests

- `crates/profile/tests/`: the visitor reads (paging, privacy through the policy, a suspended
  owner is hidden), the film state, the write limit.
- `services/api/tests/profile_http.rs`: every route's happy path, `401` without a token (also the
  existing `protected_routes` sweep), `404` for an unknown username and another user's entry,
  `422` for bad stars, dates and pages, `429` after the write limit.
- Identity: `user_id_by_username` finds verified accounts in any case, not pending ones.

## 5. Security

- SEC-PROF-01 moves from `planned` to `done` (the write limit, tested with `429`).
- Privacy (FR-07.8, FR-08.5) goes through `AccessPolicy` on every read; until authz-policy
  stores privacy levels, every section is public and only suspension hides an owner. The tests
  prove that path (a suspended owner answers `404`), so the real levels need no profile change.
- Client ids (film, entry, username) are checked on the server: unknown films are `404` through
  the film foreign key, entries are looked up with the caller's id.

## 6. Reviews (FR-08.3)

- **Storage:** `profile.reviews`, one per diary entry (`entry_id` unique, `ON DELETE CASCADE`):
  body (1–5000 characters), spoiler mark, `removed_at`. Author and film come from the entry.
- **Routes:** `PUT /api/diary/{entry_id}/review` `{text, spoiler}` → `204` writes or replaces the
  caller's review (`404` not their entry, `422` empty, too long or blocked by the filter, `409`
  removed by a moderator, `429`); `DELETE /api/diary/{entry_id}/review` → `204`.
- **Filter:** every write passes `TextScreen` (moderation's filter through the adapter) with
  `ProfileText::Review(id)` before it is stored; a block stores nothing.
- **Reading:** a diary entry carries `review: {id, text, spoiler} | null`. A visitor gets the
  review only when they may also see the owner's `Scope::Reviews`; a removed review is left out
  for everyone. The spoiler text is sent with `spoiler: true`; the apps keep it hidden until the
  reader chooses to show it (FR-08.3).
- **Moderation (K5):** `profile::ReviewSource` gives a review's author and text and removes it;
  `services/api` adapts it to moderation's `ContentSource` for `ContentKind::Review`. It holds
  only the database and identity, not `ProfileService`, so no reference cycle forms
  (`tests/state_drop.rs`).
- **Later:** the film page's reviews and average (FR-08.7), §11.

## 7. Shelves (FR-07.6)

- `GET /api/profiles/{username}/shelves?sort=watched|rating|release&year=&page=`: each film the
  owner logged once, with its latest watch date (in `year` when given) and the current rating.
- The shelves show the diary, so they follow `Scope::Diary`.
- `watched` (default) and `rating` (unrated last) sort and page in SQL. The release year is
  catalog's, so `release` reads the owner's watched films, sorts them by catalog's year (unknown
  last) and cuts the page in memory. The read is bounded by the owner's own diary, which the
  write limit (SEC-PROF-01) keeps from growing fast.

## 8. Custom lists (FR-07.7)

- **Storage:** `profile.lists` (title 1–100, description up to 1000 or none, `removed_at`) and
  `profile.list_films` (primary key `(list_id, film_id)`, so a film is on a list once; `position`
  from 1, gaps allowed after a removal; film key `RESTRICT` with its index).
- **Routes:** `POST /api/lists` → `201 {id}`; `PUT|DELETE /api/lists/{list_id}`;
  `POST /api/lists/{list_id}/films {film_id}` (a second add is `409`);
  `DELETE /api/lists/{list_id}/films/{film_id}`; `PUT /api/lists/{list_id}/order {films}`
  (exactly the list's films, each once); `GET /api/lists/{list_id}?page=` and
  `GET /api/profiles/{username}/lists?page=` (each list with its first four films).
- **Rules:** only the owner changes a list (`404` otherwise); texts pass `TextScreen` as one text
  (title, blank line, description); at most 100 lists per user and 500 films per list (SEC-PROF-05);
  a user's list changes are serialized with an advisory lock, so limits and positions hold under
  concurrent requests. Visitors need `Scope::Lists`.
- **Moderation (K5):** `profile::ListSource` adapted as `ProfileListSource` for
  `ContentKind::List`. A removed list is hidden from everyone, `409` for changes, and the owner can
  still delete it.

## 9. Display name and bio (FR-07.3)

- **Ownership:** identity stores only the username (`identity.users`); the display name and bio
  are profile texts, in `profile.about` (one row per user, `ON DELETE CASCADE`). No row means
  neither is set.
- **Route:** `PUT /api/profiles/me/about` `{display_name, bio?}` → `200 {display_name, bio}` as
  stored (`422` with the reason, `429`). Both are sent together, as the lobby's edit form saves
  them (UC-07.1 step 3); a request that only changes the bio sends the current name again.
- **Rules (`domain::about_texts`):** both trimmed; the display name has 1–50 characters
  (UC-07.1 E4: empty is refused, so a name, once set, cannot be removed) on one line; the bio
  has at most 300 characters, line breaks allowed, and a blank or missing bio removes it. Other
  control characters are refused. Characters are counted, not bytes, also in the table checks.
- **Filter:** name and bio pass `TextScreen` as one text (name, blank line, bio) with
  `ProfileText::Profile(user)` (moderation's `ContentKind::User`); a block stores nothing and
  keeps the previous texts (UC-07.1 E2). Every save counts against the write limit (SEC-PROF-01).
- **Reading:** the lobby (`GET /api/profiles/{username}`) carries `display_name` and `bio`, under
  `Scope::Profile` like the rest of the lobby; `null` display name: the apps show the username
  alone. The owner's edit form reads their own lobby.
- **Decided with the product owner of this area (2026-11-29):**
  1. Without a display name the lobby answers `display_name: null`, and the apps show the
     username alone; a new account does not copy its username into the display name.
  2. A display name, once set, cannot be cleared: 1–50 characters are required (UC-07.1 E4).
  3. Control characters stay refused (line breaks only in the bio).
  4. Name and bio are saved together with one `PUT`; a bio-only change sends the current name.
- **Moderation (K5, SEC-PROF-08):** `profile::AboutSource`, adapted as `ProfileAboutSource` for
  `ContentKind::User` (the content id is the `UserId`). The snapshot text is
  `Display name: …`, `Bio: …`, `Photo: set` on three lines (`(none)` for what is missing), read
  behind `Scope::Profile`, so a report of an unknown or hidden user is `404`, unless the reporter
  has met them (moderation's SR-20 rule: the report then holds the username only). A profile with
  nothing set can still be reported. `remove` clears name, bio, photo row and photo file together
  (moderation contract: the three are judged as one); the account stays visible, and the user
  can set new texts, which pass the filter again.

## 10. Yearly statistics (FR-08.8)

- **Route:** `GET /api/profiles/{username}/stats?year=` (login optional) → `YearStatsDto`.
  `year` is required, 1–9999 (the years a `YYYY-MM-DD` watch date can have); a year without
  viewings answers zeros. `422` without a year or outside the range, `404` unknown or hidden.
- **Privacy:** statistics are their own section (FR-02.3), so the route checks
  `Scope::Stats`, not `Scope::Diary`: the owner can share the statistics page with a friend
  (SC-08.1) and still keep the diary private. The owner and staff always see them.
- **Counting rules** (`domain::stats`, unit tests there; use-case test
  `tests/stats.rs::every_figure_matches_the_hand_calculated_value`):
  - A viewing belongs to the year of its watch date, not the day it was logged.
  - `films` counts each film once; `viewings` counts every diary entry, so a rewatch adds a
    viewing, not a film. The rewatch mark does not change the counts: a film first seen in an
    earlier year and logged as a rewatch is still one of this year's films.
  - `minutes_watched` adds the runtime once per viewing; viewings of films without a known
    runtime are counted in `viewings_without_runtime` (then the minutes are a lower bound).
  - `per_month`: viewings per month, twelve entries.
  - `ratings`: ten half-star steps, each with the year's films that have that **current**
    rating (the one on the shelves); `unrated_films` for the rest. Changing or removing a rating
    changes the distribution (FR-08.4).
  - `genres` and `directors`: films per genre and per director (not viewings), most first, then
    by name; at most 10 each.
- **Data:** two grouped SQL reads on `profile.diary_entries` (with the current rating from
  `profile.ratings`) over the year's date range, which uses the `(user_id, watched_on)` index;
  one `CatalogService::summaries` call for the year's distinct films (runtime, genres,
  directors). No migration.

## 11. The film page: average rating and reviews (FR-08.7)

- **Route:** `GET /api/films/{film_id}/reviews?page=` (login optional) →
  `{average_rating, rating_count, reviews: [{id, username, text, spoiler, watched_on, rating,
rewatch}], page, has_more}`. It sits next to catalog's `GET /api/films/{id}`; the profile
  router owns it because the data is profile's. `404` for a film not in the catalogue (checked
  with `CatalogService::summaries`, also for a non-numeric id), `422` for a bad page.
- **Average:** the mean of the **current** ratings of the film (`profile.ratings`), in stars
  with two decimals, and the number of ratings in it; `null` and `0` without ratings.
- **Rule (user decisions, 2026-11-29): every rating counts, whatever the rater's privacy
  levels, except the ratings of suspended users.** A single rating is then the average. This
  follows the decision on issue #49 that ratings feed matching and recommendations regardless
  of privacy: privacy levels control only what people see of a user's own sections (lobby,
  diary, reviews, lists, watchlist, statistics), not aggregates. Suspended users are left out
  of the average and the count: their reviews are already hidden, and a suspended account
  should not move a film's score. The rating comes back when the suspension ends or is lifted.
  The average is the same for every viewer, staff included. Accepted risk SEC-PROF-11; tests
  `tests/film_reviews.rs::a_single_raters_rating_is_the_average_for_every_viewer` and
  `a_suspended_raters_rating_does_not_count`.
- **How suspension is checked:** one call to identity's `AccessPolicy::suspended_now()` (every
  user suspended now; a new identity read, reviewed by its owner) and one SQL aggregate that
  leaves those users out (`user_id <> ALL($2)`). No check per rater, so the cost does not grow
  with the film's raters; the set grows only with moderation actions.
- **Reviews:** newest written first (`reviews.created_at`), 30 per page, pages 1–100. Each
  carries the author's username (for the link to their cinema, FR-07.8), the spoiler mark (the
  apps blur the text until "Show", FR-08.3), and the watch date and rating of the log it belongs
  to, and its rewatch mark. **The date, rating and rewatch mark are diary data (review of
  #113, 2026-12-02):** they are sent only
  when the viewer may also see the author's diary (`visible_owners(viewer, page authors,
Scope::Diary)`, one call per request) or wrote the review, otherwise `null`. Guests count as
  visitors; the text still follows the reviews level. SEC-PROF-10.
- **Who sees what:** the service reads the ids and authors of the film's newest
  `REVIEW_WINDOW` (3001) reviews that are not removed, keeps the authors
  `AccessPolicy::visible_owners(viewer, authors, Scope::Reviews)` returns (privacy levels,
  suspension; the author and staff always) minus `blocked_with(viewer)` (FR-02.6), cuts the
  page from the visible ids, and reads only that page's texts by id. Pages are full and
  `has_more` is exact. A removed review (FR-15.6) is missing for everyone, staff and the author
  included (moderators read it through `ReviewSource`). Until authz-policy stores levels and
  blocks, only suspension hides an author; the block and privacy tests are ignored with the
  rule in their name.
- **Bounded read:** the window is every page a request can ask for (100 × 30) plus one, so a
  film with many reviews costs at most 3001 small rows (id, author), one policy call over at
  most 3001 authors and one page of texts. A viewer therefore reaches the newest 3000 reviews,
  fewer when some of them are hidden from that viewer; older ones are not listed.
- **Data:** no migration: the ratings average uses `ratings_film_id_idx`, the reviews window
  uses `diary_entries_film_id_idx` and the unique `reviews.entry_id`, and the page reads
  reviews by primary key. The window still sorts all of a film's reviews in the database to
  find the newest; an index on review time per film would need the film on `profile.reviews`,
  which is not worth it at the course's scale.
