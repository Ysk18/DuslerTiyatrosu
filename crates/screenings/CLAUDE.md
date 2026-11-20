# `screenings` crate

Online Movie Nights (group film suggestions, swipe voting, start countdown, live chat in the room) and in-person Film Events (screening option, festival and ticket links, ticket card).

- **Plan:** T-13 Movie Nights, T-14 Film Events
- **Owner:** @itu-itis23-ciftcia22
- **Layer:** 5 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity`, `catalog`, `moderation`, `recommender`, `chat` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** nobody (top layer)

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `screenings` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `screenings` (planned tables: movie_nights, candidates, votes, film_events, participants, tickets). Migrations: `db/migrations/*_screenings_*.sql`.
- Routes: `/api/movie-nights/*`, `/api/film-events/*`
- Jobs: Movie Night start and countdown (every minute)
- Events: publishes `MovieNightCreated` (and later `VoteCast`, `MovieNightStarting`)

## Public API (planned)

- `MovieNightService::create`, `vote`, `start`
- `FilmEventService::create`, `join`

## Rules for this area

- Movie Nights live inside chat rooms: use `chat`'s room contract, never `chat` tables.
- Candidates come from `recommender::group_suggestions`; film data from `catalog`.
- Creating a night checks membership, blocks and suggestions in one transaction; publish events only after commit.
- This crate is on the critical path (R-07): until the chat backend is ready, build against the room contract.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- Creating or joining: `policy.ensure_not_blocked` against the host and members where it
  applies; room membership comes from `chat`'s room contract.
