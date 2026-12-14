# 0010. Ids, errors and roles in the shared kernel

- **Status:** Accepted, amended by [0016](0016-closed-kernel.md) (two new error codes, kernel change rule)
- **Date:** 2026-11-06
- **Deciders:** team

## Decision

- **Ids** are typed newtypes in `kernel::ids`. Our own entities use UUIDs generated in Rust
  (`Uuid::now_v7()`, time-ordered). Films and people keep their TMDB ids (`i64`), so imports are
  idempotent and links to TMDB are trivial.
- **Errors:** every handler returns `kernel::AppError`; clients always receive
  `{"error": {"code": "not_found" | "unauthorized" | "forbidden" | "validation" | "conflict" |
"rate_limited" | "internal", "message": "..."}}`. Internal details are logged, not returned.
  Resources the caller may not know about (blocked users, private profiles) answer `not_found`.
- **Roles:** `User < Moderator < Admin`; `Actor::require(role)` accepts the role or any higher
  one.

## Consequences

- Clients handle errors in one place; error codes are part of the API contract.
- Mixing up two kinds of ids is a compile error.
