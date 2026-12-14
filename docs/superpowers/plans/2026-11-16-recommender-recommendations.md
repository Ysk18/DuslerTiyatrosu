# Recommender Recommendations Implementation Plan

**Goal:** Build T-10's backend (WBS-10.1): the "For you" list, the "People who liked this also
liked" list, group suggestions and group scores for Movie Nights, and the popular-films
fallback, as designed in
[`../specs/2026-11-16-recommender-recommendations-design.md`](../specs/2026-11-16-recommender-recommendations-design.md)
(decisions D1–D10 there).

**Why:** FR-10.1–FR-10.4, NFR-14, NFR-22, UC-10.1, UC-10.2; `screenings` needs the group calls for
FR-13.4 and the FR-13.7 tie-break (promised on #41).

**Architecture:** no new crate and no new engine. The model in memory (`service/engine.rs`) gains
what a prediction needs; every list is computed per request from memory, except "also liked",
which is computed at each refit and stored with the model.

**Owner:** @Ysk18. The migration needs @akifdundar's review (`db/`); the `RatingsSource` change
touches the adapter `profile` will back (@cigdemahmet27): say so in the PR.

## Global constraints

- Branching (ADR 0012): task branch `feat/recommender-recommendations` (on top of
  `feat/recommender-matching`, PR #44; once #44 is on `develop`, merge `develop` into the task
  branch). Part branches `feat/recommender-recommendations--<part>`, merged with
  `git merge --no-ff` after the checks pass.
- One part at a time; stop after each part and wait for @Ysk18's approval. Commit only when asked.
- Before merging a part: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
  `scripts/check-schema-boundaries.sh`; `yarn api:generate` when a route or DTO changes.
- Every design decision goes to `docs/recommender-design-choices.md` (next free row: 56) in the
  same part, with its status. New values (`MIN_FILM_RATERS`, `MISERY_FLOOR`, `FOR_YOU_LEN`,
  `ALSO_LIKED_LEN`) go to `domain/thresholds.rs` as **Provisional** and are flagged in code,
  commit and PR ("Provisional thresholds" line).
- Engine commits carry: `Model design: Yavuz's SVD item-based prototype (Film_Recommender); Rust
port assisted by Claude Code.`
- `domain/` stays pure and deterministic: ties by film id. Never hold the engine lock across an
  `.await`: read ratings first, then lock and compute.
- Commits: `Refs:` line with the ids of the part (taken from the spec and the plan, never guessed).

## Dependencies on teammates

| Needed                                     | From                      | Until it lands                                                     |
| ------------------------------------------ | ------------------------- | ------------------------------------------------------------------ |
| `ProfileService::ratings_of`               | @cigdemahmet27 (#54)      | Tests use the `HashMap` `RatingsSource`; wiring in part 6          |
| `watched_films(&[UserId])` (diary + rated) | @cigdemahmet27            | Default method: rated films count as watched (D10, Temporary)      |
| `CatalogService::popular(limit)`           | @akifdundar (#48)         | Behind the `PopularFilms` port; tests use a fixed list             |
| A film lookup (does film X exist?)         | @akifdundar (to be asked) | `also-liked` answers an empty list for an unknown film (Temporary) |

## Parts

### Part 0 — `--predict-space`: predictions from the model in memory

The stored model must predict without the rating matrix (after a restart, between refits).

- `domain/taste.rs`: `FilmSpace` also keeps the film factors `√S·Vᵀ` (from `singular_values` and
  the directions), their lengths, and each film's rater count. New
  `FilmSpace::predict(&self, ratings: &Ratings, film: FilmId) -> Option<f32>`: the same formula as
  `TasteModel::predict` (choice 33), with the user bias from `baseline.user_bias_of`; clamped to
  0.5–5.0.
- `SavedFilm` gains `raters: u32`; `TasteModel::to_saved` fills it.
- Migration `db/migrations/<timestamp>_recommender_film_raters_and_also_liked.sql`: add
  `raters integer NOT NULL DEFAULT 0 CHECK (raters >= 0)` to `recommender.film_vectors` (the
  `also_liked` table of part 2 goes in the same file, so the schema changes once). `store/model.rs`
  writes and reads `raters`.
- Tests: on the demo data and on a synthetic model, `FilmSpace::from_saved(model.to_saved())`
  predicts exactly what `TasteModel::predict` predicts (difference < 1e-9) for every user and
  film; a saved model round-trips `raters`.
- Measure: `scale_check` gets "predict every film for one user" at 1000 and 10 000 films.
- Design choices: `FilmSpace` predicts (memory ≈ 16 MB at 100 000 films); raters stored.

### Part 1 — `--for-you`: the personal list and the fallback

- `domain/thresholds.rs`: `MIN_FILM_RATERS = 3`, `FOR_YOU_LEN = 20` (Provisional).
- `domain/recommend.rs` (new, pure): `for_you(space, ratings, watched, len) -> Vec<FilmId>`: every
  film with at least `MIN_FILM_RATERS` raters, minus `watched`, by predicted rating, ties by id.
- `service.rs`: `RatingsSource::watched_films(users)` with a default that returns the rated films
  (D10). New port `PopularFilms` (`async fn popular(&self, limit: u32) -> Result<Vec<FilmId>>`),
  passed to `RecommenderService::new`; a `Vec<FilmId>` implementation for tests and the demo.
- `service/recommendations.rs` (new): `for_you(&self, actor: &Actor) -> Result<Recommendations>`.
  Fewer than `MIN_RATINGS` known ratings → popular with `reason: too_few_ratings`; no model or a
  failed ratings read → popular with `reason: unavailable` (logged, no error); only a failed
  `PopularFilms` call is an error. Popular lists ask for `len + watched` (at most 100) and drop the
  watched films.
- DTOs: `Recommendations { source, reason, films }`, `RecommendationSource`, `FallbackReason`
  (`ToSchema`).
- Tests (`crates/recommender/tests/recommendations.rs`, `#[sqlx::test]`): seeded users get a list
  with no watched film, in predicted order (FR-10.1 acceptance); a user with 9 ratings and a
  service with no model both get the popular list without their watched films (FR-10.4); a film
  rated by 2 users never appears.
- Design choices: D1 (closes 35), D2, D8, D10.

### Part 2 — `--also-liked`: counted at each refit

- `domain/recommend.rs`: `also_liked(ratings: &HashMap<UserId, Ratings>, len) ->
HashMap<FilmId, Vec<(FilmId, u32)>>`: for each film X, the films Y ≠ X most often rated at least
  `HIGH_RATING` by the users who rated X at least `HIGH_RATING`; count at least `MIN_FILM_RATERS`;
  first `ALSO_LIKED_LEN = 20` (Provisional), ties by id. Pure, deterministic.
- Same migration as part 0: `recommender.also_liked (model_version bigint REFERENCES
recommender.models ON DELETE CASCADE, film_id bigint, rank smallint, other_film_id bigint,
likers integer, PRIMARY KEY (model_version, film_id, rank))`.
- `store/model.rs`: `save_model` writes the lists with the model (`COPY`, as the vectors);
  `load_model` reads them. `Engine` keeps them in memory.
- `service/recommendations.rs`: `also_liked(&self, film: FilmId) -> Result<Vec<FilmId>>`: memory
  only; no model → empty list.
- Tests: domain unit tests (count, minimum, ties, a film liked by nobody); a refit stores lists
  that a restarted service loads and answers; private users' ratings count (agreed on #49).
- Measure: time and size of the lists in `scale_check` at 10 000 users (the count is
  Σ liked films² per user).
- Design choices: D5, D6.

### Part 3 — `--group`: suggestions and scores for Movie Nights

- `domain/thresholds.rs`: `MISERY_FLOOR = 2.5` (Provisional).
- `domain/recommend.rs`: `GroupScore { passes_floor: bool, mean: f32 }` with `Ord` (floor first,
  then mean); `group_score(predictions) -> Option<GroupScore>`; `group_ranking(space,
members_ratings, watched_by_any, exclude, len) -> Vec<FilmId>`.
- `service/recommendations.rs`: `group_suggestions(participants, exclude, limit) ->
Recommendations` and `group_scores(participants, films) -> Option<Vec<(FilmId, GroupScore)>>`,
  both through the same domain functions (one order, D3). Counted participants = those with a
  taste vector (D4); watched films of every participant are left out; no counted participant or
  no model → popular films / `None`. Films the model does not know get no score.
- Tests: candidates ranked by the group's predicted ratings and none watched by any participant
  (FR-10.3 acceptance); a film below the floor for one participant comes after the films that
  pass; `group_scores` gives the same order as `group_suggestions`; `None` without a model;
  participants with few ratings do not count but their watched films are left out.
- Design choices: D3, D4.

### Part 4 — `--routes`: HTTP

- `http.rs`: `GET /api/recommendations/for-you` (`actor: Actor`, `security(("bearer" = []))`) and
  `GET /api/recommendations/films/{film_id}/also-liked` (`Option<Actor>`), both in `ApiDoc`.
- `services/api/tests/`: `for-you` without a token is `401`; `also-liked` works without a token.
- `yarn api:generate`; commit `contracts/openapi.json` and `packages/api-types`.
- `docs/security.md`: `planned` row for the rate limit of these routes (waits for the shared
  limiter, ADR 0015).

### Part 5 — `--measure`: NFR-14

- `scale_check`: "For you" and a group of 10 at 100 000 users and 10 000 films, with the reads.
  Target: under 300 ms of computation, under 1 s per request. If over, add a cut (for example
  films with more raters first) as a recorded choice; not before.
- Numbers go to the commit and to Measurements in the design notes.

### Part 6 — `--wiring` (after #48 and #54 are on `develop`)

- `PopularFilms` for `CatalogService` (`popular`), `RatingsSource` (and `watched_films` when
  profile has it) for `ProfileService`, in `services/api/src/state.rs`; replace the empty
  `HashMap` source.
- `also-liked`: `404` for an unknown film once catalog offers a lookup.
- Update `crates/recommender/CLAUDE.md` (public API, owns `also_liked`, the ports) and the design
  notes (D10 Temporary → Decided when profile offers `watched_films`).

## Outside this plan

- The FR-10.3 sentence for the group score of given films, in `docs/RequirementsSpec.md`
  (branch `docs/requirements-spec`, promised on #41).
- Asking @cigdemahmet27 for `watched_films` and @akifdundar for a film lookup.
- The web and mobile screens (WBS-10.2, WBS-10.3).
