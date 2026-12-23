# `recommender` crate

Taste matching and recommendations: rating matrix, user similarity, film twins, mutual approval, personal, "also liked" and group (Movie Night) recommendations.

- **Plan:** T-09 Taste Matching, T-10 Recommendations
- **Owner:** @Ysk18
- **Layer:** 3 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity`, `catalog`, `profile` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** `chat`, `screenings`

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `recommender` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `recommender`: `models`, `film_vectors`, `user_vectors` (the stored taste model, `src/store/model.rs`), `also_liked` (T-10, written with the model), `match_requests`, `matches`, `dirty_users`. Migrations: `db/migrations/*_recommender_*.sql`. Every user column references `identity.users` `ON DELETE CASCADE` (ADR 0020, `*_recommender_user_keys.sql`), so tests write rows only for users with an account: the fixture `tests/fixtures/users.sql` creates accounts for `Uuid::from_u128(0..=499)`.
- Routes: `/api/matches/*`, `/api/recommendations/*`
- Jobs (`src/jobs.rs`, scheduled by `services/api/src/jobs.rs`): every 15 minutes; fits the first model, folds marked users in again (safety net) and refits on all ratings at most every `REFIT_EVERY` (1 h), only when ratings changed. The model and the twin index live in the service's memory (`src/service/engine.rs`); twin lists are computed per request
- Events: publishes `MatchRequested`, `MatchRequestWithdrawn` (a pending request withdrawn; nothing for a declined one), `MatchRequestDeclined` (a pending request declined; only the target's notification handles it, the requester is never told, BG-SOC-05) and `MatchApproved`; listens to `RatingLogged` (marks the user dirty and folds them in at once; when the event channel drops events, `note_events_missed` makes the next due refit read every rating). Blocks are not an event here: every match use case reads them from identity's `AccessPolicy`

## Public API

- The engine (`baseline`, `matrix`, `sparse`, `rsvd`, `similarity`, `taste`, `twin_index`,
  `favorites`, `evaluation`, `recommend`, `thresholds`): pure, and `#[doc(hidden)]`: public only for this
  crate's `examples/` and `tests/`; other crates use the service. `taste::Tuning` carries the tuning values of one
  model; `TasteModel::fold_in` gives a changed or new user's taste vector without a refit;
  `TasteModel::to_saved` gives the stored form (`SavedModel`), and `FilmSpace::from_saved` folds
  users in from it after a restart;
  `twin_index::TwinIndex` answers twin lists at request time (`twins(user, skip)`, `upsert`,
  `remove`) and one pair's score by the same rule (`pair_score(a, b)`, the percent on request and
  match rows, BG-SOC-04).
- Measurements: `examples/quality_check.rs` (accuracy on MovieLens 100k) and
  `examples/scale_check.rs` (time and memory); `examples/surprise_compare.py` runs the Surprise
  library's algorithms on the folds `quality_check` writes (rating prediction on the same folds). Run both before and after an engine change and
  put the numbers in the commit and in `docs/recommender-design-choices.md`.
- `RecommenderService::new(db, events, ratings: Arc<dyn RatingsSource>)`, then
  `.with_popular(Arc<dyn PopularFilms>)` (`CatalogService` implements it; without it the
  fallback list is empty).
- Recommendations (`src/service/recommendations.rs`): `for_you(actor)` → `ForYou`
  (`source`: `personal` | `popular`, `reason`: `too_few_ratings` | `unavailable`, `films`).
  `also_liked(film)` → film ids (FR-10.2), the same list for every viewer, from memory.
  `for_you(actor)` → `ForYou` also tells the caller's predicted ratings, rating count and
  `ratings_needed` (choice 72). `for_you_films(actor)` → `RecommendedFilms`, without the films of
  Home's other shelf (`because_you_liked`, UI-118), and
  `also_liked_films(film)` → `FilmCard`s are the same lists with a card per film (needs
  `.with_film_summaries(catalog)`); `also_liked_films` is `NotFound` for a film the catalog
  does not know. `because_you_liked(actor)` → Home's liked film and its list without watched
  films, a different film each day (`recommend::anchor_of_day`, choice 73).
- Routes (`src/http.rs`): `GET /api/recommendations/for-you` (bearer) → `RecommendedFilms`;
  `GET /api/recommendations/because-you-liked` (bearer) → `BecauseYouLiked`;
  `GET /api/recommendations/films/{film_id}/also-liked` (login optional) → `AlsoLikedFilms`
  (`{ "films": [FilmCard] }`); a malformed or non-positive id, or a film the catalog does not
  know, is `404`. Film cards (public catalog data) plus only the caller's own predictions and
  counts, never another user's data (SEC-REC-02). Tests: `services/api/tests/recommendations_http.rs`.
- Match routes (`src/http/matches.rs`, spec `docs/superpowers/specs/2026-11-25-recommender-matching-routes-design.md`):
  `GET /api/matches/twins` → `TwinList`, `GET /api/matches/twins/{user_id}` → `TwinDetail`,
  `GET /api/matches/relation/{user_id}` → `RelationView` (the caller's `Relation` to any visible
  user, for a profile's button), `GET /api/matches/requests` → `MatchRequests`, `POST /api/matches/requests` (`{user_id}`),
  `DELETE /api/matches/requests/{user_id}`, `POST …/{user_id}/approve` and `…/decline`,
  `GET /api/matches` → `MatchList`; all bearer. Answers come from `src/service/match_views.rs`
  (`twin_list`, `twin_detail`, `match_requests`, `match_list`), which need
  `.with_people(identity, verification)` and `.with_film_summaries(catalog)`; then
  `.with_display_names(profile)` (after `with_people`; before it does nothing) puts each user's
  display name and photo version on `UserCard` as profile shows them to the caller
  (`display_name`, BG-SOC-02; `photo_version`, #431);
  `UserCard.account_type` and `verified` come from one `account_types` call (BG-SOC-01). Hidden users
  (blocked, suspended, or whose profile the caller may not see: `visible_owners` with
  `Scope::Profile`, choice 68) are never listed and are `404` (`visible_users`); users who opted out of
  film twins leave twin lists, twin details and new requests only, and keep their requests and
  matches (`domain::visibility::Listing`). Tests:
  `services/api/tests/matches_http.rs`.
- Matches (`src/service/matches.rs`): `twins(actor)`, `request_match(actor, target)` →
  `MatchRequestOutcome`, `incoming_requests(actor)`, `approve(actor, requester)`,
  `decline(actor, requester)`, `withdraw_request(actor, target)`, `relations(actor, users)`
  (what each listed user's button shows, `Relation`), `relation(actor, other)` (one user, checked
  visible: `NotFound` when hidden, `Validation` for the actor's own id), `matches(actor)`,
  `are_matched(a, b)`.
- Jobs: `handle_event(&DomainEvent)`, `recompute_twins()`, `note_events_missed()` (the event
  channel dropped events), `RECOMPUTE_EVERY`.
- `RatingsSource` has `all_ratings()` (for a refit), `ratings_of(users)` (for a fold-in; it
  must not read everyone's ratings) and `watched_films(users)` (default: the rated films, D10). `services/api` wires
  `ProfileRatingsSource` (`src/adapters.rs`), which reads all three from `ProfileService`.
- `MatchLookup::have_met(a, b)` (SR-20): matched, or a match request either way (declined ones
  too), for moderation's reporting rule through `services/api` (`MetInChatOrMatches`).
- Implements `identity::RelationshipLookup` twice: on the service, and on `MatchLookup`
  (`match_lookup()`, only the pool), which `services/api/src/state.rs` binds into identity
  (`bind_relationships`) for the `matches_only` privacy level without a reference cycle.
- Movie Nights (for `screenings`, which checks the participants): `group_suggestions(participants,
exclude, limit)` → `Recommendations` (a participant's watched films are left out only when every
  other participant may see their diary, choice 76, SR-15); `group_scores(participants, films)` →
  `Option<Vec<(FilmId, GroupScore)>>`, best first in the suggestion order (FR-13.7 tie-break).

## Design decisions

Every design decision is recorded in `docs/recommender-design-choices.md` (table "Choices",
numbered rows). A design decision is any choice the requirements and the plan do not dictate:
a threshold or parameter, a behaviour the FRs do not cover, a deviation from the Python
prototype or from the plan, a temporary workaround for a missing dependency.

- Add the row in the **same part branch** as the code that applies it, with the reason and a
  status: `Decided`, `Changeable`, `Temporary` (waits for a teammate) or `Provisional`.
- If the team should weigh in, add a question to "Questions for the team".
- Name the decision in the commit message (e.g. "Design decision - …", "changeable design
  decision"), and keep the "Provisional thresholds" line when thresholds are involved.
- A behaviour the FRs do not cover needs the product owner's (@Ysk18) approval first.

## Commit messages

Every commit names the plan and requirement ids it works for in a `Refs:` line, placed just
before the attribution lines, e.g. `Refs: WBS-9.1, FR-09.1, FR-09.2, NFR-13`. Take the ids from
`docs/ProjectPlan.md` (WBS-xx, T-xx, R-xx) and `docs/RequirementsSpec.md` (FR-xx, NFR-xx) on
their branches; never guess one. A pure tooling or docs commit names the WBS item it supports.

## Rules for this area

- The engine in `domain/` stays pure and unit-tested; the job loads data, calls it and stores results.
- Ratings come from `profile` through the `RatingsSource` port, never from `profile` tables.
- Requests answer from the model in memory (no refit, no list table) so they stay under 1 s
  (performance NFR). Never hold the engine lock across an `.await`.
- Cold start: fall back to `catalog` popular films; seed demo users with ratings (R-05).
- Matches between blocked users are never shown, even before the next recompute: check `identity`.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- `identity::RelationshipLookup::are_matched` answers the `matches_only` privacy level (bound
  in `state.rs` through `MatchLookup`). It does not check blocks: callers that act on a match,
  such as chat's private conversations, check blocks themselves.
- Hide matches with `policy.is_blocked` / `blocked_with`. Demo users have fixed ids (spec §15)
  for the rating seeds (R-05).
