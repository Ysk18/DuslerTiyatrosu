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

- Schema `profile`. Tables: `ratings` (one current rating per user and film, in half stars 1–10), `watchlist` (films a user wants to watch, with the time they were added), `diary_entries` (one row per viewing: date, optional rating, rewatch mark), `favorites` (films per user by position from 1; the limit of four is `domain::MAX_FAVORITES`, not a table check), `reviews` (one per diary entry: 1–5000 characters, spoiler mark, `removed_at` set by moderation; author and film come from the entry), `lists` (title 1–100, description up to 1000, `removed_at`; `updated_at` also moves when its films change, BG-PROF-10) and `list_films` (one row per film, ordered by `position`), `photos` (one per user: the stored object's key, type and size; the file itself is in the `PhotoStore`), `about` (one per user: display name 1–50 characters or none, bio up to 300 or none, at least one of them (`about_not_empty`); no row until the user sets them, and clearing both deletes it), `removed_about` (a moderated profile's display name, bio and photo, kept for an Admin's restore, SR-19), `deleted_diary_entries` (the Undo trash, BG-PROF-14: a deleted entry and its review with their ids and times, kept 10 minutes; nothing else reads it). Every `user_id` references `identity.users` with `ON DELETE CASCADE` (ADR 0020), so deleting an account removes the profile. Migrations: `db/migrations/*_profile_*.sql`.
- Routes (design `docs/superpowers/specs/2026-11-26-profile-api-design.md`): own data with a
  login: `PUT|DELETE /api/ratings/{film_id}`, `PUT|DELETE /api/watchlist/{film_id}`,
  `POST /api/diary`, `PUT|DELETE /api/diary/{entry_id}`, `POST /api/diary/{entry_id}/restore`,
  `PUT|DELETE /api/diary/{entry_id}/review`,
  `PUT /api/profiles/me/favorites`, `PUT /api/profiles/me/about`, `PUT|DELETE /api/profiles/me/photo` (raw image body),
  `GET /api/profiles/me/films/{film_id}`, `GET /api/profiles/me/films?ids=`,
  `GET /api/profiles/me/watched?films=`; visiting, login optional: `GET /api/profiles/{username}`,
  `/diary`, `/diary/months?year=`, `/shelves`, `/watchlist`, `/lists`, `/photo`, `/stats?year=`,
  `GET /api/diary/{entry_id}`; the film page, login optional: `GET /api/films/{film_id}/reviews?page=`. Lists:
  `POST /api/lists`, `GET|PUT|DELETE /api/lists/{list_id}`, `POST /api/lists/{list_id}/films`,
  `PUT /api/lists/{list_id}/films` (the whole new film list), `DELETE /api/lists/{list_id}/films/{film_id}`,
  `PUT /api/lists/{list_id}/films/{film_id}/position`, `PUT /api/lists/{list_id}/order`.
- Jobs: `ProfileService::retain_recent` (forget idle write- and photo-limit keys) and
  `sweep_photos` (remove stored photo files no row names, older than an hour: replaced photos,
  failed uploads, deleted accounts) and `purge_deleted_entries` (Undo trash older than 10
  minutes, BG-PROF-14), run hourly by `services/api`
- Events: publishes `RatingLogged` (after commit) whenever a user's rating of a film is set, replaced or removed; nothing is published when nothing changed

## Public API

- `ProfileService::new(db, events, identity, verification, catalog, screen)`: identity resolves
  usernames and gives `AccessPolicy`; `verification` (identity's `VerificationService`) says who
  has the blue tick, shown as the lobby's `verified` (FR-03.4, public); catalog gives the film cards (`summaries`); `screen` is the `TextScreen`
  port. Tests: `tests/common::profile_service` (with `FakeScreen`, which blocks `BLOCKED_WORD`).
- `ProfileService::write_review(user, entry, text, spoiler)`, `delete_review` (FR-08.3): own
  entries only; the text is screened first; a review removed by a moderator is `Conflict`, and
  `delete_review` keeps it (answers as for no review, SR-37).
  Diary entries carry `review`; visitors get it only with `Scope::Reviews`.
- `ProfileService::review_source()` → `ReviewSource` (`snapshot`, `remove`): moderation's K5 for
  reviews, adapted in `services/api` (`ProfileReviewSource`). It holds no `ProfileService`, so
  registering it with moderation forms no cycle. The three sources' `snapshot` checks
  `ensure_can_view_in_tools` (a staff tool): staff get any review, list or profile, others
  only what they may browse (authz-policy). Every browsing read uses `ensure_can_view` /
  `visible_owners`, where staff have no bypass (FR-02.4).
- `ProfileService::lobby(viewer, username)`, `visible_diary(viewer, username, year, month, page)`,
  `visible_watchlist(viewer, username, WatchlistSort, unreleased, page)`: visiting (FR-07.8, FR-08.5), privacy checked with
  `Scope::Profile` / `Diary` / `Watchlist`; `NotFound` for unknown and hidden alike; pages of 30,
  pages 1–100, with `FilmCard`s and the filter's `total`. The lobby (BG-PROF-01–03) answers which
  sections the viewer may open (`LobbySections`, one `visible_owners` per section), the counts of
  diary, reviews and lists (`None` for a hidden section; one SQL), and the owner's
  `account_type` (from `VerificationService::verified_as`, `verified` = it is set).
- `visible_diary_months(viewer, username, year)` (BG-PROF-13): viewings per month behind the
  diary's level, not the statistics'. `visible_entry(viewer, id)` (BG-PROF-15): one entry with
  its owner, the diary page's checks (`Scope::Diary`, the review only with `Scope::Reviews`).
- `ProfileService::visible_shelves(viewer, username, ShelfSort, year, page)` (FR-07.6): each
  logged film once with its latest watch date and current rating; `Diary` privacy. `Watched`
  and `Rating` sort in SQL; `Release` sorts the owner's `domain::MAX_SHELF_SCAN` (3000) most
  recently watched films in memory by the year of catalog's release date (`release_dates` in
  chunks of 1000, SR-14).
- Film cards (`FilmCard`, BG-PROF-04) carry the release date (Turkish when catalog knows it,
  `turkish_date`), from one `CatalogService::release_dates` call per page, and the directors
  from `summaries`. The watchlist's `Release` sort and Unreleased filter (BG-PROF-05) read the
  newest `domain::MAX_WATCHLIST_SCAN` (3000) films, ask catalog for their dates in chunks of
  1000, and order them in `domain::watchlist_view` (after today in Istanbul; undated last).
- Lists (FR-07.7): `create_list`, `change_list`, `delete_list`, `add_to_list` (a film twice is
  `Conflict`), `remove_from_list`, `reorder_list` (exactly the list's films),
  `replace_list_films` (the whole new list: adds, removes and orders in one transaction,
  BG-PROF-11), `move_list_film` (`domain::move_film`, BG-PROF-12), `visible_lists` and
  `visible_list` (`Scope::Lists`; it names the owner's display name, photo version and tick,
  BG-PROF-10). Every change to the films bumps `updated_at`. At most 100 lists per user and 500 films per list; texts
  pass `TextScreen` as `ProfileText::List(id)`. `list_source()` → `ListSource` for moderation,
  like `review_source()`.
- Photos (FR-07.4, SEC-PROF-06): `set_photo(user, bytes)` → the new `photo_version`
  (`domain::photo::check_photo` judges the type by the bytes, limits 5 MB and 4096 px, refuses
  animated files, with three texts for a wrong type, an unreadable file and an animated
  one (BG-PROF-07), and strips EXIF/XMP/text metadata without decoding; a JPEG is walked to the
  EOI that ends the image, between scans too, and cut there; only segments decoders need are
  kept and a second frame header is refused; a WebP frame must match its VP8X
  canvas, SR-38). The route takes the body
  unread (SR-13): `check_write_limit`, then `start_photo_upload(user)` → `PhotoUpload` (one of
  `domain::MAX_CONCURRENT_PHOTO_UPLOADS` (4) places, else `RateLimited` at once, then the photo
  limit), then reads at most 5 MB and calls `save_photo(upload, bytes)`; `set_photo` does both
  for callers that already hold the bytes. `remove_photo(user)`,
  `visible_photo(viewer, username)` (`Scope::Profile`, like the lobby). `Lobby::photo_version`
  is `None` without a photo. Files go to a `PhotoStore` (`photos/`): `S3PhotoStore`
  (`photos/s3.rs`, issue #52, ADR 0004) in staging and production, set with `with_photo_store` by
  `services/api` when `S3_*` are set: the private Supabase Storage bucket `profile-photos`,
  path-style URLs under the endpoint's prefix (`…/storage/v1/s3`), SigV4 signed by hand, keys only
  on the server (`S3Settings` hides them in `Debug`). The API reads the object and serves it
  after the privacy check, so the bucket needs no public or signed URL. Development and tests use
  `MemoryPhotoStore`, the default (a restart forgets the files, the `GET` then answers `404`); no
  local S3 container (decision on #52, 2026-12-08). Tests: `tests/photo_s3.rs` against a faked S3
  server (wiremock). Apps fetch the photo with their token (it
  follows the privacy level), not with a bare `<img src>`, at `?v=<photo_version>`: the route
  answers `private, no-cache` with the version as `ETag`, so every view is checked again and an
  unchanged photo is a `304` (sent only after the privacy check). Tests: `profile::photo_samples` builds small JPEG/PNG/WebP files.
- Display name and bio (FR-07.3, SEC-PROF-07): `set_about(user, Option<display_name>, Option<bio>)` → the
  stored `About` (`domain::about_texts` trims both; name 1–50 characters on one line, bio at most
  300 with line breaks; a missing or blank text is none (BG-PROF-06); what is set passes
  `TextScreen` as one text with `ProfileText::Profile(user)`, nothing set skips the filter and
  deletes the row), `about(user)` (own data, `None` until set). The lobby carries
  `display_name` (`None` until set: the apps show the username) and `bio`. Identity owns the
  username only; never copy it here.
- `ProfileService::about_source()` → `AboutSource` (`snapshot`, `remove`, `restore`, SEC-PROF-08):
  moderation's K5 for `ContentKind::User`, keyed by the `UserId`, adapted in `services/api`
  (`ProfileAboutSource`). The snapshot is `domain::about_snapshot` (name, bio, whether a photo
  is set) behind `Scope::Profile`; `remove` clears name, bio and photo together and leaves the
  account; it moves them into `removed_about` and keeps the photo file (the clean-up treats its
  key as in use), so an Admin's `restore` puts them back where the user has not set new ones
  (SR-19). `ReviewSource::restore` and `ListSource::restore` clear `removed_at`. It copies the
  photo store, so take it after `with_photo_store`.
- `ProfileService::visible_stats(viewer, username, year)` → `YearStats` (FR-08.8, SEC-PROF-09):
  `Scope::Stats`; films (distinct) and viewings, minutes (runtime × viewings), viewings per
  month, films per current rating, top 10 genres and directors by films. Grouped in SQL over
  the year's date range, film data from `CatalogService::summaries`; the counting rules are
  pure in `domain::stats` (design §10). At most `domain::MAX_STATS_FILMS` (3000) films of the
  year are read, the most watched first; past it the film figures count those films, viewings
  per month still count every viewing (SR-14). `visible_top_rated(viewer, username, year)`
  (BG-PROF-16): the year's six best current ratings (`domain::stats::top_rated`), `None` unless
  the viewer may also see the diary (single ratings are diary data).
- `ProfileService::film_reviews(viewer, film, page)` → `FilmReviews` (FR-08.7, SEC-PROF-10,
  SEC-PROF-11): the average of the current ratings without suspended users
  (`AccessPolicy::suspended_now`, one query; privacy does not matter) and its count, and a
  page of 30 reviews newest first with author username, spoiler mark, the log's watch date and
  rating and rewatch mark. These three are diary data: `None` unless `visible_owners(Scope::Diary)`
  (one call for the page's authors) allows the author or the viewer wrote the review
  (`domain::shown_viewing`). One review per author, their newest (SR-12; the diary still shows
  all). Reads only the newest `domain::REVIEW_WINDOW` of those ids, suspended authors and those
  `blocked_with(viewer)` left out in SQL, keeps the authors `visible_owners(Scope::Reviews)`
  allows, and reads that page's texts by id; removed reviews are missing for everyone; unknown film is `NotFound`. It also
  answers the ten-bucket rating distribution of the average's raters (BG-PROF-17) and each
  author's display name and photo version (`display_names`, `photo_versions`: the lobby's rule)
  and tick (BG-PROF-18, #431).
- `ProfileService::film_state(user, film)`: the caller's rating, watchlist mark, viewings, last
  watch date and entry, and the lists that hold the film (BG-PROF-08). `film_states(user,
&[film])` (BG-PROF-09): the same short state for up to 100 films, three bounded queries.
- `ProfileService::watched_among(user, films)`: which of at most 600 films the caller rated or
  logged, for the Watched marks on a person page.
- `ProfileService::check_write_limit(user)`: every write route calls it first (SEC-PROF-01).
- `ProfileService::set_favorites(user, &[film])` replaces the ordered list (add, reorder and remove all send the whole list; at most four, no film twice), `favorites(user)` (FR-07.2)
- `ProfileService::rate(user, film, stars)`, `remove_rating`, `rating_of` (FR-08.2)
- `ProfileService::all_ratings()`: every user's ratings in stars, the bulk read for the recommender's matrix
- `ProfileService::ratings_of(&[user])`: the ratings of those users only, for the recommender's fold-in of changed users (an empty slice reads nothing)
- `ProfileService::watched_films(&[user])`: every film those users rated or logged in the diary, once (recommender D10); users who watched nothing are left out
- The recommender reads these three through `ProfileRatingsSource` (`services/api/src/adapters.rs`), its `RatingsSource`
- `ProfileService::add_to_watchlist`, `remove_from_watchlist` (both harmless when repeated), `watchlist(user)` newest first (FR-07.5, FR-08.6), `is_on_watchlist`
- `ProfileService::log_film(user, LogFilm)` → entry id (FR-08.1): the rating becomes the current rating unless a newer viewing of the film has a rating (the same rule for `edit_entry`), the film leaves the watchlist, all or nothing; at most `domain::MAX_LOGS_PER_DAY` (200) entries
  in 24 hours, Undo trash included, then `RateLimited` (SR-14); `edit_entry`, `delete_entry` (own entries only, otherwise `NotFound`; the entry and its review go to the Undo trash), `restore_entry` (within `domain::UNDO_WINDOW`, same ids, a removed review stays removed, also one a moderator removed while the entry was in the trash: `ReviewSource::remove` marks the trash row too; BG-PROF-14); `diary(user, year, month)` newest first (FR-08.5). Watch dates are `YYYY-MM-DD` text checked in SQL (no date crate): a real day, at most tomorrow in UTC.
- `ProfileService::watchers(&[film])`: every `(user, film)` pair waiting for those films, for catalog's release reminders (FR-06.7)
- Lookups for other areas (BG-PROF-19, BG-STAFF-02, SEC-PROF-13): `display_names(viewer, &[user])`
  (recommender's twin and match cards), `photo_versions(viewer, &[user])` (the same cards, and
  chat's `ChatPhotos` through `ProfileChatPhotos`, screenings' `ScreeningPhotos` through
  `ProfileScreeningPhotos`), and `ProfileCardLookup::new(db, policy)`, identity's
  `ProfileCards` for the verification queue and the moderation panel (pool and policy only, no
  service: no reference cycle). All three go through one helper, `cards::visible_cards`
  (`visible_owners(viewer, Scope::Profile)`, then one query on `about` and `photos`), so a name
  or photo is never visible through one door and hidden through another; staff get no bypass
  (decision 7). Repeats are dropped; more than `domain::MAX_LOOKUP_USERS` (200; cards
  `MAX_CARD_USERS`, 100) distinct users is `Internal` (a caller bug). Users who are hidden or
  have nothing are absent.
- `review_film(review)`, `list_title(list)` (BG-PROF-19): the film of a review and the title of a
  list, removed or not, for notification's subject snapshots (`NoticeSubjectsAdapter`). No
  access check: a server-side lookup for the notice to the content's own author; no HTTP
  answer is built from them.
- `ReviewSource::context(review)` → `ReviewFacts` (BG-STAFF-05): entry, film title and year
  (catalog `summaries`), the log's half stars and watch date and the spoiler mark, removed
  reviews included; `None` for an unknown review. Moderation's queue panel reads it through
  `ProfileReviewSource::context`; staff tools only (no viewer).

Planned:

- `ProfileCounts::new(db)`: logged films (diary entries) and reviews not removed by moderation for the admin statistics; implements `identity::StatsSource`, registered in `services/api/src/state.rs` (FR-04.7, ADR 0026; `tests/counts.rs`).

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
