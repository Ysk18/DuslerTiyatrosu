# `identity` crate

Accounts, sessions, roles, privacy, blocking, verified accounts and admin. (Reports live in
`moderation`, #40.)

**Pitfalls found in auth-core:** compare `citext` columns with `$1::citext` (a `text` bind
makes the comparison case-sensitive); integration tests that assert on another crate's logs
need `tracing-test`'s `no-env-filter` feature; `FixedClock` does not follow the database's
`now()`, so advance it past SQL fixtures.

- **Plan:** T-01 Authentication, T-02 Authorization & Security, T-03 Verified Accounts, T-04 Admin Panel (API)
- **Owner:** @eemreyazc; `src/verification/` (T-03) is owned by @Ysk18
- **Layer:** 1 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** every area crate except `catalog`
- **Design:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (read it before changing auth);
  ADRs 0013 (auth and sessions), 0014 (e-mail), 0015 (rate limiting), 0016 (closed kernel),
  0020 (account deletion), 0021 (first Admin, web hand-off code, privacy additions, shared limiter)
- **Plan:** `docs/superpowers/plans/2026-11-07-identity-auth.md` (sessions auth-core, auth-recovery, auth-google, auth-passkey)

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `identity` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles. Helpers owned by this
crate: `mail.rs` (`Mailer`), `rate_limit.rs` (`RateLimiter`, `ClientIp`), `tokens.rs` (JWT and
random tokens), `policy.rs` (`AccessPolicy`), `testing.rs` (feature `test-util`).

## Owns

- Schema `identity`: `users`, `sessions`, `refresh_tokens`, `email_tokens`, `suspensions`
  (auth-core); `oauth_identities` (auth-google); `passkeys`, `webauthn_challenges`
  (auth-passkey); `privacy_settings` (six sections + `use_ratings_for_twins`), `blocks`
  (authz-policy); `role_changes` (admin-api); `verification_requests` (T-03). Reports are
  `moderation.reports` (#40). Migrations: `db/migrations/*_identity_*.sql`. Seed:
  `db/seed/010_identity_users.sql` (fixed demo ids).
- Routes: `/api/auth/*` (incl. `DELETE /api/auth/account`, `/api/auth/web-handoff`),
  `/api/users/*`, `/api/admin/*`, `/api/verification/*` (list in the spec, section 9)
- Binary: `services/api` `grant_admin` (first Admin, FR-04.9) calls `identity::Operator`
- Jobs (hourly): delete expired refresh/e-mail tokens and challenges, delete accounts unverified
  for 7 days, sweep WebSocket tickets, hand-off codes and idle rate-limit keys
- Events: publishes `UserBlocked`, `UserSuspended`, `SessionsRevoked` (also on account
  deletion); listens to nothing
- Environment: `JWT_SECRET`, `PUBLIC_BASE_URL`, `SMTP_URL`, `MAIL_FROM` (bare address; sender
  name "Solaris Team"), `GOOGLE_CLIENT_IDS`, `TRUSTED_PROXIES` (spec, section 14)

## Public API

Available since auth-core; signatures are fixed by the spec (sections 10–11).

- `kernel::Actor` / `Option<Actor>` extractors, resolved lazily through `IdentityService` as
  `kernel::ActorResolver`. Other crates take `actor: Actor` and never parse tokens. Mark such
  handlers `security(("bearer" = []))`; `services/api/tests/protected_routes.rs` checks them.
- `IdentityService::policy() -> AccessPolicy`: `ensure_can_view(viewer, owner, Scope)`,
  `visible_owners(viewer, owners, Scope)`, `is_blocked(a, b)`, `ensure_not_blocked(a, b)`,
  `blocked_with(user)`, `is_suspended(user)`, `twin_opt_outs()` (FR-02.12). `Scope` has six
  sections (`Watchlist` included). Suspension is real; blocks, privacy levels and the opt-out
  are permissive until authz-policy makes them real.
- `IdentityService::redeem_ws_ticket(&str) -> Result<Actor, AppError>` for the `/ws` handshake
  and `ensure_session_active(&Actor)`, which `/ws` calls right after `Hub::connect` (spec §8.4).
  `sweep_ws_tickets()` is called by the hourly job.
- `KeyedLimit`, `Quota`, `ClientIp`, `TrustedProxies`: the rate limiter for every crate (usage
  below). Identity's own rules: `RateLimiter` / `Rule`. JSON request bodies: `kernel::JsonBody` (ADR 0022).
- `mail::{Mailer, Mail, SmtpMailer, MemoryMailer}`; `jobs::cleanup`; `Operator` (first Admin,
  `services/api` binary `grant_admin`; never reachable from a route).
- `identity::testing` (feature `test-util`): `test_service`, `service_with_mailer`,
  `test_config`, `register_and_verify`, `log_in` (an `Actor` with a real session), `link_token`,
  `subscribe` (domain events), `FixedClock`, `suspend(db, user)`, `set_role(db, user, role)`. Add
  `identity = { workspace = true, features = ["test-util"] }` under `[dev-dependencies]`.
- `RelationshipLookup` trait (already defined): implemented by `recommender`, late-bound into
  identity in `services/api/src/state.rs` (authz-policy).
- `VerificationService` (T-03, `src/verification/`, design
  `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md`): `apply`, `my_status`,
  and for admins `pending`, `application`, `approve`, `reject`, `revoke`; `is_verified(&[UserId])`
  for the blue tick and public rooms (no actor: the tick is public). Built in `state.rs` as
  `AppState::verification`; routes follow auth-core.

## Rate limits in other crates

Every crate that depends on identity uses its limiter instead of writing one (spec §11.5,
ADR 0021). Example for #66's `apply`:

```rust
use identity::{ClientIp, KeyedLimit, Quota};

// In the service, built once (cheap to clone):
apply_limit: KeyedLimit::new("verification_apply_per_user", Quota::per_day(3)),

// At the start of the use case, before any other work:
self.apply_limit.check(&actor.id.to_string())?;   // AppError::RateLimited → 429 + Retry-After
```

- Key by `actor.id` for logged-in routes; by `ClientIp` (an extractor that works with any router
  state) for anonymous ones. Never read `X-Forwarded-For` or `X-Real-IP` yourself.
- `peek(key)` checks without counting, for rules where only failures count.
- Call `retain_recent()` on each of your limits from your crate's hourly job.
- Put the numbers in your spec; the requirement is FR-02.9 / NFR-10. A refusal is logged with the
  limit's name only, never the key.

## Rules for this area

- `AccessPolicy` is the single implementation of block, privacy and suspension rules. Other crates call it; they never re-implement or cache it.
- Hidden resources return `AppError::NotFound` so a blocked user cannot tell they are blocked.
- No endpoint may reveal whether an e-mail has an account: register, resend and forgot answer
  `202` either way; login burns a dummy argon2 hash for unknown e-mails.
- Passwords: 10–128 chars, `zxcvbn` score ≥ 3, argon2id (crate defaults) inside `spawn_blocking`.
- Access token: JWT HS256, 15 min, no role inside; every resolution checks session, suspension
  and role in one query. Refresh token: random, SHA-256 stored, rotated on every use, any reuse
  revokes the session; 30 days sliding, 90 days absolute.
- E-mail verification is mandatory before login; there is no bypass flag in any environment.
- Account deletion deletes the `users` row (ADR 0020). Every FK to `users` is `ON DELETE CASCADE`
  and indexed, except columns recording what a user did to someone else (`*_by`): those are
  `SET NULL` with a `*_by_name` snapshot. An Admin cannot delete their account.
- No route grants Admin except an Admin's role change; the first Admin comes from `grant_admin`.
- Every session revocation publishes `SessionsRevoked { user, sessions }` after commit.
- Rate-limit every auth route through `RateLimiter` (limits in the spec, section 12); the client
  IP comes only from `ClientIp` (never read `X-Forwarded-For`).
- Never log passwords, tokens, refresh cookies, reset/verification links or auth request bodies.
- Every security measure has a test and a row in `docs/security.md` (new rows: `SEC-ID-nn`);
  update it in the same PR.
- Test the policy as a table: block × privacy level × match × role (risk R-03).
- Admin and moderator routes live in their own router with the role check at the top.
