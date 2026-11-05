# `kernel` crate

Shared kernel: the few types every crate uses. Layer 0, depends on no other crate of this repo.

- **Owner:** whole team. Changes need two reviews (see `.github/CODEOWNERS`): every crate and
  both clients depend on it.

## Contents

- `ids.rs`: typed ids. `UserId`, `RoomId`, `MessageId`, `MovieNightId`, `FilmEventId` are UUIDs
  (generate v7: `Uuid::now_v7()`); `FilmId`, `PersonId` are TMDB ids (`i64`). All are
  `sqlx::Type` + serde transparent.
- `error.rs`: `AppError`, the only error type handlers return. JSON shape
  `{"error": {"code", "message"}}` is part of the API contract: do not rename codes.
  `sqlx::Error::RowNotFound` maps to `NotFound`; internal errors are logged, not returned.
- `actor.rs`: `Role` (`User < Moderator < Admin`) and `Actor { id, role }` with `require(role)`.
  The extractor that builds an `Actor` from a token lives in `identity`.
- `events.rs`: `DomainEvent` and `EventBus` (tokio broadcast). Publish after commit; handlers
  idempotent; never use events for security rules.

## Rules

- Add something here only when at least two areas need it. No domain logic, no SQL, no routes.
- A new `DomainEvent` variant is fine in a feature PR; mention it in the PR description.
