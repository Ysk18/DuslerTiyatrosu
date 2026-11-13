# `moderation` crate

Spam and profanity filter, link checks, the moderator review queue, content removal and suspension decisions.

- **Plan:** T-15 Content Moderation
- **Owner:** @itu-itis23-ciftcia22
- **Layer:** 2 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** `chat`, `screenings`; `profile` through its `TextScreen` port (adapter in `services/api`)

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `moderation` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `moderation` (planned tables: word_lists, blocked_domains, queue_items, flags, reports,
  decisions, linked_content). Migrations: `db/migrations/*_moderation_*.sql`.
- Routes: `/api/moderation/*` (moderator role, web only)
- Jobs: shared-link check (every 5 minutes)
- Events: publishes `ContentRemoved`

## Public API

Contract: `docs/superpowers/specs/2026-11-13-moderation-contract-design.md`.

- `ModerationService::screen(author, target, text)`: every user text, before it is stored.
  Block → `Validation`; flag → stored and queued.
- `ModerationService::check_link(url)`: URL fields (Film Event links).
- `ModerationService::report(reporter, NewReport)`: FR-02.8.
- `ContentSource` (`snapshot`, `remove`): implemented by each area that owns content, registered
  with `set_source` in `services/api/src/state.rs`.
- Planned (backend): queue, decisions, word-list routes for staff.

## Rules for this area

- Keep `Filter` pure and fast: it runs synchronously on every message and review.
- Word lists cover Turkish and English; keep a labelled test set of real-looking examples (R-04).
- If the filter misjudges too much, switch it to flag-only mode instead of blocking (R-04 contingency).
- Only HTTPS links are allowed in shared content.
- Suspension state belongs to `identity`: moderation asks `identity` to suspend, it does not store it.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- Moderator routes: `actor.require(Role::Moderator)?` at the top. Staff bypass privacy and
  blocks in `AccessPolicy`, so moderators can see reported content.
- Suspension is stored by `identity` (`identity.suspensions`); ask identity to suspend.
- Reports live in `moderation` (spec §16 option A, agreed on PR #23).
