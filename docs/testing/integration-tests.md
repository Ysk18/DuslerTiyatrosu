# Cross-feature integration tests (WBS-17.3)

Owner: @cigdemahmet27 (quality owner). This page describes `develop` at `a6ae700` (2026-12-04, with #145, #148,
#114 and #118 merged) plus the tests of PR #162 (#167 merged into it).

## Read this first

- **What this is.** An _integration test_ here checks that two or more areas (crates) agree with
  each other, through the HTTP API exactly as a client calls it. Example: "after Ada blocks Bob,
  every profile route of Ada answers `404` to Bob".
- **What it is not.** _Unit tests_ check one area's rules alone and stay with their owner
  (`crates/<area>/tests`). _E2E / acceptance tests_ click through the real web and mobile apps
  (Cucumber suite, `@smoke` scenarios); they run in the final regression below.
- **Why it exists.** Project Plan, WBS-17.3: _"cross-feature integration tests written from the
  API contracts before the features are merged, run on staging as features land, and a final
  regression on all three platforms on 2026-12-10 and 2026-12-11."_
- **What you must do.** Find your row in [Who checks what](#who-checks-what), read the sections
  it names, and answer its questions as review comments on PR #162
  ([how](#how-to-request-changes-to-this-plan)).
- **Deadline: 2026-12-08**, two days before the feature freeze on 2026-12-10. Anything not
  raised by then is taken as agreed.

## Who checks what

Rows follow the Owners table of the repo `CLAUDE.md`. Every row answers the same three yes/no
questions for its flows:

- **Q-a:** Is the expected result right for your area?
- **Q-b:** Is a case missing (a rule of your area that another area could break)?
- **Q-c:** Are your name, time and platform in the
  [regression schedule](#final-regression-2026-12-10-and-2026-12-11) right?

| Teammate              | Areas                                           | Read                                                                                                                                              | Also check                                                                                  |
| --------------------- | ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| @eemreyazc            | `identity` (+ admin)                            | F3, F4, F5, F9; `integration_account_deletion.rs`, `integration_block_privacy.rs`, `integration_identity_rules.rs`, `integration_admin.rs` (#148) | Answered: #148 landed with `integration_admin.rs` (F5 end to end, F9).                      |
| @Ysk18                | `recommender`, verified accounts; Product Owner | F1, F8; #94 matches row; `integration_ratings_recommender.rs`                                                                                     | Product-owner read of the whole page: do F1–F9 cover the flows a user would notice?         |
| @tahacali             | `chat`, `notification`, `realtime`              | F7 (notification side), F5 (socket close); #100 and #105 rows                                                                                     | Are the chat and notification flows to land the right ones?                                 |
| @akifdundar           | `catalog`, `db/`, CI/CD, deployment             | F6, F7; [Running](#running); `integration_catalog_references.rs`                                                                                  | Can staging (#133) run these flows after each deploy? Does the CI Rust job need any change? |
| @itu-itis23-ciftcia22 | `moderation`, `screenings`, Flutter shell       | F2; #124 and #80 rows; `integration_moderation_reports.rs`; Day 2 10:00 iOS row                                                                   | Answered: the 12-10 Android run moves to the quality owner; iOS on 12-11 (Q2).              |
| @cigdemahmet27        | `profile`; quality owner                        | Every flow (all touch profile except F7's notification side); the whole regression                                                                | Answers every comment; keeps this page true.                                                |

## The flows

Words used below:

- **Event bus** (`kernel::EventBus`): in-process messages an area sends _after_ a change is
  saved (for example `RatingLogged`); other areas react to them.
- **Adapter / port**: a small piece in `services/api/src/adapters.rs` that lets one area call
  another of the same layer (ADR 0017).
- **`404` for hidden things**: a blocked, private or suspended resource answers `404 Not Found`,
  never `403`, so nobody learns that it exists.
- **Status words**: **covered** = an earlier test checks it end to end; **partial** = each side
  is tested, but not both together over HTTP; **added** = one of the 19 tests of PR #162 (#167's
  `integration_identity_rules.rs` included);
  **gap / later** = nothing checks it yet (usually waiting for a PR).

```mermaid
flowchart LR
  identity["identity<br/>(AccessPolicy, accounts)"]
  profile["profile<br/>(ratings, diary, reviews, lists)"]
  catalog["catalog<br/>(films, Coming Soon)"]
  recommender
  moderation
  notification
  chat
  realtime["realtime (/ws)"]
  profile -- "F1 RatingLogged + RatingSource" --> recommender
  profile -- "F2 TextScreen, reports" --> moderation
  identity -- "F3 account deletion" --> profile
  identity -- "F3" --> recommender
  identity -- "F3" --> moderation
  identity -- "F4 block / privacy 404" --> profile
  identity -- "F5 suspension" --> profile
  identity -- "F5 close socket 4003" --> realtime
  profile -- "F6 film_id must exist" --> catalog
  catalog -- "F7 ReleaseUpcoming" --> notification
  identity -- "F9 role change" --> moderation
  identity -. "F8 blue tick (to land: #166, #100, #94)" .-> profile
  identity -. "to land: #100" .-> chat
```

All added tests, and `integration_admin.rs` of #148, are in `services/api/tests/`. Run one file with
`cargo test -p api --test <file name without .rs>`.

### F1. Ratings and diary feed the recommender

- **Trigger:** a user rates a film, logs it in the diary with stars, or removes a rating.
- **Areas:** profile → event bus → recommender (reads ratings back through the `RatingSource`
  adapter).
- **Expected:**
  - each of these HTTP calls publishes one `RatingLogged` (user, film) on the bus;
  - after a refit (the recommender rebuilds its model), `also-liked` and `for-you` follow the
    ratings, and leave out films the user already rated or watched;
  - privacy does not stop recommendations (FR-02.3): a user with every section `private` still
    counts in `also-liked`, and no answer shows who rated what;
  - "watched" is read live (D10): a film whose diary entry is deleted comes back into `for-you`
    without a refit;
  - after a rating is removed and the user has too few ratings, `for-you` falls back to popular
    films, without the films the user rated;
  - after a long rating history (120 films each), the twin list shows the users of the same
    taste in percent order, with the same percent from both sides; a newcomer's ratings over
    HTTP change their twin list at once, without a refit (fold-in); a block hides a twin both
    ways and an unblock brings them back with the same percent (FR-09.1, FR-09.2, FR-09.6).
- **Tests:**
  - added: `integration_ratings_recommender.rs::ratings_and_diary_logs_over_http_publish_rating_logged`,
    `::the_recommender_learns_from_ratings_logged_over_http`;
    `integration_twins_recommender.rs::after_a_long_history_the_twin_list_shows_the_same_taste_in_score_order`,
    `::a_newcomers_ratings_over_http_change_their_twins_before_any_refit`,
    `::a_block_hides_a_twin_both_ways_and_an_unblock_brings_them_back`
  - covered: `adapters.rs::the_recommender_reads_ratings_and_watched_films_from_profile`;
    `recommendations_http.rs::for_you_without_a_model_answers_popular_films`;
    `crates/recommender/src/jobs.rs` unit tests (`RatingLogged` marks the model dirty)
- **Status:** covered + added; the fold-in case, left for #94, is added with
  `integration_twins_recommender.rs`.
- **Owner to confirm:** @Ysk18

### F2. Profile content reaches moderation

- **Trigger:** a user writes a review, list or bio; another user reports it with
  `POST /api/reports`.
- **Areas:** profile → moderation (texts pass `profile::TextScreen`, the moderation filter,
  before they are saved; reports take a snapshot through profile's `ContentSource`).
- **Expected:**
  - a reported review, list and profile reach the staff queue with their text;
  - reporting content the reporter cannot see (a private review, the blocker's list or account)
    or content that does not exist is `404` and stores nothing;
  - a review, bio or list title the filter refuses is `422` and stores nothing;
  - a text with a word the filter flags (not blocks) is stored and shown, and reaches the queue
    with `filter_reasons: ["flagged_word"]` and no report.
- **Manual step (Day 1, 13:00):** the app has no word list yet (FR-15.2 and FR-15.9 are planned
  under T-15; `develop` starts with an empty filter), so only the link rules refuse a text. Use
  an `http://` link as the refused text (a review with `see http://site.example`: refused,
  nothing saved), not a swear word. The flag path has no manual step until the word list lands.
- **Tests:**
  - added: `integration_moderation_reports.rs::reviews_lists_and_profiles_reported_over_http_reach_the_queue_with_their_text`,
    `::content_the_reporter_cannot_see_is_not_found_and_reaches_no_queue`,
    `::texts_the_filter_refuses_are_422_and_store_nothing`,
    `::texts_the_filter_flags_are_stored_shown_and_queued_without_a_report` (the flag word is a
    setup step, as rule 6 allows)
  - covered: `adapters.rs::profile_texts_go_through_the_moderation_screen`;
    `moderation_sources.rs`; `moderation_http.rs::a_reported_user_reaches_the_queue_with_their_profile`
  - partial: `adapters.rs::moderation_reads_and_removes_*` (adapter level, no HTTP)
- **Status:** added. **Later:** staff remove a reported review (#124; checks in
  [Flows still to land](#flows-still-to-land)).
- **Owner to confirm:** @itu-itis23-ciftcia22

### F3. Account deletion reaches every area's data

- **Trigger:** `DELETE /api/auth/account`.
- **Areas:** identity → every area. Each user-owned table references `identity.users`
  `ON DELETE CASCADE` (the row goes when the user goes), except moderation (`author_id`,
  `reporter_id` become `NULL`) and chat rooms (handed over first, ADR 0023).
- **Expected:**
  - ratings, diary, reviews, lists, photo, about and favourites are gone; the film page average
    and reviews no longer count them;
  - a new account with the freed username shows an empty cinema;
  - no `uuid` column in any area schema still holds the deleted id, except
    `moderation.queue_items.target_id` of a report of the account itself (evidence, SEC-ID-04;
    the id points to nobody after deletion; see Q1). The recommender's rows (`user_vectors`,
    `match_requests`) go too (cascade of #118);
  - queue items about the deleted author keep the name and snapshot as evidence, with
    `author_id` `null` (ADR 0020, SEC-ID-04; see Q1).
- **Tests:**
  - added: `integration_account_deletion.rs::a_deleted_account_leaves_no_data_in_any_area`
  - added (#167): `integration_identity_rules.rs::a_refused_deletion_keeps_every_areas_data`
    (wrong password, an Admin)
  - covered: `crates/identity/tests/delete_account.rs` (identity rows, sessions, tokens,
    suspensions; username and e-mail freed); `account_deletion.rs` and
    `crates/chat/tests/account_deletion.rs` (room handover)
- **Status:** covered + added. **Later:** Google-only account deletion (#151; test on the PR
  branch, see [Flows still to land](#flows-still-to-land)).
- **Owner to confirm:** @eemreyazc

### F4. Blocking and privacy hide content as `404` in every area

- **Trigger:** `PUT /api/users/me/blocks/{id}`, `PATCH /api/users/me/privacy`.
- **Areas:** identity (`AccessPolicy`, #145: `ensure_can_view`, `visible_owners`,
  `blocked_with`) → profile, moderation.
- **Expected:**
  - after a block, **both** users get `404` on every profile route of the other (profile, diary,
    watchlist, shelves, lists, a list, stats, photo) and neither sees the other's review on a
    film page; a guest and the owners still see everything; unblocking restores it all;
  - a section set to `private` is `404` for a visitor and a guest while the rest of the cinema
    answers `200`; the owner still sees it; the rating still counts in the film's average;
  - a blocked user cannot report the blocker's list or account (`404`);
  - _later (#94):_ while a block exists, an existing match or pending request is hidden and
    unusable (`404`) and the users are missing from each other's twin lists; the rows stay, and
    unblocking brings them back (identity spec §25).
- **Tests:**
  - added: `integration_block_privacy.rs::a_block_hides_each_cinema_and_review_from_the_other_until_unblocked`,
    `::a_private_section_is_not_found_for_others_while_the_cinema_stays_open`;
    `integration_moderation_reports.rs::content_the_reporter_cannot_see_is_not_found_and_reaches_no_queue`
  - covered: `blocks_http.rs` (self-block `422`, unknown user `404`); `privacy_http.rs`;
    `profile_http.rs::a_hidden_cinema_is_not_found_for_visitors`; `match_privacy.rs`
    (`matches_only` sections)
  - added (#167): `integration_identity_rules.rs`: staff browse like anyone and
    see hidden content only in the queue; a `private` profile hides every section and the film
    page review; the diary and reviews sections hide each other's parts; an unverified account
    has no cinema and cannot be blocked or reported; a block follows the account across a
    username change
  - partial: `crates/profile/tests/stats.rs`, `film_reviews.rs` (no HTTP)
  - gap / later (#94): `crates/recommender/tests/identity_pending.rs` (every test `#[ignore]`
    until #94)
- **Status:** covered + added; gap: matches (#94).
- **Owner to confirm:** @eemreyazc (and @cigdemahmet27 for the profile side)

### F5. Suspension hides the user everywhere

- **Trigger:** staff suspend a user over HTTP (`POST /api/admin/users/{id}/suspension`, #148),
  or, once #124 lands, a moderator removes content with `suspend_days`.
- **Areas:** identity → profile, realtime.
- **Expected:**
  - the suspended user's own next request is `403` (SEC-02); their sockets close with code
    `4003` (SEC-05);
  - their cinema is `404` for others; their review leaves the film page and their rating leaves
    the average; staff still see their reported content in the queue;
  - lifting (or the end of) the suspension restores everything with the same token, no new
    login.
- **Tests:**
  - added: `integration_block_privacy.rs::a_suspended_users_cinema_review_and_rating_disappear`
  - added (#167):
    `integration_identity_rules.rs::a_suspended_user_writes_nothing_and_comes_back_when_the_suspension_ends`
  - covered (#148): `integration_admin.rs::a_suspension_over_http_hides_the_user_everywhere_until_lifted`
    (suspend over HTTP, the open socket closes with `4003`, the next request is `403`, cinema
    `404`, review and rating leave the film page; lifting restores all with the same token)
  - covered: `suspension_http.rs`;
    `profile_http.rs::a_suspended_authors_review_is_missing_from_the_film_page`
  - also: `crates/identity/tests/suspend.rs` (the service publishes `UserSuspended`), `ws.rs`
    (the hub closes on it). `identity::testing::suspend`, used by the tests above, is plain SQL
    and publishes nothing, so the socket close is proved by `integration_admin.rs` only.
- **Status:** covered + added, socket close included.
- **Owner to confirm:** @eemreyazc (socket side: @tahacali)

### F6. Profile refers to catalogue films

- **Trigger:** rate, watchlist, log, list or favourite a `film_id`.
- **Areas:** profile → catalog (`catalog.films` foreign key). The film page
  (`/api/films/{id}`) is catalog's; its reviews (`/api/films/{film_id}/reviews`) are profile's.
- **Expected:**
  - any of these writes with a film not in the catalogue is `404` and stores nothing (not even
    the valid film of a refused favourites list);
  - `/api/films/{id}` and its reviews are `404` for an unknown film;
  - `GET /api/profiles/me/films/{film_id}` answers an empty state for an unknown film (its `404`
    is only for a malformed id).
- **Tests:**
  - added: `integration_catalog_references.rs::a_film_outside_the_catalogue_is_not_found_everywhere_and_nothing_is_stored`
  - covered: `crates/profile/tests/film_keys.rs`, `favorite_film_keys.rs`;
    `profile_http.rs::a_film_page_shows_the_average_and_the_reviews`
- **Status:** covered + added.
- **Owner to confirm:** @akifdundar

### F7. Coming Soon and release events

- **Trigger:** a film is on the upcoming list; catalog's daily job runs on its release day.
- **Areas:** catalog → profile (watchlist) → event bus → notification (release reminders,
  FR-06.7, #220).
- **Expected:**
  - a film from `/api/releases/upcoming` (no token needed) can be watchlisted over HTTP;
  - on its release day `ReleaseUpcoming` reaches the bus, once per film per day;
  - users who watchlisted it get one "Today in cinemas: {film}" notice that opens the film;
    users who did not get nothing (#220).
- **Tests:**
  - added: `integration_catalog_references.rs::a_coming_soon_film_is_watchlisted_and_its_release_reminds_the_watcher`
  - covered: `catalog_events.rs`; `crates/catalog/tests/release_reminders.rs` (once a day, moved
    dates); `catalog_http.rs::the_upcoming_list_answers_without_a_token`;
    `crates/notification/tests/release_reminders.rs` (one per watcher, once per film and day)
- **Status:** added, with the reminder (#220).
- **Owner to confirm:** @akifdundar (notification side: @tahacali)

### F8. Verified accounts show the blue tick

- **Trigger:** a user applies (`POST /api/verification/applications`), an Admin approves
  (`/api/admin/verification/applications/{id}/approve`) or revokes (#114).
- **Areas:** identity → profile (cinema, #166), chat (#100), recommender (twin lists, #94).
- **Expected:**
  - approval gives the blue tick; revocation removes it and the user may apply again;
  - _later:_ the tick shows in the cinema (#166), chat (#100) and twin lists (#94), and a
    verified user may open a public room (#100); revocation removes both.
- **Tests:**
  - covered (identity side only): `verification_http.rs::an_admin_approves_and_the_applicant_gets_the_blue_tick`,
    `::a_revoked_blue_tick_shows_as_revoked_and_the_user_may_apply_again`,
    `::only_admins_reach_the_admin_routes`
  - gap / later: the tick in the other areas; @Ysk18 writes this test once #166, #100 and #94
    land.
- **Status:** covered (identity only); gap: cross-area tick.
- **Owner to confirm:** @Ysk18

### F9. A role change moves the staff tools and nothing else

- **Trigger:** an Admin changes a role over `PUT /api/admin/users/{id}/role` (#148).
- **Areas:** identity → moderation (queue, reports of hidden content), profile (browsing).
- **Expected:**
  - from the next request, with the same token, a new Moderator reaches the queue; a report
    stays a user's act, so content hidden from them while browsing is still `404` (SR-19);
  - browsing follows the same rules as before (FR-02.4); demoting takes the tools away;
  - a suspended user cannot be given a staff role; a Moderator cannot be suspended.
- **Tests:**
  - covered (#148): `integration_admin.rs::a_role_change_over_http_moves_the_staff_tools_and_nothing_else`
  - covered: `crates/identity/tests/admin_roles.rs`, `admin_http.rs`
- **Status:** covered.
- **Owner to confirm:** @eemreyazc

## Flows still to land

**Who writes the test:** the quality owner (@cigdemahmet27) drafts each test from the PR's
contract while the PR is open and commits it **within 1 day of the PR's merge**. The PR's owner
reviews that test. Owners finishing features before the freeze do not write these tests; they
only answer the questions above. **Exception:** where the row says "test on the PR branch", the
PR's owner already wrote the test there; the quality owner reviews it on that PR instead, and
moves it onto `common/mod.rs` after both PRs land.

| Flow               | Open PR | Owner                 | What the test will check                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ------------------ | ------- | --------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Moderation removal | #124    | @itu-itis23-ciftcia22 | Remove a reported review → gone from `/api/films/{id}/reviews` and the diary; a list → `/api/lists/{id}` is `404`; a user → display name, bio and photo cleared, the account stays. One `ContentRemoved` for the author, after the commit. Dismiss keeps the content and closes the item; a second decision on the same item is `409`. Remove with `suspend_days` (1–30) → the F5 checks hold for the author (the `403` itself is in #124's `moderation_http.rs`); deciding an item about one's own content (dismiss or remove) → `403` `forbidden` (rule D9); staff or an author already suspended → `422` / `409`; in every case the item stays open. The reporter's `GET /api/reports/mine` says `reviewed`, never the decision                                                                               |
| Chat               | #100    | @tahacali             | Block → the other user's messages are missing from the history both ways (FR-11.9), a private conversation is `404` for both (FR-11.12), and their new messages aren't delivered live (FR-11.13); the room and its member list stay. Report a message; account deletion → room handover over HTTP; a match opens a private conversation, a non-match is `404` (#135). Chat ignores blocks and suspension today: these ignored tests of `crates/chat/tests/identity_pending.rs` must turn on: `messages_of_a_blocked_user_are_missing_from_the_history`, `a_conversation_is_hidden_from_both_users_while_a_block_exists`, `a_message_from_a_blocked_user_is_not_delivered_live`, `a_suspended_users_messages_are_hidden`                                                                                          |
| Screenings         | #80     | @itu-itis23-ciftcia22 | A candidate or event film outside the catalogue is `422` `validation` (a form field, not F6's `404`); participant lists, "added by" names and the going list leave out users blocked with the viewer and suspended users, counts stay the same for every viewer, and `created_by` always names the creator (also to someone they are blocked with); room left → its nights and events `404`, and the user is out of its open nights and upcoming events; titles, venues and notes go through the filter and links through `check_link` (an `http://` festival link is `422`); a reported night or event reaches the queue, and after #124 removing one cancels it and hides it from the members; suggestions leave out films any participant watched, a tie goes to the best group score (recommender, #89, #90) |
| Notifications      | #105    | @tahacali             | Match request / approval notices; `ContentRemoved` → notice to the author. A block hides notifications both ways (FR-12.5): no new notice from a blocked user, and the old ones leave `list` and `unread`, `mark_read` on one is `404`. A private message creates one combined notice ("{n} new messages from {name}"); a room message creates none (FR-11.14). Removed from a room, made a room moderator, and the Movie Night and Film Event notices (`ScreeningNotice`) reach the right people. A notice arrives live as a `notification.new` frame; a read on one device reaches the others as `notification.read`. `ReleaseUpcoming` → watchlist reminder (FR-06.7) came after #105, with #220 (F7)                                                                                                         |
| Matches            | #94     | @Ysk18                | Match request to a hidden or blocked user is `404` and not announced; while a block exists, an existing match or pending request is hidden (`404`), and it comes back on unblock (identity spec §25); approval → `matches_only` sections visible; "Use my ratings for film twins" off → missing from others' twin lists and new requests, matches kept (FR-02.12, FR-09.6); a declined request is never announced (the sender sees "Request sent" for 30 days); a new rating changes the twin list at once (fold-in)                                                                                                                                                                                                                                                                                             |
| Google sign-in     | #151    | @eemreyazc            | **Landed:** `integration_google_account_deletion.rs`, on `common` since #151's follow-up. Deleting a Google-only account → the F3 checks; a token of another Google account deletes nothing; the same Google account comes back as a new, empty account                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |

## How to add a test for your flow

1. **File:** `services/api/tests/integration_<flow>.rs`, one file per flow, starting with
   `mod common;`.
2. **Fresh database:** mark each test `#[sqlx::test(migrator = "api::MIGRATOR")]`; it gets its
   own empty database with all migrations.
3. **Helpers** (`services/api/tests/common/mod.rs`):

   | Helper                                                            | Does                                                                         |
   | ----------------------------------------------------------------- | ---------------------------------------------------------------------------- |
   | `TestApp::new(db)`                                                | Builds the whole app on the test database                                    |
   | `app.films(&[(id, title)])`                                       | Inserts catalogue films (as the TMDB import would)                           |
   | `app.user(name)` / `app.user_with_role(name, role)`               | Registers, verifies and logs in an account; returns `User` (id, name, token) |
   | `TestApp::with_google(db)`                                        | The app with Google sign-in on; returns `(app, keys)`                        |
   | `app.google_sign_in(&keys, subject, email)`                       | Signs in with a fresh Google test token; returns the body                    |
   | `app.log_in(email)`                                               | A new access token                                                           |
   | `app.get` / `put` / `post` / `patch` / `delete`                   | One HTTP call (`uri`, `bearer`, body); returns `(StatusCode, JSON body)`     |
   | `app.put_bytes(uri, bearer, bytes)`                               | Raw upload (a photo)                                                         |
   | `app.rate`, `log_film`, `review`, `list`, `block`, `unblock`      | One flow step each (rate, diary entry, review, list with films, block)       |
   | `app.reviewers(film, viewer)`                                     | Usernames whose reviews `viewer` sees on the film page                       |
   | `expect(&answer, status)` / `expect_error(&answer, status, code)` | Assert the status (and the error code), printing the body when it differs    |
   | `columns_holding(&db, user_id)`                                   | Every area `uuid` column still holding the user (F3)                         |
   | `ids(&value)`                                                     | Film ids of a JSON array of ids or film cards                                |

4. **Skeleton** (shortened from `integration_block_privacy.rs`):

   ```rust
   mod common;

   use axum::http::StatusCode;
   use common::{TestApp, expect, expect_error};
   use serde_json::json;
   use sqlx::PgPool;

   const DUNE: i64 = 438_631;

   #[sqlx::test(migrator = "api::MIGRATOR")]
   async fn a_private_diary_is_not_found_for_others(db: PgPool) {
       let app = TestApp::new(db);
       app.films(&[(DUNE, "Dune")]).await;
       let ada = app.user("ada").await;
       let bob = app.user("bob").await;
       app.log_film(&ada, DUNE, Some(4.0)).await;

       let changed = app
           .patch("/api/users/me/privacy", ada.bearer(), json!({"diary": "private"}))
           .await;
       expect(&changed, StatusCode::OK);

       let hidden = app.get("/api/profiles/ada/diary", bob.bearer()).await;
       expect_error(&hidden, StatusCode::NOT_FOUND, "not_found");
       let own = app.get("/api/profiles/ada/diary", ada.bearer()).await;
       expect(&own, StatusCode::OK);
   }
   ```

5. **Run one file** (in the dev container): `cargo test -p api --test integration_<flow>`. All
   of them run in `cargo test`, so CI runs them too.
6. **Rules:**
   - The flow's steps are HTTP calls only. Setup (accounts, catalogue rows, a suspension, or a
     job the server would run on a timer) may use the helpers and test functions, as the
     existing tests do.
   - No change to production code in a test PR.
   - `integration_account_deletion.rs` checks every `uuid` column of every area schema
     (`columns_holding`). A new area table that keeps a user id without `ON DELETE CASCADE` (or
     an agreed exception) makes it fail **on purpose**: add the cascade in your migration, or
     agree the exception with identity and add it to that test and to F3.
   - A test that finds a real bug stays in the suite as `#[ignore = "bug: <what>"]`, and the bug
     becomes a GitHub issue for the area owner; the fix PR removes the `ignore`.

## How to request changes to this plan

1. Open PR #162 → **Files changed** → this file, and comment on the line you disagree with (or
   use **Review → Request changes** for something that must change).
2. The quality owner answers every comment and updates this page in the same PR.
3. Anything not raised by **2026-12-08** is taken as agreed.

## Running

- **Local and CI:** `cargo test -p api --test 'integration_*'` (part of `cargo test`; no extra
  setup). The CI Rust job runs them with everything else.
- **Staging, as features land:** staging has no server yet (#133). Once it runs, after each
  deploy of `develop` the quality owner runs the acceptance `@smoke` scenarios against it (web)
  and a short manual pass of the flows above with two test accounts. Until then, `develop` in
  the dev container (`yarn db:reset && yarn dev`) stands in for staging.

## Final regression (2026-12-10 and 2026-12-11)

Freeze: feature work stops on 2026-12-10 (plan). The regression runs on the `develop` commit
tagged `regression-1` that morning; only bug fixes merge after it, each followed by a rerun of
the affected part.

### Day 1: 2026-12-10

| Time  | What                                                                                                                                                                                                                                                                                                | Who                                               |
| ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| 09:00 | Tag `regression-1`; `yarn db:reset` with the demo seed                                                                                                                                                                                                                                              | quality owner                                     |
| 09:30 | Automated checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (incl. `integration_*`), `scripts/check-schema-boundaries.sh`, `yarn api:generate` (no diff), `yarn lint`, `yarn typecheck`, `yarn workspace @solaris/web test`, `flutter analyze`, `flutter test` | quality owner                                     |
| 11:00 | Acceptance suite on **web**: `./mvnw test -pl projects/solaris -am -Dplatform=web -Dweb.headless=true`                                                                                                                                                                                              | quality owner                                     |
| 11:00 | Acceptance suite on **Android** (emulator, debug APK of the tag): `-Dplatform=android -Dappium.autoStart=true`                                                                                                                                                                                      | @cigdemahmet27 (quality owner)                    |
| 13:00 | Manual cross-feature pass on each platform with two accounts: F1–F9 and the merged "still to land" flows. Admin steps are **web only** (admin is desktop-only by design). Identity's steps: `docs/testing/regression-identity.md` (#167)                                                            | each owner on their own flows, on web and Android |
| 15:00 | Triage: each failure becomes an issue labelled `regression` with the platform, steps and severity; blockers assigned to the area owner                                                                                                                                                              | quality owner                                     |

### Day 2: 2026-12-11

| Time  | What                                                                                      | Who                        |
| ----- | ----------------------------------------------------------------------------------------- | -------------------------- |
| 09:00 | Fixes for blockers merged (reviewed PRs into `develop`), tag `regression-2`               | area owners                |
| 10:00 | Rerun the automated checks and the failed scenarios on all platforms                      | quality owner              |
| 10:00 | Acceptance suite and manual pass on **iOS** (simulator or a phone; needs macOS + Xcode)   | @itu-itis23-ciftcia22 (Q2) |
| 15:00 | Sign-off: results go to the Test Report (D-05); open non-blocking bugs listed with owners | quality owner              |

Exit criteria (D-05): every automated check green, every acceptance scenario passes or has a
written reason on each platform, no open blocker.

### Prepare before 2026-12-10

Accounts come from the demo seed (`yarn db:reset`, local databases only; the shared password is
in `db/seed/README.md`): `ada` and `baran` as the two users, `moderator` and `admin` for staff
steps, `demo01`–`demo24` for matching and recommendations.

- `demo01`–`demo24` get their ratings from #132: it must be on `develop` before the
  `regression-1` tag, or every twin list is empty.
- Expected first twins for the manual pass: `ada` → `deniz`, `baran` → `cem`
  (`services/api/tests/demo_seed.rs` checks both).
- #114 has merged, but the seed still has no verified account: before the pass, `ada` applies
  and `admin` approves (F8), or @Ysk18 adds one to the seed.

| Who                            | Prepare                                                                                                                                                                                                                                                                                              |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Every owner                    | Dev container up to date; `yarn db:reset && yarn dev` works; a short written list of the steps of your flows (from the blocks above) for web and Android                                                                                                                                             |
| @akifdundar                    | The CI Rust job green on `develop`; staging (#133) running if possible, otherwise say so by 12-08 so the dev container stays the stand-in                                                                                                                                                            |
| @eemreyazc                     | The Android Google steps: an emulator image with Google Play and a Google test account                                                                                                                                                                                                               |
| @tahacali                      | Runs the realtime steps (chat, notifications, socket close) on web and Android with two users online                                                                                                                                                                                                 |
| @itu-itis23-ciftcia22          | iOS on 12-11 (Q2): macOS with Xcode and an iOS simulator, Flutter installed, the app built once on the simulator (`http://localhost:8080`) before 12-10                                                                                                                                              |
| @cigdemahmet27 (quality owner) | The tag, the seed, the acceptance suite on web, the Test Report template, the `regression` issue label; Android on 12-10: an emulator with Appium, a debug APK built once from `develop` (the emulator reaches the dev proxy at `http://10.0.2.2:8080`), one dry run of the Android acceptance suite |

**Where results go:** every failure is a GitHub issue labelled `regression` (platform, steps,
expected vs actual, severity), assigned to the area owner. Passes, failures and the iOS outcome
go into the Test Report (D-05).

## Open questions

- **Q1 (moderation, data), answered:** when an account is deleted, queue items about it keep
  the name, the content snapshot and, for a report of the account itself, its id as
  `target_id`. This is the moderation design's decision (ADR 0020, SEC-ID-04: a reported user
  cannot erase the evidence by deleting the account); `integration_account_deletion.rs` pins it,
  so a change of that decision has to change the test too.
- **Q2 (iOS), answered:** @itu-itis23-ciftcia22 runs iOS on 2026-12-11 on a Mac simulator
  (Xcode): the acceptance suite and the manual pass, with the app built once on the simulator
  before 12-10. If the Mac is not available on the day, the iOS run is the acceptance dry run
  (`-Dcucumber.execution.dry-run=true`) and the gap is written in the Test Report.
