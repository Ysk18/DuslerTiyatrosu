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

- Schema `recommender`: `similarities` (stored twin lists), `match_requests`, `matches`, `dirty_users`; planned: `suggestions` (T-10). Migrations: `db/migrations/*_recommender_*.sql`. Foreign keys to `identity.users` follow in a later migration, once identity's tables are on `develop`.
- Routes: `/api/matches/*`, `/api/recommendations/*`
- Jobs (`src/jobs.rs`, scheduled by `services/api/src/jobs.rs`): similarity and suggestion recompute every 15 minutes, only when a user is marked dirty; then every user's list is rewritten, because the SVD is global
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

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- Implement `identity::RelationshipLookup::are_matched` for the `matches_only` privacy level;
  identity's authz-policy wires it (late-bound in `state.rs`). Until then `matches_only` fails
  closed (behaves like `private`).
- Hide matches with `policy.is_blocked` / `blocked_with`. Demo users have fixed ids (spec §15)
  for the rating seeds (R-05).
