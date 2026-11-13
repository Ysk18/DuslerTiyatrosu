# `chat` crate

Public rooms (verified users), private rooms with invite codes, room moderators, messages with spoiler tags, private messages between matches.

- **Plan:** T-11 Chat Rooms & Private Messages
- **Owner:** @tahacali
- **Layer:** 4 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity`, `moderation`, `recommender`, `realtime` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** `screenings`

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `chat` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `chat` (planned tables: rooms, members, invites, messages, room_moderators). Migrations: `db/migrations/*_chat_*.sql`.
- Routes: `/api/rooms/*`, `/api/messages/*`
- Jobs: none
- Events: publishes `MessageSent`; listens to `UserSuspended`, `UserBlocked`, `ContentRemoved`

## Public API (planned)

- `ChatService::send(actor, room, text, spoiler)`, room create/join/leave, invite codes
- room contract for `screenings`: `ensure_member(user, room)`, `post_system(room, message)`

## Rules for this area

- On every send: membership, block check (`identity`), `moderation.screen` (see the moderation contract), then store, then publish to `realtime`. Stored before delivered (reliability NFR).
- Private messages only between users with an approved match (`recommender::are_matched`).
- Public rooms can be created only by verified users; rooms have at most 100 members.
- The room contract is used by `screenings` (critical path R-07): changing it needs the screenings owner's review.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- DMs, invites and room joins: `policy.ensure_not_blocked(a, b)` first (`NotFound` when
  blocked). Filter messages with `policy.blocked_with(viewer)`. Until identity's authz-policy
  lands these answer "not blocked"; keep the calls.
- `/ws`: see `crates/realtime/CLAUDE.md` (ticket handshake, `SessionsRevoked`).
