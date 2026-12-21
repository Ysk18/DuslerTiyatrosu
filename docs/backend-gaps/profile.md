# Backend gaps: profile area (BG-PROF)

Implementer: **@cigdemahmet27** (crate `profile`, its routes in `crates/profile/src/http.rs`, its
tests). Base: `main` 160fb382. Sources: the gap list (`backend-gaps-source.md`, kept with the frontend rebuild, not in this repository) section "Profile area", plus the
profile-owned rows of "Discovery" (per-film diary state, watched flags, `on_watchlist`, "Watched
2×", rating distribution, review author id).

> **Reconciled 2026-12-16 (coordinator).** Migrations have fixed names (plan order 4–6). BG-PROF-04
> carries `directors: Vec<ProfilePersonDto>` (all directors in credit order), the same shape as catalog's
> `FilmCardDto.directors` and screenings' `ScreeningFilm.directors`. BG-PROF-05 reads at most the 3000
> newest watchlist films and asks catalog in chunks of 1000 (catalog's cap). Profile also implements two
> items specified in staff.md: `ProfileCardLookup` (BG-STAFF-02, decision 7: no staff bypass, one helper
> shared with `display_names` and `photo_versions`) and `ReviewSource::context` (BG-STAFF-05). Security
> rows: new SEC-PROF-12 (BG-PROF-14), SEC-PROF-13 (BG-PROF-19 and the profile cards); existing rows
> updated: SEC-PROF-02, SEC-PROF-05, SEC-PROF-07 (BG-PROF-06), SEC-PROF-09, SEC-PROF-11.
> **Builder check 2026-12-16:** three part branches (`--profile-providers`, `--profile`,
> `--profile-release-dates`; see "Order of work"); named signature exceptions for BG-PROF-05
> (`visible_watchlist`), BG-PROF-06 (`set_about`) and BG-PROF-18 (`FilmReview` fields).

Conventions used below (all match the crate today):

- Pages: 30 items, pages 1–100 (`domain::PAGE_SIZE`, `domain::check_page`), `split_page`.
- Visiting reads: `visible_owner(viewer, username, Scope::…)`; hidden or unknown is
  `AppError::NotFound`. Lists of owners: `AccessPolicy::visible_owners`.
- Every write route calls `check_write_limit(actor.id)` first (SEC-PROF-01).
- Dates on the wire: `YYYY-MM-DD` strings with `#[schema(format = Date)]`; times: RFC 3339
  (`time::serde::rfc3339`, `#[schema(value_type = String, format = DateTime)]`).
- Every new DTO goes into `ApiDoc` `components(schemas(...))`, every new handler into `paths(...)`.
- Each item starts with a **Trace** line: the UI review finding ids (UI-nnn, PR #324; no RR-nnn
  is known for these rows) and the frame ids, for the commit messages, e.g.
  `feat(profile): visible sections and counts in the lobby (BG-PROF-01, UI-070, W-PROFILE-01)`
  (item, finding ids, frame ids, as the owner prompt says). HTTP tests without a named file go
  into `services/api/tests/profile_http.rs`.
- "Contract placeholder" is what the contract stage (`feat/backend-gaps--contract`) returns before
  the logic exists. It must compile and keep every existing test green.

## Cross-crate calls this spec relies on

| Call                                                                                                                                                                                                                                                                                                                                                   | Kind                                                      | Owner / writer               | Used by                |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------- | ---------------------------- | ---------------------- |
| `identity::AccessPolicy::{ensure_can_view, visible_owners, blocked_with, suspended_now}`                                                                                                                                                                                                                                                               | existing                                                  | identity                     | all visiting reads     |
| `IdentityService::{user_id_by_username, usernames}`                                                                                                                                                                                                                                                                                                    | existing                                                  | identity                     | lobby, lists, entry    |
| `VerificationService::verified_as(user) -> Option<(AccountType, OffsetDateTime)>`                                                                                                                                                                                                                                                                      | existing                                                  | identity (verified accounts) | BG-PROF-02             |
| `VerificationService::is_verified(&[UserId])`                                                                                                                                                                                                                                                                                                          | existing                                                  | identity                     | BG-PROF-10, BG-PROF-18 |
| `CatalogService::summaries(&[FilmId])` (title, poster, year, genres, runtime, directors)                                                                                                                                                                                                                                                               | existing                                                  | catalog                      | every card             |
| **`CatalogService::release_dates(&[FilmId]) -> Result<HashMap<FilmId, catalog::ReleaseDate>, AppError>`** with `pub struct ReleaseDate { pub date: time::Date, pub turkish: bool }` — the Turkish release date when catalog has one (`catalog.releases_tr`), else the primary `films.release_date`; films with neither are absent; one `ANY($1)` query | new, **catalog.md BG-CAT-12** (at most 1000 ids per call) | BG-PROF-04, BG-PROF-05       |
| `catalog::today_in_istanbul() -> time::Date`                                                                                                                                                                                                                                                                                                           | existing (`crates/catalog/src/jobs.rs`)                   | catalog                      | BG-PROF-05             |

Profile **provides** to other crates (new public service methods, all in `service.rs`):

| Method                                                                                                                                                                                                | For                                                                                                                                                                                                                                                                                                                      |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `ProfileService::display_names(viewer: Option<&Actor>, users: &[UserId]) -> Result<HashMap<UserId, String>, AppError>`                                                                                | recommender `UserCard.display_name` (BG-SOC-02), reused inside profile                                                                                                                                                                                                                                                   |
| `ProfileService::review_film(review: Uuid) -> Result<Option<FilmId>, AppError>`                                                                                                                       | notification subjects (BG-SOC-07), via `services/api` adapter                                                                                                                                                                                                                                                            |
| `ProfileService::list_title(list: Uuid) -> Result<Option<String>, AppError>`                                                                                                                          | notification subjects (BG-SOC-07), via adapter                                                                                                                                                                                                                                                                           |
| `ProfileService::photo_versions(&self, viewer: Option<&Actor>, users: &[UserId]) -> Result<HashMap<UserId, String>, AppError>`                                                                        | chat `ChatUser.photo_version` (BG-CHAT-01) through chat's `ChatPhotos` port and the `ProfileChatPhotos` adapter                                                                                                                                                                                                          |
| `ProfileCardLookup::new(PgPool, identity::AccessPolicy)` implementing `identity::ProfileCards::cards(&self, viewer: &Actor, users: &[UserId])` (**staff.md BG-STAFF-02**, decision 7)                 | verification (applicant names), moderation (author card)                                                                                                                                                                                                                                                                 |
| `ReviewSource::context(&self, review: Uuid) -> Result<Option<ReviewFacts>, AppError>` (**staff.md BG-STAFF-05**); `ReviewSource` gains a `catalog: CatalogService` field (built in `review_source()`) | moderation's queue panel through the `ProfileReviewSource` adapter                                                                                                                                                                                                                                                       |
| `GET /api/profiles/me/films?ids=` (BG-PROF-09)                                                                                                                                                        | the discovery screens: search results ("Watched 2×"), person page ("You've watched 4 of her 10 films"), Coming Soon (`on_watchlist`). **Catalog does not need to call profile**: the client asks profile for the films it shows. The catalog writer gives the director on `FilmCardDto`; profile gives nothing for that. |

---

## BG-PROF-01 · Lobby: which sections the visitor may see, and the counts line

Trace: UI-070, UI-019 · frames W-PROFILE-05, W-PROFILE-01, M-PROFILE-02, M-PROFILE-01 · commit type `feat`.

1. **Frames / findings:** W-PROFILE-05, W-PROFILE-01, M-PROFILE-02, M-PROFILE-01 ("412 FILMS · 38
   REVIEWS · 6 LISTS"); W-PROFILE-01 `.not-matched-diary-and-lists-hidden`, UI-070 (a
   hidden section is simply missing).
2. **Contract** (`LobbyDto`, new fields; new DTO):

   ```rust
   /// Which sections of this cinema the caller may open (FR-02.3, FR-07.8). A `false` section is
   /// left out of the page with no lock or placeholder (SC-02.1).
   #[derive(Debug, Serialize, ToSchema)]
   pub struct LobbySectionsDto {
       diary: bool,     // diary, Watched shelf, individual ratings
       reviews: bool,
       lists: bool,
       watchlist: bool,
       stats: bool,
   }
   // LobbyDto gains:
   sections: LobbySectionsDto,
   /// Different films in the diary; `null` when `sections.diary` is false.
   film_count: Option<u32>,
   /// Reviews not removed by moderation; `null` when `sections.reviews` is false.
   review_count: Option<u32>,
   /// Lists not removed by moderation; `null` when `sections.lists` is false.
   list_count: Option<u32>,
   ```

   `Lobby` (service struct) gains `sections: LobbySections` (same five bools, `Copy`) and the
   three `Option<u32>`. Route unchanged: `GET /api/profiles/{username}` (login optional, 200/401/404).

3. **Behaviour:** after `visible_owner(viewer, username, Scope::Profile)` succeeds, the service asks
   `policy.visible_owners(viewer, &[owner], scope)` once per scope `Diary, Reviews, Lists,
Watchlist, Stats` (five calls; each is one query plus a match lookup for `matches_only`). The
   owner gets all `true`. Staff get what any visitor gets (no bypass, FR-02.4). Counts come from
   one SQL statement and are `None` for a hidden section (never computed then):
   - `film_count` = `count(DISTINCT film_id)` of `profile.diary_entries` of the owner (the
     Watched shelf's size; a film only rated is not counted).
   - `review_count` = reviews of the owner's entries with `removed_at IS NULL`.
   - `list_count` = `profile.lists` of the owner with `removed_at IS NULL`.
     A deleted account is `NotFound` already (no user). A suspended or blocked owner is `NotFound`
     already (`ensure_can_view`).
4. **Access:** the lobby's existing `Scope::Profile` check; each flag and count follows its own
   scope through `visible_owners`. A visitor never learns a count of a hidden section (the field is
   `null`, not 0).
5. **Data:** no migration. `store::lobby_counts(db, owner) -> (i64, i64, i64)`:
   `SELECT (SELECT count(DISTINCT film_id) FROM profile.diary_entries WHERE user_id = $1),
(SELECT count(*) FROM profile.reviews r JOIN profile.diary_entries e ON e.id = r.entry_id
 WHERE e.user_id = $1 AND r.removed_at IS NULL),
(SELECT count(*) FROM profile.lists WHERE user_id = $1 AND removed_at IS NULL)`
   (indexes `diary_entries_user_watched_idx`, `reviews.entry_id` unique, `lists_user_id_idx`).
6. **Cross-crate:** `AccessPolicy::visible_owners` (existing).
7. **Tests:** `crates/profile/tests/visiting.rs`:
   `lobby_sections_follow_each_privacy_level` (owner sets diary private, lists matches_only:
   stranger gets `diary=false, lists=false`, a match gets `lists=true`, owner all true);
   `lobby_counts_are_null_for_hidden_sections` (hiding test: private diary → `film_count None`,
   reviews public → `Some`); `lobby_counts_count_distinct_films_and_skip_removed`
   (a rewatch counts one film; a review removed by `review_source().remove` and a list removed by
   `list_source().remove` are not counted); add these hiding tests to SEC-PROF-02.
   HTTP `services/api/tests/profile_http.rs`:
   `lobby_answers_sections_and_counts` (JSON shape, `null` for hidden).
8. **Contract placeholder:** every `sections` flag `false`, all three counts `None`.
9. **Frontend use:** W-/M-PROFILE-01/02 render only sections with `true`, and the counts line from
   the three numbers (each part left out when `null`); no more per-section `404` probing.

## BG-PROF-02 · Lobby: the account type of a verified cinema

Trace: UI-158, UI-100 · frames W-PROFILE-01, M-PROFILE-01, W-VERIFIED-04, M-VERIFIED-05 · commit type `feat`.

1. **Frames / findings:** UI-158 (W-VERIFIED-01 promise "Your account type on your cinema"),
   M-VERIFIED-05 tick sheet, W-VERIFIED-04 profile header ("· Film club"), cinema tick tooltip
   ("Verified film club"). Implementer: @cigdemahmet27 (the field is profile's DTO; identity's
   method already exists).
2. **Contract:** `LobbyDto` gains
   `/// The blue tick's account type; `null`unless`verified`. account_type: Option<identity::AccountType>`
   (the existing `snake_case` enum `film_club | independent_cinema | festival | critic`, already a
   schema). `verified` stays and equals `account_type.is_some()`.
3. **Behaviour:** replace the lobby's `is_verified(&[owner])` call with
   `verification.verified_as(owner)`: `Some((type, _))` → `verified = true, account_type = Some(type)`.
   A revoked tick → both off. The approval date is not exposed.
4. **Access:** public like the tick (FR-03.4); shown only when the lobby itself is visible.
5. **Data:** none.
6. **Cross-crate:** `VerificationService::verified_as` (existing).
7. **Tests:** `crates/profile/tests/verified.rs`: `lobby_names_the_account_type_of_a_verified_owner`,
   `a_revoked_tick_has_no_account_type`.
8. **Contract placeholder:** `account_type: None`.
9. **Frontend use:** cinema header "· Film club" next to the tick; tick tooltip text from the type.

## BG-PROF-03 · Totals on paged sections

Trace: UI-019 · frames W-PROFILE-05, W-PROFILE-01, W-DIARY-04, W-PROFILE-04 · commit type `feat`.

1. **Frames:** W-PROFILE-05/01 ("WATCHLIST 24 FILMS", "WATCHED 412 FILMS", "LISTS 6 LISTS"),
   W-DIARY-04, W-PROFILE-04, lobby "Diary · 212 entries in 2026".
2. **Contract:** add `/// Items matching the request's filters, over all pages. total: u32` to
   `DiaryPageDto`, `ShelvesPageDto`, `WatchlistPageDto`, `ListsPageDto`. `Page<T>` gains
   `pub total: u32`.
3. **Behaviour:** the count uses the same filters as the page:
   - diary: entries of the owner in `year`/`month` (all when absent);
   - shelves: distinct films of the owner in `year` (all when absent);
   - watchlist: films on it, or only unreleased ones with `unreleased=true` (BG-PROF-05);
   - lists: lists with `removed_at IS NULL`.
     The total is computed only after the section's privacy check passed (a hidden section is still
     `404`). A page beyond the end answers `total` with an empty list.
4. **Access:** unchanged per route (`Diary`, `Diary`, `Watchlist`, `Lists`).
5. **Data:** four `count` queries in `store.rs` next to the page queries, same `WHERE`
   (`store::diary_count`, `shelves_count`, `watchlist_count`, `lists_count`). No migration.
6. **Cross-crate:** none (the unreleased watchlist total uses BG-PROF-05's catalog call and comes
   with BG-PROF-05 on `--profile-release-dates`; on `--profile` the watchlist total is the plain
   count). `ListView.films.total` (one list's films) stays `0`: `ListDto` has no total field, so
   nothing reads it.
7. **Tests:** in `diary.rs`, `shelves.rs`, `watchlist.rs`, `lists.rs`:
   `<section>_total_counts_every_page` (31 items → page 1 `total 31`, `has_more`),
   `diary_total_follows_the_month_filter`, `shelves_total_counts_a_rewatch_once`.
8. **Contract placeholder:** `total: 0`.
9. **Frontend use:** the section kickers show the exact number instead of "30+".

## BG-PROF-04 · Release date and director on profile film cards

Trace: UI-161, UI-075 · frames W-PROFILE-05, W-PROFILE-06, W-DIARY-04, M-PROFILE-02, M-DIARY-05, W-LISTS-03 · commit type `feat`.

1. **Frames / findings:** W-PROFILE-05, W-PROFILE-06 `.coming-soon-labels`, W-DIARY-04,
   M-PROFILE-02, M-DIARY-05, UI-161 ("Coming soon · 12 Dec", "19 Dec · Worldwide date");
   W-LISTS-03 (director on list rows).
2. **Contract:** `ProfileFilmCard` (and the service `FilmCard`) gains:

   ```rust
   /// `YYYY-MM-DD`: the Turkish release date when known, else the primary release date;
   /// `null` when the catalogue has none.
   #[schema(format = Date)]
   release_date: Option<String>,
   /// `release_date` is the Turkish date; `false` when it is the worldwide date or absent.
   turkish_date: bool,
   /// Directors in credit order; empty when the film's details are not stored.
   directors: Vec<ProfilePersonDto>,
   ```

   `#[derive(Debug, Serialize, ToSchema)] pub struct ProfilePersonDto { /// Catalog's person id
(`GET /api/people/{id}`). id: i64, name: String }`.
   Every profile route that returns `ProfileFilmCard` carries them (lobby favorites, diary, shelves,
   watchlist, lists, list previews, BG-PROF-16).

3. **Behaviour:** `ProfileService::cards` calls `catalog.summaries(films)` (as today) and
   `catalog.release_dates(films)` once per page; `directors` = `summary.directors` (id and name).
   Clients decide "Coming soon": `release_date > today` in Europe/Istanbul.
4. **Access:** public catalogue data.
5. **Data:** none in profile.
6. **Cross-crate:** `CatalogService::release_dates` (new, catalog writer), `summaries` (existing).
7. **Tests:** `crates/profile/tests/watchlist.rs`
   `watchlist_cards_carry_the_turkish_release_date_when_known` (seed `catalog.releases_tr` →
   `turkish_date = true`; a film with only `films.release_date` → `false`; none → `None`);
   `lists.rs` `list_cards_name_the_directors_in_credit_order`.
8. **Contract placeholder:** `release_date: None, turkish_date: false`; `directors` mapped from the
   summary already read (real, no new call).
9. **Frontend use:** watchlist posters show "Coming soon · {date}" (+ "Worldwide date" when
   `turkish_date` is false); list rows show "2023 · Nuri Bilge Ceylan" as a `PersonLink`.

## BG-PROF-05 · Watchlist: the Unreleased filter and the release-date sort

Trace: UI-161 · frames W-DIARY-04, M-DIARY-05 · commit type `feat`.

1. **Frames:** W-DIARY-04 `.unreleased-only` ("4 UNRELEASED", sort "Release date"), M-DIARY-05,
   UI-161.
2. **Contract:** `GET /api/profiles/{username}/watchlist` takes a new query struct (replaces
   `PageQuery` for this route only):

   ```rust
   #[derive(Debug, Deserialize, IntoParams)]
   #[into_params(parameter_in = Query)]
   pub struct WatchlistQuery {
       /// `added` (default, most recently added first) or `release` (soonest release first,
       /// films without a date last).
       sort: Option<String>,
       /// `true`: only films whose release date (Turkish, else worldwide) is after today in
       /// Istanbul. Default `false`.
       unreleased: Option<bool>,
       /// 1–100, default 1; 30 films per page.
       page: Option<u32>,
   }
   ```

   `domain::WatchlistSort { Added, Release }` with `parse(Option<&str>)` like `ShelfSort`
   (anything else → `Validation("Sort the watchlist by `added`or`release`.")`, 422).
   Responses unchanged (200 `WatchlistPageDto` with `total`, 401, 404, 422).
   Service (a named exception to the frozen signatures, owner prompt §4):
   `ProfileService::visible_watchlist(viewer, username, sort: WatchlistSort, unreleased: bool, page)`.

3. **Behaviour:**
   - `sort=added, unreleased=false`: today's SQL page.
   - Otherwise: read the film ids of the owner's watchlist in added order, at most
     `MAX_PAGE × PAGE_SIZE` = 3000 (the most any page can show; `store::watchlist(db, owner, Some(3000), 0)`), ask `catalog.release_dates` in chunks of 1000 ids (catalog's cap), then in memory: filter `date > catalog::today_in_istanbul()`
     when `unreleased`; sort by `(date is None, date, added order index)` for `release` (index 0 = most recently
     added, so equal dates keep "most recently added first");
     then `skip(offset).take(31)` and `split_page`. `total` = length after the filter
     (of those 3000 at most; documented on the field).
   - A film released today is not unreleased. A film without a date is never unreleased.
4. **Access:** `Scope::Watchlist`, unchanged.
5. **Data:** none.
6. **Cross-crate:** `CatalogService::release_dates` (new), `catalog::today_in_istanbul` (existing).
7. **Tests:** `watchlist.rs`: `unreleased_keeps_only_films_after_today_in_istanbul` (films
   yesterday, today, next month, no date → only next month), `release_sort_puts_undated_last`,
   `a_bad_watchlist_sort_is_refused`; hiding test `a_private_watchlist_stays_hidden_with_filters`
   (`unreleased=true` on a private watchlist → `NotFound`). HTTP: `watchlist_takes_sort_and_unreleased`.
8. **Contract placeholder:** parse the query, ignore `sort`/`unreleased`, return today's page.
9. **Frontend use:** the Unreleased chip and the Release date sort on W-DIARY-04 / M-DIARY-05.

## BG-PROF-06 · A display name that may be empty

Trace: UI-173 · frames W-PROFILE-05, M-PROFILE-04 · commit type `feat`.

1. **Frames / findings:** W-PROFILE-05, M-PROFILE-04, UI-173.
2. **Contract:**
   - `AboutRequest.display_name: Option<String>` with `#[serde(default)]`: `null`, missing or blank
     → no display name (the apps show the username). Doc: "1–50 characters on one line after
     trimming; `null` or blank removes it."
   - `AboutDto.display_name: Option<String>`; service `About.display_name: Option<String>`.
   - `PUT /api/profiles/me/about` stays `200 AboutDto` / 401 / 422 / 429.
   - Service (a named exception to the frozen signatures, owner prompt §4):
     `ProfileService::set_about(user, display_name: Option<&str>, bio: Option<&str>)`. Its callers
     outside the crate change with it: `services/api/tests/adapters.rs:232`,
     `services/api/tests/moderation_http.rs:429` and `:522` (pass `Some("Ada")`).
3. **Behaviour:** `domain::about_texts(display_name: Option<&str>, bio: Option<&str>) ->
Result<(Option<&str>, Option<&str>), AppError>`: trim; blank → `None`; limits as today. The
   filter screens only what is set (`name`, `bio` or `name\n\nbio`); nothing set → no screen call.
   Both `None` → delete the `profile.about` row (the lobby then reads `None`/`None`, same as a user
   who never set them). `about_snapshot` already takes `Option<&str>`.
4. **Access:** own data.
5. **Data:** migration `20261216130300_profile_about_optional_display_name.sql` (fixed name, plan order 4):
   `ALTER TABLE profile.about ALTER COLUMN display_name DROP NOT NULL;
ALTER TABLE profile.about ADD CONSTRAINT about_not_empty CHECK (display_name IS NOT NULL OR bio IS NOT NULL);`
   (existing rows all have a name, so the constraint holds). `store::set_about` binds
   `Option<&str>`; new `store::delete_about(db, user)`. The readers of the column change too:
   `store::about_of` returns `(Option<String>, Option<String>)` (a `String` cannot decode `NULL`),
   `ProfileService::about` maps it without wrapping in `Some`, and `AboutSource::snapshot` passes
   the `Option` to `about_snapshot`.
6. **Cross-crate:** `TextScreen` port (existing).
7. **Tests:** `domain.rs` unit `a_blank_display_name_is_none`; `about.rs`
   `a_bio_without_a_display_name_is_saved`, `clearing_both_removes_the_row`,
   `the_filter_screens_only_the_bio_when_no_name`; HTTP `about_accepts_a_null_display_name`.
   Existing tests that expect a blank name to be refused change to the new rule (blank → no
   name): `crates/profile/tests/about.rs` (the `""` and `"   "` cases of the refusal loop),
   `crates/profile/src/domain.rs` (the `"   "` case of the `about_texts` unit test) and
   `services/api/tests/profile_http.rs` (`{"display_name": "   "}`). Security: update SEC-PROF-07's
   measure ("name 1–50 characters on one line, or none").
8. **Contract placeholder:** accept `Option`, map `None` to the old validation error ("Write a
   display name." 422) until the logic lands.
9. **Frontend use:** the editors no longer pre-fill or require a name.

## BG-PROF-07 · A distinct refusal for an unreadable or animated image

Trace: UI-172 · frames W-PROFILE-02, M-PROFILE-03 · commit type `fix (a broken JPEG is refused as a wrong type today)`.

1. **Frames / findings:** W-PROFILE-02, M-PROFILE-03, UI-172.
2. **Contract:** unchanged route and status (`422 validation`); three distinct messages:
   - wrong type (bytes are not JPEG/PNG/WebP): "Use a JPEG, PNG or WebP image." (as today);
   - right type, cannot be read (cut off, broken structure, zero size): "Couldn't read this
     image. Use a JPEG, PNG or WebP image.";
   - animated PNG/WebP: "Animated images aren't supported. Use a still JPEG, PNG or WebP image."
     Add the two new texts to `design/copy.md` (M-PROFILE-03 / W-PROFILE-02 error row) in the PR.
3. **Behaviour:** `jpeg`, `png`, `webp` cleaners return `Result<Cleaned, Refusal>` with
   `enum Refusal { Broken, Animated }` instead of `Option`; `check_photo` maps `Broken →
unreadable()`, `Animated → animated()`, zero width/height → `unreadable()`. The type sniff
   failure stays `unsupported()`.
4. **Access:** own upload.
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `domain/photo.rs` units: `a_broken_or_cut_off_file_is_refused` now expects the
   unreadable text; `animated_images_are_refused_for_now` expects the animated text;
   `other_types_are_refused_whatever_their_name` unchanged.
8. **Contract placeholder:** none (no contract change).
9. **Frontend use:** the app shows the server text; it now tells a broken file from a wrong type.

## BG-PROF-08 · The caller's state of one film: viewings, last watch, lists

Trace: UI-012, UI-020 · frames W-FILM-01, M-FILM-01, W-LISTS-01, M-LISTS-01, W-DIARY-03 · commit type `feat`.

1. **Frames:** W-FILM-01 / M-FILM-01 ("You watched this 2 times, last on 3 Nov"), W-LISTS-01 /
   M-LISTS-01 (the lists that hold a film), W-DIARY-03 side panel (current rating: already
   `rating`, no change needed).
2. **Contract:** `FilmStateDto` gains:

   ```rust
   /// Diary entries of this film.
   viewings: u32,
   /// The latest watch date (`YYYY-MM-DD`); `null` without viewings.
   #[schema(format = Date)]
   last_watched: Option<String>,
   /// The diary entry of that latest viewing (diary order); `null` without viewings.
   last_entry_id: Option<Uuid>,
   /// The caller's lists (not removed by moderation) that hold the film, newest list first.
   lists: Vec<Uuid>,
   ```

   `logged` stays (`viewings > 0`). Route unchanged: `GET /api/profiles/me/films/{film_id}`.

3. **Behaviour:** one query for the viewings:
   `SELECT count(*), max(watched_on)::text, (array_agg(id ORDER BY watched_on DESC, created_at DESC, id DESC))[1]
 FROM profile.diary_entries WHERE user_id = $1 AND film_id = $2`; one for the lists:
   `SELECT l.id FROM profile.lists l JOIN profile.list_films f ON f.list_id = l.id
 WHERE l.user_id = $1 AND f.film_id = $2 AND l.removed_at IS NULL ORDER BY l.created_at DESC, l.id DESC`
   (at most 100 lists, `domain::MAX_LISTS`). An unknown film answers zeros (as today).
4. **Access:** own data only (`Actor`).
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `diary.rs` `film_state_counts_viewings_and_names_the_latest_entry` (two logs,
   back-dated one → latest is the newer date); `lists.rs`
   `film_state_lists_the_callers_lists_that_hold_it` (another user's list and a removed list are
   not listed).
8. **Contract placeholder:** `viewings: 0, last_watched: None, last_entry_id: None, lists: vec![]`.
9. **Frontend use:** film page line "You watched this {n} times, last on {date}" linking to the
   entry; the add-to-list dialog ticks the boxes without reading every list.

## BG-PROF-09 · The caller's state of many films (discovery screens)

Trace: UI-112 (UI-049 for the search dropdown's "Watched" part; its director is catalog's) · frames SEARCH-02, W-DIARY-01, W-PROFILE-03, W-LISTS-04, W-PERSON-01, M-PERSON-01, W-SOON-01, M-SOON-01 · commit type `feat`.

1. **Frames / findings:** SEARCH-02, W-DIARY-01, W-PROFILE-03, W-LISTS-04 ("Watched 2×" in film
   search results); PERSON-01, UI-112 ("You've watched 4 of her 10 films", Watched marks);
   SOON-01 (`on_watchlist` bookmark without one call per film).
2. **Contract:** new route `GET /api/profiles/me/films?ids=603,27205,…` (bearer).

   ```rust
   #[derive(Debug, Deserialize, IntoParams)]
   #[into_params(parameter_in = Query)]
   pub struct FilmIdsQuery {
       /// Comma-separated TMDB ids, 1–100 of them, each a positive whole number.
       ids: Option<String>,
   }
   #[derive(Debug, Serialize, ToSchema)]
   pub struct FilmStateItemDto {
       film_id: i64,
       /// The caller's current rating in stars.
       rating: Option<f32>,
       on_watchlist: bool,
       /// Diary entries of this film ("Watched 2×").
       viewings: u32,
       /// Rated or logged: what "watched" means everywhere (recommender D10).
       watched: bool,
   }
   #[derive(Debug, Serialize, ToSchema)]
   pub struct FilmStatesDto {
       /// One item per distinct requested id, in the request's order.
       films: Vec<FilmStateItemDto>,
   }
   ```

   Responses: 200 `FilmStatesDto`; 401; 422 `validation` ("Send 1–100 film ids, separated by
   commas."): missing, empty, more than 100, non-numeric or non-positive id. Handler
   `film_states`; axum route `.route("/profiles/me/films", get(film_states))`.

3. **Behaviour:** parse and de-duplicate keeping the first position. Three bounded queries with
   `= ANY($2::bigint[])`: `profile.ratings`, `profile.watchlist`, and `SELECT film_id, count(*)
FROM profile.diary_entries WHERE user_id = $1 AND film_id = ANY($2) GROUP BY film_id`. Ids
   that are not films answer all-empty items (no catalogue lookup, no existence leak). Not counted
   against the write limit (a read).
4. **Access:** own data only. Another user's watched marks are **not** offered (that would be
   diary data across many users; out of scope).
5. **Data:** none (existing primary keys `(user_id, film_id)` and the diary user index).
6. **Cross-crate:** none. Catalog does not call profile; the client merges.
7. **Tests:** `watched.rs` `film_states_answer_each_requested_film_once_in_order`,
   `watched_means_rated_or_logged`, `unknown_films_answer_empty_states`; HTTP
   `film_states_refuse_more_than_100_ids`, `film_states_need_a_token` (covered by
   `protected_routes.rs`).
8. **Contract placeholder:** every requested id with `rating: None, on_watchlist: false,
viewings: 0, watched: false` (validation already real).
9. **Frontend use:** after each page of search results, a person's filmography (batches of 100) or
   Coming Soon, one call marks "Watched 2×", Watched ticks, the "You've watched N of M" count and
   the bookmarks.

## BG-PROF-10 · A list's owner and "updated {date}"

Trace: UI-075 · frames W-LISTS-03, M-LISTS-04 · commit type `feat`.

1. **Frames:** W-LISTS-03, M-LISTS-04 (owner's photo, display name, tick; "updated {date}";
   Report/Block on a list need the owner id).
2. **Contract:** `ListDto` gains

   ```rust
   owner: ListOwnerDto,
   /// Last change of the texts or the films (RFC 3339).
   #[serde(with = "time::serde::rfc3339")]
   #[schema(value_type = String, format = DateTime)]
   updated_at: OffsetDateTime,
   ```

   `#[derive(Debug, Serialize, ToSchema)] pub struct ListOwnerDto { id: Uuid, username: String,
display_name: Option<String>, /// As the lobby's: the photo is at GET
/api/profiles/{username}/photo?v=… photo_version: Option<String>, verified: bool }`.
   `ListDto.username` stays (same value as `owner.username`) for this round.

3. **Behaviour:** `visible_list` reads `about`, `photo_of` and `is_verified` for the owner.
   `updated_at` is bumped (`UPDATE profile.lists SET updated_at = now() WHERE id = $1`) inside the
   same transaction by `add_to_list`, `remove_from_list` (only when a row was deleted),
   `reorder_list`, BG-PROF-11 and BG-PROF-12; `change_list` already sets it.
4. **Access:** the list's `Scope::Lists` check. The lobby-level `Scope::Profile` is implied (the
   effective level of a section is the stricter of the section and the profile), so the display
   name and photo version are never more visible than the list.
5. **Data:** migration `20261216130400_profile_lists_updated_at_backfill.sql` (fixed name, plan order 5):
   `UPDATE profile.lists l SET updated_at = greatest(l.updated_at, f.last) FROM (SELECT list_id,
max(added_at) AS last FROM profile.list_films GROUP BY list_id) f WHERE f.list_id = l.id;`
   `store::list_info` returns `updated_at` too.
6. **Cross-crate:** `VerificationService::is_verified` (existing).
7. **Tests:** `lists.rs` `adding_or_moving_a_film_updates_the_list_time`,
   `list_names_its_owner_with_display_name_and_photo`; hiding test
   `a_hidden_lists_owner_is_not_revealed` (private lists → `NotFound`, no owner data); add it to
   SEC-PROF-02's Test column (the owner's name and photo on a list follow the list's level).
8. **Contract placeholder:** `owner` from `view.owner`/`username` with `display_name: None,
photo_version: None, verified: false`; `updated_at: OffsetDateTime::UNIX_EPOCH`.
9. **Frontend use:** list header with `UserLink` + tick + photo; "updated {date}"; Report/Block use
   `owner.id` without reading the lobby.

## BG-PROF-11 · Replace a list's films in one call (add, remove and order)

Trace: UI-075 · frames W-LISTS-04, M-LISTS-03 · commit type `feat`.

1. **Frames:** W-LISTS-04 `.edit-list-drag-and-add`, M-LISTS-03.
2. **Contract:** new route `PUT /api/lists/{list_id}/films` (bearer), body
   `ListFilmsRequest { /// The whole list in its new order: at most 500 films, none twice. films: Vec<i64> }`.
   Responses: 204; 401; 404 `not_found` (not the caller's list, or a film not in the catalogue);
   409 `conflict` (the list was removed); 422 `validation` (more than 500, or a film twice: "A list
   holds each film once, at most 500."); 429.
3. **Behaviour:** `ProfileService::replace_list_films(user, list, &[FilmId])` (the handler
   already called `check_write_limit`; do not count again): `domain::check_list_films(films)` (≤ `MAX_LIST_FILMS`, no duplicates); in one transaction:
   `lock_user_lists`, `own_list_in`, `DELETE … WHERE list_id = $1 AND film_id <> ALL($2)`,
   `INSERT … SELECT … FROM UNNEST($2) WITH ORDINALITY ON CONFLICT (list_id, film_id) DO UPDATE SET
position = EXCLUDED.position` (new rows keep `added_at = now()`), bump `updated_at`. A foreign key
   error → `NotFound`. An empty list is allowed (clears the list). `PUT …/order` stays.
4. **Access:** own list only (`NotFound` otherwise).
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `domain.rs` unit `check_list_films_refuses_duplicates_and_501`; `lists.rs`
   `replacing_adds_removes_and_orders_at_once`, `replacing_another_users_list_is_not_found`,
   `replacing_a_removed_list_is_a_conflict`, `an_unknown_film_leaves_the_list_unchanged`.
8. **Contract placeholder:** `check_write_limit`, then `Ok(StatusCode::NO_CONTENT)` without a change.
9. **Frontend use:** Save in the list editor sends one call.

## BG-PROF-12 · Move one film

Trace: UI-075 · frames M-LISTS-03, W-LISTS-04 · commit type `feat`.

1. **Frames:** M-LISTS-03 `.reorder-drag-and`, W-LISTS-04.
2. **Contract:** new route `PUT /api/lists/{list_id}/films/{film_id}/position` (bearer), body
   `ListPositionRequest { /// 1 = first; at most the number of films on the list. position: u32 }`.
   Responses: 204; 401; 404 (not the caller's list, or the film is not on it); 409 (removed list);
   422 (`position` 0 or beyond the end: "Choose a position from 1 to {n}."); 429. axum:
   `.route("/lists/{list_id}/films/{film_id}/position", put(move_list_film))`.
3. **Behaviour:** in one transaction with `lock_user_lists`: read the ordered films
   (`list_films(None)`), `domain::move_film(&current, film, position) -> Result<Vec<FilmId>, AppError>`
   (pure), `set_list_order`, bump `updated_at`. Moving to the same place is a no-op 204.
4. **Access:** own list only.
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `domain.rs` units `move_film_to_first_last_and_middle`, `move_film_out_of_range`;
   `lists.rs` `moving_one_film_keeps_the_others_in_order`.
8. **Contract placeholder:** `check_write_limit`, then 204.
9. **Frontend use:** the app moves a film without reading up to 500 films.

## BG-PROF-13 · Diary month counts without the statistics

Trace: none in the source row (UI-070 for the hidden-section side) · frames W-DIARY-03, M-DIARY-04 · commit type `feat`.

1. **Frames:** W-DIARY-03, M-DIARY-04 (month list of the filter).
2. **Contract:** new route `GET /api/profiles/{username}/diary/months?year=` (login optional).
   Query `DiaryMonthsQuery { /// Required, 1–9999. year: Option<i32> }`. Response
   `DiaryMonthsDto { year: i32, /// Twelve months, January first. months: Vec<MonthCountDto> }`
   (reuses `MonthCountDto { month, viewings }`). 200; 401 (bad token); 404 (unknown user or diary
   hidden); 422 (no year or out of range: "Choose a year.").
3. **Behaviour:** reuses `store::year_months` and fills the missing months with 0.
4. **Access:** `Scope::Diary` (not `Stats`): it is the diary's own index.
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `diary.rs` `diary_months_count_entries_per_month`; hiding test
   `diary_months_follow_the_diary_level_not_the_stats_level` (stats public, diary private →
   `NotFound`; stats private, diary public → 200).
8. **Contract placeholder:** twelve months with `viewings: 0` after the real privacy check.
9. **Frontend use:** the diary's month filter shows counts even when statistics are hidden.

## BG-PROF-14 · Undo a deleted diary entry

Trace: UI-071 · frames W-DIARY-03, M-DIARY-04 · commit type `feat`.

1. **Frames:** W-DIARY-03 `.delete-then-undo`, M-DIARY-04 `.deleted-undo`.
2. **Contract:** new route `POST /api/diary/{entry_id}/restore` (bearer). 204; 401; 404
   (`not_found`: no entry of the caller deleted in the last 10 minutes); 429. `DELETE
/api/diary/{entry_id}` keeps its contract; its doc adds "Undo with `POST …/restore` within 10
   minutes."
3. **Behaviour:** delete moves the entry and its review into a trash table in one transaction;
   restore moves them back with the **same ids and timestamps**, so the order and any moderation
   reference stay. Rules:
   - Window `domain::UNDO_WINDOW = 10 minutes`; restore checks `deleted_at > now() - 10 min`.
   - A review removed by moderation goes to the trash with its `removed_at` and comes back removed
     (undo never bypasses moderation).
   - Ratings are untouched by delete (as today) and by restore. The watchlist is untouched.
   - Hourly job `ProfileService::purge_deleted_entries()` deletes trash rows older than the
     window (wired in `services/api/src/main.rs` `spawn_hourly_jobs` next to `sweep_photos`). So a
     deleted entry is gone for good after at most 70 minutes.
   - Restore is a write: `check_write_limit`.
   - Nothing else reads the trash: no existing query changes.
4. **Access:** own entries only (`user_id = actor`); another user's id is `NotFound`.
5. **Data:** migration `20261216130500_profile_create_deleted_diary_entries.sql` (fixed name, plan order 6):

   ```sql
   CREATE TABLE profile.deleted_diary_entries (
       id                 uuid        PRIMARY KEY,
       user_id            uuid        NOT NULL REFERENCES identity.users (id) ON DELETE CASCADE,
       film_id            bigint      NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT,
       watched_on         date        NOT NULL,
       half_stars         smallint    CHECK (half_stars BETWEEN 1 AND 10),
       rewatch            boolean     NOT NULL,
       created_at         timestamptz NOT NULL,
       review_id          uuid,
       review_body        text        CHECK (char_length(review_body) BETWEEN 1 AND 5000),
       review_spoiler     boolean,
       review_created_at  timestamptz,
       review_updated_at  timestamptz,
       review_removed_at  timestamptz,
       deleted_at         timestamptz NOT NULL DEFAULT now()
   );
   CREATE INDEX deleted_diary_entries_user_idx ON profile.deleted_diary_entries (user_id, deleted_at);
   CREATE INDEX deleted_diary_entries_film_idx ON profile.deleted_diary_entries (film_id);
   CREATE INDEX deleted_diary_entries_deleted_at_idx ON profile.deleted_diary_entries (deleted_at);
   ```

   `store::delete_entry` becomes `INSERT INTO profile.deleted_diary_entries SELECT … FROM
profile.diary_entries e LEFT JOIN profile.reviews r ON r.entry_id = e.id WHERE e.id = $1 AND
e.user_id = $2` then the `DELETE`, in one transaction; `store::restore_entry` inserts the entry
   and (when `review_id` is set) the review back, then deletes the trash row.

6. **Cross-crate:** none. `ProfileCounts` (admin statistics) still counts `diary_entries` only.
7. **Tests:** `diary.rs` `a_deleted_entry_comes_back_with_its_id_and_review`,
   `restore_after_the_window_is_not_found` (set `deleted_at` back 11 minutes in SQL),
   `restoring_another_users_entry_is_not_found`, `a_removed_review_stays_removed_after_restore`,
   `purge_forgets_old_trash_only`, `account_deletion_removes_the_trash` (in `user_keys.rs`).
   Security: new row SEC-PROF-12 "Deleted diary entries are kept 10 minutes for Undo, then purged
   hourly; only the owner restores; a removed review comes back removed".
8. **Contract placeholder:** route returns `NotFound` (delete unchanged).
9. **Frontend use:** Undo calls restore; the entry keeps its id and review.

## BG-PROF-15 · One diary entry by id

Trace: none in the source row · frames M-DIARY-03, M-DIARY-02, W-DIARY-03 · commit type `feat`.

1. **Frames:** M-DIARY-03 and M-DIARY-02 opened as deep links; W-DIARY-03 side panel.
2. **Contract:** `GET /api/diary/{entry_id}` (login optional; add `get(entry_view)` to the existing
   `/diary/{entry_id}` route). Response:

   ```rust
   #[derive(Debug, Serialize, ToSchema)]
   pub struct DiaryEntryViewDto {
       /// The diary's owner; their cinema is `GET /api/profiles/{username}`.
       owner_id: Uuid,
       username: String,
       entry: DiaryEntryDto,
   }
   ```

   200; 401 (bad token); 404 (unknown id, deleted, or the owner's diary hidden from the caller).

3. **Behaviour:** `ProfileService::visible_entry(viewer, id)`: read the entry (with its review if not
   removed) and owner; `ensure_can_view(viewer, owner, Scope::Diary)`; drop `review` unless
   `Scope::Reviews` is also visible (as `visible_diary` does); card via `cards`.
4. **Access:** `Scope::Diary` + `Scope::Reviews` for the review; blocks and suspension through the
   policy; hidden is `NotFound`.
5. **Data:** `store::entry_by_id(db, id)` returns the owner and the entry columns as one flat row
   (`(UserId, Uuid, FilmId, String, Option<i16>, bool, Option<Uuid>, Option<String>, Option<bool>)`
   or a small `FromRow` struct; sqlx cannot decode a nested tuple such as `(UserId, EntryRow)`).
   No migration.
6. **Cross-crate:** `IdentityService::usernames`.
7. **Tests:** `visiting.rs` `an_entry_of_a_private_diary_is_not_found`,
   `an_entry_hides_its_review_when_reviews_are_private`,
   `a_blocked_viewer_cannot_open_an_entry`; HTTP `entry_view_answers_owner_and_entry`.
8. **Contract placeholder:** `NotFound`.
9. **Frontend use:** the app opens any entry link directly instead of scanning 10 diary pages.

## BG-PROF-16 · "Highest rated this year" on the statistics

Trace: UI-076 · frames W-STATS-01 · commit type `feat`.

1. **Frames / findings:** W-STATS-01 (six posters).
2. **Contract:** `YearStatsDto` gains

   ```rust
   /// The year's best-rated films by current rating, at most 6; `null` when the caller may see
   /// the statistics but not the diary (individual ratings are diary data).
   top_rated: Option<Vec<TopRatedFilmDto>>,
   ```

   `#[derive(Debug, Serialize, ToSchema)] pub struct TopRatedFilmDto { film: ProfileFilmCard,
/// Current rating in stars. rating: f32 }`.

3. **Behaviour:** among films watched in the year that have a current rating: highest rating first,
   then the latest watch date in that year, then film id descending; at most
   `domain::stats::TOP_RATED = 6` (a new constant you add). Pure ranking
   `domain::stats::top_rated(&[(FilmId, i16, String)])`. `store::year_films` adds
   `max(e.watched_on)::text` to its row. The use case is the contract's own method
   `ProfileService::visible_top_rated(viewer, username, year) -> Result<Option<Vec<TopRatedFilm>>, AppError>`,
   which the stats handler calls after `visible_stats` (`http.rs` `stats`).
4. **Access:** `visible_top_rated` repeats the page's check itself (`visible_owner(…, Scope::Stats)`,
   `NotFound` when hidden) **and** asks `visible_owners(viewer, &[owner], Scope::Diary)` for this
   field; otherwise `None` (owner always gets it).
5. **Data:** no migration.
6. **Cross-crate:** catalog cards as BG-PROF-04.
7. **Tests:** `domain/stats.rs` unit `top_rated_orders_by_rating_then_latest_watch`; `stats.rs`
   `top_rated_is_null_when_the_diary_is_hidden` (hiding test: stats public, diary private),
   `unrated_films_are_not_top_rated`.
8. **Contract placeholder:** `top_rated: None`.
9. **Frontend use:** the "Highest rated this year" row, missing when `null`.

## BG-PROF-17 · Film page rating distribution

Trace: none in the source row · frames W-FILM-01, M-FILM-01 · commit type `feat`.

1. **Frames:** W-FILM-01 / M-FILM-01 (ten half-star bars next to the Solaris average).
2. **Contract:** `FilmReviewsDto` gains
   `/// Ten half-star steps from 0.5 to 5, each with the ratings in the average.
rating_distribution: Vec<RatingBucketDto>` and
   `#[derive(Debug, Serialize, ToSchema)] pub struct RatingBucketDto { stars: f32, ratings: i64 }`.
3. **Behaviour:** the same population as `average_rating` (every current rating, except suspended
   users): `SELECT half_stars, count(*) FROM profile.ratings WHERE film_id = $1 AND user_id <>
ALL($2) GROUP BY half_stars`; always ten buckets (0 when empty). Sum equals `rating_count`.
4. **Access:** aggregate like the average (SEC-PROF-11 accepted risk; no new exposure: a single
   rating is already readable from the average).
5. **Data:** index `ratings_film_id_idx` (existing).
6. **Cross-crate:** `AccessPolicy::suspended_now` (existing, already called).
7. **Tests:** `film_reviews.rs` `distribution_has_ten_buckets_and_sums_to_the_count`,
   `a_suspended_raters_rating_is_not_in_the_distribution`.
8. **Contract placeholder:** ten buckets with `ratings: 0`.
9. **Frontend use:** the bars next to the average.

## BG-PROF-18 · A review's author id, display name and tick

Trace: none in the source row · frames W-FILM-01, M-FILM-01, W-VERIFIED-04 · commit type `feat`.

1. **Frames:** W-FILM-01 / M-FILM-01 review menu (Block needs the author id), W-VERIFIED-04 "review
   card" tick.
2. **Contract:** `FilmReviewDto` gains `author_id: Uuid`, `display_name: Option<String>`,
   `verified: bool`.
3. **Behaviour:** `FilmReview.author` already exists. Display names via `display_names(viewer,
page authors)` (one query), ticks via `is_verified(page authors)` (one query), both in
   `film_reviews`. The service struct `FilmReview` gains `display_name: Option<String>` and
   `verified: bool` (a named exception, owner prompt §4: the placeholder sits in the synchronous
   `From<FilmReviews>` of `http.rs`, which cannot call anything async). It needs the real
   `display_names` (BG-PROF-19), so the `--profile` PR is a draft until `--profile-providers` is
   merged into `feat/backend-gaps`.
4. **Access:** only shown reviews are listed (existing `Scope::Reviews` + block filter); a hidden
   author never appears, so no id leaks.
5. **Data:** none.
6. **Cross-crate:** `VerificationService::is_verified` (existing).
7. **Tests:** `film_reviews.rs` `reviews_carry_the_author_id_and_tick`; existing hiding tests keep
   proving that hidden authors are absent.
8. **Contract placeholder:** `author_id` real (already in the service), `display_name: None`,
   `verified: false`.
9. **Frontend use:** Block from a review; name and tick on review cards.

## BG-PROF-19 · Service methods for other crates

Trace: UI-093, UI-103 (through BG-SOC-02 and BG-SOC-07) · frames W-TWINS-01/02, M-TWINS-01/02, W-NOTIF-02, M-NOTIF-01 · commit type `feat`.

Not routes; used by BG-SOC-02, BG-SOC-07 and chat's BG-CHAT-01. `display_names`, `photo_versions` and
`ProfileCardLookup::cards` (staff.md BG-STAFF-02) share one internal helper (visible owners for the viewer,
then one query on `profile.about` and `profile.photos`), so a name or photo is never visible through one
door and hidden through another (decision 7). The helper takes its bound as an argument:
`domain::MAX_LOOKUP_USERS = 200` for `display_names` and `photo_versions`, and
`domain::MAX_CARD_USERS = 100` for `cards` (a new constant you add; identity's `ProfileCards` doc
says 100). Security: new row SEC-PROF-13 "Display names, photo versions and profile cards for other
areas follow `Scope::Profile` for the viewer; staff get no bypass; at most 200 users per call (100
for cards)"; name both constants in its measure.

- `display_names(viewer: Option<&Actor>, users: &[UserId]) -> Result<HashMap<UserId, String>, AppError>`:
  `policy.visible_owners(viewer, users, Scope::Profile)`, then `SELECT user_id, display_name FROM
profile.about WHERE user_id = ANY($1) AND display_name IS NOT NULL` for the visible ones. Users
  without a name or hidden are absent. Empty input reads nothing.
- `photo_versions(&self, viewer: Option<&Actor>, users: &[UserId]) -> Result<HashMap<UserId, String>, AppError>`
  (for chat's BG-CHAT-01 `ChatPhotos` port; the adapter `ProfileChatPhotos` in
  `services/api/src/adapters.rs` only forwards; trace UI-095, UI-196; frames W-CHAT-07, M-CHAT-10,
  W-CHAT-05, M-CHAT-08, M-CHAT-01):
  - **Contract:** no route. The value is the lobby's `photo_version` (`photo_version(&key)`, the
    object key without its extension); the client loads
    `GET /api/profiles/{username}/photo?v={photo_version}`, which checks the same rule again.
  - **Behaviour:** de-duplicate `users`; empty → empty map, no query. More than
    `domain::MAX_LOOKUP_USERS = 200` distinct users → `AppError::Internal("profile: at most 200
users per lookup")` (a caller bug, never a client input; rooms hold at most 100 members and
    history pages 50 messages). Then `policy.visible_owners(viewer, &users, Scope::Profile)` (one
    query plus one match lookup), then `store::photo_keys(db, &visible)`:
    `SELECT user_id, object_key FROM profile.photos WHERE user_id = ANY($1)`. Users without a photo
    or hidden from `viewer` are absent.
  - **Access:** exactly the lobby's and the photo route's rule (`Scope::Profile`): blocked in either
    direction, suspended owner, unverified/unknown user, or a profile level the viewer does not
    meet → absent. `viewer: None` gets public profiles only. Staff get no bypass (FR-02.4). A photo
    removed by moderation has no row, so it is absent.
  - **Tests** (`crates/profile/tests/photo.rs`): `photo_versions_match_the_lobby_version`,
    `photo_versions_leave_out_users_without_a_photo`, hiding tests
    `photo_versions_leave_out_a_private_profile_for_a_stranger_and_an_anonymous_viewer`,
    `photo_versions_leave_out_blocked_users_in_both_directions`,
    `photo_versions_leave_out_a_suspended_owner`, `a_matches_only_photo_is_given_to_a_match`;
    `photo_versions_refuse_more_than_200_users`; `services/api/tests/adapters.rs`
    `profile_chat_photos_forwards_photo_versions` (append the test and add `ProfileChatPhotos` to
    the file's `use api::adapters::{…}` line).
  - **Contract placeholder:** `Ok(HashMap::new())`.
  - The same 200-user bound and de-duplication apply to `display_names` above.
- `review_film(review: Uuid) -> Result<Option<FilmId>, AppError>`: the film of a review, removed
  or not (for "Your review of {film} was removed"). No access check: server-side lookup for the
  notification of the review's own author.
- `list_title(list: Uuid) -> Result<Option<String>, AppError>`: the title of a list, removed or not.
  Same reason.

Tests: `visiting.rs` `display_names_leave_out_hidden_profiles` (hiding test: private profile →
absent for a stranger and for staff browsing (no staff bypass, FR-02.4), present for the
owner); `reviews.rs` `review_film_finds_a_removed_review`; `lists.rs`
`list_title_finds_a_removed_list`. Contract placeholder: methods return empty / `None`.

---

## Covered without a backend change

- W-DIARY-03 side panel "Your current rating for this film": `GET /api/profiles/me/films/{id}`
  `rating` (existing).

## Not in this round

- M-PROFILE-03 upload progress: frontend only (dio `onSendProgress`), per the brief.
- Another user's "watched" marks on search or person pages: diary data of other users across many
  films; not asked by the design.

## Order of work and estimate (coding agent)

Three part branches (README "Order of work and pull requests"):

1. `feat/backend-gaps--profile-providers`: BG-PROF-19 (with `photo_versions`), `ProfileCardLookup`
   and `ReviewSource::context` (staff.md). 1.25 h + 3 h.
2. `feat/backend-gaps--profile` (a draft until `--profile-providers` is merged into
   `feat/backend-gaps`; BG-PROF-18 needs `display_names`):
   1. BG-PROF-01, 02, 03 (lobby and totals). 3 h.
   2. BG-PROF-06 (migration), 07. 2 h.
   3. BG-PROF-08, 09 (film state). 2 h.
   4. BG-PROF-10, 11, 12 (lists; 10's migration). 3 h.
   5. BG-PROF-13, 15, 16, 17, 18. 2.75 h.
   6. BG-PROF-14 (trash table, restore, purge job). 3 h.
3. `feat/backend-gaps--profile-release-dates`: BG-PROF-04, then BG-PROF-05 (uses it). 3 h. Both
   need catalog's BG-CAT-12 `release_dates`, which has no test double: the PR is a draft with these
   tests red until BG-CAT-12 is merged into `feat/backend-gaps`; then merge it in, make them green
   and mark the PR ready.

Total about **20 h**, plus 3 h for the staff.md parts (`ProfileCardLookup`, `ReviewSource::context`):
**23 h**. BG-PROF-19 must land before recommender's BG-SOC-02, notification's
BG-SOC-07 subject adapter and chat's BG-CHAT-01 adapter. Update `crates/profile/CLAUDE.md` (routes, trash table, new public
methods, `ProfileCardLookup`) and `docs/security.md` (SEC-PROF-12, SEC-PROF-13; updates of
SEC-PROF-02, -05, -07, -09, -11) in the PR of the items that touch them. BG-PROF-07's two texts go into `design/copy.md` in the same PR.
