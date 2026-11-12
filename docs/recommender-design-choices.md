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

| Name            | Value  | Meaning                                                                | Basis                                                    |
| --------------- | ------ | ---------------------------------------------------------------------- | -------------------------------------------------------- |
| `MIN_RATINGS`   | 10     | Fewest ratings to get, and appear in, a twin list                      | Measured (raised from 5, see below). Changeable decision |
| `TWIN_LIST_LEN` | 20     | Longest twin list returned (FR-09.2)                                   | Chosen, not measured                                     |
| `HIGH_RATING`   | 4.0    | Lowest rating that counts as "rated highly" (FR-09.3 shared favorites) | Chosen, not measured                                     |
| `SVD_K`         | 20     | SVD dimensions kept; engine uses `min(SVD_K, users, films)`            | Python prototype                                         |
| `NEIGHBORS_L`   | 20     | Most similar films used to predict a rating                            | Lowest MAE in the Python prototype                       |
| Job interval    | 15 min | How often the recompute job runs (`recommender::RECOMPUTE_EVERY`)      | Project plan                                             |

## Choices

| #   | Topic                        | Choice                                                                                                                                                  | Why                                                                                                                                                                                   | Status     |
| --- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- |
| 1   | Algorithm                    | SVD + item-based prediction, ported from the Python prototype                                                                                           | Proven on the prototype; no external ML service needed                                                                                                                                | Decided    |
| 2   | Linear algebra               | `nalgebra` 0.35 (pure Rust)                                                                                                                             | No system libraries (BLAS) to install in the dev container or on the server                                                                                                           | Decided    |
| 3   | Means                        | User mean over **rated films only**                                                                                                                     | The prototype divided by all films, which pushed every mean towards 0 (MAE 6.7)                                                                                                       | Decided    |
| 4   | Unrated cells                | **0** (= the user's own mean). The prototype (Sarwar et al.) used the film's mean                                                                       | Film-mean fill copied a niche film's few ratings into everyone's row: 3 horror films rated by one demo user made everyone look like him. 0 fixed it and lowered MAE 0.910 → 0.893     | Decided    |
| 5   | Twin score                   | Cosine of **U·S** rows. Tried U·√S first                                                                                                                | U·√S squeezed every score towards 0 (ada–deniz 0.09 with 6 shared favorites; now 0.54)                                                                                                | Decided    |
| 6   | Prediction neighbors         | Top `NEIGHBORS_L` films by similarity, **positive similarity only**, never the target film itself                                                       | Negative neighbors broke predictions (MAE 2.1 with all films as neighbors); the prototype used the target film as its own neighbor                                                    | Decided    |
| 7   | Prediction range             | Clamped to 0.5–5; no similar rated film → the user's mean                                                                                               | Always a valid star value                                                                                                                                                             | Decided    |
| 8   | Watched                      | A rated film counts as watched until the diary (WBS-8.1) is available                                                                                   | No diary table yet                                                                                                                                                                    | Temporary  |
| 9   | Shared favorites             | Both users rated ≥ `HIGH_RATING`; sorted by the two ratings' sum                                                                                        | FR-09.3                                                                                                                                                                               | Decided    |
| 10  | Precomputed results          | Twin lists stored in `recommender.similarities`; requests only read them, the job writes them                                                           | Performance NFR (< 1 s)                                                                                                                                                               | Decided    |
| 11  | Match flow                   | Request → the other user approves → match (one row per pair)                                                                                            | FR-09.4                                                                                                                                                                               | Decided    |
| 12  | Declined requests            | Kept; the same user can **never resend**. The user who declined can still send a request themself                                                       | Anti-harassment, anti-spam. FR-09.4 does not cover resending                                                                                                                          | Changeable |
| 13  | Foreign keys to users        | Not yet; added by a new migration when identity's `identity.users` is on `develop`                                                                      | The table does not exist yet, the migration would fail                                                                                                                                | Temporary  |
| 14  | Ratings source               | `RatingsSource` trait; the engine does not read profile tables                                                                                          | Data ownership rule; works with demo data until `profile.ratings` exists                                                                                                              | Decided    |
| 15  | Approval                     | Approving deletes the request and creates the match in **one transaction**; a duplicate request is ignored                                              | A crash cannot leave a request approved without a match                                                                                                                               | Decided    |
| 16  | When the job runs            | Every 15 minutes, but **only if at least one user is marked dirty** (logged a rating); the first run is at startup, missed runs are skipped, not queued | No work while nothing changed                                                                                                                                                         | Decided    |
| 17  | What the job rewrites        | When it runs, it refits on **all** ratings and rewrites **every** user's list, not only the dirty users'                                                | The SVD is global: one new rating moves everyone's taste vectors. Rewriting only dirty users would leave lists that disagree (A lists B at 0.5, B's stored list still shows A at 0.3) | Changeable |
| 18  | Dirty marks                  | Taken and deleted in one statement when the job starts                                                                                                  | A rating logged during a run is picked up by the next run, never lost                                                                                                                 | Decided    |
| 19  | Failed run                   | Stored lists stay as they were; the dirty marks are put back and the next run retries                                                                   | Users never see an empty or half-written list because of an outage                                                                                                                    | Decided    |
| 20  | SVD thread                   | The model is fitted on a blocking thread (`spawn_blocking`)                                                                                             | The SVD takes CPU time; requests keep their speed while it runs                                                                                                                       | Decided    |
| 21  | Lost events                  | If the event channel overflows, a dropped `RatingLogged` is only logged                                                                                 | Every run rewrites all lists, so that user's list still catches up at the next run any other rating triggers                                                                          | Decided    |
| 22  | User without ratings         | Their list is emptied, and they disappear from everyone else's list                                                                                     | No list from data that no longer exists                                                                                                                                               | Decided    |
| 23  | Ratings until profile exists | `services/api` wires an **empty** ratings source: the job runs but writes no lists                                                                      | No `profile.ratings` table yet; the profile adapter replaces it (WBS-8.1)                                                                                                             | Temporary  |

## Measurements

Synthetic data (seeded random generator, so the numbers are repeatable) and the demo users.

| What                                             | Result                                                                                                                        |
| ------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| Prediction error (MAE) vs "user's mean" baseline | 0.893 vs 1.417 (lower is better)                                                                                              |
| Unrated cells: film mean → 0                     | MAE 0.910 → 0.893; the horror-film artifact disappears                                                                        |
| `MIN_RATINGS` 5 → 10 (150 users, 4 taste groups) | Lists of users with 5–9 ratings: only 65–73% right. Leaving them out raised everyone else's precision@5 from 86–90% to 89–92% |
| Twin score U·√S → U·S (demo ada–deniz)           | 0.09 → 0.54                                                                                                                   |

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

## Depends on teammates

| Needed                                          | From                           | Until then                                                   |
| ----------------------------------------------- | ------------------------------ | ------------------------------------------------------------ |
| `profile.ratings` and the diary (WBS-8.1)       | @cigdemahmet27                 | Demo data; rated = watched                                   |
| `identity.users`, auth (`Actor`), blocking      | @eemreyazc                     | No foreign keys; block filter (FR-09.6) and HTTP routes wait |
| `catalog.films` popular films (FR-10.4)         | @akifdundar                    | Cold-start fallback waits                                    |
| Private messages only between matches (FR-09.5) | @tahacali (uses `are_matched`) | `are_matched` is ready in the store                          |
