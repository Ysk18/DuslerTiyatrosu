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

- Schema `recommender` (planned tables: similarities, matches, approvals, suggestions, dirty_users). Migrations: `db/migrations/*_recommender_*.sql`.
- Routes: `/api/matches/*`, `/api/recommendations/*`
- Jobs: similarity and suggestion recompute (every 15 minutes, only for users marked dirty)
- Events: publishes `MatchApproved`; listens to `RatingLogged` (marks the user dirty), `UserBlocked` (hides the match)

## Public API (planned)

- `domain::similarity::cosine` and the rest of the engine: pure, exists today
- `MatchService::matches(actor)`, `approve`, `are_matched(a, b)`
- `group_suggestions(&[UserId])` for Movie Night candidates
- implements `identity::RelationshipLookup` (wired in `services/api/src/state.rs`)

## Rules for this area

- The engine in `domain/` stays pure and unit-tested; the job loads data, calls it and stores results.
- Ratings come from `profile` (`RatingsReader`), never from `profile` tables.
- Requests read precomputed results so recommendations answer in under 1 s (performance NFR).
- Cold start: fall back to `catalog` popular films; seed demo users with ratings (R-05).
- Matches between blocked users are never shown, even before the next recompute: check `identity`.
