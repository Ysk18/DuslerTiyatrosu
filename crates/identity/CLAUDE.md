# `identity` crate

Accounts, sessions, roles, privacy, blocking, reports, verified accounts and admin.

- **Plan:** T-01 Authentication, T-02 Authorization & Security, T-03 Verified Accounts, T-04 Admin Panel (API)
- **Owner:** @eemreyazc; `src/verification/` (T-03) is owned by @Ysk18
- **Layer:** 1 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** every area crate except `catalog`

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `identity` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

- Schema `identity` (planned tables: users, sessions, refresh_tokens, roles, privacy_settings, blocks, reports, verification_requests, suspensions). Migrations: `db/migrations/*_identity_*.sql`.
- Routes: `/api/auth/*`, `/api/users/*`, `/api/admin/*`, `/api/verification/*`
- Jobs: expired refresh token cleanup (hourly)
- Events: publishes `UserBlocked`, `UserSuspended`; listens to nothing

## Public API (planned)

- `AuthService`: register, login, Google sign-in, refresh, logout, password reset
- `AccessPolicy`: `ensure_can_view(viewer, owner)`, `is_blocked(a, b)`, `is_suspended(user)`
- `Actor` axum extractor (verifies the access token) and `require(Role::…)` on `kernel::Actor`
- `RelationshipLookup` trait (already defined): implemented by `recommender`, injected in `services/api`

## Rules for this area

- `AccessPolicy` is the single implementation of block, privacy and suspension rules. Other crates call it; they never re-implement or cache it.
- Hidden resources return `AppError::NotFound` so a blocked user cannot tell they are blocked.
- Passwords: argon2id. Access tokens short-lived; refresh tokens stored hashed, rotated on every use, reuse of an old token revokes the whole session family.
- Rate-limit login, registration and password reset. Never log passwords, tokens or reset links.
- Test the policy as a table: block × privacy level × match × role (risk R-03).
- Admin and moderator routes live in their own router with the role check at the top.
