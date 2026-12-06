# Identity: authentication design (T-01) and the contracts other areas use

- **Date:** 2026-11-07
- **Owner:** @eemreyazc (`identity`, T-01 / T-02 / T-04)
- **Status:** Agreed in the `auth-design` session; implementation plan:
  [`../plans/2026-11-07-identity-auth.md`](../plans/2026-11-07-identity-auth.md)
- **Updated:** 2026-11-19 (auth-core design sync): decisions taken on later PRs (#40, #44, #46,
  #56, #57, #58, #63, #66, #67, #68) are folded in; the list is in section 21.
- **Decisions recorded as ADRs:** [0013](../../decisions/0013-authentication-and-sessions.md)
  (authentication and sessions), [0014](../../decisions/0014-email-delivery.md) (email),
  [0015](../../decisions/0015-rate-limiting-and-client-ip.md) (rate limiting),
  [0016](../../decisions/0016-closed-kernel.md) (kernel changes need an ADR),
  [0020](../../decisions/0020-account-deletion.md) (account deletion),
  [0021](../../decisions/0021-auth-additions.md) (first Admin, web hand-off code, privacy
  additions; amends 0013)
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
- Account deletion by the user, immediate and complete (section 6.1, FR-01.19).
- The first Admin appointed by the operator on the server (section 6.2, FR-04.9).
- The mobile app opens a web-only page already logged in with a 60-second code (section 8.6,
  FR-01.20).
- Rate limiting on every auth route, using the real client IP behind Caddy; the limiter is
  reusable by other crates (section 12).
- Public contracts: `Actor` extractor, `AccessPolicy`, WebSocket ticket and session re-check,
  `Mailer`, rate limiter, test helpers.

**Non-goals (not in this design; may come later)**

- Changing the e-mail address, two-factor authentication (passkeys cover strong login), "list
  my devices" screen, login with username.
- Passkey registration without a password/Google account (passkeys are only an extra method).
- Passkeys and deep links in the Flutter app before the project has a domain (section 13).
- Reports: they live in `moderation` (#40); identity only answers its `AccessPolicy` questions.
- Admin statistics aggregation (open, section 16).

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

| #   | Topic                 | Decision                                                                                                                                                                                                                                                     |
| --- | --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| D1  | Identity              | E-mail (citext, unique) is the login name. `username` (citext, unique, **changeable**) is the public handle. Other areas reference users only by `UserId`.                                                                                                   |
| D2  | Sign-in methods       | Sign up: e-mail + password, or Google. Log in: password, Google, passkey. Passkeys are an optional extra added from settings; no passkey-only sign-up.                                                                                                       |
| D3  | Passwords             | 10–128 characters, no composition rules, `zxcvbn` score ≥ 3 (with e-mail and username as user inputs). argon2id with the `argon2` crate defaults (m = 19 MiB, t = 2, p = 1).                                                                                 |
| D4  | E-mail verification   | Mandatory: a password account cannot log in until the link is clicked. Google sign-ups are verified by Google. Unverified accounts are deleted after 7 days.                                                                                                 |
| D5  | Access token          | JWT, HS256, 15 minutes, claims `sub`, `sid`, `iat`, `exp`, `iss`, `aud`; no role in the token. Every resolution does one indexed query (session alive, suspension, role).                                                                                    |
| D6  | Refresh token         | Opaque 32 random bytes, SHA-256 stored, rotated on every use, **strict** reuse detection (any reuse revokes the session family), 30 days sliding, session 90 days absolute.                                                                                  |
| D7  | Token transport       | Web: refresh token in an `HttpOnly; Secure; SameSite=Strict; Path=/api/auth` cookie, access token in memory, `Authorization: Bearer`. Mobile (`X-Client: mobile`): both in JSON.                                                                             |
| D8  | Google                | Client gets an ID token, backend verifies it (JWKS, `iss`, `aud`, `exp`, `email_verified`), identity keyed by Google `sub`; **auto-link** to an existing verified account when Google is authoritative for the address (section 27).                         |
| D9  | Reset / verify e-mail | Links with the token in the URL fragment; reset 30 min, verify 24 h; single use, hashed; `forgot` always `202`; reset revokes all sessions.                                                                                                                  |
| D10 | E-mail delivery       | `lettre` over SMTP behind a `Mailer` trait. Dev: Mailpit; CI: in-memory; staging before the domain: a project Gmail account; with the domain: Resend. No verification bypass.                                                                                |
| D11 | Rate limiting         | In-memory sliding-window keyed limiter in `identity` (ADR 0021), called at the start of use cases (per IP and per e-mail/user). Client IP from `X-Real-IP` only when the peer is a trusted proxy.                                                            |
| D12 | Errors                | `kernel::AppError` gains `EmailNotVerified`, `AccountSuspended` and `RateLimited { retry_after_secs }` (adds `Retry-After`).                                                                                                                                 |
| D13 | Actor                 | Lazy resolution: `services/api` attaches an `ActorResolver`; the kernel extractors `Actor` / `Option<Actor>` resolve only when a handler asks. Protected routes are marked in OpenAPI and tested.                                                            |
| D14 | WebSocket             | Single-use 30-second ticket from `POST /api/auth/ws-ticket`, connect with `/ws?ticket=…`, redeemed before the upgrade.                                                                                                                                       |
| D15 | Privacy               | Six sections: `Scope::{Profile, Diary, Reviews, Lists, Watchlist, Stats}`, each `public` / `matches_only` / `private`; the effective level is the stricter of the section and `Profile`. Plus the one-way "Use my ratings for film twins" switch (FR-02.12). |
| D16 | Kernel                | All kernel changes of this design land in one part; afterwards the kernel changes only through an ADR (new `DomainEvent` variants and id types stay free).                                                                                                   |
| D17 | Account deletion      | Immediate hard delete of `identity.users`; `ON DELETE CASCADE` removes the user's data everywhere; records about other people keep a name snapshot with `SET NULL`; Admins cannot delete themselves (ADR 0020).                                              |
| D18 | First Admin           | Operator runs `yarn admin:grant <email>` (`services/api --bin grant_admin`) on the server; idempotent; verified e-mail required; no HTTP route grants Admin except an Admin's (ADR 0021).                                                                    |
| D19 | Web hand-off code     | The app gets a single-use 60-second code (Bearer) and opens `/stats#code=…`; the web page redeems it for a new web session. Hashed, in memory, never logged (ADR 0021).                                                                                      |

## 5. Data model (schema `identity`)

Migrations are named `<UTC timestamp>_identity_<description>.sql` (see `db/CLAUDE.md`). Primary
keys are UUIDv7 generated in Rust. All times are `timestamptz`. The session that creates each
table is in the last column.

| Table                   | Columns (main)                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | Created by        |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------- |
| `users`                 | `id uuid PK`, `email citext UNIQUE NOT NULL`, `username citext UNIQUE NOT NULL`, `password_hash text NULL` (null for Google-only accounts), `role identity.role NOT NULL DEFAULT 'user'`, `email_verified_at`, `created_at`, `updated_at`; `country text NOT NULL DEFAULT 'TR'` (`CHECK ~ '^[A-Z]{2}$'`, #75)                                                                                                                                                                  | auth-core         |
| `sessions`              | `id uuid PK` (= JWT `sid`, the refresh "family"), `user_id → users ON DELETE CASCADE`, `created_at`, `last_used_at`, `expires_at` (created + 90 d), `revoked_at NULL`, `revoked_reason text NULL`, `user_agent text NULL`                                                                                                                                                                                                                                                      | auth-core         |
| `refresh_tokens`        | `id uuid PK`, `session_id → sessions ON DELETE CASCADE`, `token_hash bytea UNIQUE`, `created_at`, `expires_at`, `used_at NULL`, `replaced_by uuid NULL`                                                                                                                                                                                                                                                                                                                        | auth-core         |
| `email_tokens`          | `id uuid PK`, `user_id → users ON DELETE CASCADE`, `kind identity.email_token_kind` (`verify_email`, `reset_password`), `token_hash bytea UNIQUE`, `created_at`, `expires_at`, `used_at NULL`                                                                                                                                                                                                                                                                                  | auth-core         |
| `suspensions`           | `id uuid PK`, `user_id → users ON DELETE CASCADE`, `reason text`, `suspended_by → users ON DELETE SET NULL NULL`, `suspended_by_name text NULL`, `starts_at`, `ends_at NULL` (null = indefinite), `lifted_at NULL`, `lifted_by → users ON DELETE SET NULL NULL`, `lifted_by_name text NULL`; admin-api adds `origin` (`moderation_queue` / `admin_panel`) and `suspended_by_role` (both `NULL` on older rows), and `lift_reason` (`NULL` on lifts before it, only with a lift) | auth-core (table) |
| `oauth_identities`      | `provider text`, `subject text`, `user_id → users ON DELETE CASCADE`, `email citext`, `created_at`; `PRIMARY KEY (provider, subject)`, `UNIQUE (user_id, provider)`                                                                                                                                                                                                                                                                                                            | auth-google       |
| `passkeys`              | `id uuid PK`, `user_id → users ON DELETE CASCADE`, `credential_id bytea UNIQUE`, `passkey jsonb` (webauthn-rs `Passkey`), `name text`, `created_at`, `last_used_at`                                                                                                                                                                                                                                                                                                            | auth-passkey      |
| `webauthn_challenges`   | `id uuid PK`, `user_id NULL`, `kind text` (`register`/`login`), `state jsonb`, `expires_at` (5 min)                                                                                                                                                                                                                                                                                                                                                                            | auth-passkey      |
| `privacy_settings`      | `user_id PK → users ON DELETE CASCADE`, one `identity.privacy_level` column per `Scope` (`profile`, `diary`, `reviews`, `lists`, `watchlist`, `stats`), default `public`; `use_ratings_for_twins boolean NOT NULL DEFAULT true` (FR-02.12); partial index on `user_id` where the switch is off (`twin_opt_outs`); no row = all defaults                                                                                                                                        | authz-policy      |
| `blocks`                | `blocker`, `blocked` (both `→ users ON DELETE CASCADE`), `created_at`; `PRIMARY KEY (blocker, blocked)`, `CHECK (blocker <> blocked)`, index on `blocked`                                                                                                                                                                                                                                                                                                                      | authz-policy      |
| `role_changes`          | audit of role changes: `user_id → users ON DELETE CASCADE`, `old_role`, `new_role`, `changed_by → users ON DELETE SET NULL NULL` (null = the operator's `grant_admin`), `changed_by_name text NULL`, `changed_at`; `CHECK (old_role <> new_role)`, index `(user_id, changed_at DESC)`                                                                                                                                                                                          | admin-api         |
| `verification_requests` | owned by T-03 (@Ysk18), designed there (#66). Its follow-up adds the FKs: `user_id` CASCADE; `decided_by` / `revoked_by` `SET NULL` with name snapshots                                                                                                                                                                                                                                                                                                                        | T-03              |
| `reports`               | **not in identity**: `moderation.reports` (#40). Moderation's report snapshots keep the author's name and use `SET NULL` (section 6.1)                                                                                                                                                                                                                                                                                                                                         | moderation        |

Types: `CREATE TYPE identity.role AS ENUM ('user', 'moderator', 'admin')`,
`identity.email_token_kind AS ENUM ('verify_email', 'reset_password')`,
`identity.privacy_level AS ENUM ('public', 'matches_only', 'private')` (authz-policy).

Indexes the queries need: `sessions(user_id)`, `refresh_tokens(session_id)`,
`email_tokens(user_id, kind)`, `suspensions(user_id) WHERE lifted_at IS NULL`,
`users(created_at) WHERE email_verified_at IS NULL` (cleanup job).

**Foreign keys** (`db/CLAUDE.md`, #63; account deletion, section 6.1). Every identity migration
follows these rules, because a migration on `develop` can never be edited later:

- A column that holds the user's own data (`user_id`, `session_id`) is `ON DELETE CASCADE`.
- A column that records what a user did to **someone else** (`suspended_by`, `lifted_by`,
  `changed_by`, #66's `decided_by` / `revoked_by`) is nullable, `ON DELETE SET NULL`, and has a
  `<column>_name text` snapshot of the username at that moment, so the record reads
  "<name> (deleted)" after the account is gone.
- Every FK column has an index (partial is fine), unless it is the first column of an existing
  index or primary key. Deleting a user looks up every row that points at it.
- Functions (none planned) use `SET search_path = ''` and schema-qualified names.

"Active suspension" means `lifted_at IS NULL AND starts_at <= now() AND (ends_at IS NULL OR
ends_at > now())`.

**Not stored in the database** _(designer's call)_: WebSocket tickets, web hand-off codes and
rate-limit counters (in memory, single instance), client IP addresses (not needed; avoids
storing personal data).

## 6. Accounts, passwords and verification

**E-mail** (D1): trimmed, at most 254 characters, exactly one `@`, non-empty local part, domain
containing a dot, no whitespace. Stored as entered (citext compares case-insensitively). A pure
function in `domain.rs`, no extra crate _(designer's call)_.

**Username** (D1): 3–30 characters of `[a-z0-9_]`, stored lowercase. Reserved names are
rejected: `admin`, `administrator`, `api`, `auth`, `me`, `mod`, `moderator`, `root`, `settings`,
`solaris`, `support`, `system`, `www` (list in `domain.rs`). Changing it is allowed at any time
(rate limited); the old name is free immediately and is not redirected. Other areas must never
store usernames as references.

**Country** (FR-05.10, issue #75): the country of "Where to watch", stored on the account as
an ISO 3166-1 alpha-2 code, `TR` for every new account. It is set **only in the settings**
(`PATCH /api/users/me/country`); register and Google sign-up take no country. The input is
trimmed and upper-cased, then must be one of a short list to start with (`SUPPORTED_COUNTRIES`
in `domain.rs`: DE, ES, FR, GB, IT, NL, TR, US; decided on #86); anything else is
`422 validation`. Adding a country is one line there. `Me.country` carries it to
both clients, which pass it to `GET /api/films/{id}?country=` (catalog film API spec §2.3,
§4); catalog never calls identity. Guests have no country: their client sends `TR`
(UC-05.1 A4). Changing it is not rate limited (#86).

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
  address the "attempt" mail (E-02, section 13): "someone tried to sign up with your e-mail; if
  it was you, log in or reset your password". The response does not reveal anything. The notice
  shares the resend budget of that e-mail address (3 per hour, silent), so registering with
  someone's address cannot flood their inbox _(designer's call)_.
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

### 6.1 Account deletion (FR-01.19, UC-01.6; ADR 0020)

Decided on #57: deletion is **immediate and complete**. There is no grace period, no "deleted"
flag and no clean-up event.

- **Route:** `DELETE /api/auth/account` (Bearer) with `DeleteAccountRequest { password?: string,
google_id_token?: string }` → `204`, and the refresh cookie is cleared. (Until auth-google the
  second field was `username`; it is still accepted and ignored, marked deprecated in the contract,
  until every client is past this change.)
- **Order of checks:**
  1. Rate limit `AccountDeletePerUser` (5 attempts per 15 minutes per user, #67). Every attempt
     counts, successful or not.
  2. An account with the Admin role → `409 conflict` ("an Admin account cannot be deleted;
     another Admin must remove the role first"). This comes before the confirmation, as in UC-01.6
     E2.
  3. Confirmation:
     - An account with a password needs `password`, verified with argon2id (`spawn_blocking`).
     - An account without one (Google-only) needs `google_id_token`: a valid Google ID token
       (section 8.3) whose `sub` is the Google account linked to this user, issued (`iat`) at most
       10 minutes ago. The client gets it by signing in with Google again. Google not configured
       → `422` ("Google is not available; set a password first").
     - A missing or wrong value → `422 validation` ("wrong password" / "couldn't confirm with
       Google").
     - **Residual risk closed by auth-google (section 27):** the username used to confirm a
       Google-only account, and it is public, so a stolen access token was enough. Now a stolen
       access token alone deletes nothing. FR-01.19's wording ("confirms with the password, or
       with Google for an account without one") needs the same change in the requirements:
       _needs Emre's confirmation_.
     - Why not `401`: the request itself is authenticated (valid Bearer token); only the typed
       confirmation is wrong, which is a validation error _(designer's call)_. (Password change
       keeps `401` for a wrong current password, as designed; `api()` never refreshes or
       retries `/api/auth/*`, so neither answer logs the user out. The web's Bearer auth calls
       refresh a token that expires within a minute first; only logout-all and deletion also
       refresh once on `401`, never password change: section 24.)
- **Transaction:**
  - Lock the user row (`FOR UPDATE`) and read the user's live session ids.
  - Run every registered **deletion step** of another area (ADR 0023) on the same connection,
    in registration order. A step still sees all of the user's rows; its writes commit or roll
    back with the deletion.
  - Delete the row with `DELETE FROM identity.users WHERE id = $1 AND role <> 'admin'`, so a
    promotion that races the request cannot delete an Admin. Zero rows → re-read and answer
    `409`.
  - A step's error rolls everything back: `500 internal`, logged as `account deletion step
failed` with the step's name only; the account and its sessions stay, and the user can try
    again.
- **Effects of the delete:**
  - `ON DELETE CASCADE` removes the user's sessions, tokens, suspensions and settings, and their
    data in every other area (each area's FKs to `identity.users`, `db/CLAUDE.md`).
  - Records about other people keep a name snapshot and `SET NULL` (section 5): moderation's
    report snapshots, #66's verification decisions, `suspended_by`, `lifted_by`, `changed_by`.
    They show "<name> (deleted)".
  - The e-mail address and username are free at once.
- **After commit:** publish `SessionsRevoked { user, sessions }`. The hub closes the sockets.
  Then run the steps' `AfterCommit` work (their frames and events), in registration order.
  Open ws tickets and hand-off codes die, because redemption re-checks the session (sections
  11.3, 8.6). Log `account deleted` with the user id only.
- **Other areas (ADR 0023):** most areas need nothing: foreign keys cascade the user's own
  data and keep name snapshots for records about others. A rule that a key cannot express is
  an **`AccountDeletionStep`**: a trait in identity, implemented by the higher area, registered
  in `services/api/src/state.rs` with `IdentityService::with_deletion_step`. Today only chat
  has one: it hands over the rooms the user owned as when the owner leaves (FR-11.7), closes
  the rooms where the user is the last member, and closes the user's private 1:1
  conversations, which then disappear for the other side. Screenings needs none (its design,
  A4). The hourly clean-up of unverified accounts runs no steps: such accounts never logged in.
- **Tests** (`crates/identity/tests/delete_account.rs`):
  - `delete_removes_the_user_and_frees_email_and_username`
  - `delete_publishes_sessions_revoked_and_refresh_fails`
  - `wrong_password_is_validation_and_deletes_nothing`
  - `google_only_account_confirms_with_its_username`
  - `admin_cannot_delete_their_account`
  - `sixth_attempt_in_15_minutes_is_rate_limited`
  - `delete_cascades_to_sessions_tokens_and_suspensions`
  - `suspension_by_a_deleted_admin_keeps_the_name` (`SET NULL` + snapshot)
  - Deletion steps (ADR 0023): `a_step_runs_before_the_row_goes_and_sees_the_user`,
    `a_failing_step_deletes_nothing_answers_500_and_logs_nothing_personal`,
    `a_failing_step_rolls_back_the_writes_of_earlier_steps`,
    `after_commit_work_runs_only_once_the_deletion_committed`,
    `steps_do_not_run_when_the_deletion_is_refused`; chat's step:
    `crates/chat/tests/account_deletion.rs`

### 6.2 First Admin (FR-04.9; ADR 0021)

- **How:** the operator runs `yarn admin:grant <email>` on the server. That is
  `cargo run -p api --bin grant_admin -- <email>`, or the `grant_admin` binary in the API image.
  It needs only `DATABASE_URL` and calls `identity::Operator::new(db).grant_admin(email)`.
- **Outcomes:**
  - A verified account → role `admin`, prints "granted", exit 0.
  - Already an Admin → nothing changes, prints "already an Admin", exit 0.
  - Unknown or unverified e-mail → nothing changes, an error message, exit 1. The operator is
    trusted, so naming the reason is fine here.
- **No HTTP route** grants Admin, except the Admin role change of admin-api (FR-04.3).
  `Operator` is not reachable from any router.
- **Audit:** when admin-api adds `role_changes`, the binary writes a row with
  `changed_by = NULL`, meaning the operator.
- **Development:** the seed already has `admin@solaris.test`. Staging and production (#64) run
  the binary once per database.
- **Tests:** `crates/identity/tests/grant_admin.rs`:
  - `grants_admin_to_a_verified_account`
  - `second_run_changes_nothing`
  - `unknown_or_unverified_email_is_refused`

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
- **Account deletion** ends every session of the user (section 6.1).
- **Every revocation** (logout, logout-all, refresh reuse, password reset/change, account
  deletion) publishes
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
    else e-mail of a verified account, Google authoritative for it
        A->>DB: link (google, sub) to that account
    else e-mail of a verified account, Google not authoritative
        A-->>C: 409 (log in with the e-mail)
    else e-mail of an unverified account
        A->>DB: delete the pending account, create a verified Google account
    else new
        A->>DB: create verified user, generated username, no password
    end
    A->>A: suspended? → 403
    A-->>C: 200 TokenResponse (+ created: bool)
```

How the token is checked (`crates/identity/src/google.rs`, section 27 for the reasons):

- RS256 only, with a key of Google's JWKS (`https://www.googleapis.com/oauth2/v3/certs`) chosen by
  `kid`; the keys are cached for the response's `Cache-Control: max-age` (5 minutes without
  one); an unknown `kid` refetches the keys, at most once a minute (failed fetches count). While
  Google cannot be reached, keys fetched in the last 24 hours keep working.
- `iss` is `accounts.google.com` or `https://accounts.google.com`; `aud` is one of
  `GOOGLE_CLIENT_IDS`; `exp` and `iat` (not in the future) are checked against the service clock
  with 60 seconds of leeway; `email_verified` is `true` (a boolean or the string `"true"`);
  `email` is not empty. Google is **authoritative** for the address when it is a `gmail.com`
  address or `hd` (a Workspace domain) equals its domain; only then does the e-mail auto-link
  to an existing account.
- Every invalid token is `401` on `POST /auth/google`; a failure to fetch the keys is `500`.
- A known `sub` keeps its account; its stored Google address is updated, the account e-mail is
  not. A new account gets a generated username (the e-mail's local part with other characters
  as `_`, then `name2`, `name3`, …, then a random number; section 27) and no password.
- Link (`POST /auth/google/link`) and the deletion confirmation use the same check, but a bad
  token is `422`, never `401` (section 27). Link asks for no password; every new link, and
  every auto-link above, sends the notice e-mail E-05 after commit (section 27,
  [ADR 0027](../../decisions/0027-link-google-without-password.md)).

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
        WS->>H: connect(socket, actor), subscribe Topic::User(actor.id)
        WS->>A: identity.ensure_session_active(&actor)
        alt session revoked / user suspended meanwhile
            WS->>H: disconnect that connection
        end
    end
    Note over H: UserSuspended → all user's sockets, SessionsRevoked → those sessions' sockets closed
```

**The race between redemption and `connect`** (found by @cigdemahmet27 on #58):

- Suppose `SessionsRevoked` or `UserSuspended` is handled after `redeem_ws_ticket` checked the
  session but before `Hub::connect` registered the socket. The hub has nothing to close, and the
  socket stays open.
- **Fix:** the `/ws` handler calls `identity.ensure_session_active(&actor)` **after** `connect`
  and drops the connection on any error.
- An event handled after `connect` closes the socket through the hub. An event handled before
  the re-check makes the re-check fail. So no ordering leaves a revoked socket open.
- `ensure_session_active` is the resolver's query without the JWT: one indexed lookup (section
  11.3).
- **Ownership:** auth-core provides the check and its tests. The `/ws` route is wired by
  @tahacali's realtime follow-up after #58. SEC-05 names the re-check.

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

### 8.6 Mobile → web hand-off code (FR-01.20, #56 Q6; ADR 0021)

The yearly statistics page (FR-08.9) exists only on the web. The app opens it with the user
already logged in:

```mermaid
sequenceDiagram
    participant App as Mobile app
    participant A as API (identity)
    participant B as Browser (web app)
    App->>A: POST /api/auth/web-handoff (Bearer)
    A-->>App: {code, expires_in: 60}
    App->>B: open PUBLIC_BASE_URL/stats#code=…
    B->>B: read code from location.hash, remove it from the address
    B->>A: POST /api/auth/web-handoff/redeem {code} (Origin checked)
    alt unknown / used / expired
        A-->>B: 401 → the page shows "log in first" (W-STATS-01)
    else suspended
        A-->>B: 403 account_suspended
    else ok
        A->>A: new session for that user (like a login)
        A-->>B: 200 TokenResponse + Set-Cookie solaris_refresh
    end
```

- **The code** is 32 random bytes, base64url, single use, valid for 60 seconds. It is kept in
  memory like the ws tickets: the same store type, keyed by its SHA-256, holding the issuing
  `Actor` and its expiry. Redeeming removes it.
- **Redemption** re-checks that the issuing session is alive and the user not suspended. It then
  creates a **new** session, because the browser is another device; the web session never shares
  the app's refresh family.
- **Where the code travels:** only in the URL fragment and a POST body. It never reaches server
  or proxy logs or the `Referer`. It is never logged (SEC-ID-05).
- **Only the app's sessions issue codes** (fixes the known vulnerability of the auth-core
  review, SEC-ID-05; authz-hardening, section 28). Before, any session could issue a code, so a
  stolen 15-minute web access token (XSS) could become a new 90-day web session; the `Origin`
  check stops CSRF only, not a script outside a browser. Now every session records its client
  (`sessions.client`), and a session that is not `mobile` gets `404 not_found`, the answer of
  a missing route, before the limit counts. The browser's own session (from a redeemed code)
  is `web`.
- **Redeem route:**
  - It is for the web only. It answers the web transport (cookie, no `refresh_token` in the
    body) and requires `Origin` = `PUBLIC_BASE_URL`, like a cookie refresh, so a foreign page
    cannot plant a session.
  - Limit: `RefreshPerIp`-style, 30 per minute per IP.
- **Issue route:** Bearer, limit `WebHandoffPerUser`, 10 per minute per user _(designer's
  call)_.
- **Tests** (`crates/identity/tests/web_handoff.rs`, `services/api/tests/auth_http.rs`):
  - `code_redeems_once_into_a_new_session`
  - `code_expires_after_60_seconds`
  - `code_of_a_revoked_session_is_unauthorized`
  - `code_of_a_suspended_user_is_account_suspended`
  - `redeem_from_a_foreign_origin_is_unauthorized`
  - `redeem_sets_the_web_cookie`
  - the no-secrets log test includes the code.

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
                created_at: datetime, country: string }   // country: ISO 3166-1 alpha-2, "TR" by default
WsTicket      { ticket: string, expires_in: 30 }
WebHandoff    { code: string, expires_in: 60 }
DeleteAccountRequest { password?: string, username?: string }
```

Confirmed with the web shell (#46, Q4/Q5):

- The name stays `TokenResponse`, and it carries `user: Me`. `Me.role` is `user` / `moderator` /
  `admin`, so clients keep the role from the token response; `GET /auth/me` gives the same
  shape after a reload.
- `POST /api/auth/refresh` with the cookie and **no body** answers `200 TokenResponse` (new
  cookie). It can also answer `403 account_suspended`, which moves the client to its suspended
  state, not to anonymous.
- The auth error codes are exactly `unauthorized`, `account_suspended`, `email_not_verified`
  and `rate_limited` (plus the generic `validation`, `conflict`, `not_found`). `Retry-After`
  is in whole seconds, rounded up.

### 9.2 Routes

| Route                                                            | Auth                        | Request                                      | Success                                                 | Errors                                                                                                     | Session           |
| ---------------------------------------------------------------- | --------------------------- | -------------------------------------------- | ------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ----------------- |
| `POST /auth/register`                                            | —                           | `{email, username, password}`                | `202`                                                   | `409` username taken, `422`, `429`                                                                         | auth-core         |
| `POST /auth/verify-email`                                        | —                           | `{token}`                                    | `204`                                                   | `422` invalid/expired                                                                                      | auth-core         |
| `POST /auth/verify-email/resend`                                 | —                           | `{email}`                                    | `202` always                                            | `422` malformed e-mail                                                                                     | auth-core         |
| `POST /auth/login`                                               | —                           | `{email, password}`                          | `200 TokenResponse` (+ cookie)                          | `401`, `403 email_not_verified`, `403 account_suspended`, `429`                                            | auth-core         |
| `POST /auth/refresh`                                             | cookie or `{refresh_token}` | —                                            | `200 TokenResponse` (+ cookie)                          | `401`, `403 account_suspended`, `429`                                                                      | auth-core         |
| `POST /auth/logout`                                              | cookie or `{refresh_token}` | —                                            | `204` (clears cookie)                                   | —                                                                                                          | auth-core         |
| `POST /auth/logout-all`                                          | Bearer                      | —                                            | `204`                                                   | `401`                                                                                                      | auth-core         |
| `GET /auth/me`                                                   | Bearer                      | —                                            | `200 Me`                                                | `401`, `403 account_suspended`                                                                             | auth-core         |
| `POST /auth/password/change`                                     | Bearer                      | `{current_password, new_password}`           | `204`                                                   | `401` wrong current password, `422`, `429`                                                                 | auth-core         |
| `PATCH /users/me/username`                                       | Bearer                      | `{username}`                                 | `200 Me`                                                | `409`, `422`, `429`                                                                                        | auth-core         |
| `PATCH /users/me/country`                                        | Bearer                      | `{country}`                                  | `200 Me`                                                | `422`, `429`                                                                                               | identity-requests |
| `POST /auth/ws-ticket`                                           | Bearer                      | —                                            | `200 WsTicket`                                          | `401`, `403`, `429`                                                                                        | auth-core         |
| `DELETE /auth/account`                                           | Bearer                      | `DeleteAccountRequest`                       | `204` (clears cookie)                                   | `401`, `409` Admin, `422` wrong confirmation, `429`                                                        | auth-core         |
| `POST /auth/web-handoff`                                         | Bearer                      | —                                            | `200 WebHandoff`                                        | `401`, `403`, `429`                                                                                        | auth-core         |
| `POST /auth/web-handoff/redeem`                                  | — (Origin checked)          | `{code}`                                     | `200 TokenResponse` + cookie                            | `401` unknown/used/expired, `403 account_suspended`, `429`                                                 | auth-core         |
| `POST /auth/password/forgot`                                     | —                           | `{email}`                                    | `202` always                                            | `422` malformed e-mail                                                                                     | auth-recovery     |
| `POST /auth/password/reset`                                      | —                           | `{token, new_password}`                      | `204`                                                   | `422`, `429`                                                                                               | auth-recovery     |
| `POST /auth/google`                                              | —                           | `{id_token}`                                 | `200 GoogleTokenResponse`                               | `401` invalid token, `403`, `404` not configured, `409`, `429`                                             | auth-google       |
| `POST /auth/google/link`                                         | Bearer                      | `{id_token}` (no password, ADR 0027)         | `204`; E-05 to the account for a new link               | `401`, `404`, `409` linked elsewhere or no password, `422` bad token or another field, `429`               | auth-google       |
| `DELETE /auth/google/link`                                       | Bearer                      | —                                            | `204`                                                   | `401`, `409` no password set, `429`                                                                        | auth-google       |
| `POST /auth/passkeys/register/start` / `…/finish` (§31)          | Bearer                      | — / `{challenge_id, credential, name?}`      | `200 PasskeyChallenge` / `201 PasskeyInfo`              | `401`, `403`, `404` passkeys off, `409` 10 passkeys or already added, `422` bad or expired ceremony, `429` | auth-passkey      |
| `POST /auth/passkeys/login/start` / `…/finish` (§31)             | —                           | — / `{challenge_id, credential}`             | `200 PasskeyChallenge` / `200 TokenResponse` (+ cookie) | `401` passkey didn't work, `403 account_suspended`, `404` passkeys off, `422`, `429`                       | auth-passkey      |
| `GET /auth/passkeys`, `PATCH`/`DELETE /auth/passkeys/{id}` (§31) | Bearer                      | — / `{name}` / —                             | `200 [PasskeyInfo]` / `200 PasskeyInfo` / `204`         | `401`, `403`, `404`, `422`, `429`                                                                          | auth-passkey      |
| `GET /admin/users`                                               | Bearer, Admin               | `?q&role&verified&status&sort&page&per_page` | `200 UserPage`                                          | `401`, `403`, `422`                                                                                        | admin-api         |
| `GET /admin/users/{id}`                                          | Bearer, Admin               | —                                            | `200 AdminUserDetail`                                   | `401`, `403`, `404`                                                                                        | admin-api         |
| `PUT /admin/users/{id}/role`                                     | Bearer, Admin               | `{role}`                                     | `204`                                                   | `401`, `403` own role, `404`, `409` staff for a suspended user, `422`, `429`                               | admin-api         |
| `POST /admin/users/{id}/suspension`                              | Bearer, Admin               | `{reason, ends_at}` (`null`: until lifted)   | `204`                                                   | `401`, `403` oneself or staff, `404`, `409` already, `422`, `429`                                          | admin-api         |
| `DELETE /admin/users/{id}/suspension`                            | Bearer, Admin               | `{reason}`                                   | `204`                                                   | `401`, `403`, `404`, `409` not suspended, `422`, `429`                                                     | admin-api         |
| `GET /admin/users/{id}/history`                                  | Bearer, Admin               | `?page`                                      | `200 HistoryPage`                                       | `401`, `403`, `404`, `422`                                                                                 | admin-api         |
| `GET /admin/statistics`                                          | Bearer, Admin               | —                                            | `200 PlatformStatistics`                                | `401`, `403`, `500` a count failed                                                                         | admin-api         |

Every `/admin/*` route checks the Admin role before it reads the path, the query or the body,
so a guest gets `401` and anyone else `403` whatever they send (section 29). The verification
admin routes (`/admin/verification/*`, `/admin/users/{id}/revoke-verification`) are T-03's.

Malformed e-mails get `422` even on the "always 202" routes: that reveals nothing about
accounts. A malformed body (missing field, invalid JSON, no `Content-Type`) is `422 validation`
in the error contract on every route (`kernel::JsonBody`, ADR 0022).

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
after every revocation (logout, logout-all, refresh reuse, password reset and change, account
deletion). `SessionId` and this variant are also in #58 and #60 (approved): auth-core adds them
byte-identical to #58, so whichever lands first, the other merges cleanly. Listener:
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

### 11.2 `AccessPolicy` (final rules since authz-policy)

```rust
// identity::AccessPolicy — cheap to clone; get it with identity_service.policy()
pub enum Scope { Profile, Diary, Reviews, Lists, Watchlist, Stats }   // six sections (FR-02.3, #56 Q18/Q25)
pub enum PrivacyLevel { Public, MatchesOnly, Private }

impl AccessPolicy {
    /// Ok, or NotFound when `viewer` may not see `owner`'s content in `scope` (never Forbidden).
    pub async fn ensure_can_view(&self, viewer: Option<&Actor>, owner: UserId, scope: Scope) -> Result<(), AppError>;
    /// Batch form for lists and feeds: the subset of `owners` that `viewer` may see.
    pub async fn visible_owners(&self, viewer: Option<&Actor>, owners: &[UserId], scope: Scope) -> Result<HashSet<UserId>, AppError>;
    /// Moderation and admin tools only: staff see every existing user's content (NotFound for
    /// an unknown user); anyone else gets exactly ensure_can_view (authz-policy, FR-02.4).
    pub async fn ensure_can_view_in_tools(&self, viewer: &Actor, owner: UserId, scope: Scope) -> Result<(), AppError>;
    /// Blocked in either direction.
    pub async fn is_blocked(&self, a: UserId, b: UserId) -> Result<bool, AppError>;
    /// NotFound when blocked in either direction (DMs, invites, room joins).
    pub async fn ensure_not_blocked(&self, a: UserId, b: UserId) -> Result<(), AppError>;
    /// Everyone `user` blocked or is blocked by, to filter lists in the caller's own SQL.
    pub async fn blocked_with(&self, user: UserId) -> Result<HashSet<UserId>, AppError>;
    pub async fn is_suspended(&self, user: UserId) -> Result<bool, AppError>;
    /// Users who turned off "Use my ratings for film twins" (FR-02.12). recommender leaves them
    /// out of everyone else's twin lists, suggestions and shared favorites (its `skip` filter),
    /// but still computes their own.
    pub async fn twin_opt_outs(&self) -> Result<HashSet<UserId>, AppError>;
}
```

**"Use my ratings for film twins"** (FR-02.12, #44, #49, #56 Q25; built by authz-policy):

- The setting is stored in identity next to the privacy levels:
  `privacy_settings.use_ratings_for_twins`, default `true`.
- It is changed on the Privacy screen through authz-policy's privacy route.
- It is **one-way**. While it is off:
  - the user is missing from other users' twin lists, match suggestions and shared favorites;
  - the user keeps their own twin list and recommendations.
- recommender asks identity, as it does for blocks: per request,
  `skip = blocked_with(me) ∪ twin_opt_outs()`. It never stores the setting.
- Turning the setting on again shows the user again after the next recomputation (FR-09.1).
- auth-core ships the signature returning an empty set; authz-policy makes it real (section 19).

**Rules (final, authz-policy; `crates/identity/tests/policy_table.rs` checks every owner × scope
× viewer combination against an oracle, R-03):**

1. A user always sees their own content.
2. Staff (Moderator, Admin) see every existing user's content **only in the moderation and
   admin tools** (the queue, moderation's content sources, admin screens), through
   `ensure_can_view_in_tools`. Browsing the site they follow rules 3–5 like anyone (FR-02.4;
   decision of 2026-12-03, replacing the draft "staff see everything").
3. Content of a suspended user is hidden from everyone but the owner (staff: rule 2).
4. A block in either direction hides everything (`NotFound`), whatever the level.
5. Effective level = the stricter of the section's level and the `Profile` level. `public`:
   everyone including guests; `matches_only`: the owner and users mutually matched with them
   (`RelationshipLookup`, recommender's `MatchLookup`); a guest is never matched; `private`:
   the owner only.
6. Defaults: every section `public`, "Use my ratings for film twins" on _(designer's call:
   matching and discovery need data)_.

`ensure_can_view` and `visible_owners` share one query (`store::policy::owner_facts`:
suspension, block with the viewer, both levels) and one decision (`domain::access`), so the
single and the batch form cannot disagree (`visible_owners_matches_ensure_can_view`). The match
lookup is asked once per call, only for the `matches_only` owners
(`RelationshipLookup::matched_among`); its error propagates (`500`), it never turns into
"visible". Accepted residual (2026-12-03): a hidden owner (block, suspension, `private`) costs
no lookup, a `matches_only` owner one; the timing difference is not practical to exploit.

**Blocking never reveals a block:** `PUT /api/users/me/blocks/{user_id}` answers `204` for any
verified account other than the caller, whatever it is to them, and stores the caller's own
direction; only an unknown or unverified account is `404` (section 25).

**Wiring `RelationshipLookup`** (authz-policy): `recommender` is built after `identity` in
`state.rs`, so identity holds the lookup in a late-bound slot (`OnceLock`, shared by every clone
of `IdentityService`) that `state.rs` fills with `identity.bind_relationships(Arc::new(
recommender.match_lookup()))`. `MatchLookup` holds only the pool, so no reference cycle once
recommender holds identity (#94). Until bound, `matches_only` behaves like `private` (fails
closed). A second bind is ignored and logged.

### 11.3 WebSocket ticket

```rust
impl IdentityService {
    /// Single use, 30 s. Errors: Unauthorized (unknown/used/expired), AccountSuspended.
    pub async fn redeem_ws_ticket(&self, ticket: &str) -> Result<Actor, AppError>;
    /// Ok while `actor.session` is alive and the user is not suspended; one indexed query.
    /// Errors: Unauthorized (revoked, expired or deleted), AccountSuspended. `/ws` calls it right
    /// after `Hub::connect` (section 8.4).
    pub async fn ensure_session_active(&self, actor: &Actor) -> Result<(), AppError>;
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
needs to send e-mail it moves under the closed-kernel rule (ADR 0016). Sender, templates and the
outage behaviour: section 13.

### 11.5 Rate limiter for other crates

Other areas need limits soon: verification `apply` (#66), reports (moderation), chat messages.
They reuse identity's limiter instead of writing their own (section 12):

```rust
// identity (public)
pub struct Quota;                       // Quota::per_minute(n), ::per_hour(n), ::per_day(n), ::new(n, Duration)
pub struct KeyedLimit;                  // one rule: a quota per key
impl KeyedLimit {
    pub fn new(name: &'static str, quota: Quota) -> Self;   // `name` appears in refusal logs
    /// Counts one attempt for `key`; over the quota → AppError::RateLimited { retry_after_secs }.
    pub fn check(&self, key: &str) -> Result<(), AppError>;
    /// Checks without counting and without storing the key.
    pub fn peek(&self, key: &str) -> Result<(), AppError>;
    /// Gives back the newest counted attempt (rules where only failures count: `check` before
    /// the attempt, `refund` after a success; peek-then-check overshoots under concurrency).
    pub fn refund(&self, key: &str);
    /// Drops keys idle longer than the quota period; call it from the crate's hourly job.
    pub fn retain_recent(&self);
}
pub struct ClientIp(pub IpAddr);        // extractor usable with any router state
```

- A crate keeps its `KeyedLimit`s in its service, keyed by `UserId` (`actor.id.to_string()`)
  or by IP, and calls `check` at the start of the use case.
- `ClientIp` reads the trusted-proxy list from a request extension that `services/api` adds to
  `/api`, so it works in every crate's router, not only identity's.
- Limits are part of the requirement (`#67`, FR-02.9); put the numbers in the crate's spec.

### 11.6 Test helpers (`identity::testing`, feature `test-util`)

recommender (#44) and chat (#60) have ignored tests waiting for these:

```rust
pub fn test_service(db: PgPool) -> (IdentityService, Arc<MemoryMailer>);   // random secret, MemoryMailer
pub fn service_with_mailer(db: PgPool, mailer: Arc<MemoryMailer>) -> IdentityService; // set_down(true) = mail outage
pub fn test_config() -> IdentityConfig;
pub struct FixedClock;                                                            // svc.with_clock(Arc::new(clock)); clock.advance(secs)
pub fn subscribe(svc: &IdentityService) -> broadcast::Receiver<DomainEvent>;
pub async fn register_and_verify(svc: &IdentityService, mailer: &MemoryMailer,
                                 email: &str, username: &str, password: &str) -> UserId;
pub async fn log_in(svc: &IdentityService, email: &str, password: &str) -> Actor;  // a real session
pub fn link_token(mail: &Mail) -> String;                                         // text after "#token="
pub async fn suspend(db: &PgPool, user: UserId);                                  // until authz/admin add the route
pub async fn set_role(db: &PgPool, user: UserId, role: Role);
pub async fn block(db: &PgPool, blocker: UserId, blocked: UserId);               // authz-policy
pub async fn set_privacy(db: &PgPool, user: UserId, scope: Scope, level: PrivacyLevel);
pub async fn opt_out_of_twins(db: &PgPool, user: UserId);
pub struct Matches;   // RelationshipLookup: svc.bind_relationships(Arc::new(m.clone())); m.add(a, b)
```

Other crates add `identity = { workspace = true, features = ["test-util"] }` under
`[dev-dependencies]`.

## 12. Rate limiting and client IP (D11)

**Limiter:** `identity::RateLimiter` holds one `KeyedLimit` per rule: an in-memory sliding
window (the timestamps of the last attempts per key; ADR 0021 explains why not `governor`). A use
case calls `limits.check(Rule::LoginPerIp, ip)?` at its start; on refusal it returns
`AppError::RateLimited { retry_after_secs }` (rounded up). Keys are normalised (lowercased
e-mail); only a well-formed e-mail becomes a key, and `peek` never stores one, so junk input
cannot grow memory. The hourly job calls `retain_recent()` to drop idle keys.

| Rule                           | Key           | Limit                                                                                                                                                     |
| ------------------------------ | ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| login per IP                   | IP            | 10 / minute                                                                                                                                               |
| login failures per e-mail      | e-mail        | 5 failed attempts / 15 minutes (counted before verifying, refunded after correct credentials; only failures consume) — throttles, never locks the account |
| register                       | IP            | 5 / hour                                                                                                                                                  |
| forgot / resend                | e-mail and IP | 3 / hour per e-mail, 10 / hour per IP, a separate budget each; over the limit still `202`, nothing is sent                                                |
| password reset                 | IP            | 30 / minute (auth-recovery, section 22)                                                                                                                   |
| refresh, google, passkey login | IP            | 30 / minute                                                                                                                                               |
| web hand-off redeem            | IP            | 30 / minute                                                                                                                                               |
| WebSocket ticket               | user          | 30 / minute (review of auth-core)                                                                                                                         |
| web hand-off issue             | user          | 10 / minute _(designer's call)_                                                                                                                           |
| "attempt" notice (E-02)        | e-mail        | shares the resend budget, 3 / hour, silent                                                                                                                |
| password change                | user          | 5 / 15 minutes                                                                                                                                            |
| username change                | user          | 5 / day                                                                                                                                                   |
| account deletion               | user          | 5 attempts / 15 minutes (#67)                                                                                                                             |
| Google link and unlink         | user          | 10 / hour, both together (auth-google)                                                                                                                    |

**Limits for every request** (authz-hardening, section 28, ADR 0028): on top of the rules above,
`services/api` gives every client IP a budget of 1200 requests a minute for all of `/api` and the
`/ws` upgrade (IPv6 per /64), limits request bodies to 64 KiB (`413`) and ends a request after 30 s
(`503`). The per-route rules stay as they are.

**Client IP:** Caddy sets `header_up X-Real-IP {remote_host}` on `/api/*` and `/ws`, which
overwrites any value the client sent. The API reads `X-Real-IP` only when the TCP peer
(`ConnectInfo<SocketAddr>`, so `main.rs` serves with `into_make_service_with_connect_info`) is
inside `TRUSTED_PROXIES`; otherwise it uses the peer address. `X-Forwarded-For` is never read.
`identity::ClientIp` is the extractor for this. In tests without `ConnectInfo` it falls back to
`127.0.0.1`. The limiter types are public for other crates (section 11.5).

## 13. E-mail delivery (D10)

| Environment                       | Transport                                                            | Notes                                                                                 |
| --------------------------------- | -------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| Dev container                     | Mailpit `axllent/mailpit:v1.33.0`, `SMTP_URL=smtp://mailpit:1025`    | New compose service, no bind mount; inbox UI at http://localhost:8025                 |
| Tests / CI                        | `MemoryMailer`                                                       | Test helper `register_and_verify(...)` pulls the token out of the captured mail       |
| Staging before the domain         | Project Gmail account + app password, `smtps://…@smtp.gmail.com:465` | ~500 mails/day, sender is the Gmail address                                           |
| Production / demo with the domain | Resend over SMTP                                                     | Verify the domain, add SPF/DKIM/DMARC records, change `SMTP_URL` and `MAIL_FROM` only |

Mails are sent from a spawned task after the transaction commits. Every mail has a plain-text
and an HTML body.

**When the mail service fails (NFR-37):**

- The request that sent the mail is answered exactly as usual: `202` with the same shape for
  register / resend / forgot, `204` for password change.
- `SmtpMailer::send` hands the message to a spawned task and returns at once, so an outage
  never shows in the response or its timing.
- The failure is logged at `warn` with the template id and the recipient's **domain** only,
  never the link, token, address or body.
- The user can ask for a new link (resend, forgot) once the service is back.
- **Tests:**
  - `register_answers_202_when_the_mail_service_is_down`: a `Mailer` that always fails, plus a
    log assertion that the token does not appear.
  - `resend_works_after_the_mail_service_is_back`.

**Templates** (#56, design E-01 to E-05; texts in `design/copy.md`, files in
`design/email/{verify,attempt,reset,changed,google-linked}.{html,txt}`):

| Id   | Template        | Subject                                      | Sent by                                                                      | Placeholders                                                        |
| ---- | --------------- | -------------------------------------------- | ---------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| E-01 | `verify`        | Verify your Solaris e-mail                   | register (new or replacing a pending account), resend                        | `username`, `action_url`, `expires_in` ("24 hours")                 |
| E-02 | `attempt`       | Someone tried to sign up with your e-mail    | register with the e-mail of a **verified** account                           | `username`, `login_url`, `reset_url`                                |
| E-03 | `reset`         | Reset your Solaris password                  | forgot (auth-recovery)                                                       | `username`, `action_url`, `expires_in` ("30 minutes")               |
| E-04 | `changed`       | Your Solaris password was changed            | password change (auth-core), password reset (auth-recovery)                  | `username`, `changed_at`, `reset_url`                               |
| E-05 | `google-linked` | Google was connected to your Solaris account | a new Google link: link, auto-link at Google sign-in (auth-google, ADR 0027) | `username`, `google_email`, `linked_at`, `account_url`, `reset_url` |

- **Sender:** display name **"Solaris Team"**, address from `MAIL_FROM` (#56 Q16).
- **No support line:** `{{support_text}}` is removed (#56 Q17). The security mails keep their "if
  this wasn't you, reset your password" step.
- **`{{changed_at}}`** (and E-05's `{{linked_at}}`) is Europe/Istanbul time with the zone, for example "19 Nov 2026, 14:05
  (Istanbul time, UTC+3)" (#56 Q26). Istanbul has no daylight saving time, so a fixed `UtcOffset`
  of +3 with `time` is enough; no time-zone database.
- **Escaping:** values are HTML-escaped in the HTML body. Only the username is user-chosen, and
  it matches `[a-z0-9_]`, so this is defence in depth.
- **The templates are copied into the crate** (`crates/identity/src/mail/templates/`), so the
  crate builds on its own. A unit test checks that every placeholder is filled. When `design/`
  changes a text, the same PR updates the copy _(designer's call)_.
- **Links:** `action_url` is the verify or reset link below. `login_url` =
  `{PUBLIC_BASE_URL}/login`. `reset_url` = `{PUBLIC_BASE_URL}/forgot-password` (the page that asks
  for a reset link). `account_url` = `{PUBLIC_BASE_URL}/settings/account` (E-05). auth-web builds
  these pages under these paths.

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

| Variable                    | Required | Dev value                                 | Notes                                                                                                                                       |
| --------------------------- | -------- | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `JWT_SECRET`                | yes      | a dev-only constant in compose            | **Secret.** At least 32 bytes; shorter → refuse to start.                                                                                   |
| `PUBLIC_BASE_URL`           | yes      | `http://localhost:8080`                   | Links in mails, `Origin` check, WebAuthn RP ID and origin.                                                                                  |
| `SMTP_URL`                  | yes      | `smtp://mailpit:1025`                     | **Secret** in production (contains the password).                                                                                           |
| `MAIL_FROM`                 | yes      | `no-reply@solaris.test`                   | A bare address; the display name "Solaris Team" is added by the code (#56 Q16). The project Gmail address until the domain.                 |
| `GOOGLE_CLIENT_IDS`         | no       | the web and iOS ids (compose)             | Comma-separated client ids (not secret): web and iOS. Android uses the web id. Unset → Google off (`404`), startup warning.                 |
| `TRUSTED_PROXIES`           | no       | `10.0.0.0/8,172.16.0.0/12,192.168.0.0/16` | CIDRs whose `X-Real-IP` is trusted. Unset → trust none. Production: the compose network, `172.30.0.0/24` (Caddy runs in its own container). |
| `API_RATE_LIMIT_PER_MINUTE` | no       | unset (1200)                              | Requests a minute per client IP, `/api` and `/ws` together (section 28).                                                                    |
| `API_MAX_BODY_BYTES`        | no       | unset (65536)                             | Largest request body; a route's own limit wins (section 28).                                                                                |
| `API_REQUEST_TIMEOUT_SECS`  | no       | unset (30)                                | Longest time one request may take (section 28).                                                                                             |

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

1. _(Closed by #40: reports live in `moderation` (`moderation.reports`, `POST /api/reports`).
   identity offers only `AccessPolicy` and suspension; moderation's report snapshots keep the
   author's name with `SET NULL` (section 6.1).)_
2. _(Closed by admin-api, ADR 0026: option (b). Each owning crate implements
   `identity::StatsSource` with a pool-only struct, registered in `state.rs` with
   `AdminService::with_stats_source`; `GET /api/admin/statistics` stays in identity's admin
   router. Section 29.)_
3. _(Closed by #56 Q18/Q25 and FR-02.3: six sections, `Scope::Watchlist` added.)_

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
| Token leakage in URLs                          | Mail links carry the token in the fragment; `/ws` uses a 30-second single-use ticket, not the access token; the web hand-off code travels only in the fragment and a POST body          |
| A01 Privilege escalation to Admin              | No route grants Admin except an Admin's; the first Admin comes from the operator's `grant_admin` on the server                                                                          |
| A07 Account deletion with a stolen token       | Deletion needs the password (or username for Google-only accounts), is rate limited, and an Admin cannot delete their account                                                           |
| A07 Google link with a stolen token            | Link asks for no password; every new link (and auto-link) e-mails the owner E-05, who disconnects Google and changes the password (ADR 0027, accepted residual)                         |
| A09 Evidence lost when an account is deleted   | Records about other people keep a name snapshot with `SET NULL` instead of cascading                                                                                                    |
| Revoked session keeps a socket (race)          | `/ws` re-checks the session after `Hub::connect`                                                                                                                                        |
| Mail outage                                    | Same `202`; failure logged without the link; the user can ask again (NFR-37)                                                                                                            |

`docs/security.md` is the presentable register of these measures with their tests.

## 18. Testing requirements

- **Pure rules (`domain.rs`):** e-mail, username, reserved names, password policy (length,
  zxcvbn with user inputs), token expiry arithmetic, effective privacy level.
- **Use cases (`crates/identity/tests/`, `#[sqlx::test]`):** register (all four branches),
  verify (ok, expired, reused), login (ok, wrong password, unknown e-mail, unverified,
  suspended), refresh (rotation, reuse revokes family, expired, absolute expiry, suspended),
  logout, logout-all, password change keeps the current session only, username change,
  ws ticket (single use, expiry), `ensure_session_active`, resolver (revoked session,
  suspended, role change takes effect), cleanup job, account deletion (section 6.1), first
  Admin (section 6.2), web hand-off code (section 8.6), mail outage (section 13).
- **Migrations:** a test proves that deleting a user cascades to every identity table holding
  their data and sets the `*_by` columns of other people's records to `NULL` with the name kept.
- **HTTP (`services/api/tests/`):** cookie attributes, `X-Client: mobile` body tokens,
  `Origin` check on cookie refresh, error JSON shapes, `Retry-After`, the protected-routes test
  (section 10.3).
- **Logging:** a test captures `tracing` output during register/login/reset and asserts the
  password and token do not appear.
- Each test that proves a security measure is listed next to it in `docs/security.md`.

## 19. Sessions

| Session       | Builds                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| auth-core     | kernel changes; identity migrations (deletion-ready FKs); register/verify/login/refresh/logout/me/password change/username; **account deletion**; Mailer + templates + Mailpit; reusable `KeyedLimit`, `ClientIp`, `TRUSTED_PROXIES`, Caddy `X-Real-IP`; Actor resolver; ws ticket + `ensure_session_active`; **web hand-off code**; first `AccessPolicy` (incl. `twin_opt_outs` signature); `identity::testing`; protected-routes test; seed; **`grant_admin` binary** |
| auth-recovery | **done:** password forgot/reset (with their limits) and the deferred auth-core minors (section 22)                                                                                                                                                                                                                                                                                                                                                                      |
| auth-google   | Google ID token verification, auto-linking, link/unlink, `GOOGLE_CLIENT_IDS`; Google re-auth to confirm deleting a Google-only account (section 6.1)                                                                                                                                                                                                                                                                                                                    |
| auth-passkey  | **done (section 31):** webauthn-rs 0.6 registration, discoverable login, list, rename and delete on the web (mobile after the domain)                                                                                                                                                                                                                                                                                                                                   |

Rate limiting is part of auth-core _(designer's call, from the builder check)_: no auth route
reaches `develop` without its limits.

**Not in the implementation plan of this spec** (separate sessions, each with its own plan, all
owned by @eemreyazc unless noted):

| Session              | Builds                                                                                                                                                                                                                                                                                     |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `auth-web`           | login, register, verify-email, forgot/reset-password (`/login`, `/forgot-password`, `/reset-password`, `/verify-email`) and account settings pages incl. **Delete account**; the `/stats#code=` exchange on the web; the web refresh logic itself is in @cigdemahmet27's API client        |
| `auth-mobile`        | the same screens in Flutter after the Flutter shell, incl. Delete account and opening `/stats` with a hand-off code                                                                                                                                                                        |
| `authz-policy`       | T-02: blocks, privacy settings (six sections incl. `Watchlist`), **"Use my ratings for film twins"** (`twin_opt_outs`, FR-02.12), real `AccessPolicy` rules and the table test, `RelationshipLookup` wiring                                                                                |
| `authz-hardening`    | the rest of T-02 (formerly `authz-reports-hardening`; reports moved to moderation, #40): global limits, security headers (CSP, COOP), the SEC-ID-05 fix, dependency scanning with @akifdundar, the register for the final review (section 28). The suspension API came with `authz-policy` |
| `admin-api`          | T-04: role changes with the `role_changes` audit (incl. the operator rows of `grant_admin`), suspensions, statistics                                                                                                                                                                       |
| realtime (@tahacali) | `/ws` route: redeem the ticket, `Hub::connect`, then `ensure_session_active` (section 8.4); `SessionsRevoked` / `UserSuspended` wiring                                                                                                                                                     |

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
- In tests, create users with the identity test helpers (section 11.6: `register_and_verify`,
  `log_in` for an `Actor` with a real session), or use the seeded demo users locally.
- These calls exist from auth-core on; blocks and privacy start working with authz-policy
  without changes on your side.
- **Account deletion (section 6.1):**
  - Give every user column `REFERENCES identity.users(id)` with an index (`db/CLAUDE.md`).
  - Use `ON DELETE CASCADE` for the user's own data.
  - Use `ON DELETE SET NULL` plus a `<column>_name` snapshot for records about other people.
  - There is no deletion event to handle. If a rule cannot be a foreign key (chat's room
    ownership), implement `identity::AccountDeletionStep` and register it in
    `services/api/src/state.rs` (ADR 0023): it runs inside the deletion's transaction, before
    the `users` row goes, and returns its frames and events as `AfterCommit` work.
- **Rate limits** in your area: use `identity::KeyedLimit` and `ClientIp` (section 11.5).
- **`Actor` gained `session`.** auth-core fixes the literal `Actor { .. }` constructions in tests
  already on `develop`. In new tests, use `identity::testing::log_in`.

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
- `TokenResponse.user` is `Me` with `role`; keep it in the session (#46 Q5). Refresh may answer
  `403 account_suspended` → suspended state.
- `/stats#code=…`: if a code is in the fragment, remove it from the address, POST it to
  `/api/auth/web-handoff/redeem`, then continue as after a login (built in `auth-web`).
- Kernel and `services/api` changes in auth-core need your review.

**@itu-itis23-ciftcia22 (Flutter shell, mobile; moderation, screenings):**

- Send `X-Client: mobile` on auth calls; store both tokens in `flutter_secure_storage`; send the
  refresh token in the body of `refresh` and `logout`. Make refresh single-flight (one in-flight
  future shared by all requests).
- Google: use `google_sign_in`, send the ID token to `POST /api/auth/google`; the iOS and
  Android client ids must be in `GOOGLE_CLIENT_IDS`.
- Passkeys and deep links on mobile wait for the domain.
- The statistics page: call `POST /api/auth/web-handoff` (Bearer), open
  `{PUBLIC_BASE_URL}/stats#code=<code>` in the browser at once (60 seconds).
- Reports live in moderation (#40). `POST /api/reports` can take `actor: Actor` once auth-core
  is on `develop`. When the snapshot author column gets its key to `identity.users`, use
  `ON DELETE SET NULL` with the stored name, so the evidence survives a deleted account.

**@tahacali (realtime, chat, notification):**

- `/ws` handshake: the client calls `POST /api/auth/ws-ticket` (Bearer), then opens
  `/ws?ticket=…`. In `services/api`, redeem with `state.identity.redeem_ws_ticket(&ticket)`
  **before** the upgrade; `401`/`403` on failure. Subscribe `Topic::User(actor.id)`. **Right
  after `Hub::connect`, call `state.identity.ensure_session_active(&actor)` and drop the
  connection on error** (the race of section 8.4; you wire `/ws` after #58).
- `chat.messages.author_id`: `REFERENCES identity.users(id) ON DELETE CASCADE` plus an index (#57).
- Room ownership on deletion (FR-11.7) is chat's deletion step (`chat::AccountDeletion`,
  ADR 0023, section 6.1): it reuses `leave_room`'s hand-over and closes 1:1 conversations.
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
- Your FK follow-up (#66):
  - `user_id` gets `ON DELETE CASCADE`.
  - `decided_by` and `revoked_by` get `ON DELETE SET NULL` plus `decided_by_name` /
    `revoked_by_name` snapshots, and indexes.
  - Rate limit `apply` with `identity::KeyedLimit`.
- Film twins (FR-02.12): build `skip` from `policy.blocked_with(me)` and
  `policy.twin_opt_outs()`. Both are real since authz-policy (section 25).

**@akifdundar (db, CI, deployment):**

- auth-core adds a Mailpit service to `.devcontainer/compose.yaml`, new environment variables,
  and `header_up X-Real-IP {remote_host}` to the Caddyfile. These need your review.
- Deployment needs `JWT_SECRET`, `SMTP_URL`, `MAIL_FROM`, `PUBLIC_BASE_URL`,
  `GOOGLE_CLIENT_IDS`, `TRUSTED_PROXIES` in the server environment; never load `db/seed`.
- Domain checklist in ADR 0014 (mail DNS records, passkey RP ID, `.well-known` files).
- The workspace `sqlx` needs the `time` feature (timestamps) — auth-core adds it to the root
  `Cargo.toml` with the same lines as #66.
- `MAIL_FROM` is a bare address (the code adds "Solaris Team").
- The API image needs the `grant_admin` binary. Staging (#64) runs it once for the first Admin
  (section 6.2).

## 21. Design sync of 2026-11-19 (auth-core `--design-sync`)

| Decision                                                                                                                                     | Source                                | Sections             |
| -------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------- | -------------------- |
| Reports live in `moderation`                                                                                                                 | #40                                   | 2, 5, 16, 20         |
| Account deletion: immediate hard delete, CASCADE, name snapshot + `SET NULL`, no Admin self-delete; built in auth-core                       | #57, #67 (FR-01.19, UC-01.6), #56 Q24 | 4, 5, 6.1, 9, 12, 17 |
| First Admin via `grant_admin` binary, built in auth-core `--finish`                                                                          | #67 (FR-04.9)                         | 4, 6.2, 19           |
| Mobile → web hand-off code (60 s), built in auth-core `--contracts`                                                                          | #56 Q6, #67 (FR-01.20)                | 4, 8.6, 9, 12        |
| NFR-37: mail outage answers as usual, logged without link                                                                                    | #67                                   | 13, 18               |
| E-mail templates E-01–E-04, sender "Solaris Team", no support line, Istanbul time; "attempt" = E-02 for verified e-mails, limited per e-mail | #56 Q16, Q17, Q26                     | 6, 13, 14            |
| `TokenResponse` name, `Me.role`, refresh `200` / `403`, exact error codes, `Retry-After` seconds                                             | #46 Q4, Q5                            | 9.1                  |
| `Scope::Watchlist`; "Use my ratings for film twins" (one-way) in identity, read by recommender; authz-policy builds it                       | #44, #49, #56 Q18/Q25, #67 (FR-02.12) | 4, 5, 11.2, 19       |
| `/ws` re-check after `connect`; auth-core ships `ensure_session_active`, @tahacali wires `/ws`                                               | #58                                   | 8.4, 11.3, 17, 20    |
| FK rules: CASCADE + index on every FK column, `SET NULL` + snapshot for records about others                                                 | #63, #57                              | 5                    |
| New security rows use `SEC-ID-nn`                                                                                                            | #68                                   | `docs/security.md`   |
| Rate limiter reusable by other crates (`KeyedLimit`, `ClientIp`)                                                                             | auth-core prompt; #66                 | 11.5, 12             |

## 22. auth-recovery notes (2026-11-19)

Choices the auth-recovery session made from this spec without a new decision (no ADR changed):

| Choice                                                                                                                                                                               | Why                                                                                                                                                                                                           |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Forgot sends E-03 to **any** existing account: verified, unverified or Google-only                                                                                                   | The link reaches the inbox, which proves the address; Google-only accounts set their first password this way (section 8.5)                                                                                    |
| A completed reset marks the e-mail verified                                                                                                                                          | Same proof as the verification link; the real owner of a pending account can take it over (section 6, residual risk)                                                                                          |
| Forgot's link is issued in one SQL statement (lock user, invalidate older reset links, insert) whether or not the account exists                                                     | Same round trips for both answers. Not equal cost: the known branch writes and its commit flushes the WAL; the per-e-mail limit (3/hour) leaves too few samples to measure that per address (SEC-30 residual) |
| Forgot and resend have separate budgets with the numbers of section 12 (`ForgotPerEmail`, `ForgotPerIp`)                                                                             | Sharing would let "attempt" notices (E-02) or resends block a victim's reset mails                                                                                                                            |
| Reset: 30 / minute per IP (`ResetPerIp`)                                                                                                                                             | Section 12 named no reset rule; modelled on hand-off redeem, the other anonymous single-use-token route. Tokens are 32 random bytes, so the limit guards load, not guessing                                   |
| A weak new password answers `422` and leaves the link usable; the link is used up only in the transaction that stores the hash                                                       | The user retries on the same page; of two concurrent resets with one link only one succeeds                                                                                                                   |
| A reset uses up every reset link of the user and revokes every session (`password_reset`), in one transaction with the new hash; E-04 after commit                                   | Section 7.2; SEC-64, SEC-66                                                                                                                                                                                   |
| A suspended user can reset; login still answers `403 account_suspended`                                                                                                              | Nothing to protect: the reset proves the address and grants no access                                                                                                                                         |
| Every transaction that touches a user's sessions or tokens locks the user row first, then sessions, then tokens (deletion, refresh, new sessions, reset, forgot, verify, logout-all) | Deletion racing refresh, forgot or verify deadlocked (500); a login racing deletion failed on the FK (now `401`); refresh racing the clean-up deadlocked                                                      |
| A new session locks the user row `FOR SHARE` and re-checks its proof under the lock: the password hash the login verified, or the hand-off code's issuing session                    | A login or hand-off redeem racing a reset, password change or logout-all created a session that the revocation never saw                                                                                      |
| The rehash after a login only replaces the hash it verified                                                                                                                          | Otherwise it could undo a reset that committed meanwhile                                                                                                                                                      |
| The loser of two concurrent deletes of one account answers `204` (a later request with that token gets `401` from the resolver)                                                      | Idempotent `DELETE`; the loser got the Admin `409`                                                                                                                                                            |
| Resolver and refresh share one session check, which also requires a verified e-mail; an unverified session gets `401`                                                                | Section 7.2 ("still verified"); `401` keeps the documented responses (no new `email_not_verified` on bearer routes)                                                                                           |
| Login failures are counted before the password check and refunded after correct credentials                                                                                          | Peek-then-count let concurrent guesses overshoot the limit; still throttle only                                                                                                                               |
| `PUBLIC_BASE_URL` is normalised (lowercase scheme and host, no default port, no trailing slash)                                                                                      | Browsers send `Origin` that way, so the check and the links agree                                                                                                                                             |

Residual risks: anyone can spend an address's 3 forgot mails per hour (inherent to a per-e-mail
limit, as for resend); two forgot requests in the same instant can leave two live links until
one is used, which then uses up the other.

## 23. Country setting and deletion steps (2026-11-25, identity-requests)

Choices made from #75, the review of #78 and ADR 0020 (ADR 0023 records the second):

| Choice                                                                                                                                 | Why                                                                                                        |
| -------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `PATCH /api/users/me/country` answers `200 Me`, like the username route                                                                | Clients replace their copy of `Me` in one step                                                             |
| A short list of countries (DE, ES, FR, GB, IT, NL, TR, US), no rate limit                                                              | Decided on #86: enough to try "Where to watch"; one line in `domain.rs` adds a country                     |
| `AccountDeletionStep::before_delete(&mut PgConnection, UserId) -> Result<AfterCommit, AppError>`, registered with `with_deletion_step` | The step must share the deletion's transaction; it returns work for after the commit instead of publishing |
| `AfterCommit` is a lazy future, awaited after `SessionsRevoked`, in registration order                                                 | Frames and events need no database; a future also allows async work later                                  |
| A step's error is logged with the step's name only, and answers `500`                                                                  | The error may carry personal data; the user can try again                                                  |
| Steps run after the row lock, the Admin check and the confirmation; the clean-up job of unverified accounts runs none                  | A refused deletion must not touch other areas; unverified accounts never logged in                         |

## 24. Web client notes (2026-12-03, auth-web)

Choices made in the web login and account screens (`apps/web/src/features/identity/`, task
branch `feat/identity-auth-web`):

| Choice                                                                                                                                                                               | Why                                                                                                                                 |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------- |
| The session (`src/api/session.ts`) keeps `Me` from the `TokenResponse`; `unknown` until the startup refresh answers, `anonymous` with `ended: other-tab \                            | elsewhere`, `authenticated`, `suspended`                                                                                            | Header, settings and Log in banners read one source; protected pages wait instead of sending to Log in |
| Bearer calls under `/api/auth/` go through `callWithFreshToken`: refresh first when the token expires within a minute; on `401`, refresh once and send again, except password change | `api()` skips refresh there (a wrong password is a `401`); a retried password change would use two of its five attempts             |
| A refresh answer that arrives after a login or logout is dropped; Log in and the hand-off redeem wait for the startup refresh                                                        | Otherwise a late `401` logs the new session out, or a late success signs a logged-out user back in (and may replace the new cookie) |
| Logout, logout-all and deletion go to `/` (with `flushSync`) before the session ends, and tell other tabs over `BroadcastChannel('solaris-session')`                                 | A protected page still on screen would redirect to Log in; the channel carries no token                                             |
| `/stats#code=` redeems the hand-off code and opens `/u/{username}?tab=stats`; a used or expired code goes to `/login?next=/stats`                                                    | The statistics live on the profile page (`?tab=stats`); there is no `/stats` page of its own                                        |
| `next` passes `safeNext()` (same-site paths only, entry pages go home)                                                                                                               | Open redirect (SEC-WEB-01)                                                                                                          |

## 25. Blocks, privacy levels and suspensions (2026-12-03, authz-policy)

Choices made in authz-policy from the requirements, section 11.2 and Emre's decisions of
2026-12-03. Routes: `GET /api/users/me/blocks?page=`, `PUT` / `DELETE
/api/users/me/blocks/{user_id}` (`204`), `GET` / `PATCH /api/users/me/privacy`.

| Choice                                                                                                                                                                                                                                                                         | Why                                                                                                                                                                                                                       |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Blocking is idempotent: `PUT` answers `204` also when the block exists; `UserBlocked` is published only for a new block. `DELETE` is `204` also without a block                                                                                                                | Retries and double taps are harmless; the event is the only side effect and handlers stay idempotent                                                                                                                      |
| Blocking yourself is `422`; only an unknown or unverified account is `404`. Any other account answers `204` and stores my own direction, whatever it is to me (it blocked me, is private or suspended); both directions stay independent and each unblock removes only its own | The route must never reveal a block (FR-02.5, FR-02.6; review of #145): a `404` for "blocked me" told the user they were blocked. Every existing target takes the same two statements, so neither answer nor cost differs |
| A user I blocked stays in my blocked list while suspended, so I can unblock them                                                                                                                                                                                               | The list is the blocker's own data; hiding it would make a block impossible to undo                                                                                                                                       |
| Unverified accounts do not exist for the policy (`NotFound`, left out of `visible_owners`, also in the tools)                                                                                                                                                                  | One answer to "does this user exist" for the policy and for blocking; unverified accounts have no content                                                                                                                 |
| Moderation's sources check `ensure_can_view_in_tools`; they are called when a report is filed, so staff may report content hidden from them while browsing (also content of a user who blocked them)                                                                           | Decision 6 names reported-content snapshots a tool; the queue reads moderation's stored copy (Emre agreed, 2026-12-03)                                                                                                    |
| Blocks are rate-limited to 30 per hour per user; privacy changes to 60 per hour                                                                                                                                                                                                | Blocking writes a row and fans out an event; neither is a hot path for a real user                                                                                                                                        |
| The blocked list is 50 per page, newest first, pages 1–1000                                                                                                                                                                                                                    | Same paging rules as other identity lists; the page cap bounds `OFFSET`                                                                                                                                                   |
| No privacy row means all defaults; `PATCH` upserts only the fields given; unknown fields and levels are `422`                                                                                                                                                                  | No back-fill migration; partial updates from the Privacy screen                                                                                                                                                           |
| An unknown level read from the database counts as `private`                                                                                                                                                                                                                    | Fails closed if the enum ever grows before the code                                                                                                                                                                       |
| Staff browse like anyone; `ensure_can_view_in_tools` is the only staff bypass, and profile's moderation sources use it                                                                                                                                                         | Emre's decision (FR-02.4): staff see hidden content only in the tools                                                                                                                                                     |
| While a block exists, matches and pending match requests between the two are hidden and unusable (`NotFound`), not deleted; on unblock they come back as they were                                                                                                             | Emre's decision. **UC-02.3 A1** and **UC-09.1 E1** in the requirements are updated to match in #149. Recommender applies it once it holds identity (#94)                                                                  |
| `suspend` is a service call only; Moderator: an end at most 30 days ahead is required; Admin: any end or none; the end lies in the future; staff targets and oneself `Forbidden`; an active suspension `Conflict`                                                              | FR-04.4, FR-15.7, Emre's review on #124; an Admin demotes a Moderator first; a second suspension would hide who decided the first                                                                                         |
| The target's `users` row is locked first (`users::lock_for_update`, shared with account deletion)                                                                                                                                                                              | A promotion racing a suspension cannot end with a suspended Moderator; one lock order (user → sessions → tokens)                                                                                                          |
| No session is deleted on suspension                                                                                                                                                                                                                                            | The resolver and refresh already answer `account_suspended`; realtime closes sockets on `UserSuspended`; lifting needs no new login                                                                                       |

## 26. Web privacy and safety screens (2026-12-03, authz-web)

Choices made in the web Privacy, Blocked users, Block and Report screens
(`apps/web/src/features/identity/`, task branch `feat/identity-authz-web`, stacked on #143 and
#145):

| Choice                                                                                                                                                                                                               | Why                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| A privacy change is saved at once with only the changed field; a change made while another is saved, or while a `429` asks to wait, is not sent; the controls stay enabled; the levels shown are the server's answer | `PATCH` is partial; one save at a time cannot be answered out of order; a disabled focused radio would lose the keyboard focus                                           |
| A failed save shows the previous level again, with "Try again" that sends the same change (`Try again in m:ss` after a `429`)                                                                                        | The copy promises "Your previous levels are kept."                                                                                                                       |
| A section stricter-limited by the profile keeps its own choice, with every level open and undimmed, and "Limited by profile: {level}"                                                                                | The choice applies again once the profile opens up, so a section can be set first and nothing is briefly more open than wanted (Emre, 2026-12-03; the app does the same) |
| The unblock confirmation leaves out the design's "Earlier matches, conversations and match requests won't come back."                                                                                                | Decision 6 (section 25): matches and requests are hidden by a block and come back                                                                                        |
| The block dialog has one text for every page; the design's conversation variant ("This conversation will be removed for both of you.") is not used                                                                   | Decision 6: nothing is deleted by a block                                                                                                                                |
| Every dialog gives the focus back to the page's button that opened it, also after report → thanks → block; when an action button disappears (`404`) the focus moves to Cancel; after an unblock to the page heading  | Keyboard and screen-reader users keep their place                                                                                                                        |
| "Also block @name" after a report opens the block confirmation instead of blocking at once                                                                                                                           | The user sees what blocking does before it happens                                                                                                                       |
| "Also block" is offered only when the page passes the author's user id (`blockable`); review and list answers carry a username only                                                                                  | `PUT /api/users/me/blocks/{user_id}` takes an id                                                                                                                         |
| `404` from block or report shows "This content is no longer available." (report adds "It may have been removed already, so there's nothing left to report.") and drops the action; `422` shows the server's reason   | One answer for unknown, removed and hidden targets (SEC-WEB-05)                                                                                                          |
| Blocked users: dates as "3 Nov 2026" with fixed month names; Load more reads the page holding the first user not shown (rows shown ÷ 50), each user once                                                             | `Intl` writes "Sept"; the server pages by offset, so an unblock moves later users up a page                                                                              |
| Report and block buttons only for a signed-in user, never on their own content                                                                                                                                       | Both routes need login; reporting one's own content is `422`                                                                                                             |
| Not built: "Preview my cinema as" (W-PRIVACY-01), the phone settings list → detail (`.settings-phone-list`)                                                                                                          | No preview route; the settings layout shows the sections above the page on phones                                                                                        |

## 27. Google sign-in (2026-12-03, auth-google)

Choices made in auth-google (task branch `feat/identity-auth-google`). Routes: `POST
/api/auth/google`, `POST` / `DELETE /api/auth/google/link`; the Google confirmation of
`DELETE /api/auth/account` (section 6.1). _Section numbers are fixed since 2026-12-03: §24 auth-web and §25 authz-policy are on
`develop`; §26 authz-web (#146), §28 authz-hardening (#153), §29 admin-api (#148) and §30
admin-web (#150) keep their numbers when they merge._

| Choice                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | Why                                                                                                                                                                                                                                                                                                                                                                                   |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The token check is our own (`jsonwebtoken`, RS256 only, Google's JWKS cached per `Cache-Control`, an unknown `kid` refetches at most once a minute, failed fetches included; keys fetched in the last 24 hours keep working while Google is unreachable; 60 s leeway on `exp` and on an `iat` in the future, `email_verified` as `true` or `"true"`, `hd` read)                                                                                                                                                                                        | No Google SDK for Rust; the rules are the ones Google documents. The refetch limit keeps a stream of forged `kid`s from hammering Google, also during an outage; Google publishes keys well before use and keeps them for days, so a day of stale keys is safe and keeps sign-in up; an `iat` in the future would stretch the 10-minute deletion confirmation (review of auth-google) |
| `azp` is not checked; `aud` must be one of `GOOGLE_CLIENT_IDS` (the web and iOS ids)                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | Google documents `aud` as the check; on Android the token's `aud` is the web id (`serverClientId`) while `azp` is the Android client, so an `azp` check would need the Android id after all                                                                                                                                                                                           |
| Every invalid token is `401` on sign-in; a failure to fetch Google's keys is `500`; tokens and bodies are never logged                                                                                                                                                                                                                                                                                                                                                                                                                                 | The client can only retry or use e-mail; a key outage is ours, not the user's (SEC-ID-15)                                                                                                                                                                                                                                                                                             |
| Auto-link only to a **verified** account with the Google e-mail, and only when Google is authoritative for the address: a `gmail.com` address, or an `hd` claim equal to the address's domain (a Workspace account). Otherwise `409`: "log in with your e-mail and connect Google in Account". Checked before suspension, so a refusal tells nothing about the account. An unverified (pending) account with that e-mail is deleted and replaced by the Google account; its username counts as free; a new account may use any verified Google address | D8 and Google's rule: for other addresses `email_verified` only says the address was checked once, when the Google account was made; the address may have changed hands since (an expired domain, a reused work address), and auto-link would hand over the account, staff accounts included. A pending account holds no data (as a new registration, section 6)                      |
| A suspended account is refused before anything is written (no link, no Google address update)                                                                                                                                                                                                                                                                                                                                                                                                                                                          | A refusal changes nothing                                                                                                                                                                                                                                                                                                                                                             |
| An account already linked to another Google account answers `409` on sign-in with this Google e-mail                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `UNIQUE (user_id, provider)`: one Google account per user; the user logs in with e-mail instead                                                                                                                                                                                                                                                                                       |
| A known Google account keeps its user; the stored Google address follows Google's, the account e-mail never does. `Me.google_email` shows it                                                                                                                                                                                                                                                                                                                                                                                                           | The account e-mail can't be changed (FR-01); the settings show "Connected · address"                                                                                                                                                                                                                                                                                                  |
| The generated username: the e-mail's local part, lowercased, other characters as `_` (runs collapsed, trimmed), cut to 30, padded with `_` to 3, `user` when empty; then `name2` … `name100`, then a random number; two first sign-ins racing on one name retry once                                                                                                                                                                                                                                                                                   | Readable names that the user can keep (W-AUTH-06 / M-AUTH-06); `UNIQUE` decides races                                                                                                                                                                                                                                                                                                 |
| A Google sign-in's new session re-checks the link under the user row lock (`SessionProof::GoogleLink`), like a password change re-checks the password                                                                                                                                                                                                                                                                                                                                                                                                  | An unlink racing a sign-in cannot leave a session that came from a removed link; one lock order (user → sessions → tokens)                                                                                                                                                                                                                                                            |
| A Google sign-in records the client like a login (`google_sign_in_from`, `X-Client: mobile` → an app session)                                                                                                                                                                                                                                                                                                                                                                                                                                          | Only an app session may issue a web hand-off code (SEC-ID-05, section 28); without it, "Stats on web" would fail after a Google sign-in in the app                                                                                                                                                                                                                                    |
| Rate limits: sign-in 30 / minute per IP (the shared "refresh, google, passkey login" rule); link and unlink together 10 / hour per user                                                                                                                                                                                                                                                                                                                                                                                                                | Section 12; link and unlink write rows and need a Google round trip                                                                                                                                                                                                                                                                                                                   |
| Link asks for **no password** (`id_token` only; a body with another field, such as `password`, is `422`) and takes any Google account (also one with another address); the same one again is `204` and sends nothing; one linked elsewhere, or a second one, is `409` (an account without a password always has its Google account). Web: Google's button in the CONNECTED ACCOUNTS row; app: Connect opens Google's picker                                                                                                                            | [ADR 0027](../../decisions/0027-link-google-without-password.md) (Emre, 2026-12-03), replacing the password step the review of auth-google had added: the design's one-step Connect, and the notice e-mail E-05 makes a link by a stolen access token visible; disconnect plus a password change undo it (SEC-ID-21, accepted residual)                                               |
| A bad Google token on link and on the deletion confirmation is **`422`, not `401`** (deviation from the route table as first written)                                                                                                                                                                                                                                                                                                                                                                                                                  | These are Bearer routes: both clients treat `401` as "the session ended", refresh and may log the user out. The session is fine; the confirmation failed                                                                                                                                                                                                                              |
| Sign-in and link answer `404` when Google is not configured; unlink keeps working                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | A user can always leave Google, even after it was switched off                                                                                                                                                                                                                                                                                                                        |
| Unlink needs a password (`409` otherwise) and is `204` also when nothing is linked                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Without a password the user could not log in any more (design: Disconnect disabled with the reason)                                                                                                                                                                                                                                                                                   |
| A Google-only account confirms deletion with a Google ID token of **its own** linked Google account issued within 10 minutes; the username no longer confirms (the field is ignored, deprecated)                                                                                                                                                                                                                                                                                                                                                       | Closes the residual risk of section 6.1: the username is public                                                                                                                                                                                                                                                                                                                       |
| After an unlink, a Google sign-in with the account's verified e-mail links it again (and sends E-05 again)                                                                                                                                                                                                                                                                                                                                                                                                                                             | D8 auto-link; unlink is "stop using this Google account", not a block. Noted, not changed                                                                                                                                                                                                                                                                                             |
| Every new link sends E-05 "Google was connected to your Solaris account" to the account's address after commit: a manual link and an auto-link. Not sent for an account created with Google, the same Google account linked again, a sign-in through an existing link, or a refused link. A mail failure keeps the link and is logged with the template and the recipient's domain only                                                                                                                                                                | [ADR 0027](../../decisions/0027-link-google-without-password.md); SEC-ID-24. It names the Google address and the way back (disconnect Google in Account settings, then change the password; or reset it)                                                                                                                                                                              |
| `GoogleTokenResponse` repeats the `TokenResponse` fields and adds `created`, instead of `#[serde(flatten)]`                                                                                                                                                                                                                                                                                                                                                                                                                                            | utoipa renders a flattened struct poorly; generated TS and Dart types stay plain                                                                                                                                                                                                                                                                                                      |
| No `Origin` check on `POST /auth/google`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | As login: the body carries the proof, and the token is bound to our client ids                                                                                                                                                                                                                                                                                                        |
| Web: Google's own button (Google Identity Services `renderButton`, `filled_black`, `pill`, popup mode), loaded only when `VITE_GOOGLE_CLIENT_ID` is set; nothing of Google shows without it or when the script cannot load                                                                                                                                                                                                                                                                                                                             | Only GIS's button gives an ID token reliably (One Tap has cool-downs); it is the design's dark pill. The web id lives in the committed `apps/web/env.public.json` (`.env*` files are git-ignored)                                                                                                                                                                                     |
| Web: no "cancelled" toast                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | GIS does not tell the page when the user closes its window                                                                                                                                                                                                                                                                                                                            |
| Web: W-AUTH-06 at `/welcome/username` after a first Google sign-in (from Log in or Create account), then `next`; Account shows "Not connected" with Connect when nothing is linked, and Disconnect has no dialog                                                                                                                                                                                                                                                                                                                                       | The design shows only the connected row; linking is undone by linking again                                                                                                                                                                                                                                                                                                           |
| Web: Google Identity Services keeps one callback per page; the button mounted last gets the credential                                                                                                                                                                                                                                                                                                                                                                                                                                                 | No screen shows two Google buttons at once (Connect's button is in the Account row only while nothing is linked; the deletion dialog shows Google only to accounts without a password, which always have Google linked). Leftover: a stack of handlers if a screen ever needs two                                                                                                     |
| App: `google_sign_in` 7.2 with `serverClientId` = the web id; iOS reads `GIDClientID`, `GIDServerClientID` and the reversed-id URL scheme from `Info.plist`; Android needs only its OAuth client (package + SHA-1) in Google                                                                                                                                                                                                                                                                                                                           | Checked in the plugin source: `google_sign_in_android` 7.2.20 builds Credential Manager's `GetSignInWithGoogleOption(serverClientId)` and refuses without it, so Android tokens carry the web id                                                                                                                                                                                      |
| App: the router holds M-AUTH-06 while `SessionController.choosingUsername` (in memory) is set; the Google button uses theme tokens and a "G" mark                                                                                                                                                                                                                                                                                                                                                                                                      | The app has no screen state that survives a restart; the theme has no Google tokens yet (design follow-up: Google's official button)                                                                                                                                                                                                                                                  |

## 28. Request limits, the browser policy and the hand-off fix (2026-12-03, authz-hardening)

Choices of the `authz-hardening` session (ADR 0028; `docs/security.md` SEC-OPS-06, SEC-OPS-09,
SEC-OPS-10, SEC-ID-05, SEC-ID-25). Section numbers are fixed since 2026-12-03: §24 auth-web
and §25 authz-policy are on `develop`; §26 authz-web (#146), §27 auth-google (#151), §29
admin-api (#148) and §30 admin-web (#150) stay as they are when they merge.

| Choice                                                                                                                                                                          | Why                                                                                                                                                                                                                  |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| One middleware in `services/api/src/limits.rs` around `/api` and `/ws`, using identity's `KeyedLimit` and `ClientIp`                                                            | One limiter for the whole API (ADR 0021); every route, including later ones, is covered without code in its crate                                                                                                    |
| 1200 requests a minute per client IP, `/api` and the `/ws` upgrade together                                                                                                     | A page load fires several calls, a page of reviews loads each author's photo, and a classroom may share one address (campus NAT, the demo); a script from one address is still throttled                             |
| IPv6 clients counted per /64; IPv4-mapped addresses as IPv4                                                                                                                     | One host usually owns a whole /64; single addresses would give it endless budgets                                                                                                                                    |
| `TrustedProxies` added outside the middleware, so it reaches `/ws`                                                                                                              | `/ws` is outside the `/api` router: with the extension on `/api` only, every socket would count as Caddy's address                                                                                                   |
| Idle addresses forgotten every minute (not hourly)                                                                                                                              | A flood from many addresses would otherwise stay in memory for an hour                                                                                                                                               |
| Request bodies up to 64 KiB, `413 payload_too_large`; JSON is read through a limit when no `Content-Length` is sent                                                             | The longest text is a 5000-character review; a chunked body must not get around the limit                                                                                                                            |
| Other bodies (refresh, logout) get the same cap through `DefaultBodyLimit`; a route's own wins; an extractor's plain-text `413` is answered in the error contract               | The photo upload (5 MB) sets its own; the review of this branch found refresh and logout reading 2 MB of any type                                                                                                    |
| 30 s per request, body included, `503 timeout`                                                                                                                                  | Stops slow uploads and stuck handlers; a dropped handler is the same as a client that went away (transactions roll back). `/ws` answers its upgrade at once                                                          |
| `payload_too_large` and `timeout` built in `limits.rs`, in the error contract                                                                                                   | `AppError` has neither, and the kernel is closed (ADR 0016)                                                                                                                                                          |
| Unknown `/api` paths answer `404 not_found` in the error contract                                                                                                               | Clients always get the contract; a refused hand-off looks exactly like a missing route                                                                                                                               |
| Hand-off codes only from `mobile` sessions; the client is stored on the session (`identity.sessions.client`, `web` by default)                                                  | The preferred fix of SEC-ID-05. Capping the new web session's lifetime would still turn a stolen token into a fresh session. Sessions from before the column count as `web` (fails closed; nothing is in production) |
| A refused issue is `NotFound` before the limit counts                                                                                                                           | The limit is per user: a stolen web token's tries must not use up the app's 10 codes; the answer stays the same however often it asks                                                                                |
| `LoginInput` unchanged; `login()` makes a web session, `login_from(client, input)` records the client                                                                           | The open PRs that build `LoginInput` keep compiling; `start_session` takes the client, so a new sign-in path (Google, #151) must choose one                                                                          |
| CSP: `'self'`, Google Identity Services (`/gsi/client`, `/gsi/` frames and requests, `/gsi/style`), `https://image.tmdb.org`, `blob:`, `wss://{hostport}`; no `'unsafe-inline'` | The built app has no inline script or style, and Motion and React use the CSSOM. Profile photos come from the API. Older Safari does not count `wss:` as `'self'`                                                    |
| `/api/docs` gets its own CSP with the inline script's `sha256`                                                                                                                  | Swagger UI needs unpkg and one inline script; the check script recomputes the hash from `openapi.rs`                                                                                                                 |
| `Cross-Origin-Opener-Policy: same-origin-allow-popups`                                                                                                                          | Google's sign-in popup must answer the page (#151)                                                                                                                                                                   |
| No CSP in `Caddyfile.dev`                                                                                                                                                       | Vite's hot reload injects inline scripts                                                                                                                                                                             |
| The CSP check runs Caddy's image in CI, no browser                                                                                                                              | It catches a missing header, an unsafe source and a stale docs hash; a browser check on staging stays a manual step                                                                                                  |
| OSV-Scanner (Google's action) on `pubspec.lock`; any finding fails                                                                                                              | No account or key; Dart dev tools are not separated reliably, so all packages must be clean                                                                                                                          |

## 29. Admin API (2026-12-03, admin-api)

T-04, WBS-4.1; FR-04.1–FR-04.5, FR-04.7, FR-04.9; UC-04.1, UC-04.2, UC-04.4. Routes in section
9.2. The use cases are `identity::AdminService` (holds `IdentityService` and
`VerificationService`), served by `identity::admin_router`, built in `services/api/src/state.rs`
as `AppState::admin`. FR-04.6 (verification decisions) stays with T-03's routes (#114).

| Choice                                                                                                                                                                                                                                | Why                                                                                                                                                                                                         |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `actor.require(Role::Admin)` is the first line of every handler and use case; path, query and body arrive as `Result`s and are read after it                                                                                          | FR-04.1, SEC-04: a non-Admin learns nothing from a `422`; the role matrix test walks every `/api/admin` operation of the contract                                                                           |
| A user is the path parameter `{id}`                                                                                                                                                                                                   | #114 mounts `/admin/users/{id}/revoke-verification` on the same router tree; axum refuses two parameter names at one position                                                                               |
| Own role: `403` (not `422`)                                                                                                                                                                                                           | Same answer as suspending oneself and approving one's own application; it is a permission, not a malformed request                                                                                          |
| The same role again: `204` and no `role_changes` row                                                                                                                                                                                  | Idempotent like the block routes; the history shows only real changes (`CHECK (old_role <> new_role)`)                                                                                                      |
| A role change, a suspension and a lift lock the decider's and the target's rows in id order and read the decider's role again under the lock                                                                                          | Two Admins demoting each other at once would otherwise leave none; id order avoids a deadlock between the two transactions                                                                                  |
| A staff role for a user with an active suspension is `409`; the operator's `grant_admin` refuses a suspended account too                                                                                                              | `suspend` never makes a suspended Moderator (§25); promotion must not either. Lift first                                                                                                                    |
| 30 role changes and 60 suspensions or lifts per hour per Admin, refused ones included                                                                                                                                                 | FR-02.9 asks every write to be limited; an Admin changes a few roles a day                                                                                                                                  |
| `IdentityService::suspend` stays the moderation queue's door; `AdminService::suspend` shares its rules. Each suspension records `origin` and the decider's role                                                                       | The history shows "by Deniz · Moderator · from the moderation queue" (W-ADMIN-03); no change to #124's call                                                                                                 |
| The admin panel has no Moderator powers: suspend and lift are Admin-only; Moderators suspend from the queue (≤ 30 days)                                                                                                               | FR-04.4 gives Moderators only FR-15.7's suspension                                                                                                                                                          |
| Lifting: `DELETE …/suspension`, `204`; `409` when there is no active suspension (never, lifted, or ended by itself). No event                                                                                                         | A stale page learns the suspension already ended; every request reads the suspension, and the kernel has no lift event (ADR 0016)                                                                           |
| Lifting needs a reason (`{reason}`, the suspend reason's rule: 1–1000 characters after surrounding spaces, `422`, checked before `409`); stored as `suspensions.lift_reason` and returned as the lift entry's `reason` in the history | Emre's decision (2026-12-03, admin-web): W-ADMIN-03 shows "Reason: Appeal accepted" under a lift. Required, like the suspend reason, so every lift is explained. `DELETE` keeps the route; the body is JSON |
| No route changes a suspension's end or reason                                                                                                                                                                                         | FR-04.4 and UC-04.2 ask only for suspend and lift; lift and suspend again covers a change and keeps both in the history                                                                                     |
| `ends_at` is required in the suspend body; `null` means until lifted                                                                                                                                                                  | Leaving the field out by mistake cannot suspend someone forever                                                                                                                                             |
| Unverified accounts are `404` for every admin route (also suspend, now for moderation too) and are not listed or counted                                                                                                              | One answer to "does this user exist" with the policy (§25)                                                                                                                                                  |
| Search: trimmed, 1–254 characters, case-insensitive **contains** on username or e-mail, `\`, `%`, `_` escaped; blank = no search. Filters `role`, `verified`, `status` (`active`/`suspended`), sort by registration date              | FR-04.2 acceptance ("part of a username"); W-ADMIN-02's filters and sort. No trigram index yet: the list is admin-only and small; add one if it grows                                                       |
| Pages 1–10 000 of 1–100 users (25 by default) with a `total`; history 50 a page, pages 1–1000                                                                                                                                         | W-ADMIN-02 offers 25/50/100 and "1–25 of 12,486"; the caps bound `OFFSET`                                                                                                                                   |
| The blue tick of a listed user comes from `VerificationService::is_verified`; the `verified` filter uses the same V1 rule in SQL                                                                                                      | One page, one call; `the_verified_filter_agrees_with_verification` pins the two together                                                                                                                    |
| History: role changes, suspensions and lifts in one list, newest first; a decider reads "<name> (deleted)" once gone; a role change without a decider is the operator. Account creation is `registered_at`, not an entry              | FR-04.5, ADR 0020. Verification decisions are T-03's data (left for #114's follow-up)                                                                                                                       |
| Statistics: `identity::StatsSource`, implemented by each owning crate with a pool-only struct (ADR 0026). Missing, doubled or failing counts are `500`, never partial numbers                                                         | §16 question 2; UC-04.4 E1                                                                                                                                                                                  |

## 30. Admin web notes (2026-12-03, admin-web)

Choices made in the admin screens on the web (`apps/web/src/features/admin/`, task branch
`feat/identity-admin-web`, T-04, WBS-4.2), on top of section 29's routes:

| Choice                                                                                                                                                                                                                                                                                 | Why                                                                                                                                                                                        |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `/admin` (Statistics), `/admin/users`, `/admin/users/{id}`, as `adminRoutes` in `featureRoutes` inside the shared `Layout`                                                                                                                                                             | The same pattern as moderation's routes (#141), so the two staff areas sit side by side                                                                                                    |
| `RequireAdmin` = `RequireLogin` + `me.role === 'admin'`; anyone else gets the ordinary `NotFoundPage` and no admin call is sent; a `403` from any admin call also shows it                                                                                                             | The area does not reveal itself; the server's role check (SEC-04) is the real protection                                                                                                   |
| Desktop only: touch without hover (phones and tablets alike) → "Use a computer", a window under 1024 px → "Make the window wider" (W-SYSTEM-04)                                                                                                                                        | Emre's decision: admin and moderation screens are desktop only, as a UX gate                                                                                                               |
| The user page's address uses the user's id, not the username                                                                                                                                                                                                                           | The API reads users by id; a renamed user keeps their link                                                                                                                                 |
| The list's filters, sort, page and page size live in the address; values the API would refuse are dropped; a page past the end offers \"First page\"                                                                                                                                   | Back, reload and a shared link keep the list; an old link never shows a `422`                                                                                                              |
| Search runs on Enter (no search-as-you-type); `/` focuses it; ↑↓ move between rows, Enter opens one                                                                                                                                                                                    | One request per search; keyboard use from the design (W-ADMIN-02)                                                                                                                          |
| The list shows `@username` and the e-mail; no display name                                                                                                                                                                                                                             | The admin API has no display name yet (#148 leftover, profile's data)                                                                                                                      |
| Own page: Change role and Suspend stay visible, disabled with the reason as text; a Moderator or Admin target has Suspend disabled with "Change their role to User before suspending them."                                                                                            | The API answers `403` for both; the reason is better than a refusal                                                                                                                        |
| Suspend: reason required, quick chips write "Spam: " etc. at its start; 1, 7 or 30 days from the click, a custom day ending 23:59 local (future only), or until lifted (`null`)                                                                                                        | W-ADMIN-05; the end shows in the Admin's time zone                                                                                                                                         |
| Lift: the reason is required (stored since #148's `--lift-reason`), staff-only, shown in the history                                                                                                                                                                                   | Emre's decision of 2026-12-03                                                                                                                                                              |
| `409`, `422`, `429` (wait from `Retry-After`, in minutes), `403` and `404` from an action are sentences in the dialog; anything else is the design's "Nothing has changed. Try again." with the dialog kept filled                                                                     | W-ADMIN-05 `.action-failed`                                                                                                                                                                |
| After a role change the page shows "@x is now a Moderator. It applies from their next request." inline, with no Undo; suspend and lift end in a toast; the page reads the user and the history again, also after a `403`, `404` or `409` from an action (the dialog keeps its message) | W-ADMIN-04 `.role-changed-inline` without its Undo: decisions are final (`design/open-questions.md`, copy.md "Differences to fix"); a stale page would offer the same refused action again |
| History: 50 a page with Show older; "Account created" closes it once the oldest page is shown; a role change without a decider reads "by the server operator"                                                                                                                          | FR-04.5, FR-04.9                                                                                                                                                                           |
| Statistics: all seven counts or one error with Reload; "Updated just now / N min ago"; the verification quick link waits for #114                                                                                                                                                      | W-ADMIN-01, ADR 0026                                                                                                                                                                       |

## 31. Passkeys (2026-12-06, auth-passkey)

FR-01.16 (Could, web only), UC-01.2 A2, UC-01.5 A3; D2 and ADR 0013 ("passkeys, `webauthn-rs`").
Task branch `feat/identity-auth-passkey`; plan
[`../plans/2026-12-06-identity-auth-passkey.md`](../plans/2026-12-06-identity-auth-passkey.md).
Screens W-AUTH-02 (the passkey button, `.passkey-not-recognised`), W-ACCOUNT-01 (the PASSKEYS
group, `.google-only-no-passkeys`) and W-ACCOUNT-03 (`.add-a-passkey-browser`,
`.name-the-passkey`, `.remove-a-passkey`). The app shows nothing about passkeys (no mobile frame
mentions them).

| Choice                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | Why                                                                                                                                                                                                                                                                                       |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `webauthn-rs` **0.6.2**, default features off, with `danger-allow-state-serialisation` (ceremony state stored in `webauthn_challenges.state`) and `conditional-ui` (discoverable login); `serde_cbor_2` 0.13 (already in its tree) reads the AAGUID                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | ADR 0013's library, current release. Checked on 2026-12-06: 0.6 is pure Rust (RustCrypto through `crypto-glue`), no `openssl-sys`, `ring` or `aws-lc`, so the API image, `cargo audit` and CI stay as they are; it uses `rsa` 0.10, outside RUSTSEC-2023-0071's ignore reason. No new ADR |
| Tests use our own software authenticator (`identity::testing::TestAuthenticator`, P-256, `none` attestation), not `webauthn-authenticator-rs`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | Its `SoftPasskey` cannot make discoverable credentials (no user handle) and always counts 0, so neither discoverable login nor the counter rule could be tested. Ours can set the origin, the RP id, the UV flag and the counter                                                          |
| RP id = the host of `PUBLIC_BASE_URL`, the only allowed origin = `PUBLIC_BASE_URL` itself (scheme, host and port must match; no subdomains); RP name "Solaris"                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | One origin serves web and API (Caddy). Development: `localhost` / `http://localhost:8080` (browsers treat localhost as secure)                                                                                                                                                            |
| A `PUBLIC_BASE_URL` whose host is an IP address turns passkeys off: every passkey route answers `404 not_found` and the API logs a warning at startup; `Me.passkey_count` still counts                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | WebAuthn refuses IP addresses as RP ids. The same pattern as Google without `GOOGLE_CLIENT_IDS` (§27)                                                                                                                                                                                     |
| Staging: the RP id is the staging host (`*.cloudapp.azure.com`, ADR 0025). Passkeys are bound to it; when `PUBLIC_BASE_URL` moves to the project domain, every passkey made on staging stops working (the browser does not offer it). Users then log in with the password or Google and add a passkey again; the old rows stay listed until removed                                                                                                                                                                                                                                                                                                                                                                                                                                           | WebAuthn binds a credential to its RP id; that cannot be migrated. `docs/deployment.md` says it next to the domain checklist                                                                                                                                                              |
| Challenges in `identity.webauthn_challenges`: 5 minutes, single use. Finish takes the row with `DELETE … RETURNING` matched on `id`, `kind` and owner (the caller for `register`, none for `login`), whatever happens next. Unknown, used, expired or the other kind: login `401`, registration `422`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | One database for several API instances later; a replayed or swapped challenge can never be used twice or for the other ceremony. The state (which holds the challenge) is never logged                                                                                                    |
| The hourly clean-up deletes expired challenges (`CleanupReport.challenges`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | Anonymous login starts write rows; they must not pile up                                                                                                                                                                                                                                  |
| User verification **required** in both ceremonies (fingerprint, face, PIN or screen lock); a response without the UV flag is refused                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | A passkey replaces the password, so it must be two factors in one (the library's passkey profile)                                                                                                                                                                                         |
| Registration asks for a **discoverable** credential (`residentKey: required`, set on the options the library makes) and `attestation: none`; existing credentials are excluded                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Login takes no e-mail: the browser offers the account's passkeys itself. Attestation would add nothing for a social site and needs vendor CA lists                                                                                                                                        |
| Login is discoverable: `login/start` takes nothing and returns options without `allowCredentials`; finish reads the user handle and credential id, finds the passkey by **both** (`credential_id` and `user_id`), then verifies the signature against it                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | No account lookup by e-mail, so nothing to enumerate; a credential presented with another account's user handle is refused                                                                                                                                                                |
| User handle = the user's id; the browser shows the account as the e-mail (`user.name`) and `@username` (`user.displayName`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | The id is already public in the API; a separate handle would need a column and changes nothing a viewer can learn. The design's browser picker shows the e-mail                                                                                                                           |
| Every failure of login finish (unknown challenge, unknown passkey, other user's handle, bad signature, wrong origin or RP id, no UV, counter going back) is the same `401 unauthorized` "that passkey didn't work"                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | One answer tells an attacker nothing (W-AUTH-02.passkey-not-recognised)                                                                                                                                                                                                                   |
| Counter: the stored `Passkey` (JSON) is updated after every login; a counter that does not go up when it is not 0 is refused (`401`) and logged as a warning with the passkey id only. Synced passkeys always send 0: no check for them                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | WebAuthn §6.1.1 (cloned authenticator); the library implements the comparison                                                                                                                                                                                                             |
| After the assertion is verified: e-mail verified, then suspension (`403 account_suspended`, no session), then `start_session(client)` with `SessionProof::Passkey(id)`, which re-checks under the user row lock that the passkey still exists                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | The same order and session issuing as a password login (§8.2) and Google (§27); a passkey removed at the same moment cannot leave a new session. The suspension shows only to someone who holds the passkey                                                                               |
| `X-Client: mobile` on login finish gives an app session with the refresh token in the body, as login does; the web gets the cookie                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | One transport rule for every sign-in. The app does not use it before the domain (ADR 0014)                                                                                                                                                                                                |
| Names: the client may send `name` with register finish (the web sends "Chrome on Windows" etc. from the browser); otherwise the provider's name, otherwise "Passkey". Trimmed, 1–64 characters, no control characters (`422`). Rename: `PATCH /auth/passkeys/{id}` `{name}` → `200`. Names need not be unique                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | W-ACCOUNT-03.name-the-passkey prefills a name and offers Skip; the list shows the name                                                                                                                                                                                                    |
| Provider: the AAGUID from the registration's authenticator data, matched against a short list in `domain.rs` (Google Password Manager, iCloud Keychain, Windows Hello, Chrome on Mac, 1Password, Bitwarden, Dashlane, Samsung Pass); unknown or all zeros → `null` and the list shows no provider                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | The design's list shows the provider ("iCloud Keychain"). With `none` attestation the AAGUID is a hint, never a security decision                                                                                                                                                         |
| At most **10** passkeys per account (`409`), counted under the user row lock at finish                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | Bounds rows and the browser's exclude list                                                                                                                                                                                                                                                |
| Limits: login start 30 / minute per IP (the §12 row "refresh, google, passkey login"; `Rule::PasskeyLoginPerIp`); register start 10 / hour per user (`Rule::PasskeyRegisterPerUser`); rename and delete together 30 / hour per user (`Rule::PasskeyChangePerUser`). Finish routes are not counted separately                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | Starts are the writes (a challenge row each); every finish needs a fresh single-use challenge, so it is bounded by its start. FR-02.9: every write is limited                                                                                                                             |
| Removing a passkey: `DELETE /auth/passkeys/{id}`, `204`; someone else's or an unknown id `404`. It ends no session. Every account keeps a password or Google (no passkey-only sign-up, D2), so a removal never locks anyone out                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | Hidden resources are `404`. Sessions are ended with "Log out of all devices" (the remove dialog says the other ways to log in stay)                                                                                                                                                       |
| "Log out of all devices", a password change and a reset keep passkeys; deleting the account deletes them (`ON DELETE CASCADE`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Design W-ACCOUNT-01.log-out-of-all-devices: "Log back in with your password, a passkey or Google". A passkey is a credential, not a session                                                                                                                                               |
| Suspended users: Bearer passkey routes answer `403 account_suspended` like every Bearer route (the resolver)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | One rule (§7.1)                                                                                                                                                                                                                                                                           |
| Routes and shapes: `POST /auth/passkeys/register/start` (Bearer) → `200 PasskeyChallenge { challenge_id, options }`; `POST …/register/finish` (Bearer) `{ challenge_id, credential, name? }` → `201 PasskeyInfo`; `POST /auth/passkeys/login/start` → `200 PasskeyChallenge`; `POST …/login/finish` `{ challenge_id, credential }` → `200 TokenResponse` (+ cookie); `GET /auth/passkeys` (Bearer) → `200 [PasskeyInfo]` newest first; `PATCH /auth/passkeys/{id}` (Bearer) `{ name }` → `200 PasskeyInfo`; `DELETE /auth/passkeys/{id}` (Bearer) → `204`. `PasskeyInfo { id, name, provider?, created_at, last_used_at? }`. `options` is the WebAuthn JSON (`{ publicKey: … }`, binary fields in base64url) as a free-form object; `credential` is the browser's answer in the same encoding | `options`/`credential` are the standard WebAuthn JSON shapes; typing them in OpenAPI would duplicate the W3C IDL and the browser converts them anyway. No `Origin` header check: the signed `clientDataJSON` carries the origin                                                           |
| `Me.passkey_count` is the number of the user's passkeys (also in `TokenResponse.user`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | W-ACCOUNT-01 and the clients' "has passkeys" checks                                                                                                                                                                                                                                       |
| Web: the button "Sign in with a passkey" under Google on Log in (modal request), and the e-mail field offers passkeys in the browser's autofill (`autocomplete="username webauthn"`, conditional request) when the browser supports it; one challenge per page view serves both. Without WebAuthn (`window.PublicKeyCredential` missing) no passkey UI shows, here and in Account. Cancelling (`NotAllowedError`) shows nothing and puts focus back on the button; a `401` shows `.passkey-not-recognised`; `429` the "Too many attempts" banner                                                                                                                                                                                                                                              | W-AUTH-02 frames and notes                                                                                                                                                                                                                                                                |
| Web: Account's PASSKEYS group lists name, provider and "Created … · last used …" with Remove; the empty state explains passkeys in one line; "Add a passkey" opens W-ACCOUNT-03.add-a-passkey-browser (Cancel only) while the browser asks, then `.name-the-passkey` (Save / Skip); Remove asks first (`.remove-a-passkey`). The CSP needs nothing for WebAuthn (no external origin, no frame)                                                                                                                                                                                                                                                                                                                                                                                                | W-ACCOUNT-01, W-ACCOUNT-03                                                                                                                                                                                                                                                                |
