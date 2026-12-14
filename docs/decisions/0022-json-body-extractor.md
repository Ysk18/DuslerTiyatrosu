# 0022. Request bodies use `kernel::JsonBody`

- **Status:** Accepted
- **Date:** 2026-11-19
- **Deciders:** @eemreyazc (identity owner; kernel change under ADR 0016)
- **Related:** [0010](0010-kernel-conventions.md) (error contract), [0016](0016-closed-kernel.md)

## Context

ADR 0010 promises clients one error shape: `{"error": {"code", "message"}}`. The auth routes were
the first handlers with JSON request bodies. With `axum::Json`, a missing field, invalid JSON or
a missing `Content-Type` is rejected by axum before the handler runs, with a plain-text body and
status 400, 415 or 422. Clients then get a second error format, and axum's message can quote the
offending value, which may be a password. The review of auth-core found this; every crate will
copy whatever the first handlers do.

## Decision

- `kernel::JsonBody<T>` is the extractor for JSON request bodies. It wraps `axum::Json` and turns
  every rejection into `AppError::Validation` (`422 validation`) with a fixed message that never
  quotes the body.
- Handlers write `JsonBody(body): JsonBody<Request>`; responses keep using `axum::Json`.
- It lives in the kernel because every area crate needs it and an area crate cannot depend on
  another of its layer (ADR 0003). This is the kernel change ADR 0016 asks an ADR for.

## Consequences

- Clients handle one error format for every route, including malformed bodies.
- No request value reaches an error message or a log through a rejection.
- A body sent without `Content-Type: application/json` is `422`, not `415`.
- Crates moving off `axum::Json` for bodies change one line per handler.

## Alternatives considered

- **A wrapper in identity only:** every other crate would write its own or copy it.
- **A middleware that rewrites plain-text 4xx answers:** it would also catch other routers'
  responses and has to parse bodies it did not produce.
- **Leave axum's rejections:** two error formats, and possible secrets in messages.
