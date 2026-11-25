# `kernel` crate

Shared kernel: the few types every crate uses. Layer 0, depends on no other crate of this repo.

- **Owner:** whole team. Changes need two reviews (see `.github/CODEOWNERS`): every crate and
  both clients depend on it.

## Contents

- `ids.rs`: typed ids. `UserId`, `RoomId`, `MessageId`, `MovieNightId`, `FilmEventId`, `SessionId` are UUIDs
  (generate v7: `Uuid::now_v7()`); `FilmId`, `PersonId` are TMDB ids (`i64`). All are
  `sqlx::Type` + serde transparent.
- `error.rs`: `AppError`, the only error type handlers return. JSON shape
  `{"error": {"code", "message"}}` is part of the API contract: do not rename codes.
  `sqlx::Error::RowNotFound` maps to `NotFound`; internal errors are logged, not returned.
  Auth variants: `EmailNotVerified` (403 `email_not_verified`), `AccountSuspended`
  (403 `account_suspended`), `RateLimited { retry_after_secs }` (429 + `Retry-After` in whole
  seconds).
- `actor.rs`: `Role` (`User < Moderator < Admin`) and `Actor { id, role, session }` with
  `require(role)`. The `ActorResolver` trait (implemented by `identity`) and the
  `ActorResolverHandle` request extension (ADR 0013/0016); `FromRequestParts` for `Actor` and
  `OptionalFromRequestParts` for `Option<Actor>`, resolving lazily (only when a handler asks,
  once per request). Behaviour table: identity auth spec, section 10.2. In tests of other
  crates, get an `Actor` from `identity::testing::log_in` rather than building one.
- `extract.rs`: `JsonBody<T>`, the extractor for JSON request bodies (ADR 0022): rejections
  answer `422 validation` in the error contract and never quote the body. Use it instead of
  `axum::Json` for request bodies.
- `events.rs`: `DomainEvent` and `EventBus` (tokio broadcast). Publish after commit; handlers
  idempotent; never use events for security rules.

## Rules

- **The kernel is closed (ADR 0016).** After the auth-core kernel part, only two changes are
  free: a new `DomainEvent` variant and a new id type (mention them in the PR description).
  Anything else needs an ADR explaining why it cannot live in an area crate, then two reviews.
- No domain logic, no SQL, no routes. Helpers stay in the area that owns them
  (`identity::RateLimiter`, `identity::Mailer`) until an ADR moves them.
