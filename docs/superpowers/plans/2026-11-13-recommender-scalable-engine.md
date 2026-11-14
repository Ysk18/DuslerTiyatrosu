# Recommender Scalable Engine Implementation Plan

**Goal:** Make the taste-matching engine (WBS-9.1, FR-09.1, FR-09.2) accurate and fast with
hundreds of thousands of users and tens of thousands of films, without replacing the SVD model:
"option B" of the 2026-11-13 analysis.

**Why:** `crates/recommender/examples/scale_check.rs` measured the current engine. Extrapolated
to 100 000 users: SVD about 5 minutes, dense matrix 0.8–8 GB, all twin lists about 9 hours, job
writes about 346 s. The same run showed that a twin list computed at request time from vectors in
memory takes 1.1 ms at 100 000 users and that fold-in equals the fitted vector (difference
3.3e-14).

**Architecture after this plan:** the model is a set of vectors. One fit produces a vector and a
bias per film and a unit vector per user. A new rating updates only its user's vector (fold-in).
A twin list is computed when it is requested. Nothing is stored per pair of users.

**Tech stack:** no new crate. `nalgebra` for the small dense steps; sparse matrix and randomized
SVD are written in `domain/`.

**Owner:** @Ysk18. The migration change needs @akifdundar's review (`db/`): say so in the PR.

## Global constraints

- Branching (ADR 0012): part branches `feat/recommender-matching--<part>` from
  `feat/recommender-matching`, merged with `git merge --no-ff` after the checks pass. Merge
  `--matches` and `--design-notes` into the task branch before starting.
- One part at a time; stop after each part and wait for @Ysk18's approval. Commit only when asked.
- Before merging a part: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
  `scripts/check-schema-boundaries.sh`.
- **Every part ends with a measurement.** Run `scale_check` (and `quality_check` once part 0
  exists), put the before/after numbers in the commit body and in the Measurements section of
  `docs/recommender-design-choices.md`.
- Every design decision goes to `docs/recommender-design-choices.md` in the same part branch with
  its status (`crates/recommender/CLAUDE.md`). New tuning values are **Provisional** and are
  flagged in code, commit and PR.
- Engine commits carry: `Model design: Yavuz's SVD item-based prototype (Film_Recommender); Rust
port assisted by Claude Code.`
- `domain/` stays pure (no IO, no async). Results must be deterministic: fixed seed, ties by id.

## The model

For a rating `r(u,i)` of user `u` for film `i`:

```
mean  = mean of all ratings
b(i)  = sum over raters of (r(u,i) - mean)        / (FILM_BIAS_SHRINK + raters of i)
b(u)  = sum over rated films of (r(u,i) - mean - b(i)) / (USER_BIAS_SHRINK + ratings of u)
a(u,i) = r(u,i) - mean - b(u) - b(i)      rated cells; unrated cells are 0 and are not stored
A ≈ U_k · S_k · V_kᵀ                      randomized SVD of the sparse matrix, k = SVD_K
taste(u) = sum over rated films of a(u,i) · V_k[i]      (= row u of U_k·S_k = A·V_k)
twin score(u,v) = cosine(taste(u), taste(v))
```

- Today only the user's mean is subtracted. Subtracting the film's bias too removes "everyone
  likes this film" from the taste vectors, so a twin score measures specific taste.
- An unrated cell now means "as expected for this user and this film", not "the user's mean".
  `taste(u)` reads only the films the user rated; unrated cells influence only which directions
  `V_k` learns.
- Fold-in is the `taste(u)` formula with the stored `mean`, `b(i)` and `V_k`: it needs only that
  user's ratings.

Prediction (FR-10.x uses it; kept here because the current code has it):

```
predicted(u,i) = mean + b(u) + b(i)
               + sum over N of sim(i,j) · (r(u,j) - mean - b(u) - b(j)) / sum over N of sim(i,j)
                                                              (the divisor also adds NEIGHBOR_SHRINK)
N = the NEIGHBORS_L films the user rated that are most similar to i (positive similarity only)
sim = cosine of the film vectors (√S·Vᵀ columns)
```

It uses the user's real ratings instead of reconstructed ones, and searches neighbors among the
user's own ratings instead of the whole catalog (cost per prediction: user's ratings × k).

## Decisions to confirm before the part that needs them

| #   | Decision                                                                                                                                               | Recommended                                                         | Part |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------- | ---- |
| D1  | Accuracy is measured on MovieLens 100k (real ratings). The data set is downloaded by the example and never committed                                   | Yes                                                                 | 0    |
| D2  | `FILM_BIAS_SHRINK` and `USER_BIAS_SHRINK` values                                                                                                       | Done: 50 and 10 (measured in part 1). Provisional                   | 1    |
| D3  | Randomized SVD is an approximation: lists can differ slightly from an exact SVD                                                                        | Done: 97.0% on MovieLens 100k, twin agreement +0.216 against +0.217 | 2    |
| D4  | Confidence weight: `score × n / (n + CONFIDENCE_SHRINK)`, `n` = the smaller rating count of the two users. It changes the shown score and the order    | Done: off; agreement +0.213…+0.217 for shrink 5–50 vs +0.216 off    | 4    |
| D5  | Twin lists are no longer stored: `recommender.similarities` is replaced by vector tables. Check the wording of FR-09.1 and WBS-9.1 before doing this   | Yes                                                                 | 6    |
| D6  | When the model is refitted: every hour, only if ratings changed since the last fit (product owner, 2026-11-14). Provisional                            | Decided: hourly if dirty                                            | 6    |
| D7  | A new rating is folded in by the 15-minute job, or immediately when the event arrives (the job stays as the safety net because the event bus can drop) | Immediately                                                         | 6    |

## Parts

### Part 0 — `--quality-check`: accuracy measurement on real data

- [x] `examples/quality_check.rs`: reads MovieLens 100k from the git-ignored `target/movielens/`
      (its header gives the download command; no new crate), splits each user's ratings, prints:
  - MAE on held-out ratings, against the user-mean baseline and a bias baseline (no SVD);
  - precision@10 of the best predicted unseen films, against the most-rated films;
  - twin agreement: twins are found from half of each user's ratings; on the other half, the
    Pearson correlation on films both rated, for engine twins, plain Pearson twins and random
    users.
- [x] Run it and `scale_check` on the current engine: these are the "before" numbers
      (`docs/recommender-design-choices.md`, Measurements).
- [x] Commit `scale_check.rs`, `quality_check.rs`, this plan and the numbers.

Done when: both examples run with one command each and the baseline numbers are recorded.

### Part 1 — `--baseline`: film bias in the normalization

- [x] `domain/baseline.rs`: `Baseline { mean, film_bias, user_bias }` with the formulas above.
      Unit tests: a film everyone rates high gets a positive bias; a film with one rating is
      shrunk towards 0; a user with few ratings is shrunk towards the mean.
- [x] `matrix.rs`: `normalized(&baseline)` subtracts the baseline. Existing tests updated.
- [x] `thresholds.rs`: `FILM_BIAS_SHRINK` 50, `USER_BIAS_SHRINK` 10, `NEIGHBOR_SHRINK` 2
      (Provisional).
- [x] Prediction uses the user's real ratings (formula above, with `NEIGHBOR_SHRINK` added to
      the divisor). `the_model_beats_the_user_mean_baseline` and
      `predictions_stay_on_the_rating_scale` kept.
- [x] `taste::Tuning` holds the tuning values of a model; `quality_check` reads `QC_*`
      environment variables to try others.
- [x] Measured with `quality_check`: MAE 0.800 → 0.726, twins +0.215 → +0.217 (noise),
      precision@10 by predicted rating 12.8% → 10.2%. The last one is a finding for T-10, not a
      regression of this part: see choice 35 in the design doc.

Done when: tests pass and the commit shows MAE, precision@10 and twin agreement before and after.

### Part 2 — `--sparse-svd`: sparse matrix and randomized SVD

- [x] `domain/sparse.rs`: sparse matrix (row offsets, column indexes, values), `A·X` and `Aᵀ·X`
      for a dense `X`. `RatingMatrix` itself stores only the ratings that exist.
- [x] `domain/rsvd.rs`: randomized SVD (Halko et al.): random test matrix from a fixed-seed
      generator, 8 power iterations with QR, SVD of the small `(k + 40) × films` matrix
      (2 iterations and `k + 10` were not accurate enough: design choice 38).
- [x] `TasteModel::fit` uses them. The model still holds the (now sparse) ratings, because
      `predict` reads the user's own ratings; what the service keeps in memory is decided in
      part 6.
- [x] Tests: on a small matrix the singular values and the rebuilt matrix match nalgebra's exact
      SVD (1e-9); a larger matrix is within 1%; twin scores equal a full SVD's on the test club;
      the same input gives the same output twice; a matrix of zeros gives no NaN.
- [x] `scale_check`: the real fit at 100 000 users (8.1 s; 9.9 s with 10 000 films) and the
      top-20 overlap with the exact SVD at 2 000 users. `quality_check`: the same overlap on
      real ratings (D3: 97.0%).

Done when: fit at 100 000 users × 10 000 films is measured, and D3's overlap is reported.

### Part 3 — `--fold-in`: one user's vector from their ratings

- [x] `TasteModel::fold_in(user, &Ratings) -> Option<TasteVector>` (None below `MIN_RATINGS`
      known films), `taste_vector(user)` for a fitted user, and `twins_of(&TasteVector)`, which
      ranks the fitted users against any vector. Fitted vectors are now `A·V_k`, the same sum
      (design choice 39).
- [x] Tests: fold-in of a fitted user equals their fitted vector (1e-9); a user unknown to the
      model gets twins from their own taste group; films unknown to the model are ignored and
      not counted; under `MIN_RATINGS` no vector; new ratings move the vector without a refit.
- [x] The B1–B3 checks of `scale_check` use the real function: 1.1e-15; 81.5% of the lists as
      a refit after 3 new ratings (76.0% without update); new users 100% right group.

### Part 4 — `--twin-index`: twin list at request time

- [x] `domain/twin_index.rs`: unit vectors in one flat `Vec<f32>` (`users × k`), rating counts,
      `HashMap<UserId, usize>`. `top(user, n, skip: impl Fn(UserId) -> bool) -> Vec<Twin>`:
      dot product against every row, keeps the best `n` in a small heap, ties by user id.
      `upsert(user, vector, count)` and `remove(user)`.
- [x] `skip` is where the service will exclude blocked and suspended users (FR-09.6, "identity
      gelince").
- [x] D4: confidence weight behind a constant; measured with `quality_check` on and off.
- [x] Tests: same lists as `TasteModel::twins` today; a score is the same from both sides; a
      user below `MIN_RATINGS` is neither listed nor served.
- [x] `scale_check` section C runs on the real index (100 000 and 1 000 000 users).

### Part 5 — `--vector-store`: tables and store

- [x] Edit `db/migrations/20261112201122_recommender_create_tables.sql` (still only on the task
      branch, not on `develop`): add (as `double precision`, choice 47; `similarities` is dropped
      in part 6, choice 49)
  - `recommender.models (version bigint PK, fitted_at, k, mean, ratings_at_fit)`,
  - `recommender.film_vectors (film_id, bias real, vector real[])`,
  - `recommender.user_vectors (user_id PK, model_version, rating_count, vector real[],
updated_at)`.
- [x] `store/model.rs`: `save_model` (one transaction: new version row, all film vectors, all user
      vectors, written in bulk with `COPY`), `load_model`, `upsert_user_vector(user, vector,
count, version)` that writes only when `version` is the current one.
- [ ] ~~Remove `replace_twins` and `twins`.~~ Moved to part 6 (choice 49).
- [x] Tests with `#[sqlx::test]`: save then load gives the same model; a fold-in computed against
      an old version is not written.

### Part 6 — `--light-job`: service and job on the new engine

- [x] Drop `recommender.similarities` (same migration), remove `replace_twins` and `twins`
      (moved from part 5, choice 49).
- [x] `RatingsSource`: add `ratings_of(&[UserId])`.
- [x] `RecommenderService` holds the model and the twin index in memory
      (`Arc<RwLock<Option<…>>>`), loaded from the store at startup.
- [x] `twins(actor)` reads the index. A user marked dirty is folded in first, so the list always
      reflects their latest ratings. (Not needed: the event folds them in at once, D7, choice 51;
      the job catches a failed fold-in.)
- [x] Job (every `RECOMPUTE_EVERY`): take the dirty users; if there is no model or a refit is due
      (D6), fit on all ratings in `spawn_blocking`, save and swap; otherwise fold in each dirty
      user and upsert. On failure the dirty marks are put back.
- [x] D7: `handle_event` marks dirty and folds in at once.
- [x] Rewrite the job tests for the new behaviour and keep what they protect:
      nothing dirty → nothing done; a failed run keeps the old model and the marks; a rating
      logged during a refit is folded in right after it in the same run (risk 8, choice 53); a fold-in that races a refit is not
      lost (new); a list is never half-written (risk 13: now true by construction, keep one test).
- [x] `scale_check` section D: the real job at 100 000 users (refit run and fold-in run).

### Part 7 — `--engine-docs`: record

- [ ] `docs/recommender-design-choices.md`: new choices, the superseded ones (stored lists, the
      proposed fixes A and B), final measurements, the remaining provisional values.
- [ ] `crates/recommender/CLAUDE.md` (tables, job, public API) and
      `docs/dev-log/` entry.

## Out of scope

- Biased matrix factorization with ALS (option C): reconsidered only if part 1's numbers on real
  data are not good enough.
- Approximate search (HNSW, pgvector): `twin_index` is the single place to replace when the
  exact scan gets too slow or the API runs on more than one server.
- The "For you" list and its cold start (T-10, FR-10.x), HTTP routes (A8), identity rules
  (risks 15–21).
