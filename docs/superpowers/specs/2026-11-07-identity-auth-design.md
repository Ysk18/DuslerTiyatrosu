# Identity: authentication design (T-01) and the contracts other areas use

- **Date:** 2026-11-07
- **Owner:** @eemreyazc (`identity`, T-01 / T-02 / T-04)
- **Status:** Agreed in the `auth-design` session; implementation plan:
  [`../plans/2026-11-07-identity-auth.md`](../plans/2026-11-07-identity-auth.md)
- **Decisions recorded as ADRs:** [0013](../../decisions/0013-authentication-and-sessions.md)
  (authentication and sessions), [0014](../../decisions/0014-email-delivery.md) (email),
  [0015](../../decisions/0015-rate-limiting-and-client-ip.md) (rate limiting),
  [0016](../../decisions/0016-closed-kernel.md) (kernel changes need an ADR)
- **Security register:** every measure below is listed in [`docs/security.md`](../../security.md)

This document is the single description of how Solaris authenticates users and what the
`identity` crate offers the other areas. It is written so that a Claude session (or a person)
can build any part of it without the conversation that produced it. Where a value was chosen by
the designer rather than discussed, it is marked _(designer's call)_; those can be changed in
review without reopening the design.

## 1. Intent

Solaris is a social film platform built by six students in about nine weeks. Every area (chat,
profiles, Movie Nights, …) needs to know **who is calling** and **what they may see**. T-01 is
graded work: the Project Plan asks us to build registration, login, Google sign-in, password
reset and access/refresh tokens ourselves (ADR 0004 keeps Supabase to PostgreSQL and Storage).
The final presentation includes the security measures, so each one must be deliberate,
explainable and covered by a test.

Two outcomes matter:

1. **A small, hard-to-misuse surface for the other areas:** `actor: Actor` in a handler,
   `policy.ensure_can_view(...)` before returning someone else's data, one function for the
   WebSocket handshake. Teammates start their features against these signatures now; the
   behaviour behind them tightens later (T-02) without changing their code.
2. **An auth system we can defend in the presentation:** each measure maps to a threat (OWASP
   Top 10) and a test.

## 2. Goals, non-goals, anti-goals

**Goals**

- Register with e-mail + password, or directly with Google. Log in with e-mail + password,
  Google, or a passkey (passkeys are added later from settings).
- Mandatory e-mail verification before the first login (password accounts).
- Short-lived access tokens, rotating refresh tokens with reuse detection, logout and "log out
  of all devices".
- Password reset by e-mail link; password change; username change.
- Rate limiting on every auth route, using the real client IP behind Caddy.
- Public contracts: `Actor` extractor, `AccessPolicy`, WebSocket ticket, `Mailer`.

**Non-goals (not in this design; may come later)**

- Changing the e-mail address, deleting the account, two-factor authentication (passkeys cover
  strong login), "list my devices" screen, login with username.
- Passkey registration without a password/Google account (passkeys are only an extra method).
- Passkeys and deep links in the Flutter app before the project has a domain (section 13).
- Reports storage and admin statistics aggregation (open, section 16).

**Anti-goals (would make this a failure even if it works)**

- A blocked or private resource answering `403` instead of `404` (leaks the block).
- Any endpoint revealing whether an e-mail address has an account.
- A suspended user keeping access until a token expires.
- Tokens, passwords or reset/verification links in logs.
- A second place where authorization rules are implemented or cached.
- A bypass switch (e.g. "skip e-mail verification") that could be left on in production.

## 3. Constraints

- Rust/axum modular monolith (ADR 0003): `identity` is layer 1 and may depend only on `kernel`.
  It cannot call `recommender`, `moderation`, `chat` or `realtime`; upward questions go through
  traits wired in `services/api/src/state.rs`.
- One PostgreSQL database, schema `identity` owned by this crate only.
- Web and API share one origin through Caddy (`http://localhost:8080` locally); Flutter talks to
  the same API.
- One API instance (in-memory state such as rate-limit counters and WebSocket tickets is
  acceptable; see ADR 0015 for what changes if that stops being true).
- No secrets in the repository or in AI prompts; secrets never get default values in code.
- No domain name yet (bought at deployment, WBS-16.2). E-mail deliverability, production
  passkeys and mobile deep links wait for it.
- All code is written by Claude sessions: rules must be enforceable (compiler, tests, CI) and
  written down, not rely on habits.

## 4. Decisions at a glance

| #   | Topic                 | Decision                                                                                                                                                                                          |
| --- | --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| D1  | Identity              | E-mail (citext, unique) is the login name. `username` (citext, unique, **changeable**) is the public handle. Other areas reference users only by `UserId`.                                        |
| D2  | Sign-in methods       | Sign up: e-mail + password, or Google. Log in: password, Google, passkey. Passkeys are an optional extra added from settings; no passkey-only sign-up.                                            |
| D3  | Passwords             | 10–128 characters, no composition rules, `zxcvbn` score ≥ 3 (with e-mail and username as user inputs). argon2id with the `argon2` crate defaults (m = 19 MiB, t = 2, p = 1).                      |
| D4  | E-mail verification   | Mandatory: a password account cannot log in until the link is clicked. Google sign-ups are verified by Google. Unverified accounts are deleted after 7 days.                                      |
| D5  | Access token          | JWT, HS256, 15 minutes, claims `sub`, `sid`, `iat`, `exp`, `iss`, `aud`; no role in the token. Every resolution does one indexed query (session alive, suspension, role).                         |
| D6  | Refresh token         | Opaque 32 random bytes, SHA-256 stored, rotated on every use, **strict** reuse detection (any reuse revokes the session family), 30 days sliding, session 90 days absolute.                       |
| D7  | Token transport       | Web: refresh token in an `HttpOnly; Secure; SameSite=Strict; Path=/api/auth` cookie, access token in memory, `Authorization: Bearer`. Mobile (`X-Client: mobile`): both in JSON.                  |
| D8  | Google                | Client gets an ID token, backend verifies it (JWKS, `iss`, `aud`, `exp`, `email_verified`), identity keyed by Google `sub`; **auto-link** to an existing verified account.                        |
| D9  | Reset / verify e-mail | Links with the token in the URL fragment; reset 30 min, verify 24 h; single use, hashed; `forgot` always `202`; reset revokes all sessions.                                                       |
| D10 | E-mail delivery       | `lettre` over SMTP behind a `Mailer` trait. Dev: Mailpit; CI: in-memory; staging before the domain: a project Gmail account; with the domain: Resend. No verification bypass.                     |
| D11 | Rate limiting         | `governor`-based keyed limiter in `identity`, called at the start of use cases (per IP and per e-mail/user). Client IP from `X-Real-IP` only when the peer is a trusted proxy.                    |
| D12 | Errors                | `kernel::AppError` gains `EmailNotVerified`, `AccountSuspended` and `RateLimited { retry_after_secs }` (adds `Retry-After`).                                                                      |
| D13 | Actor                 | Lazy resolution: `services/api` attaches an `ActorResolver`; the kernel extractors `Actor` / `Option<Actor>` resolve only when a handler asks. Protected routes are marked in OpenAPI and tested. |
| D14 | WebSocket             | Single-use 30-second ticket from `POST /api/auth/ws-ticket`, connect with `/ws?ticket=…`, redeemed before the upgrade.                                                                            |
| D15 | Privacy               | Per-section privacy: `Scope::{Profile, Diary, Reviews, Lists, Stats}`, each `public` / `matches_only` / `private`; the effective level is the stricter of the section and `Profile`.              |
| D16 | Kernel                | All kernel changes of this design land in one part; afterwards the kernel changes only through an ADR (new `DomainEvent` variants and id types stay free).                                        |

## 5. Data model (schema `identity`)

Migrations are named `<UTC timestamp>_identity_<description>.sql` (see `db/CLAUDE.md`). Primary
keys are UUIDv7 generated in Rust. All times are `timestamptz`. The session that creates each
table is in the last column.

| Table                   | Columns (main)                                                                                                                                                                                                                            | Created by        |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------- |
| `users`                 | `id uuid PK`, `email citext UNIQUE NOT NULL`, `username citext UNIQUE NOT NULL`, `password_hash text NULL` (null for Google-only accounts), `role identity.role NOT NULL DEFAULT 'user'`, `email_verified_at`, `created_at`, `updated_at` | auth-core         |
| `sessions`              | `id uuid PK` (= JWT `sid`, the refresh "family"), `user_id → users ON DELETE CASCADE`, `created_at`, `last_used_at`, `expires_at` (created + 90 d), `revoked_at NULL`, `revoked_reason text NULL`, `user_agent text NULL`                 | auth-core         |
| `refresh_tokens`        | `id uuid PK`, `session_id → sessions ON DELETE CASCADE`, `token_hash bytea UNIQUE`, `created_at`, `expires_at`, `used_at NULL`, `replaced_by uuid NULL`                                                                                   | auth-core         |
| `email_tokens`          | `id uuid PK`, `user_id → users ON DELETE CASCADE`, `kind identity.email_token_kind` (`verify_email`, `reset_password`), `token_hash bytea UNIQUE`, `created_at`, `expires_at`, `used_at NULL`                                             | auth-core         |
| `suspensions`           | `id uuid PK`, `user_id → users ON DELETE CASCADE`, `reason text`, `suspended_by → users NULL`, `starts_at`, `ends_at NULL` (null = indefinite), `lifted_at NULL`, `lifted_by → users NULL`                                                | auth-core (table) |
| `oauth_identities`      | `provider text`, `subject text`, `user_id → users ON DELETE CASCADE`, `email citext`, `created_at`; `PRIMARY KEY (provider, subject)`, `UNIQUE (user_id, provider)`                                                                       | auth-google       |
| `passkeys`              | `id uuid PK`, `user_id → users ON DELETE CASCADE`, `credential_id bytea UNIQUE`, `passkey jsonb` (webauthn-rs `Passkey`), `name text`, `created_at`, `last_used_at`                                                                       | auth-passkey      |
| `webauthn_challenges`   | `id uuid PK`, `user_id NULL`, `kind text` (`register`/`login`), `state jsonb`, `expires_at` (5 min)                                                                                                                                       | auth-passkey      |
| `privacy_settings`      | `user_id PK → users`, one `identity.privacy_level` column per `Scope` (`profile`, `diary`, `reviews`, `lists`, `stats`), default `public`                                                                                                 | authz-policy      |
| `blocks`                | `blocker`, `blocked` (both `→ users ON DELETE CASCADE`), `created_at`; `PRIMARY KEY (blocker, blocked)`, index on `blocked`                                                                                                               | authz-policy      |
| `role_changes`          | audit of role changes: `user_id`, `old_role`, `new_role`, `changed_by`, `changed_at`                                                                                                                                                      | admin-api         |
| `verification_requests` | owned by T-03 (@Ysk18), designed there                                                                                                                                                                                                    | T-03              |
| `reports`               | **open** (section 16)                                                                                                                                                                                                                     | —                 |

Types: `CREATE TYPE identity.role AS ENUM ('user', 'moderator', 'admin')`,
`identity.email_token_kind AS ENUM ('verify_email', 'reset_password')`,
`identity.privacy_level AS ENUM ('public', 'matches_only', 'private')` (authz-policy).

Indexes the queries need: `sessions(user_id)`, `refresh_tokens(session_id)`,
`email_tokens(user_id, kind)`, `suspensions(user_id) WHERE lifted_at IS NULL`,
`users(created_at) WHERE email_verified_at IS NULL` (cleanup job).

"Active suspension" means `lifted_at IS NULL AND starts_at <= now() AND (ends_at IS NULL OR
ends_at > now())`.

**Not stored in the database** _(designer's call)_: WebSocket tickets and rate-limit counters
(in memory, single instance), client IP addresses (not needed; avoids storing personal data).

## 6. Accounts, passwords and verification

**E-mail** (D1): trimmed, at most 254 characters, exactly one `@`, non-empty local part, domain
containing a dot, no whitespace. Stored as entered (citext compares case-insensitively). A pure
function in `domain.rs`, no extra crate _(designer's call)_.

**Username** (D1): 3–30 characters of `[a-z0-9_]`, stored lowercase. Reserved names are
rejected: `admin`, `administrator`, `api`, `auth`, `me`, `mod`, `moderator`, `root`, `settings`,
`solaris`, `support`, `system`, `www` (list in `domain.rs`). Changing it is allowed at any time
(rate limited); the old name is free immediately and is not redirected. Other areas must never
store usernames as references.

**Password** (D3): length 10–128 (characters), then `zxcvbn::zxcvbn(password, &[email,
username])` must score at least `Score::Three`. A rejection is `AppError::Validation` whose
message includes zxcvbn's warning/suggestion when it has one. The same rule applies to
register, reset and change. Hashing uses `argon2` (0.6) `Argon2::default()` (argon2id, OWASP
parameters), stored as a PHC string, always inside `tokio::task::spawn_blocking`. On a
successful login, if the stored hash uses older parameters, it is re-hashed.

**Login timing:** when the e-mail is unknown or the account has no password, the service still
verifies the password against a fixed dummy argon2id hash, so response time does not reveal
whether an account exists.

**Registration** (D4):

- New e-mail and free username → create the user (unverified), send the verification e-mail,
  answer `202`.
- E-mail belongs to a **verified** account → answer the same `202`, create nothing, and send that
  address a short "someone tried to register with your e-mail; if it was you, log in or reset
  your password" message. The response does not reveal anything.
- E-mail belongs to an **unverified** account → that pending account is deleted and replaced by
  the new registration (unverified accounts hold no data), and a new verification link is sent.
- Username taken by another account → `409 conflict`. Usernames are public, so this leaks nothing.
  A username held by the pending account that this registration replaces counts as free (the
  user lost the first mail and registers again) _(designer's call)_.

**Verification:** `POST /api/auth/verify-email {token}` sets `email_verified_at`, marks the token
used, answers `204`; the user then logs in (the link may be opened on another device than the
one that registered). Invalid, used or expired token → `422 validation` ("invalid or expired
link"). `POST /api/auth/verify-email/resend {email}` always answers `202` and sends a new link
only when the account exists and is unverified (older `verify_email` tokens of that user are
invalidated). A job deletes accounts still unverified after 7 days, so nobody can squat an
e-mail or username.

**Residual risk accepted:** someone registers with another person's e-mail and that person
clicks the unexpected verification link. The verification e-mail says "if you did not create
this account, ignore this e-mail"; the real owner can always take the account over with a
password reset.

## 7. Tokens and sessions

### 7.1 Access token (D5)

JWT signed with HS256 using `JWT_SECRET` (`jsonwebtoken` 11, `rust_crypto` backend: pure Rust,
no C toolchain in the dev container _(designer's call)_).

```json
{
  "sub": "0193…",
  "sid": "0193…",
  "iat": 1762500000,
  "exp": 1762500900,
  "iss": "solaris",
  "aud": "solaris"
}
```

Validation pins the algorithm to HS256 (no `none`, no RS/HS confusion), requires `exp`, `iss`
and `aud`, and allows no leeway beyond 30 seconds of clock skew. The role is **not** in the
token: resolution reads it fresh.

**Resolution** (used by the `Actor` extractor and nothing else):

1. Parse `Authorization: Bearer <jwt>`, verify signature and claims (no database).
2. One query: session `sid` exists for user `sub`, `revoked_at IS NULL`, `expires_at > now()`;
   join the user for `role` and whether an active suspension exists.
3. Session missing/revoked/expired → `Unauthorized`; suspended → `AccountSuspended`; otherwise
   `Actor { id, role, session }`.

So logout, "log out of all devices", suspension and role changes take effect on the next
request.

### 7.2 Refresh token and sessions (D6)

- A **session** is one login on one device; its id is the JWT `sid` and the family of all refresh
  tokens issued for that login.
- A **refresh token** is 32 bytes from the OS RNG, sent to clients base64url without padding;
  the database stores its SHA-256 (high-entropy tokens do not need a slow hash).
- **Rotation:** every successful refresh marks the presented token `used_at`, issues a new one
  (`replaced_by`) and a new access token, and updates `sessions.last_used_at`.
- **Lifetimes:** a refresh token expires 30 days after it was issued (so the session slides
  while it is used), but never after the session's absolute `expires_at` (90 days after login).
- **Strict reuse detection:** presenting a token that is already used revokes the whole session
  (`revoked_reason = 'refresh_reuse'`), publishes `SessionsRevoked`, and answers `401`. There is
  no grace window; clients must make refreshes single-flight (section 20).
- **Refresh also checks** the session is alive and the user is not suspended (`403
account_suspended`) and still verified.
- **Logout** revokes the session the refresh token belongs to (idempotent: `204` even without a
  valid token) and clears the cookie. **Log out of all devices** revokes every session of the
  user. **Password reset** revokes every session. **Password change** revokes every session
  except the current one _(designer's call: the user stays logged in where they changed it)_;
  the current session is `actor.session`.
- **Every revocation** (logout, logout-all, refresh reuse, password reset/change) publishes
  `SessionsRevoked { user, sessions }` after commit, listing the revoked session ids, so the
  WebSocket hub closes exactly the sockets opened from those sessions.

### 7.3 Transport (D7)

| Client                                    | Access token                                 | Refresh token                                                                                                                             |
| ----------------------------------------- | -------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Web (no `X-Client` header)                | JSON body → kept **in memory** (JS variable) | `Set-Cookie: solaris_refresh=…; HttpOnly; Secure; SameSite=Strict; Path=/api/auth; Max-Age=2592000`; never in the body; JS cannot read it |
| Mobile (`X-Client: mobile` on auth calls) | JSON body → secure storage                   | JSON body (`refresh_token`) → `flutter_secure_storage`; sent back in the body of `refresh` / `logout`                                     |

- When a request to `refresh` or `logout` uses the cookie, the API also requires the `Origin`
  header to equal the origin of `PUBLIC_BASE_URL` (defence in depth on top of `SameSite`).
  Requests with a body token (mobile) have no cookie and need no `Origin` check.
- All other routes use `Authorization: Bearer`, which a foreign site cannot attach, so they need
  no CSRF tokens.
- Browsers treat `http://localhost` as a secure context, so the `Secure` cookie works in
  development.

## 8. Flows

### 8.1 Register and verify

```mermaid
sequenceDiagram
    actor U as User
    participant W as Web / app
    participant A as API (identity)
    participant DB as identity schema
    participant M as Mailer (Mailpit / SMTP)
    U->>W: e-mail, username, password
    W->>A: POST /api/auth/register
    A->>A: rate limit (IP), validate e-mail, username, zxcvbn
    alt username taken
        A-->>W: 409 conflict
    else e-mail of a verified account
        A->>M: "someone tried to register" notice
        A-->>W: 202
    else new (or replaces an unverified account)
        A->>DB: insert user (unverified) + verify_email token hash
        A->>M: link PUBLIC_BASE_URL/verify-email#token=…
        A-->>W: 202
    end
    U->>W: opens the link
    W->>A: POST /api/auth/verify-email {token}
    A->>DB: token valid, unused, not expired → mark used, set email_verified_at
    A-->>W: 204, user logs in
```

### 8.2 Login, using the API, refresh

```mermaid
sequenceDiagram
    participant W as Web
    participant A as API
    participant DB as identity schema
    W->>A: POST /api/auth/login {email, password}
    A->>A: rate limit (IP, e-mail); argon2id verify (dummy hash if unknown)
    alt wrong credentials
        A-->>W: 401 unauthorized
    else not verified / suspended
        A-->>W: 403 email_not_verified / account_suspended
    else ok
        A->>DB: insert session + refresh token hash
        A-->>W: 200 {access_token, expires_in, user} + Set-Cookie solaris_refresh
    end
    W->>A: GET /api/... Authorization: Bearer (access)
    A->>A: verify JWT; one query: session alive? suspended? role
    A-->>W: 200
    Note over W: access expired → 401
    W->>A: POST /api/auth/refresh (cookie, Origin checked)
    alt token unused and valid
        A->>DB: mark used, insert new token (replaced_by)
        A-->>W: 200 new access + new cookie
    else token already used (reuse)
        A->>DB: revoke session (refresh_reuse)
        A-->>W: 401, user must log in again
    end
```

### 8.3 Google sign-in (auth-google)

```mermaid
sequenceDiagram
    participant C as Web / app
    participant G as Google
    participant A as API
    participant DB as identity schema
    C->>G: Google Identity Services / google_sign_in
    G-->>C: ID token (JWT)
    C->>A: POST /api/auth/google {id_token}
    A->>G: JWKS (cached per Cache-Control)
    A->>A: verify RS256, iss, aud ∈ GOOGLE_CLIENT_IDS, exp, email_verified
    alt (google, sub) known
        A->>DB: load user
    else e-mail of a verified account
        A->>DB: link (google, sub) to that account
    else e-mail of an unverified account
        A->>DB: delete the pending account, create a verified Google account
    else new
        A->>DB: create verified user, generated username, no password
    end
    A->>A: suspended? → 403
    A-->>C: 200 TokenResponse (+ created: bool)
```

### 8.4 WebSocket handshake (D14)

```mermaid
sequenceDiagram
    participant C as Client
    participant A as API (identity)
    participant WS as /ws handler (services/api)
    participant H as realtime::Hub
    C->>A: POST /api/auth/ws-ticket (Bearer)
    A-->>C: {ticket, expires_in: 30}
    C->>WS: GET /ws?ticket=… (Upgrade)
    WS->>A: identity.redeem_ws_ticket(ticket)
    alt unknown / used / expired
        A-->>WS: Unauthorized → 401, no upgrade
    else suspended
        A-->>WS: AccountSuspended → 403, no upgrade
    else ok
        A-->>WS: Actor
        WS->>H: hand over socket, subscribe Topic::User(actor.id)
    end
    Note over H: UserSuspended → all user's sockets, SessionsRevoked → those sessions' sockets closed
```

### 8.5 Password reset (auth-recovery)

```mermaid
sequenceDiagram
    participant C as Client
    participant A as API
    participant M as Mailer
    C->>A: POST /api/auth/password/forgot {email}
    A->>A: rate limit (IP, e-mail) — over the limit still answers 202, sends nothing
    opt account exists
        A->>M: link PUBLIC_BASE_URL/reset-password#token=… (30 min)
    end
    A-->>C: 202 (same response and timing either way)
    C->>A: POST /api/auth/password/reset {token, new_password}
    A->>A: token valid? zxcvbn; hash; revoke all sessions; mark token used
    A->>M: "your password was changed" notice
    A-->>C: 204
```

A user without a password (Google-only) can use the same flow to set one.

## 9. HTTP API

All routes are under `/api`, listed in `identity::ApiDoc`, and documented in
`contracts/openapi.json`. Every request/response body is a `ToSchema` DTO; clients use the
generated types. "Bearer" routes are marked `security(("bearer" = []))` (section 10.3).

### 9.1 Shapes

```text
TokenResponse { access_token: string, token_type: "Bearer", expires_in: 900,
                refresh_token?: string   // only with X-Client: mobile
                user: Me }
Me            { id: uuid, email: string, username: string, role: "user"|"moderator"|"admin",
                has_password: bool, google_linked: bool, passkey_count: int,
                created_at: datetime }
WsTicket      { ticket: string, expires_in: 30 }
```

### 9.2 Routes

| Route                                              | Auth                        | Request                            | Success                        | Errors                                                          | Session       |
| -------------------------------------------------- | --------------------------- | ---------------------------------- | ------------------------------ | --------------------------------------------------------------- | ------------- |
| `POST /auth/register`                              | —                           | `{email, username, password}`      | `202`                          | `409` username taken, `422`, `429`                              | auth-core     |
| `POST /auth/verify-email`                          | —                           | `{token}`                          | `204`                          | `422` invalid/expired                                           | auth-core     |
| `POST /auth/verify-email/resend`                   | —                           | `{email}`                          | `202` always                   | `422` malformed e-mail                                          | auth-core     |
| `POST /auth/login`                                 | —                           | `{email, password}`                | `200 TokenResponse` (+ cookie) | `401`, `403 email_not_verified`, `403 account_suspended`, `429` | auth-core     |
| `POST /auth/refresh`                               | cookie or `{refresh_token}` | —                                  | `200 TokenResponse` (+ cookie) | `401`, `403 account_suspended`, `429`                           | auth-core     |
| `POST /auth/logout`                                | cookie or `{refresh_token}` | —                                  | `204` (clears cookie)          | —                                                               | auth-core     |
| `POST /auth/logout-all`                            | Bearer                      | —                                  | `204`                          | `401`                                                           | auth-core     |
| `GET /auth/me`                                     | Bearer                      | —                                  | `200 Me`                       | `401`, `403 account_suspended`                                  | auth-core     |
| `POST /auth/password/change`                       | Bearer                      | `{current_password, new_password}` | `204`                          | `401` wrong current password, `422`, `429`                      | auth-core     |
| `PATCH /users/me/username`                         | Bearer                      | `{username}`                       | `200 Me`                       | `409`, `422`, `429`                                             | auth-core     |
| `POST /auth/ws-ticket`                             | Bearer                      | —                                  | `200 WsTicket`                 | `401`, `403`                                                    | auth-core     |
| `POST /auth/password/forgot`                       | —                           | `{email}`                          | `202` always                   | `422` malformed e-mail                                          | auth-recovery |
| `POST /auth/password/reset`                        | —                           | `{token, new_password}`            | `204`                          | `422`, `429`                                                    | auth-recovery |
| `POST /auth/google`                                | —                           | `{id_token}`                       | `200 TokenResponse + created`  | `401` invalid token, `403`, `404` when Google is not configured | auth-google   |
| `POST /auth/google/link`                           | Bearer                      | `{id_token}`                       | `204`                          | `401`, `409` Google account linked elsewhere                    | auth-google   |
| `DELETE /auth/google/link`                         | Bearer                      | —                                  | `204`                          | `409` no password set                                           | auth-google   |
| `POST /auth/passkeys/register/start` / `…/finish`  | Bearer                      | — / credential                     | options / `201`                | `401`, `422`                                                    | auth-passkey  |
| `POST /auth/passkeys/login/start` / `…/finish`     | —                           | — / assertion                      | options / `200 TokenResponse`  | `401`, `403`, `429`                                             | auth-passkey  |
| `GET /auth/passkeys`, `DELETE /auth/passkeys/{id}` | Bearer                      | —                                  | list / `204`                   | `401`, `404`                                                    | auth-passkey  |

Malformed e-mails get `422` even on the "always 202" routes: that reveals nothing about
accounts.

## 10. Kernel changes (one part, two reviews)

These are the only kernel changes of this design (D16). They land in the first part of
auth-core, `feat/identity-auth-core--kernel`, reviewed by @cigdemahmet27 and @eemreyazc.

### 10.1 Errors (D12)

```rust
pub enum AppError {
    // existing: NotFound, Unauthorized, Forbidden, Validation, Conflict, Internal
    /// Correct password, e-mail not verified yet. 403 "email_not_verified".
    EmailNotVerified,
    /// The account is suspended. 403 "account_suspended".
    AccountSuspended,
    /// 429 "rate_limited" with a `Retry-After: <secs>` header.
    RateLimited { retry_after_secs: u64 },
}
```

ADR 0010's list of error codes gains `email_not_verified` and `account_suspended`.

### 10.2 Actor resolution (D13)

`Actor` gains the session it was resolved from, and the kernel gains the id type
_(designer's call, from the builder check: password change must keep the current session, and
WebSocket sockets are closed per session)_:

```rust
id!(SessionId(Uuid));                       // kernel/src/ids.rs
pub struct Actor { pub id: UserId, pub role: Role, pub session: SessionId }
```

```rust
// kernel/src/actor.rs (additions)
#[async_trait]
pub trait ActorResolver: Send + Sync {
    /// Turns a bearer token into an Actor. Errors: Unauthorized, AccountSuspended.
    async fn resolve(&self, bearer_token: &str) -> Result<Actor, AppError>;
}

/// Request extension that carries the resolver; services/api adds it to every /api request.
#[derive(Clone)]
pub struct ActorResolverHandle(pub Arc<dyn ActorResolver>);

impl<S: Send + Sync> FromRequestParts<S> for Actor { … }          // required
impl<S: Send + Sync> OptionalFromRequestParts<S> for Actor { … }  // Option<Actor>
```

Behaviour:

| Request                       | `actor: Actor`          | `actor: Option<Actor>`                                                                |
| ----------------------------- | ----------------------- | ------------------------------------------------------------------------------------- |
| no `Authorization` header     | `401 unauthorized`      | `None`                                                                                |
| malformed / invalid / expired | `401 unauthorized`      | `401 unauthorized` (so the client refreshes instead of silently browsing anonymously) |
| session revoked               | `401 unauthorized`      | `401 unauthorized`                                                                    |
| user suspended                | `403 account_suspended` | `403 account_suspended`                                                               |
| valid                         | `Actor`                 | `Some(Actor)`                                                                         |

The resolver runs **only** when a handler asks for an `Actor`, so public routes never touch the
database for auth and an expired token never breaks a public page that does not ask. The result
is cached in the request extensions so asking twice resolves once. A missing
`ActorResolverHandle` is a wiring bug and answers `500` (logged).

Wiring in `services/api/src/lib.rs`:
`.layer(Extension(ActorResolverHandle(Arc::new(state.identity.clone()))))` on the `/api`
router. `kernel` gains `async-trait` as a dependency (already in the workspace).

### 10.3 Marking protected routes

- Every handler that takes `Actor` (not `Option<Actor>`) carries
  `#[utoipa::path(..., security(("bearer" = [])))]`. `services/api/src/openapi.rs` registers a
  `bearer` HTTP security scheme (JWT), so Swagger UI shows a lock and an "Authorize" button.
- `services/api/tests/protected_routes.rs` reads the generated OpenAPI document, calls every
  operation that has `bearer` security **without** a token, and asserts `401`. A route that
  forgets to take `Actor` fails this test.

### 10.4 Events

`DomainEvent` gains `SessionsRevoked { user: UserId, sessions: Vec<SessionId> }`, published
after every revocation (logout, logout-all, refresh reuse, password reset and change). Listener:
`realtime` (close the sockets opened from those sessions), wired in `services/api`.
`UserSuspended` keeps closing all of the user's sockets. New variants are in the free category (kernel `CLAUDE.md`).

### 10.5 After this part

The kernel is closed (ADR 0016): any further change other than a new `DomainEvent` variant or id
type needs an ADR explaining why it cannot live in an area crate, plus the two reviews.

## 11. What `identity` offers other crates

### 11.1 `Actor`

```rust
async fn send_message(actor: Actor, State(chat): State<ChatService>, …) -> Result<…, AppError>
async fn film_page(actor: Option<Actor>, …) -> Result<…, AppError>     // anonymous allowed
actor.require(Role::Moderator)?;                                          // role check (403)
```

Crates take `kernel::Actor`; they do not depend on identity for authentication.

### 11.2 `AccessPolicy` (contract; real rules in authz-policy)

```rust
// identity::AccessPolicy — cheap to clone; get it with identity_service.policy()
pub enum Scope { Profile, Diary, Reviews, Lists, Stats }
pub enum PrivacyLevel { Public, MatchesOnly, Private }

impl AccessPolicy {
    /// Ok, or NotFound when `viewer` may not see `owner`'s content in `scope` (never Forbidden).
    pub async fn ensure_can_view(&self, viewer: Option<&Actor>, owner: UserId, scope: Scope) -> Result<(), AppError>;
    /// Batch form for lists and feeds: the subset of `owners` that `viewer` may see.
    pub async fn visible_owners(&self, viewer: Option<&Actor>, owners: &[UserId], scope: Scope) -> Result<HashSet<UserId>, AppError>;
    /// Blocked in either direction.
    pub async fn is_blocked(&self, a: UserId, b: UserId) -> Result<bool, AppError>;
    /// NotFound when blocked in either direction (DMs, invites, room joins).
    pub async fn ensure_not_blocked(&self, a: UserId, b: UserId) -> Result<(), AppError>;
    /// Everyone `user` blocked or is blocked by, to filter lists in the caller's own SQL.
    pub async fn blocked_with(&self, user: UserId) -> Result<HashSet<UserId>, AppError>;
    pub async fn is_suspended(&self, user: UserId) -> Result<bool, AppError>;
}
```

**Rules (draft; authz-policy finalises them with the block × privacy × match × role table
test, R-03):**

1. A user always sees their own content.
2. Moderators and admins see everything (moderation needs it).
3. A block in either direction hides everything (`NotFound`).
4. Content of a suspended user is hidden from everyone except staff.
5. Effective level = the stricter of the section's level and the `Profile` level. `public`:
   everyone including anonymous; `matches_only`: the owner and users matched with them
   (`RelationshipLookup::are_matched`, implemented by `recommender`); `private`: the owner only.
6. Defaults: every section `public` _(designer's call: matching and discovery need data)_.

**First version (auth-core):** all signatures exist. `is_suspended` is real (the `suspensions`
table exists). There are no block or privacy tables yet, so `is_blocked` is `false`,
`blocked_with` is empty and `ensure_can_view` / `visible_owners` treat every section as
`public` (rules 1, 2 and 4 already apply). Teammates put the calls in the right places now;
when authz-policy lands, behaviour tightens and their code does not change.

**Wiring `RelationshipLookup`** (authz-policy): `recommender` is built after `identity` in
`state.rs`, so identity holds the lookup in a late-bound slot (`OnceLock`) that `state.rs` fills
once `recommender` exists; until then `matches_only` behaves like `private` (fails closed).

### 11.3 WebSocket ticket

```rust
impl IdentityService {
    /// Single use, 30 s. Errors: Unauthorized (unknown/used/expired), AccountSuspended.
    pub async fn redeem_ws_ticket(&self, ticket: &str) -> Result<Actor, AppError>;
}
```

Tickets are 32 random bytes (base64url), kept in an in-memory map (ticket → `Actor`, including
the session) with expiry, removed on redemption, swept periodically. Redemption re-checks that
the session is alive and the user not suspended. The `/ws` route lives in `services/api` (realtime cannot depend
on identity): it reads `ticket` from the query string, redeems it **before** upgrading, then
hands the socket and `Actor` to `realtime::Hub`, which remembers `actor.session` per socket. A
token that expires while the socket is open does not close it; `UserSuspended` (all of the
user's sockets) and `SessionsRevoked` (the listed sessions' sockets) do.

### 11.4 `Mailer`

```rust
#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send(&self, mail: Mail) -> Result<(), AppError>;
}
pub struct Mail { pub to: String, pub subject: String, pub text: String, pub html: Option<String> }
```

Implementations: `SmtpMailer` (`lettre`, used by the API) and `MemoryMailer` (tests; exposes
the sent mails so a test can pull the link out). It lives in `identity` for now; if another area
needs to send e-mail it moves under the closed-kernel rule (ADR 0016).

## 12. Rate limiting and client IP (D11)

**Limiter:** `identity::RateLimiter`, a thin wrapper over `governor` (0.10) keyed limiters
(`DefaultKeyedRateLimiter<String>`), one per rule. A use case calls
`limits.check(Rule::LoginPerIp, ip)?` at its start; on refusal it returns
`AppError::RateLimited { retry_after_secs }`. Keys are normalised (lowercased e-mail). A
background task calls `retain_recent()` to drop idle keys.

| Rule                           | Key           | Limit                                                                                                                 |
| ------------------------------ | ------------- | --------------------------------------------------------------------------------------------------------------------- |
| login per IP                   | IP            | 10 / minute                                                                                                           |
| login failures per e-mail      | e-mail        | 5 failed attempts / 15 minutes (checked before verifying; only failures consume) — throttles, never locks the account |
| register                       | IP            | 5 / hour                                                                                                              |
| forgot / resend                | e-mail and IP | 3 / hour per e-mail, 10 / hour per IP; over the limit still `202`, nothing is sent                                    |
| refresh, google, passkey login | IP            | 30 / minute                                                                                                           |
| password change                | user          | 5 / 15 minutes                                                                                                        |
| username change                | user          | 5 / day                                                                                                               |

**Client IP:** Caddy sets `header_up X-Real-IP {remote_host}` on `/api/*` and `/ws`, which
overwrites any value the client sent. The API reads `X-Real-IP` only when the TCP peer
(`ConnectInfo<SocketAddr>`, so `main.rs` serves with `into_make_service_with_connect_info`) is
inside `TRUSTED_PROXIES`; otherwise it uses the peer address. `X-Forwarded-For` is never read.
`identity::ClientIp` is the extractor for this. In tests without `ConnectInfo` it falls back to
`127.0.0.1`.

## 13. E-mail delivery (D10)

| Environment                       | Transport                                                            | Notes                                                                                 |
| --------------------------------- | -------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| Dev container                     | Mailpit `axllent/mailpit:v1.33.0`, `SMTP_URL=smtp://mailpit:1025`    | New compose service, no bind mount; inbox UI at http://localhost:8025                 |
| Tests / CI                        | `MemoryMailer`                                                       | Test helper `register_and_verify(...)` pulls the token out of the captured mail       |
| Staging before the domain         | Project Gmail account + app password, `smtps://…@smtp.gmail.com:465` | ~500 mails/day, sender is the Gmail address                                           |
| Production / demo with the domain | Resend over SMTP                                                     | Verify the domain, add SPF/DKIM/DMARC records, change `SMTP_URL` and `MAIL_FROM` only |

Mails are sent from a spawned task after the transaction commits; a failure is logged without
the link or token. Every mail has a plain-text body (HTML optional). Mails: verify e-mail,
"someone tried to register", reset password, "your password was changed".

Links: `{PUBLIC_BASE_URL}/verify-email#token=…` and `{PUBLIC_BASE_URL}/reset-password#token=…`.
The token is in the fragment, so it never reaches server logs or the `Referer` header; the web
page reads it and POSTs it.

**When the domain is bought** (checklist, also in ADR 0014): Resend + DNS records; set
`PUBLIC_BASE_URL` (passkey RP ID and origin follow from it); publish
`/.well-known/apple-app-site-association` and `/.well-known/assetlinks.json` for mobile
passkeys and deep links.

## 14. Configuration (`services/api/src/config.rs`)

No default values in code. Missing or invalid → the API refuses to start with a clear message.
Development values live in `.devcontainer/compose.yaml`, labelled dev-only; production values
live in GitHub Actions secrets and the server environment.

| Variable            | Required | Dev value                                 | Notes                                                                                                                    |
| ------------------- | -------- | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `JWT_SECRET`        | yes      | a dev-only constant in compose            | **Secret.** At least 32 bytes; shorter → refuse to start.                                                                |
| `PUBLIC_BASE_URL`   | yes      | `http://localhost:8080`                   | Links in mails, `Origin` check, WebAuthn RP ID and origin.                                                               |
| `SMTP_URL`          | yes      | `smtp://mailpit:1025`                     | **Secret** in production (contains the password).                                                                        |
| `MAIL_FROM`         | yes      | `Solaris <no-reply@solaris.test>`         |                                                                                                                          |
| `GOOGLE_CLIENT_IDS` | no       | added by auth-google                      | Comma-separated web/iOS/Android client ids (not secret). Unset → Google sign-in disabled (`404`) with a startup warning. |
| `TRUSTED_PROXIES`   | no       | `10.0.0.0/8,172.16.0.0/12,192.168.0.0/16` | CIDRs whose `X-Real-IP` is trusted. Unset → trust none. Production: `127.0.0.1/32`.                                      |

`AppState::new(db)` becomes `AppState::new(db, &config)` (services/api). Tests build the state
with a test config (random secret, `MemoryMailer`).

## 15. Seed data (`db/seed/010_identity_users.sql`, development only)

All accounts are verified, use the same password (documented in the seed file header and the
README), and use the reserved `.test` domain so no real mail can be sent to them. The ids are
fixed so other seeds (ratings for the recommender, R-05) can reference them.

| id                                     | username     | e-mail                   | role      |
| -------------------------------------- | ------------ | ------------------------ | --------- |
| `01900000-0000-7000-8000-000000000001` | `admin`¹     | `admin@solaris.test`     | admin     |
| `01900000-0000-7000-8000-000000000002` | `moderator`¹ | `moderator@solaris.test` | moderator |
| `01900000-0000-7000-8000-000000000003` | `ada`        | `ada@solaris.test`       | user      |
| `01900000-0000-7000-8000-000000000004` | `baran`      | `baran@solaris.test`     | user      |
| `01900000-0000-7000-8000-000000000005` | `cem`        | `cem@solaris.test`       | user      |
| `01900000-0000-7000-8000-000000000006` | `deniz`      | `deniz@solaris.test`     | user      |
| `01900000-0000-7000-8000-000000000007` | `ece`        | `ece@solaris.test`       | user      |
| `01900000-0000-7000-8000-000000000008` | `firat`      | `firat@solaris.test`     | user      |

¹ Reserved names cannot be registered through the API; the seed inserts them directly.

Password for every demo account: `solaris-demo-2026`. The argon2id hash in the seed is generated
once with the crate's own hashing function (an `#[ignore]`d test prints it). The seed runs only
through `yarn db:reset`; deployment never loads `db/seed`.

## 16. Open questions (not decided here)

1. **Where reports are stored.** `identity.reports` (T-02 lists reporting under identity) or
   `moderation.reports` (the moderator queue lives in moderation, layer 2, which can call
   identity but not the other way round). To agree with @itu-itis23-ciftcia22 before
   authz-reports. Option A: reports in `moderation`, identity only exposes the reporting UI
   rules; option B: reports in `identity`, moderation reads them through `IdentityService`.
2. **Admin statistics.** identity (layer 1) cannot see messages, ratings or films. Options: (a)
   the admin statistics route lives in `services/api` and calls each service; (b) each crate
   implements an `identity::StatsSource` trait wired in `state.rs`. Decided in admin-api.
3. **Exact privacy sections.** `Scope` has five sections now; @cigdemahmet27 confirms them
   against the T-07/T-08 screens. Adding a variant later does not break callers.

## 17. Security notes

| Threat (OWASP 2021)                            | Measure                                                                                                                                                                                 |
| ---------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A01 Broken access control                      | Single `AccessPolicy`; hidden → `404`; protected routes tested without token; role read fresh every request                                                                             |
| A02 Cryptographic failures                     | argon2id; SHA-256 for random tokens; HS256 pinned; 32-byte secret; tokens only over HTTPS in production                                                                                 |
| A04 Insecure design                            | No account enumeration (register, resend, forgot, login timing); no verification bypass                                                                                                 |
| A05 Security misconfiguration                  | No secret defaults; API refuses to start without them; `X-Forwarded-For` ignored                                                                                                        |
| A07 Identification and authentication failures | zxcvbn policy; rate limits; strict refresh rotation with family revocation; short access tokens; sessions revocable; mandatory verification; Google `aud`/`iss`/`email_verified` checks |
| A08 Software and data integrity                | Google ID tokens verified against Google's JWKS, never trusted from the client                                                                                                          |
| A09 Logging and monitoring                     | Never log passwords, tokens, links or auth request bodies; log refresh reuse and rate-limit refusals (without secrets)                                                                  |
| CSRF                                           | Bearer everywhere except `refresh`/`logout`; cookie is `SameSite=Strict`, path-scoped, plus `Origin` check                                                                              |
| XSS token theft                                | Refresh token `HttpOnly`; access token only in memory, 15 minutes                                                                                                                       |
| Token leakage in URLs                          | Mail links carry the token in the fragment; `/ws` uses a 30-second single-use ticket, not the access token                                                                              |

`docs/security.md` is the presentable register of these measures with their tests.

## 18. Testing requirements

- **Pure rules (`domain.rs`):** e-mail, username, reserved names, password policy (length,
  zxcvbn with user inputs), token expiry arithmetic, effective privacy level.
- **Use cases (`crates/identity/tests/`, `#[sqlx::test]`):** register (all four branches),
  verify (ok, expired, reused), login (ok, wrong password, unknown e-mail, unverified,
  suspended), refresh (rotation, reuse revokes family, expired, absolute expiry, suspended),
  logout, logout-all, password change keeps the current session only, username change,
  ws ticket (single use, expiry), resolver (revoked session, suspended, role change takes
  effect), cleanup job.
- **HTTP (`services/api/tests/`):** cookie attributes, `X-Client: mobile` body tokens,
  `Origin` check on cookie refresh, error JSON shapes, `Retry-After`, the protected-routes test
  (section 10.3).
- **Logging:** a test captures `tracing` output during register/login/reset and asserts the
  password and token do not appear.
- Each test that proves a security measure is listed next to it in `docs/security.md`.

## 19. Sessions

| Session       | Builds                                                                                                                                                                                                                                                                 |
| ------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| auth-core     | kernel changes; identity migrations; register/verify/login/refresh/logout/me/password change/username; Mailer + Mailpit; `RateLimiter`, `ClientIp`, `TRUSTED_PROXIES`, Caddy `X-Real-IP`; Actor resolver; ws ticket; first `AccessPolicy`; protected-routes test; seed |
| auth-recovery | password forgot/reset (with their limits)                                                                                                                                                                                                                              |
| auth-google   | Google ID token verification, auto-linking, link/unlink, `GOOGLE_CLIENT_IDS`                                                                                                                                                                                           |
| auth-passkey  | webauthn-rs registration/login/list/delete on the web (mobile after the domain)                                                                                                                                                                                        |

Rate limiting is part of auth-core _(designer's call, from the builder check)_: no auth route
reaches `develop` without its limits.

**Not in the implementation plan of this spec** (separate sessions, each with its own plan, all
owned by @eemreyazc unless noted): `auth-web` (login, register, verify-email, reset-password and
settings pages; the web refresh client logic itself is in @cigdemahmet27's API client),
`auth-mobile` (the same screens in Flutter, after the Flutter shell), `authz-policy` (T-02:
blocks, privacy settings, real `AccessPolicy` rules and the table test, `RelationshipLookup`
wiring), `admin-api`, and the rest of T-02/T-04.

Details and order: [`../plans/2026-11-07-identity-auth.md`](../plans/2026-11-07-identity-auth.md).

## 20. Notes for teammates

**Everyone (backend):**

- Take `actor: Actor` for routes that need a logged-in user, `actor: Option<Actor>` where
  anonymous visitors are allowed. Mark the handler `security(("bearer" = []))` when it takes
  `Actor`. Do not parse tokens yourself.
- Before returning another user's data, call `policy.ensure_can_view(Some(&actor), owner,
Scope::…)` (or `visible_owners` for lists). For DMs, invites and room joins call
  `ensure_not_blocked`. A hidden resource is `AppError::NotFound`, never `Forbidden`.
- Store users as `UserId` (`REFERENCES identity.users(id)`), never username or e-mail;
  usernames change.
- In tests, create users with the identity test helper `register_and_verify(...)` (or the
  seeded demo users locally), and log in through the API to get a token.
- These calls exist from auth-core on; blocks and privacy start working with authz-policy
  without changes on your side.

**@cigdemahmet27 (web shell, API client; profile):**

- Keep the access token in memory only (never `localStorage`). The refresh token is an
  `HttpOnly` cookie handled by the browser: call `POST /api/auth/refresh` with
  `credentials: 'same-origin'` on startup and on any `401`.
- **Refresh must be single-flight across tabs:** take a Web Locks API lock
  (`navigator.locks.request('solaris-refresh', …)`) around refresh; other requests wait for
  it. Refresh rotation is strict: two parallel refreshes log the user out.
- On `403 account_suspended` show the suspended screen and stop refreshing; on
  `403 email_not_verified` offer "resend verification". `429` carries `Retry-After`.
- Pages `/verify-email` and `/reset-password` read the token from `location.hash`.
- Confirm the privacy sections (`Scope`) against the profile screens.
- Kernel and `services/api` changes in auth-core need your review.

**@itu-itis23-ciftcia22 (Flutter shell, mobile; moderation, screenings):**

- Send `X-Client: mobile` on auth calls; store both tokens in `flutter_secure_storage`; send the
  refresh token in the body of `refresh` and `logout`. Make refresh single-flight (one in-flight
  future shared by all requests).
- Google: use `google_sign_in`, send the ID token to `POST /api/auth/google`; the iOS and
  Android client ids must be in `GOOGLE_CLIENT_IDS`.
- Passkeys and deep links on mobile wait for the domain.
- Open question 1 (where reports live) needs your input.

**@tahacali (realtime, chat, notification):**

- `/ws` handshake: the client calls `POST /api/auth/ws-ticket` (Bearer), then opens
  `/ws?ticket=…`. In `services/api`, redeem with `state.identity.redeem_ws_ticket(&ticket)`
  **before** the upgrade; `401`/`403` on failure. Subscribe `Topic::User(actor.id)`.
- Listen to `UserSuspended { user }` (close all of the user's sockets) and
  `SessionsRevoked { user, sessions }` (close the sockets opened from those sessions; remember
  `actor.session` per socket).
- Chat must call `ensure_not_blocked` for DMs and room invites and `blocked_with` to filter
  messages from blocked users.

**@Ysk18 (recommender, verified accounts):**

- Implement `identity::RelationshipLookup` for `matches_only`; authz-policy wires it (late-bound
  slot in identity).
- Demo users have fixed ids (section 15) for the rating seeds (R-05).
- `verification_requests` stays yours; mandatory e-mail verification means every logged-in user
  already has a verified e-mail.

**@akifdundar (db, CI, deployment):**

- auth-core adds a Mailpit service to `.devcontainer/compose.yaml`, new environment variables,
  and `header_up X-Real-IP {remote_host}` to the Caddyfile. These need your review.
- Deployment needs `JWT_SECRET`, `SMTP_URL`, `MAIL_FROM`, `PUBLIC_BASE_URL`,
  `GOOGLE_CLIENT_IDS`, `TRUSTED_PROXIES` in the server environment; never load `db/seed`.
- Domain checklist in ADR 0014 (mail DNS records, passkey RP ID, `.well-known` files).
- The workspace `sqlx` needs the `time` feature (timestamps) — auth-core adds it to the root
  `Cargo.toml`.
