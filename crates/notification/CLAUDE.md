# `notification` crate

In-app notifications for matches, messages, invitations, votes and reminders, stored and delivered live.

- **Plan:** T-12 Notifications
- **Owner:** @tahacali
- **Layer:** 3 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity`, `realtime` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** nobody calls it directly; it listens to events

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `notification` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `notification` (planned tables: notifications, read_marks). Migrations: `db/migrations/*_notification_*.sql`.
- Routes: `/api/notifications/*`
- Jobs: none
- Events: listens to `MatchApproved`, `MessageSent`, `MovieNightCreated`, `ReleaseUpcoming`, …

## Public API (planned)

- `NotificationService::notify(user, kind)`, `list(actor)`, `mark_read`
- event handlers registered in `services/api`

## Rules for this area

- Store the notification, then publish it to `realtime::Topic::User(id)`.
- Check `identity` before sending: no notifications from a blocked or suspended user.
- Handlers must be idempotent: the same event can arrive twice.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: create users with `identity::testing::register_and_verify` (dev-dependency
  `identity = { workspace = true, features = ["test-util"] }`) or the seeded demo users.
- Before delivering: skip when `policy.is_blocked(sender, recipient)` or
  `policy.is_suspended(sender)`. Live delivery goes through `realtime` (see its `CLAUDE.md`).
