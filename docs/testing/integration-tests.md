# Cross-feature integration tests (WBS-17.3)

Owner: @cigdemahmet27 (quality owner). Plan text (WBS-17.3): _cross-feature integration tests
written from the API contracts before the features are merged, run on staging as features land,
and a final regression on all three platforms on 2026-12-10 and 2026-12-11._

This page lists the flows that cross two or more areas, which tests already cover each one, the
gaps, and how the final regression runs. It describes `develop` at `b69f03d` (2026-12-04); the
flows of features still in review are listed under [Flows still to land](#flows-still-to-land).

## What counts as an integration test here

- A flow crosses at least two areas (crates), or an area and the event bus.
- It is driven **through the HTTP contract** (`contracts/openapi.json`): requests and answers are
  checked as a client sees them, never through a crate's internals. Setup may use test helpers
  (`identity::testing`) and insert catalogue rows, as the other API tests do.
- File: `services/api/tests/integration_<flow>.rs`, one file per flow, `#[sqlx::test(migrator =
"api::MIGRATOR")]` (a fresh database per test), shared helpers in `services/api/tests/common/`.
- Unit and use-case tests stay with their owners (`crates/<area>/tests`); this suite does not
  repeat them, it checks that the areas agree with each other.
- A test that finds a real bug stays in the suite as `#[ignore = "bug: <what>"]` and the bug is
  reported to the area owner; the ignore is removed in the fix PR.

## Flows on `develop`

Legend: **covered** = an existing test checks the flow end to end; **partial** = each side is
tested, but not the two together over HTTP; **gap** = nothing checks it.

### F1. Ratings and diary feed the recommender

Profile publishes `RatingLogged` (rating, diary entry with stars, their removal); `jobs.rs`
forwards it to the recommender, which reads ratings back through the `RatingSource` adapter and
serves `for-you` and `also-liked`.

| Check                                                                                                                   | Existing test                                                                                  | State   |
| ----------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- | ------- |
| Recommender reads profile ratings and watched films through the adapter                                                 | `services/api/tests/adapters.rs::the_recommender_reads_ratings_and_watched_films_from_profile` | covered |
| `RatingLogged` marks the user's model dirty                                                                             | `crates/recommender/src/jobs.rs` (unit tests)                                                  | covered |
| `for-you` without a model answers popular films                                                                         | `recommendations_http.rs::for_you_without_a_model_answers_popular_films`                       | covered |
| A rating or diary entry over HTTP publishes `RatingLogged` on the shared bus                                            | none                                                                                           | **gap** |
| Ratings logged over HTTP, after a refit, drive `also-liked` and `for-you` (films already rated or watched are left out) | none                                                                                           | **gap** |
| Removing a rating over HTTP takes it out of the next refit                                                              | none                                                                                           | **gap** |

New file: `integration_ratings_recommender.rs`.

### F2. Profile content reaches moderation

Profile texts (about, review, list) pass `profile::TextScreen` (the moderation filter) before they
are stored; `POST /api/reports` on a review, list or user puts a snapshot from profile's
`ContentSource` into the queue; staff read it.

| Check                                                                                                    | Existing test                                                                      | State   |
| -------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- | ------- |
| Profile texts go through the moderation filter                                                           | `adapters.rs::profile_texts_go_through_the_moderation_screen`; profile crate tests | covered |
| Chat and profile register their sources with moderation                                                  | `moderation_sources.rs`                                                            | covered |
| A reported user reaches the queue with their profile                                                     | `moderation_http.rs::a_reported_user_reaches_the_queue_with_their_profile`         | covered |
| Moderation reads and removes reviews, lists, profiles through profile                                    | `adapters.rs::moderation_reads_and_removes_*` (adapter level, no HTTP)             | partial |
| A review / list written over HTTP, reported over HTTP, shows its text in the staff queue item            | none                                                                               | **gap** |
| A report on content the reporter cannot see (private review, blocker's list) is `404` and stores nothing | none                                                                               | **gap** |
| A report on a review or list that does not exist is `404`                                                | none (`report_errors_use_the_error_contract` checks the body shape)                | **gap** |
| A bio or list title the filter refuses is `422` over HTTP and stores nothing                             | profile crate tests (no HTTP)                                                      | partial |
| Staff remove a reported review → gone from the film page and the diary; `ContentRemoved`                 | needs the decision routes (#124)                                                   | later   |

New file: `integration_moderation_reports.rs`.

### F3. Account deletion reaches every area's data

`DELETE /api/auth/account` deletes `identity.users`; every area table that belongs to a user
references it `ON DELETE CASCADE` (profile, recommender, chat members, screenings attendance,
identity blocks and privacy), except moderation (`author_id`, `reporter_id` → `SET NULL`) and
chat rooms (handover step, ADR 0023).

| Check                                                                                                                           | Existing test                                                  | State   |
| ------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- | ------- |
| Identity rows, sessions, tokens, suspensions; username and e-mail freed                                                         | `crates/identity/tests/delete_account.rs`                      | covered |
| The deletion step hands an owned room over (HTTP)                                                                               | `account_deletion.rs`; `crates/chat/tests/account_deletion.rs` | covered |
| A deleted user's ratings, diary, reviews, lists, photo, about, favourites are gone; the film page average and reviews drop them | none                                                           | **gap** |
| A new account with the freed username shows an empty cinema, not the old one                                                    | none                                                           | **gap** |
| The deleted user's blocks no longer hide the other user                                                                         | none                                                           | **gap** |
| A queue item about a deleted author keeps no personal data beyond the snapshot                                                  | none; see open question Q1                                     | **gap** |

New file: `integration_account_deletion.rs`.

### F4. Blocking and privacy hide content as `404` in every area

`AccessPolicy` (#145) is the one check: `ensure_can_view`, `visible_owners` and `blocked_with`.
Hidden things answer `404`, never `403`.

| Check                                                                                                                                         | Existing test                                                | State   |
| --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ | ------- |
| Block routes, self-block `422`, unknown user `404`                                                                                            | `blocks_http.rs`                                             | covered |
| Privacy routes                                                                                                                                | `privacy_http.rs`                                            | covered |
| A hidden cinema is `404` for visitors                                                                                                         | `profile_http.rs::a_hidden_cinema_is_not_found_for_visitors` | covered |
| Stats across a block; a blocked user's film reviews                                                                                           | `crates/profile/tests/stats.rs`, `film_reviews.rs` (no HTTP) | partial |
| `matches_only` sections for a match                                                                                                           | `match_privacy.rs`                                           | covered |
| Pending match requests and matches end with a block                                                                                           | `crates/recommender/tests/identity_pending.rs`               | covered |
| After a block, **both** users get `404` on every profile route of the other (profile, diary, watchlist, shelves, lists, a list, stats, photo) | none                                                         | **gap** |
| After a block, neither sees the other's review on a film page; unblocking restores everything                                                 | none                                                         | **gap** |
| A section set to `private` is `404` for a visitor while the rest of the cinema answers `200`; the owner still sees it                         | none                                                         | **gap** |
| A blocked user cannot report the blocker's review or list (`404`)                                                                             | none (in F2 file)                                            | **gap** |

New file: `integration_block_privacy.rs`.

### F5. Suspension hides the user everywhere

| Check                                                                          | Existing test                                                               | State   |
| ------------------------------------------------------------------------------ | --------------------------------------------------------------------------- | ------- |
| The next request of a suspended user is `403`                                  | `suspension_http.rs`                                                        | covered |
| Sockets of a suspended user close with `4003`                                  | `ws.rs`                                                                     | covered |
| A suspended author's review is missing from the film page                      | `profile_http.rs::a_suspended_authors_review_is_missing_from_the_film_page` | covered |
| A suspended user's cinema is `404` for visitors, visible to staff in the queue | `crates/identity/tests/policy.rs` (no HTTP)                                 | partial |

Added to `integration_block_privacy.rs` (one test).

### F6. Profile refers to catalogue films

Ratings, watchlist, diary, lists and favourites take a `film_id` that must exist in
`catalog.films` (FK); the film page (`/api/films/{id}`, catalog) and its reviews
(`/api/films/{film_id}/reviews`, profile) are served by two areas.

| Check                                                                                                                   | Existing test                                                    | State   |
| ----------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- | ------- |
| Profile film keys and catalogue rows                                                                                    | `crates/profile/tests/film_keys.rs`, `favorite_film_keys.rs`     | covered |
| A film page shows the average and the reviews                                                                           | `profile_http.rs::a_film_page_shows_the_average_and_the_reviews` | covered |
| Rating, watchlisting, logging, listing or favouriting a film not in the catalogue is `404` over HTTP and stores nothing | none                                                             | **gap** |
| `GET /api/profiles/me/films/{film_id}` and `/api/films/{film_id}/reviews` for an unknown film are `404`                 | none                                                             | **gap** |

New file: `integration_catalog_references.rs`.

### F7. Coming Soon and release events

Catalog's daily job publishes `ReleaseUpcoming` on the shared bus; the notification area will turn
it into reminders for users who watchlisted the film (#105).

| Check                                                                                 | Existing test                                                | State   |
| ------------------------------------------------------------------------------------- | ------------------------------------------------------------ | ------- |
| Reminders are published on the shared bus                                             | `catalog_events.rs`                                          | covered |
| Each film is announced once a day; moved dates                                        | `crates/catalog/tests/release_reminders.rs`                  | covered |
| The upcoming list answers without a token                                             | `catalog_http.rs::the_upcoming_list_answers_without_a_token` | covered |
| A film from the upcoming list can be watchlisted over HTTP and shows on the watchlist | none                                                         | **gap** |
| A watchlisted upcoming film produces a notification on its release day                | needs #105                                                   | later   |

Added to `integration_catalog_references.rs`.

## Flows still to land

Written from each PR's contract as soon as its routes are in the PR, run when it merges:

| PR                        | Flow to add                                                                                               |
| ------------------------- | --------------------------------------------------------------------------------------------------------- |
| #124 moderation decisions | Remove a reported review / list / about → hidden in profile, `ContentRemoved` published; dismiss keeps it |
| #100 chat routes          | Block → DM and room member lists `404`; report a message; account deletion → room handover over HTTP      |
| #80 screenings            | Movie Night film must exist in catalog; blocked user hidden from going list; room left → events `404`     |
| #105 notification         | `ReleaseUpcoming` → watchlist reminder; match request / approval; `ContentRemoved` → author notice        |
| #94 recommender matches   | Match request to a hidden or blocked user is `404` and not announced; approval → `matches_only` sections  |
| #148 admin API            | Suspend over HTTP → F5 checks; role change → queue access                                                 |
| #151 Google sign-in       | Google-only account deletion → F3                                                                         |

## Running

- **Local and CI:** `cargo test -p api --test 'integration_*'` (part of `cargo test`; no extra
  setup). The CI Rust job runs them with everything else.
- **Staging, as features land:** staging has no server yet (#133). Once it runs, after each deploy
  of `develop` the quality owner runs the acceptance `@smoke` scenarios against it (web) and a
  short manual pass of the flows above with two test accounts. Until then, `develop` in the dev
  container (`yarn db:reset && yarn dev`) stands in for staging.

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
| 11:00 | Acceptance suite on **Android** (emulator, debug APK of the tag): `-Dplatform=android -Dappium.autoStart=true`                                                                                                                                                                                      | @itu-itis23-ciftcia22 (Flutter shell)             |
| 13:00 | Manual cross-feature pass on each platform with two accounts: F1–F7 and the merged "still to land" flows                                                                                                                                                                                            | each owner on their own flows, on web and Android |
| 15:00 | Triage: each failure becomes an issue labelled `regression` with the platform, steps and severity; blockers assigned to the area owner                                                                                                                                                              | quality owner                                     |

### Day 2: 2026-12-11

| Time  | What                                                                                      | Who                         |
| ----- | ----------------------------------------------------------------------------------------- | --------------------------- |
| 09:00 | Fixes for blockers merged (reviewed PRs into `develop`), tag `regression-2`               | area owners                 |
| 10:00 | Rerun the automated checks and the failed scenarios on all platforms                      | quality owner               |
| 10:00 | Acceptance suite and manual pass on **iOS** (simulator or a phone; needs macOS + Xcode)   | team member with a Mac (Q2) |
| 15:00 | Sign-off: results go to the Test Report (D-05); open non-blocking bugs listed with owners | quality owner               |

Exit criteria (D-05): every automated check green, every acceptance scenario passes or has a
written reason on each platform, no open blocker.

## Open questions

- **Q1 (moderation, data):** when an author deletes their account, their reported content stays in
  the queue as a snapshot with `author_id = NULL`. Is the snapshot itself personal data that must
  go (KVKK), or is it kept as the moderation record? Owner: @itu-itis23-ciftcia22 with
  @eemreyazc.
- **Q2 (iOS):** who runs iOS on 2026-12-11? It needs a Mac with Xcode; without one, the iOS run
  is the acceptance dry run (`-Dcucumber.execution.dry-run=true`) and the gap is written in the
  Test Report.
