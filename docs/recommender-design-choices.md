# Recommender: design choices (taste matching, WBS-9.1)

Status: **draft for team feedback** (2026-11-12). Owner: @Ysk18. Code: `crates/recommender`.

This page lists the choices made so far for "Find your film twin" (T-09), the parameters the
engine uses, and the measurements behind them. Points marked **Provisional** or **Open** are
the ones where your feedback is most useful (see [Questions for the team](#questions-for-the-team)).

Model design: Yavuz's SVD item-based prototype (Film_Recommender, Python); Rust port assisted
by Claude Code.

## How it works (one paragraph)

Every user's ratings (0.5–5 stars) form a users × films matrix. Each rating has the user's own
mean subtracted, so a harsh and a generous rater become comparable; unrated cells are 0. A
truncated SVD (`A ≈ U·S·Vᵀ`, k dimensions) compresses this into a taste vector per user and per
film. Two users' **twin score** is the cosine of their taste vectors (−1 … 1). A film's
**predicted rating** for a user comes from the films most similar to it that the user has
rated (item-based). A job recomputes everything every 15 minutes for users whose ratings
changed; requests only read the stored results, so they answer in well under 1 s.

## Parameters

All in `crates/recommender/src/domain/thresholds.rs`. **All are provisional**: to be
reconsidered once real diary data exists.

| Name               | Value  | Meaning                                                                     | Basis                                                          |
| ------------------ | ------ | --------------------------------------------------------------------------- | -------------------------------------------------------------- |
| `MIN_RATINGS`      | 10     | Fewest ratings to get, and appear in, a twin list                           | Measured (raised from 5, see below). Changeable decision       |
| `TWIN_LIST_LEN`    | 20     | Longest twin list returned (FR-09.2)                                        | Chosen, not measured                                           |
| `HIGH_RATING`      | 4.0    | Lowest rating that counts as "rated highly" (FR-09.3 shared favorites)      | Chosen, not measured                                           |
| `SVD_K`            | 20     | SVD dimensions kept; engine uses `min(SVD_K, users, films)`                 | Python prototype                                               |
| `NEIGHBORS_L`      | 20     | Most similar films used to predict a rating                                 | Lowest MAE in the Python prototype                             |
| `FILM_BIAS_SHRINK` | 50     | A film's bias is its summed distance from the mean divided by `50 + raters` | Measured on MovieLens 100k (25–100 give the same within noise) |
| `USER_BIAS_SHRINK` | 10     | A user's bias, divided by `10 + ratings`                                    | Measured on MovieLens 100k (0–25 give the same)                |
| `NEIGHBOR_SHRINK`  | 2      | Added to the summed similarity of a prediction's neighbor films             | Measured on MovieLens 100k                                     |
| Job interval       | 15 min | How often the recompute job runs (`recommender::RECOMPUTE_EVERY`)           | Project plan                                                   |

## Choices

| #   | Topic                           | Choice                                                                                                                                                                                                                                  | Why                                                                                                                                                                                                                                                                                                 | Status                              |
| --- | ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------- |
| 1   | Algorithm                       | SVD + item-based prediction, ported from the Python prototype                                                                                                                                                                           | Proven on the prototype; no external ML service needed                                                                                                                                                                                                                                              | Decided                             |
| 2   | Linear algebra                  | `nalgebra` 0.35 (pure Rust)                                                                                                                                                                                                             | No system libraries (BLAS) to install in the dev container or on the server                                                                                                                                                                                                                         | Decided                             |
| 3   | Means                           | Superseded by choice 32 (baseline). Until then: user mean over **rated films only**                                                                                                                                                     | The prototype divided by all films, which pushed every mean towards 0 (MAE 6.7)                                                                                                                                                                                                                     | Decided                             |
| 4   | Unrated cells                   | **0** (= what the baseline expects, choice 32; before it, the user's own mean). The prototype (Sarwar et al.) used the film's mean                                                                                                      | Film-mean fill copied a niche film's few ratings into everyone's row: 3 horror films rated by one demo user made everyone look like him. 0 fixed it and lowered MAE 0.910 → 0.893                                                                                                                   | Decided                             |
| 5   | Twin score                      | Cosine of **U·S** rows. Tried U·√S first                                                                                                                                                                                                | U·√S squeezed every score towards 0 (ada–deniz 0.09 with 6 shared favorites; now 0.54)                                                                                                                                                                                                              | Decided                             |
| 6   | Prediction neighbors            | Top `NEIGHBORS_L` films by similarity **among the films the user rated** (choice 33), **positive similarity only**, never the target film itself                                                                                        | Negative neighbors broke predictions (MAE 2.1 with all films as neighbors); the prototype used the target film as its own neighbor                                                                                                                                                                  | Decided                             |
| 7   | Prediction range                | Clamped to 0.5–5; no similar rated film → the baseline (choice 32)                                                                                                                                                                      | Always a valid star value                                                                                                                                                                                                                                                                           | Decided                             |
| 8   | Watched                         | A rated film counts as watched until the diary (WBS-8.1) is available                                                                                                                                                                   | No diary table yet                                                                                                                                                                                                                                                                                  | Temporary                           |
| 9   | Shared favorites                | Both users rated ≥ `HIGH_RATING`; sorted by the two ratings' sum                                                                                                                                                                        | FR-09.3                                                                                                                                                                                                                                                                                             | Decided                             |
| 10  | Precomputed results             | Twin lists stored in `recommender.similarities`; requests only read them, the job writes them                                                                                                                                           | Performance NFR (< 1 s)                                                                                                                                                                                                                                                                             | Decided                             |
| 11  | Match flow                      | Request → the other user approves → match (one row per pair)                                                                                                                                                                            | FR-09.4                                                                                                                                                                                                                                                                                             | Decided                             |
| 12  | Declined requests               | Kept; the same user can **never resend**. The user who declined can still send a request themself                                                                                                                                       | Anti-harassment, anti-spam. FR-09.4 does not cover resending                                                                                                                                                                                                                                        | Changeable                          |
| 13  | Foreign keys to users           | Not yet; added by a new migration when identity's `identity.users` is on `develop`                                                                                                                                                      | The table does not exist yet, the migration would fail                                                                                                                                                                                                                                              | Temporary                           |
| 14  | Ratings source                  | `RatingsSource` trait; the engine does not read profile tables                                                                                                                                                                          | Data ownership rule; works with demo data until `profile.ratings` exists                                                                                                                                                                                                                            | Decided                             |
| 15  | Approval                        | Approving deletes the request and creates the match in **one transaction**; a duplicate request is ignored                                                                                                                              | A crash cannot leave a request approved without a match                                                                                                                                                                                                                                             | Decided                             |
| 16  | When the job runs               | Every 15 minutes, but **only if at least one user is marked dirty** (logged a rating); the first run is at startup, missed runs are skipped, not queued                                                                                 | No work while nothing changed                                                                                                                                                                                                                                                                       | Decided                             |
| 17  | What the job rewrites           | When it runs, it refits on **all** ratings and rewrites **every** user's list, not only the dirty users'                                                                                                                                | The SVD is global: one new rating moves everyone's taste vectors. Rewriting only dirty users would leave lists that disagree (A lists B at 0.5, B's stored list still shows A at 0.3)                                                                                                               | Changeable                          |
| 18  | Dirty marks                     | Taken and deleted in one statement when the job starts                                                                                                                                                                                  | A rating logged during a run is picked up by the next run, never lost                                                                                                                                                                                                                               | Decided                             |
| 19  | Failed run                      | Stored lists stay as they were; the dirty marks are put back and the next run retries                                                                                                                                                   | Users never see an empty or half-written list because of an outage                                                                                                                                                                                                                                  | Decided                             |
| 20  | SVD thread                      | The model is fitted on a blocking thread (`spawn_blocking`)                                                                                                                                                                             | The SVD takes CPU time; requests keep their speed while it runs                                                                                                                                                                                                                                     | Decided                             |
| 21  | Lost events                     | If the event channel overflows, a dropped `RatingLogged` is only logged                                                                                                                                                                 | Every run rewrites all lists, so that user's list still catches up at the next run any other rating triggers                                                                                                                                                                                        | Decided                             |
| 22  | User without ratings            | Their list is emptied, and they disappear from everyone else's list                                                                                                                                                                     | No list from data that no longer exists                                                                                                                                                                                                                                                             | Decided                             |
| 23  | Ratings until profile exists    | `services/api` wires an **empty** ratings source: the job runs but writes no lists                                                                                                                                                      | No `profile.ratings` table yet; the profile adapter replaces it (WBS-8.1)                                                                                                                                                                                                                           | Temporary                           |
| 24  | Mutual requests                 | If B already asked A and A now asks B, the match is created **at once** (no second approval)                                                                                                                                            | Both asked, so both agreed. Approved by the product owner; FR-09.4 does not cover it                                                                                                                                                                                                                | Changeable                          |
| 25  | Who may ask whom                | **Anyone may ask anyone**, not only the users on their twin list                                                                                                                                                                        | Users with fewer than `MIN_RATINGS` ratings have no list but can still match. Approved by the product owner                                                                                                                                                                                         | Changeable                          |
| 26  | Refused requests                | Asking yourself → `422 validation`; asking someone you are matched with, asking twice, or asking again after a decline → `409 conflict` with the same "already sent" message                                                            | The answer never tells the requester that they were declined                                                                                                                                                                                                                                        | Decided                             |
| 27  | Answering                       | Only the user who received the request can approve or decline it; no pending request → `404 not found`                                                                                                                                  | A user cannot approve their own request                                                                                                                                                                                                                                                             | Decided                             |
| 28  | `MatchApproved` event           | Published after the match is committed, on approval and on a mutual request                                                                                                                                                             | Kernel event rule: publish only after the commit (notifications, chat)                                                                                                                                                                                                                              | Decided                             |
| 29  | Simultaneous requests           | Every change to a pair (request, approve, decline) runs in **one transaction under a per-pair advisory lock** (`store::lock_pair`)                                                                                                      | **Deadlock found and fixed:** the first version stored the request and approved the reverse one in separate statements; two users asking each other at once locked the two rows in opposite order (`40P01 deadlock detected` in 2 of 5 runs, a 500 for the user). With the lock: 20 of 20 runs pass | Decided                             |
| 30  | `are_matched` for identity      | `RecommenderService` implements `identity::RelationshipLookup`; identity's access policy wires it in `state.rs`                                                                                                                         | _Matches only_ privacy level (identity spec §10–11); until wired it fails closed (acts like _private_)                                                                                                                                                                                              | Temporary                           |
| 31  | Blocking and suspension         | **Not enforced yet** (FR-09.6): twin lists and requests do not hide blocked users                                                                                                                                                       | identity's `AccessPolicy` is not on `develop`; then every use case hides blocked users as `404`, with a test for each rule                                                                                                                                                                          | Temporary                           |
| 32  | Baseline                        | The SVD factorizes `rating − (mean + user bias + film bias)`; both biases are shrunk when they rest on few ratings (`FILM_BIAS_SHRINK`, `USER_BIAS_SHRINK`). Before: `rating − user's mean`                                             | Without the film bias a film everyone likes stayed positive in every row. Part of the MovieLens gain of choice 33; on its own it changes little: twin agreement is the same with and without it (+0.21)                                                                                             | Decided; values Provisional         |
| 33  | Prediction from real ratings    | `baseline + Σ sim·(the user's rating − its baseline) / (Σ sim + NEIGHBOR_SHRINK)` over the most similar films **the user rated**. Before: the average of ratings rebuilt from the SVD, over the most similar films of the whole catalog | MovieLens 100k: MAE 0.800 → 0.726 (a formula without SVD gives 0.756), and a prediction takes 17 µs instead of 96 µs because only the user's own films are compared                                                                                                                                 | Decided                             |
| 34  | Tuning values in one struct     | `taste::Tuning` (k, shrink values, neighbors); `Tuning::default()` reads `thresholds`. `quality_check` can try other values through `QC_*` environment variables                                                                        | Values can be measured without editing constants                                                                                                                                                                                                                                                    | Decided                             |
| 35  | Order of the "For you" list     | **Open, for T-10.** Ordering by predicted rating lists less-known films (precision@10 10.2%); ordering by the taste score `U·S·Vᵀ` gives 12.4%; the 10 most-rated films 13.4%                                                           | The predicted rating is the right number to show as stars, but not necessarily the right order for a list. See question 10                                                                                                                                                                          | Open                                |
| 36  | Sparse rating matrix            | Only the ratings that exist are stored (`matrix.rs`, `sparse.rs`). Before: one cell per user × film                                                                                                                                     | 100 000 users × 10 000 films: 112 MB instead of 8 GB                                                                                                                                                                                                                                                | Decided                             |
| 37  | Randomized SVD                  | Only the `k` largest singular values are computed (`rsvd.rs`, Halko et al.), with 40 extra directions and 8 power iterations, from a fixed seed. Before: a full SVD of the dense matrix                                                 | Fit of 100 000 users × 10 000 films: 9.9 s (the full SVD was extrapolated to about 5 min). MovieLens 100k: 0.12 s instead of 6.7 s, lists 97.0% the same as with an exact SVD, twin agreement +0.216 against +0.217. A matrix smaller than 60 on one side is still decomposed exactly               | Decided; the two values Provisional |
| 38  | Fewer extra directions rejected | 10 extra directions and 4 power iterations were tried first                                                                                                                                                                             | Twin agreement on MovieLens fell to +0.207 and taste-score precision@10 to 12.0%: rating matrices have slowly falling singular values, so the last of the 20 dimensions need more iterations                                                                                                        | Decided                             |

## Concurrency and consistency risks

Situations where two things happen at the same moment, or a step fails half-way. Each one has
a test that names what it protects, or a note why there is none. Tests are in
`crates/recommender/tests/matches.rs` (M), `src/jobs.rs` (J), `src/store.rs` (S) and
`tests/identity_pending.rs` (I: skeletons, ignored with the reason "identity gelince"). The
concurrency tests run 30 pairs each and passed 20 of 20 repeated runs.

| #   | Situation                                      | Status                                                                                  | Test                                                                 | Protects                       |
| --- | ---------------------------------------------- | --------------------------------------------------------------------------------------- | -------------------------------------------------------------------- | ------------------------------ |
| 1   | Two users ask each other at the same moment    | **Deadlock found and fixed** (choice 29)                                                | M `deadlock_regression_simultaneous_requests_match_the_pair`         | FR-09.4, NFR-09, R-12          |
| 2   | Double click on "approve"                      | Covered: one approval wins, one `MatchApproved`                                         | M `approving_twice_at_once_matches_and_announces_once`               | FR-09.4, NFR-30                |
| 3   | Double click on "send request"                 | Covered: one request, the other click gets `409`                                        | M `sending_a_request_twice_at_once_stores_one_request`               | FR-09.4, NFR-09                |
| 4   | Approve and decline of one request at once     | Covered: exactly one wins; a decline leaves no match                                    | M `approve_and_decline_at_once_have_one_winner`                      | FR-09.4                        |
| 5   | Approving while asking back                    | Covered: one match, one event, no request left                                          | M `approving_while_asking_back_matches_once`                         | FR-09.4, NFR-30                |
| 6   | Crash after the commit, before `MatchApproved` | Note: the kernel event bus is in memory (no outbox, ADR 0016); the notification is lost | none                                                                 | NFR-30                         |
| 7   | The same `RatingLogged` twice                  | Covered: one mark                                                                       | J `only_rating_events_mark_a_user`                                   | FR-09.1, kernel event rule     |
| 8   | A rating logged while the job runs             | Covered: left for the next run                                                          | J `a_rating_logged_during_a_run_is_left_for_the_next_run`            | FR-09.1                        |
| 9   | Two job runs at once (two servers, a long run) | **Open:** concurrent rewrites of one list can fail with a duplicate key. Fix A proposed | written red together with fix A                                      | FR-09.1, FR-09.2, R-12         |
| 10  | The job fails half-way                         | **Open:** half the lists new, half old for up to 15 min. Fix A proposed                 | written red together with fix A                                      | FR-09.2, NFR-22                |
| 11  | The server stops during a run                  | **Open:** the dirty marks were already deleted, so the lists stay old. Fix A proposed   | written red together with fix A                                      | FR-09.1, NFR-22                |
| 12  | The event channel overflows (lag)              | **Open:** the lost rating waits for someone else's rating. Fix B proposed               | written together with fix B                                          | FR-09.1                        |
| 13  | A list is read while it is rewritten           | Covered: the reader sees the whole old or the whole new list                            | S `a_list_being_rewritten_is_read_whole`                             | FR-09.2, NFR-14                |
| 14  | The job and a match request at once            | Note: different tables, no shared rows                                                  | none                                                                 | —                              |
| 15  | A block while a request is pending             | **Identity gelince**                                                                    | I `a_block_hides_a_pending_request_from_both_sides`                  | FR-09.6, FR-02.6, NFR-03, R-03 |
| 16  | A block after a match                          | **Identity gelince** (question 9)                                                       | I `a_block_ends_an_existing_match`                                   | FR-02.6, FR-09.5, NFR-03, R-03 |
| 17  | A block between two job runs                   | **Identity gelince:** filter at read time                                               | I `a_blocked_user_disappears_from_the_twin_list_before_the_next_run` | FR-09.6, NFR-03, R-03          |
| 18  | Approve at the moment of a block               | **Identity gelince**                                                                    | I `approving_at_the_moment_of_a_block_shows_no_match`                | FR-09.6, FR-02.6, R-03         |
| 19  | A suspended user in matching                   | **Identity gelince**                                                                    | I `a_suspended_user_is_hidden_from_matching`                         | FR-02.10, FR-02.5, NFR-03      |
| 20  | The same `UserBlocked` twice                   | **Identity gelince**                                                                    | I `a_repeated_user_blocked_event_is_harmless`                        | FR-02.6, kernel event rule     |
| 21  | A deleted user's rows                          | **Identity gelince:** foreign keys with `ON DELETE CASCADE` (choice 13)                 | I `deleting_a_user_removes_their_matching_data`                      | NFR-12, FR-09.2                |

Proposed, waiting for the product owner's approval:

- **Fix A (risks 9, 10, 11):** run the whole job in one transaction: take the dirty marks,
  fit, write every list, commit. A failure or a stop rolls everything back, marks included; a
  second run finds no marks and does nothing; readers see the old lists until the commit.
- **Fix B (risk 12):** when the event channel overflows, put a "recompute everyone" mark, so
  the next run happens even if nobody else rates.

## Measurements

Synthetic data (seeded random generator, so the numbers are repeatable) and the demo users, from
before the scalable-engine plan.

| What                                             | Result                                                                                                                        |
| ------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| Prediction error (MAE) vs "user's mean" baseline | 0.893 vs 1.417 (lower is better)                                                                                              |
| Unrated cells: film mean → 0                     | MAE 0.910 → 0.893; the horror-film artifact disappears                                                                        |
| `MIN_RATINGS` 5 → 10 (150 users, 4 taste groups) | Lists of users with 5–9 ratings: only 65–73% right. Leaving them out raised everyone else's precision@5 from 86–90% to 89–92% |
| Twin score U·√S → U·S (demo ada–deniz)           | 0.09 → 0.54                                                                                                                   |

### Real data: MovieLens 100k (`cargo run --release -p recommender --example quality_check`)

943 users, 1682 films, 100 000 ratings (1–5 stars). "Before" is the engine at the start of the
scalable-engine plan (`docs/superpowers/plans/2026-11-13-recommender-scalable-engine.md`); every
part of the plan adds a column.

| What                                                                      | Before                                                    | Part 1 (baseline, prediction from real ratings) | Part 2 (sparse matrix, randomized SVD)        | Reference                                                                                |
| ------------------------------------------------------------------------- | --------------------------------------------------------- | ----------------------------------------------- | --------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Rating prediction, MAE on 20% held out (lower is better)                  | 0.800                                                     | **0.726**                                       | 0.726                                         | user's mean 0.835; mean + user and film bias, no SVD: 0.756                              |
| precision@10, list ordered by predicted rating                            | 12.8%                                                     | 10.2% (a listed film has 194 raters on average) | 10.2%                                         | the 10 most-rated films: 13.4% (353 raters)                                              |
| precision@10, list ordered by taste score `U·S·Vᵀ`                        | not measured                                              | 12.4% (215 raters)                              | 12.4%                                         |                                                                                          |
| Twins found on half of the ratings: Pearson correlation on the other half | +0.215                                                    | +0.217                                          | +0.216                                        | twins from an exact SVD +0.217; plain Pearson twins (no SVD) +0.179; random users +0.147 |
| Engine lists the same as exact-SVD lists (top 20)                         | 100% (exact)                                              | 100% (exact)                                    | **97.0%**                                     |                                                                                          |
| Time                                                                      | fit 6.5 s; predict 96 µs a call; all "For you" lists 15 s | fit 6.7 s; predict 17 µs; all lists 1.8 s       | fit **0.12 s**; predict 9 µs; all lists 0.7 s | 20 threads for the lists; exact SVD of the half-data matrix 1.7 s                        |

What this says:

- **Twins work, and part 1 did not change them**: the engine's twins agree better on films they
  had not been matched on than twins found without SVD and than random users. The difference
  between +0.215 and +0.217 is noise (about ±0.005 with 7000 pairs).
- **Predictions were the weak part and are fixed**: before, a formula with no SVD at all
  predicted better than the engine. Now the engine is 4% better than that formula and 13% better
  than the user's mean.
- **precision@10 measures popularity as much as taste**: a film the user never rated counts as a
  miss, so lists of well-known films score high. Ordering by predicted rating moved the lists to
  less-known films and the number fell; it does not mean the lists are worse. How to order the
  "For you" list is open (choice 35).

Values tried in part 1 (one change at a time from k 20, film 25, user 10, neighbors 20, shrink 2):

| Change                                           | MAE   | precision@10 by rating / by taste | Twins  |
| ------------------------------------------------ | ----- | --------------------------------- | ------ |
| none                                             | 0.723 | 9.5% / 11.7%                      | +0.213 |
| film bias shrink 10                              | 0.719 | 8.3% / 11.2%                      | +0.209 |
| film bias shrink 50 (kept)                       | 0.726 | 10.2% / 12.4%                     | +0.217 |
| film bias shrink 100                             | 0.729 | 11.3% / 13.4%                     | +0.215 |
| film bias shrink 200                             | 0.733 | 11.6% / 14.2%                     | +0.215 |
| no shrinking at all (film 0, user 0, neighbor 0) | 0.722 | 1.4% / not measured               | +0.197 |
| user bias shrink 5                               | 0.723 | 9.4% / 11.7%                      | +0.211 |
| neighbor shrink 0                                | 0.723 | 8.7% / 11.7%                      | +0.213 |
| neighbors 30                                     | 0.723 | 9.6% / 11.7%                      | +0.213 |
| k 10                                             | 0.721 | 9.5% / 12.7%                      | +0.213 |
| k 30                                             | 0.723 | 9.1% / 10.7%                      | +0.205 |

MAE and twin agreement barely move between these; one split of one data set cannot separate
them. The values stay provisional until Solaris has its own ratings.

### Scale: synthetic data (`cargo run --release -p recommender --example scale_check`)

8 taste groups, 1000 films, 40 ratings per user, 20 cores.

| What                                                         | Result                                                                                                                                                                                                                                                                      |
| ------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Fit before part 2 (dense matrix, full SVD)                   | 500 users 0.83 s, 4000 users 11.7 s; extrapolated to 100 000 users about 5 min, 0.8–8 GB                                                                                                                                                                                    |
| Fit since part 2 (sparse matrix, randomized SVD), 1000 films | 1000 users 0.07 s; 4000 users 0.22 s; 20 000 users 1.1 s; **100 000 users 8.1 s, 112 MB** (measured, not extrapolated)                                                                                                                                                      |
| Fit since part 2, 100 000 users × 10 000 films               | **9.9 s, 112 MB** (dense: 8 GB)                                                                                                                                                                                                                                             |
| Randomized against exact SVD, 2000 synthetic users           | Lists in the user's real taste group: 100% both. Only 65% of the top 20 are the same users, because the 250 users of a group have almost equal scores here; on real ratings it is 97.0% (table above)                                                                       |
| All twin lists, every user against every user                | Before part 2: 4000 users 11.5 s, about 9 h at 100 000 users. Since part 2 (rating counts no longer scan a dense row): 4000 users 1.7 s, grows about users^2.1, about 24 min at 100 000 users. Still too slow for a 15-minute job: replaced by the twin index (plan part 4) |
| Fold-in of a fitted user = its twin vector                   | max difference 3.3e-14                                                                                                                                                                                                                                                      |
| Fold-in after 3 new ratings, vs full refit                   | 83.3% of the top 20 the same (no update: 76.2%); 2.4 µs per user                                                                                                                                                                                                            |
| 50 new users with 15 ratings                                 | fold-in: right taste group 100%, 90% the same as a refit; without fold-in no list until a refit                                                                                                                                                                             |
| Twin list at request time from memory                        | 100 000 users 1.1 ms (p95 1.1 ms); 1 000 000 users 13.6 ms (p95 16.3 ms)                                                                                                                                                                                                    |
| Job writes for 100 000 users                                 | today's per-user writes about 346 s; one vector per user in bulk 0.2 s                                                                                                                                                                                                      |

### Demo twins (`cargo run -p recommender --example demo_twins`)

Demo taste groups, on purpose: ada and deniz art-house; baran and cem action; ece the
crowd-pleasers of both; firat horror and no art-house.

```
ada   → deniz 0.54, ece 0.40, firat -0.23, cem -0.62, baran -0.67
baran → cem 0.75, firat 0.33, ece -0.06, deniz -0.58, ada -0.67
cem   → baran 0.75, firat 0.40, ece 0.09, ada -0.62, deniz -0.80
deniz → ada 0.54, ece -0.08, firat -0.26, baran -0.58, cem -0.80
ece   → ada 0.40, firat 0.15, cem 0.09, baran -0.06, deniz -0.08
firat → cem 0.40, baran 0.33, ece 0.15, ada -0.23, deniz -0.26
```

## Questions for the team

1. **`MIN_RATINGS` = 10.** A new user needs 10 ratings before seeing twins (they get popular
   films until then, FR-10.4). Too strict for the demo or for onboarding?
2. **Negative scores in the list.** The list currently shows the top 20 by score, so with few
   users it also shows people with opposite taste (e.g. ada sees baran −0.67). Hide scores
   below 0, or a higher cut-off?
3. **How to show the score.** Raw cosine (−1 … 1) or a percentage ("54% match")?
4. **Few shared films.** Cosine does not see how many films two users share, so 3 shared
   films can already give a high score. Shrink the score by shared films
   (`score × n / (n + 5)`)? To be measured on real data.
5. **Declined requests** (choice 12): never resend, or allow again after e.g. 30 days?
6. **Niche films in "For you"** (T-10): require a minimum number of raters per film?
7. `TWIN_LIST_LEN` = 20 and `HIGH_RATING` = 4.0: good defaults for the UI?
8. **Full rewrite** (choice 17): one write per user each run is fine at course scale. Is a
   new rating showing up within 15 minutes fast enough, or should a run start right after a
   rating?
9. **Blocking** (choice 31): when identity's access policy lands, a block should also delete an
   existing match and pending requests between the two, or only hide them?
10. **Order of "For you"** (choice 35, T-10): by predicted rating (finds less-known films a user
    should like), by taste score (closer to what users already watch), or a mix with popularity?

## Depends on teammates

| Needed                                          | From                           | Until then                                                   |
| ----------------------------------------------- | ------------------------------ | ------------------------------------------------------------ |
| `profile.ratings` and the diary (WBS-8.1)       | @cigdemahmet27                 | Demo data; rated = watched                                   |
| `identity.users`, auth (`Actor`), blocking      | @eemreyazc                     | No foreign keys; block filter (FR-09.6) and HTTP routes wait |
| `catalog.films` popular films (FR-10.4)         | @akifdundar                    | Cold-start fallback waits                                    |
| Private messages only between matches (FR-09.5) | @tahacali (uses `are_matched`) | `are_matched` is ready in the store                          |
