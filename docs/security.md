# Security register

Every security measure of Solaris, grouped by the
[OWASP Top 10 (2021)](https://owasp.org/Top10/), with the threat it answers, where it is
enforced and the test that proves it. This is the input for the plan's "OWASP checklist review"
(Security NFR, risk R-03) and for the final presentation.

## How to keep it

- A PR that adds, changes or removes a security measure updates its row **in the same PR**. Any
  area may add rows; the identity owner (@eemreyazc) reviews the register.
- **Status:** `planned (<session>)` → `done` once the code and the named test are on `develop`.
  A row is `done` only when its test exists and passes in CI.
- **Where** names the crate/module or config file; **Test** names the test file (and function
  when useful). Design details live in the linked spec or ADR, not here.
- Ids (`SEC-nn`) are stable; never reuse a removed id.

Sources: identity auth design (`docs/superpowers/specs/2026-11-07-identity-auth-design.md`,
"spec §n" below), ADRs 0013–0016.

## A01 Broken access control

| Id     | Threat                                                                               | Measure                                                                                                                                                                                   | Where                                  | Test                                                                     | Status                           |
| ------ | ------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------- | ------------------------------------------------------------------------ | -------------------------------- |
| SEC-01 | A route that should need login is reachable anonymously                              | Handlers take `kernel::Actor`; protected routes declare `security(("bearer" = []))`; every one is called without a token and must answer `401`                                            | `kernel::actor`, every `http.rs`       | `services/api/tests/protected_routes.rs`                                 | planned (auth-core)              |
| SEC-02 | Revoked session, suspended user or demoted role keeps access until the token expires | Every token resolution checks session, suspension and current role in one query; role is not in the JWT                                                                                   | `identity` resolver (spec §7.1)        | `crates/identity/tests/resolver.rs`                                      | planned (auth-core)              |
| SEC-03 | Blocked/private content leaks, or the caller learns it is blocked                    | Single `AccessPolicy`; hidden resources answer `404 not_found`, never `403`                                                                                                               | `identity::AccessPolicy` (spec §11.2)  | `crates/identity/tests/policy.rs` (block × privacy × match × role table) | planned (authz-policy)           |
| SEC-04 | A role check is forgotten in admin/moderation routes                                 | Admin and moderator routes in their own router with `actor.require(Role::…)` at the top                                                                                                   | `identity::http` admin router          | admin route tests (role matrix)                                          | planned (admin-api)              |
| SEC-05 | Suspended user keeps a live WebSocket                                                | Hub closes the user's sockets on `UserSuspended`, and the sockets of revoked sessions on `SessionsRevoked`                                                                                | `realtime::Hub`, `services/api` wiring | realtime hub tests                                                       | planned (WBS-16.6)               |
| SEC-06 | A report is used to learn whether hidden content exists                              | The report reads its target through the owner area's `ContentSource` as the reporter; a target the reporter cannot see answers `404 not_found`                                            | `moderation::service::report`          | `crates/moderation/tests/contract.rs`                                    | partial (route pending)          |
| SEC-07 | The reported user learns who reported them                                           | Reporters are shown only on staff routes (moderator queue); the reporter sees only "reviewed"                                                                                             | `moderation` queue routes              | moderation backend API tests                                             | planned (moderation backend)     |
| SEC-08 | A user gets or keeps the blue tick without an admin's decision                       | Approve, reject, revoke and the pending list call `actor.require(Role::Admin)`; an admin cannot decide on their own application; a decision applies only while the application is pending | `identity::verification::service`      | `crates/identity/tests/verification.rs`                                  | partial (routes after auth-core) |

## A02 Cryptographic failures

| Id     | Threat                                | Measure                                                                                        | Where                           | Test                                               | Status              |
| ------ | ------------------------------------- | ---------------------------------------------------------------------------------------------- | ------------------------------- | -------------------------------------------------- | ------------------- |
| SEC-10 | Stolen database reveals passwords     | argon2id (`argon2` crate defaults, OWASP parameters), PHC strings, re-hash on parameter change | `identity::domain` / service    | `domain.rs` unit tests; `tests/login.rs`           | planned (auth-core) |
| SEC-11 | Stolen database reveals usable tokens | Refresh, e-mail and WebSocket tokens are 32 random bytes; only SHA-256 hashes are stored       | `identity::tokens`              | `tests/refresh.rs`, `tests/verify_email.rs`        | planned (auth-core) |
| SEC-12 | Forged or algorithm-confused JWTs     | HS256 pinned, `iss`/`aud`/`exp` required, `JWT_SECRET` ≥ 32 bytes or the API does not start    | `identity::tokens`, `config.rs` | `tokens` unit tests (`none`, wrong alg, wrong aud) | planned (auth-core) |
| SEC-13 | Tokens readable on the network        | HTTPS in production (Caddy); refresh cookie is `Secure`                                        | `infra/caddy`, cookie builder   | `services/api/tests/auth_http.rs` (cookie flags)   | planned (auth-core) |

## A03 Injection

| Id     | Threat                                                                          | Measure                                                                                                                                                                                                                                                 | Where                            | Test                                                    | Status   |
| ------ | ------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------- | ------------------------------------------------------- | -------- |
| SEC-20 | SQL injection                                                                   | Only parameterised `sqlx` queries; no string-built SQL                                                                                                                                                                                                  | every `store.rs`                 | review rule; clippy                                     | in force |
| SEC-21 | Stored XSS in user text                                                         | React escapes by default; no `dangerouslySetInnerHTML` on user content                                                                                                                                                                                  | `apps/web`                       | review rule                                             | in force |
| SEC-22 | Harmful links in user text (`javascript:`, `http://` phishing, known bad sites) | Only `https://` links, found anywhere in a token (`Trailer:https://…`, Markdown); blocked domains and their subdomains refused, also behind user info, a port, a backslash, `%xx` escapes or other dots (`。`); report comments pass the same link rule | `moderation::domain::Filter`     | `crates/moderation/src/domain.rs` unit tests            | done     |
| SEC-23 | Harmful or misleading link in a verification application                        | Only `http`/`https` links with a host name, at most 500 characters, no spaces, control characters or user part (`https://real.org@evil.example`); the server never fetches the link                                                                     | `identity::verification::domain` | `crates/identity/src/verification/domain.rs` unit tests | done     |

## A04 Insecure design

| Id     | Threat                                                  | Measure                                                                                                                           | Where                                                      | Test                                                             | Status                               |
| ------ | ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- | ---------------------------------------------------------------- | ------------------------------------ |
| SEC-30 | Account enumeration                                     | `register`, `verify-email/resend`, `password/forgot` answer `202` either way; login burns a dummy argon2 hash for unknown e-mails | `identity::service`                                        | `tests/register.rs`, `tests/login.rs`, `tests/password_reset.rs` | planned (auth-core / auth-recovery)  |
| SEC-31 | Pre-registration hijack via Google auto-linking         | Mandatory e-mail verification; Google auto-links only to verified accounts; a pending account with the same e-mail is replaced    | `identity::service`                                        | `tests/google.rs`                                                | planned (auth-google)                |
| SEC-32 | Squatting e-mails or usernames with unverified accounts | Unverified accounts are deleted after 7 days; re-registering replaces the pending account                                         | `identity::jobs`                                           | `tests/cleanup.rs`, `tests/register.rs`                          | planned (auth-core)                  |
| SEC-33 | A "skip verification" switch left on in production      | No bypass flag exists in any environment                                                                                          | design rule (ADR 0013/0014)                                | review rule                                                      | in force                             |
| SEC-34 | Admins flooded with verification applications           | One pending application per user, enforced by a unique index; the routes get the shared rate limit (ADR 0015)                     | `identity.verification_requests`, `identity::verification` | `crates/identity/tests/verification.rs`                          | partial (rate limit after auth-core) |

## A05 Security misconfiguration

| Id     | Threat                                       | Measure                                                                                                     | Where                               | Test                                 | Status              |
| ------ | -------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ----------------------------------- | ------------------------------------ | ------------------- |
| SEC-40 | Running with a default or missing secret     | No default values for secrets; the API refuses to start without them                                        | `services/api/src/config.rs`        | `config` unit tests                  | planned (auth-core) |
| SEC-41 | Spoofed client IP defeats rate limits        | `X-Real-IP` trusted only from `TRUSTED_PROXIES`; `X-Forwarded-For` never read; Caddy overwrites `X-Real-IP` | `identity::ClientIp`, Caddyfile     | `tests/client_ip.rs`                 | planned (auth-core) |
| SEC-42 | Database exposed through Supabase's Data API | No tables in `public`; Data API turned off                                                                  | `db/`, Supabase settings (ADR 0004) | `scripts/check-schema-boundaries.sh` | in force            |

## A06 Vulnerable and outdated components

| Id     | Threat                        | Measure                                       | Where      | Test   | Status                    |
| ------ | ----------------------------- | --------------------------------------------- | ---------- | ------ | ------------------------- |
| SEC-50 | Known-vulnerable dependencies | Dependency scanning in CI (plan Security NFR) | `.github/` | CI job | planned (CI, @akifdundar) |

## A07 Identification and authentication failures

| Id     | Threat                                      | Measure                                                                                                                  | Where                        | Test                                               | Status                              |
| ------ | ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ | ---------------------------- | -------------------------------------------------- | ----------------------------------- |
| SEC-60 | Weak or common passwords                    | 10–128 characters, `zxcvbn` score ≥ 3 with e-mail and username as inputs                                                 | `identity::domain`           | `domain.rs` unit tests                             | planned (auth-core)                 |
| SEC-61 | Credential stuffing / brute force           | Rate limits: login 10/min per IP and 5 failures per 15 min per e-mail; throttle, never lock                              | `identity::RateLimiter`      | `tests/rate_limits.rs`                             | planned (auth-core)                 |
| SEC-62 | Stolen refresh token reused                 | Rotation on every use; reuse of a used token revokes the whole session                                                   | `identity::service::refresh` | `tests/refresh.rs::reuse_revokes_session`          | planned (auth-core)                 |
| SEC-63 | Long-lived access after token theft         | Access token 15 min; refresh 30 days sliding, session 90 days absolute                                                   | `identity::tokens`           | `tests/refresh.rs`                                 | planned (auth-core)                 |
| SEC-64 | Sessions survive a password change/reset    | Reset revokes all sessions, change all but the current one; logout and "log out of all devices"                          | `identity::service`          | `tests/sessions.rs`, `tests/password_reset.rs`     | planned (auth-core / auth-recovery) |
| SEC-65 | Unverified e-mail used to log in            | Login refused (`403 email_not_verified`) until the link is clicked                                                       | `identity::service::login`   | `tests/login.rs`                                   | planned (auth-core)                 |
| SEC-66 | Reset/verification link guessed or replayed | 32-byte single-use hashed tokens; reset 30 min, verify 24 h; new token invalidates older ones                            | `identity::service`          | `tests/verify_email.rs`, `tests/password_reset.rs` | planned (auth-core / auth-recovery) |
| SEC-67 | Forged Google identity                      | ID token verified against Google JWKS: signature, `iss`, `aud` ∈ our client ids, `exp`, `email_verified`; keyed by `sub` | `identity::google`           | `tests/google.rs` (wrong aud, unverified e-mail)   | planned (auth-google)               |
| SEC-68 | Phished or reused passwords                 | Optional passkeys (WebAuthn, origin-bound)                                                                               | `identity::passkeys`         | `tests/passkeys.rs`                                | planned (auth-passkey)              |
| SEC-69 | Mass registration / mail flooding           | Register 5/hour per IP; forgot and resend 3/hour per e-mail and 10/hour per IP (silent)                                  | `identity::RateLimiter`      | `tests/rate_limits.rs`                             | planned (auth-core / auth-recovery) |

## A08 Software and data integrity failures

| Id     | Threat                                  | Measure                                                                                        | Where      | Test              | Status                |
| ------ | --------------------------------------- | ---------------------------------------------------------------------------------------------- | ---------- | ----------------- | --------------------- |
| SEC-70 | Client-supplied identity claims trusted | The backend never trusts identity data from the client; Google tokens are verified server-side | `identity` | `tests/google.rs` | planned (auth-google) |

## A09 Security logging and monitoring failures

| Id     | Threat                 | Measure                                                                                                                                                      | Where                                         | Test                                                                  | Status              |
| ------ | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------- | --------------------------------------------------------------------- | ------------------- |
| SEC-80 | Secrets end up in logs | Never log passwords, tokens, cookies, links or auth request bodies; internal errors logged, not returned                                                     | `identity`, `kernel::error`                   | `services/api/tests/no_secrets_in_logs.rs`                            | planned (auth-core) |
| SEC-81 | Attacks go unnoticed   | Log refresh-token reuse and rate-limit refusals (without secrets)                                                                                            | `identity::service`                           | `tests/refresh.rs` (log assertion)                                    | planned (auth-core) |
| SEC-82 | TMDB API key leaks     | The key is read from `TMDB_API_KEY` (no default), sent only to TMDB, and stripped from HTTP errors before they are logged or stored in `catalog.import_runs` | `catalog::tmdb`, `services/api/src/config.rs` | `crates/catalog/tests/initial_import.rs` (failed run without the key) | in force            |

## A10 Server-side request forgery

| Id     | Threat                                    | Measure                                                          | Where        | Test             | Status         |
| ------ | ----------------------------------------- | ---------------------------------------------------------------- | ------------ | ---------------- | -------------- |
| SEC-90 | Link checker used to reach internal hosts | Shared-link checks must refuse private/loopback addresses (T-15) | `moderation` | moderation tests | planned (T-15) |

## Beyond the Top 10

| Id      | Threat                         | Measure                                                                                                                                                                                                           | Where                                | Test                                               | Status              |
| ------- | ------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------ | -------------------------------------------------- | ------------------- |
| SEC-100 | CSRF                           | Bearer tokens everywhere except `refresh`/`logout`; refresh cookie `SameSite=Strict`, `Path=/api/auth`, plus an `Origin` check                                                                                    | `identity::http`                     | `services/api/tests/auth_http.rs` (foreign Origin) | planned (auth-core) |
| SEC-101 | Token theft through XSS        | Refresh token in an `HttpOnly` cookie; access token only in memory                                                                                                                                                | `identity::http`, `apps/web`         | `auth_http.rs` (cookie flags, no token in body)    | planned (auth-core) |
| SEC-102 | Tokens leaked through URLs     | Mail links carry tokens in the URL fragment; `/ws` uses a single-use 30-second ticket                                                                                                                             | `identity::service`, `/ws`           | `tests/ws_ticket.rs`                               | planned (auth-core) |
| SEC-103 | Unauthenticated WebSocket load | Ticket redeemed before the upgrade; no unauthenticated sockets                                                                                                                                                    | `services/api` `/ws`                 | `/ws` HTTP test                                    | planned (WBS-16.6)  |
| SEC-104 | Secrets shared with AI tools   | `.env` files are not committed; production secrets only in GitHub secrets and the server. Blocking `.env` reads for Claude in a shared `.claude/settings.json` is still to be added (the file does not exist yet) | ignore file, `.claude/settings.json` | review rule                                        | partly in force     |
