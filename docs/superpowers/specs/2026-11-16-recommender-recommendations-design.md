# Recommender: recommendations design (T-10, WBS-10.1)

- **Date:** 2026-11-16
- **Owner:** @Ysk18 (`recommender`, T-09 / T-10)
- **Status:** Decisions agreed with the product owner on 2026-11-16; implementation plan to follow
  in `../plans/`.
- **Requirements:** FR-10.1–FR-10.4, NFR-14, NFR-22, UC-10.1, UC-10.2, and the parts of FR-13.4
  and FR-13.7 that depend on T-10 (`docs/RequirementsSpec.md`).
- **Builds on:** the taste-matching engine of WBS-9.1 (PR #44,
  [`../plans/2026-11-13-recommender-scalable-engine.md`](../plans/2026-11-13-recommender-scalable-engine.md)).
  Every choice is recorded as a numbered row in
  [`docs/recommender-design-choices.md`](../../recommender-design-choices.md) in the part that
  builds it.

This document describes the three recommendation lists of T-10 and the group score used by
Movie Nights, so that any part of it can be built without the conversation that produced it.
Values marked **Provisional** are tuning values; they are flagged in code, commits and PRs, as
for WBS-9.1.

## 1. What is built

| List                               | Requirement                  | Who calls it                          | Answer                                                                |
| ---------------------------------- | ---------------------------- | ------------------------------------- | --------------------------------------------------------------------- |
| "For you"                          | FR-10.1, FR-10.4, UC-10.1    | web and mobile, logged-in user        | films the user has not watched, by their predicted rating, or popular |
| "People who liked this also liked" | FR-10.2, UC-10.1 A2          | web and mobile film page, anyone      | films liked by the users who liked this film                          |
| Group suggestions                  | FR-10.3, FR-13.4, UC-10.2    | `screenings` (service call, no route) | films none of the participants watched, by how well they suit all     |
| Group score of given films         | FR-10.3, FR-13.7 (tie-break) | `screenings` when voting closes       | one comparable score per film for the final participants              |

Not in T-10: showing predicted stars to users, filtering by genre, explanations ("because you
liked …"). Those would be new features and need the product owner's approval first.

## 2. Decisions at a glance

| #   | Decision                                                                                                                                                                                                                             | Status                     |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------- |
| D1  | "For you" is ordered by the **predicted rating** (choice 33), not by the taste score. Every film in the model is scored; there is no pre-selection by taste score, because the taste score favors much-rated films (see §3.1).       | Decided (closes choice 35) |
| D2  | A film is listed only when at least `MIN_FILM_RATERS` = **3** users rated it (question 6).                                                                                                                                           | Provisional                |
| D3  | Group score = **mean of the participants' predicted ratings**; a film that some counted participant is predicted to rate below `MISERY_FLOOR` = **2.5** stars ranks after every film that passes. A soft "least misery".             | Decided; floor Provisional |
| D4  | In a group, only participants with a taste vector (at least `MIN_RATINGS` = 10 ratings) are counted for the score; everyone's watched films are left out. No counted participant: popular films.                                     | Decided                    |
| D5  | "Also liked" is counted from ratings, as FR-10.2's acceptance says: among the users who rated film X at least `HIGH_RATING` (4.0), how many also rated film Y at least 4.0. At least `MIN_FILM_RATERS` such users, or Y is left out. | Decided; count Provisional |
| D6  | "Also liked" lists are computed at each refit and kept with the model (table `recommender.also_liked`, loaded into memory).                                                                                                          | Decided                    |
| D7  | EASE is not measured in T-10; it stays an open idea in the design notes.                                                                                                                                                             | Decided                    |
| D8  | Fallback (FR-10.4, NFR-22): too few ratings, no model yet or a failed read → popular films from `catalog`, without the user's watched films and without an error. The answer says which list it is (`source`).                       | Decided                    |
| D9  | `FILM_BIAS_SHRINK` stays 50; with it a film with 150 ratings keeps 75% of its bias and can rank above a film with 10 000 ratings (§3.1).                                                                                             | Decided (unchanged)        |
| D10 | "Watched" = rated or logged in the diary. Profile's `watched_films` answers it; a source without a diary counts the rated films.                                                                                                     | Decided                    |

## 3. The lists

### 3.1 "For you" (FR-10.1)

1. The actor's ratings are read (`RatingsSource::ratings_of(&[actor])`) and their watched films
   (D10).
2. Fewer than `MIN_RATINGS` ratings the model knows, or no model in memory → fallback (§3.4).
3. Every film in the model with at least `MIN_FILM_RATERS` raters, minus the watched films, gets
   the actor's predicted rating (choice 33: baseline plus the item-based correction from the
   actor's own ratings). Predictions are clamped to 0.5–5.0.
4. The top `FOR_YOU_LEN` = **20** (Provisional) by predicted rating, ties by film id.

Why not pre-select by taste score: the taste score `U·S·Vᵀ` counts a missing rating as 0, so
much-rated films get larger values (MovieLens 100k: films on a taste-score list have 215 raters
on average, by predicted rating 194). A pre-selection by it could drop a well-liked film with
few ratings. The predicted rating keeps it: with the film bias shrunk by
`sum / (raters + 50)`, a film with 150 ratings averaging 4.5 (mean 3.5) gets bias +0.75, a film
with 10 000 ratings averaging 4.0 gets +0.50. The user's taste then moves both.

Cost: one prediction takes about 9 µs on MovieLens 100k (design notes, Measurements). The model
holds only films someone in Solaris rated, so a few thousand films take a few tens of
milliseconds. If a measurement at the plan's scale is over 300 ms, the plan adds a cut (for
example films with more raters first) and records it as a choice; it is not built in advance.

### 3.2 "People who liked this also liked" (FR-10.2)

At each refit, from the ratings it already reads:

- `likers(X)` = users who rated X at least `HIGH_RATING`.
- `also_liked(X)` = films Y ≠ X ordered by how many users of `likers(X)` rated Y at least
  `HIGH_RATING`, ties by film id; only Y with a count of at least `MIN_FILM_RATERS`; the first
  `ALSO_LIKED_LEN` = **20** (Provisional).

The lists are written to `recommender.also_liked (film_id, rank, other_film_id, likers)` with the
model and loaded into memory with it, so a request reads memory only and a restart needs no
refit. They change hourly at most (choice 52); a fold-in does not change them.

The count is not personal: the same list for every viewer, so the route allows anonymous users
(`Option<Actor>`). A film with no list returns an empty list (the page hides the row).

Privacy: private users' ratings count, as for matches (agreed on #49). Nothing about a single
user is shown: a film appears only when at least `MIN_FILM_RATERS` users liked both, so one
user's ratings cannot be read back from a list.

### 3.3 Group suggestions and group score (FR-10.3, UC-10.2)

`screenings` calls these with the participants it has already checked (membership, blocks,
FR-13.11); `recommender` does no access check of its own here and returns films only.

```rust
/// Up to `limit` films for the group, best first. `exclude`: films already on the night.
pub async fn group_suggestions(&self, participants: &[UserId], exclude: &[FilmId], limit: usize)
    -> Result<Recommendations, AppError>;

/// The group score of each given film for the final participants (FR-13.7 tie-break).
/// `None` when the engine is unavailable or no participant can be scored.
pub async fn group_scores(&self, participants: &[UserId], films: &[FilmId])
    -> Result<Option<Vec<(FilmId, GroupScore)>>, AppError>;
```

Rules, the same in both calls so a tie is broken the way suggestions are ranked:

1. Counted participants = those with a taste vector (D4).
2. For each film, the predicted rating of every counted participant.
3. `GroupScore { passes_floor, mean }`: `passes_floor` is false when some counted participant's
   prediction is below `MISERY_FLOOR`; ordered by `passes_floor` first, then `mean`. A film that
   would bore one person comes after every film that suits all, but the list never runs empty.
4. Suggestions: films with at least `MIN_FILM_RATERS` raters, not watched by any participant
   (counted or not) **whose diary every other participant may see** (`Scope::Diary`; amended
   2026-12-16 for SR-15, #268, choice 76), not in `exclude`, best `GroupScore` first, ties by
   film id. A private diary's films are not left out, so the list never tells the others what
   someone watched; the popular fallback follows the same rule.
5. Scores: a film the model does not know (added by a participant, never rated in Solaris) has
   no score and is left out of the answer; `screenings` treats it as unscored, so equal
   scores and missing scores both fall back to "added first" (FR-13.7).

Fallback: no counted participant, or no model → popular films not watched by any participant
(`source: popular`); `group_scores` returns `None`. The suggestion rules of FR-13.4 (5
suggestions, 10 candidates, unvoted ones replaced) stay in `screenings`.

### 3.4 Fallback (FR-10.4, NFR-22)

`catalog.popular(limit)` (PR #48, `popular_film_ids`) gives film ids by TMDB popularity. The
recommender asks for `min(len + watched, POPULAR_MAX_LIMIT)` and removes the watched films. If
the engine side fails (no model, a failed ratings read) the error is logged and the popular list
is returned; only a failure of `catalog` itself is an error. A1 of UC-10.1 ("asks the actor to
rate more films") is the client's text when `source` is `popular` and `reason` is
`too_few_ratings`.

## 4. Data and dependencies

| Needed                               | From                | State                                 |
| ------------------------------------ | ------------------- | ------------------------------------- |
| `ratings_of(&[UserId])`              | `profile` (#54)     | done, wired (`ProfileRatingsSource`)  |
| `watched_films(&[UserId])`           | `profile`           | done, wired (`ProfileRatingsSource`)  |
| `popular(limit)`                     | `catalog` (#48)     | approved, not merged                  |
| the engine, fold-in, model in memory | `recommender` (#44) | approved by three of four, not merged |

`RatingsSource` gets a third method, `watched_films(users) -> HashMap<UserId, HashSet<FilmId>>`,
with a default that returns the rated films (D10). The adapter over `ProfileService`
(`ProfileRatingsSource` in `services/api/src/adapters.rs`) overrides it with the diary's films. Popular films come through a
second port, `PopularFilms`, which `CatalogService` (layer 1, already a dependency) implements in
`state.rs`; tests and the "engine off" case use a fixed list.

Memory: `FilmSpace` also keeps the film factors (`√S·Vᵀ`) and their lengths, so it can predict
after a restart: 100 000 films × k 20 × 8 bytes ≈ 16 MB. "Also liked": films × 20 ids.

Migration: one new file in `db/migrations/` for `recommender.also_liked` (needs @akifdundar's
review, `db/`).

## 5. HTTP API

| Route                                                 | Auth             | Answer                  |
| ----------------------------------------------------- | ---------------- | ----------------------- |
| `GET /api/recommendations/for-you`                    | `Actor` (bearer) | `Recommendations`       |
| `GET /api/recommendations/films/{film_id}/also-liked` | `Option<Actor>`  | `{ "films": [FilmId] }` |

```rust
pub struct Recommendations {
    pub source: RecommendationSource,     // "personal" | "popular"
    pub reason: Option<FallbackReason>,   // "too_few_ratings" | "unavailable", only for popular
    pub films: Vec<FilmId>,
}
```

Film details (poster, title) come from `catalog`'s routes; the lists carry ids only. The film
route answers `404` for a film id `catalog` does not know, once catalog offers a film lookup;
until then an unknown film gets an empty list (Temporary). No route exposes a predicted rating
or another user's ratings.

## 6. Performance (NFR-14)

Requests read memory only and never hold the engine lock across an `.await`: the ratings and
watched films are read first, then the lock is taken for the computation. The plan measures with
`scale_check` at 100 000 users: "For you" and a group of 10 must stay under 1 s together with the
reads (target 300 ms for the computation).

## 7. Security pass

- **Input:** `film_id` from the path; an unknown id is `404`. `limit` is not taken from the client.
  `group_*` take ids from `screenings`, which has checked them.
- **Access:** "For you" uses only the actor's own data. "Also liked" shows no single user's data
  (§3.2). Group calls return films and scores only to `screenings`; the score is not shown.
- **Abuse:** every list is bounded (20, 100 popular); the routes fall under the shared rate limit
  once identity has it (ADR 0015); until then a `planned` row in `docs/security.md`.
- **Data:** bound SQL only; no ratings or user ids in logs.

## 8. Tests

- `domain`: predictions over all films, `MIN_FILM_RATERS`, the group score order (floor, mean,
  ties), the "also liked" count and its minimum.
- `crates/recommender/tests/` (`#[sqlx::test]`): seeded users get a "For you" list with no
  watched film and in predicted order (FR-10.1 acceptance); a new user and an engine without a
  model get popular films (FR-10.4); "also liked" comes from high raters (FR-10.2); group
  candidates are ranked by the group's predicted ratings and leave out every participant's
  watched films (FR-10.3); `group_scores` agrees with that order and is `None` without a model.
- `services/api/tests/`: `for-you` without a token is `401`; `also-liked` works anonymously and
  answers `404` for an unknown film.

## 9. Open after T-10

- The FR-10.3 sentence for the group score of given films (promised on #41) is still missing in
  the spec; add it with this work.
- EASE as a "For you" baseline (D7).
- Whether suspended users' ratings should count (FR-02.10 does not say).
