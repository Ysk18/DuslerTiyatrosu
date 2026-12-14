# Identity Authentication Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build Solaris authentication (T-01) in the `identity` crate, and the contracts other
areas use (`Actor`, `AccessPolicy`, WebSocket ticket), in four sessions: **auth-core** (detailed
below), **auth-recovery**, **auth-google**, **auth-passkey** (outlined; not built, ADR 0032).

**Architecture:** `identity` owns schema `identity`, the auth routes and the token logic;
`kernel` gets a one-time set of additions (errors, `SessionId`, `Actor.session`, lazy
`ActorResolver` extractors, `SessionsRevoked`) and is then closed (ADR 0016). `services/api`
wires config, the resolver extension, connect-info and jobs. Every rule lives in `domain.rs`
(pure) or `service.rs` (use cases); HTTP is thin.

**Tech Stack:** Rust 2024, axum 0.8.9, sqlx 0.9 (PostgreSQL 17), utoipa 6, tokio; new crates:
`argon2` 0.6, `zxcvbn` 3.1, `jsonwebtoken` 11.1 (`rust_crypto`), `sha2` 0.11, `rand` 0.10,
`base64` 0.23, `lettre` 0.11, `governor` 0.10, `axum-extra` 0.12 (`cookie`), `time` 0.3,
`ipnet` 2.12, `async-trait`; dev: `tracing-test` 0.2.

**Spec:** [`docs/superpowers/specs/2026-11-07-identity-auth-design.md`](../specs/2026-11-07-identity-auth-design.md)
("spec §n" below). ADRs 0013–0016. Security register: `docs/security.md`.

## Global Constraints

- Branching (ADR 0012): task branch `feat/identity-auth-core` from `develop`; one part branch per
  part below, `feat/identity-auth-core--<part>`, merged with `git merge --no-ff` after the checks
  pass; task PR into `develop` waits for review. Same pattern for the other sessions
  (`feat/identity-auth-recovery`, `feat/identity-auth-google`, `feat/identity-auth-passkey`).
- Before merging any part: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `yarn lint`, `yarn typecheck`, `scripts/check-schema-boundaries.sh`, and
  `yarn api:generate` when a route or DTO changed (commit `contracts/` and `packages/api-types/`).
- Before using a new crate API, check its docs.rs page for the pinned version (argon2 0.6,
  rand 0.10, lettre 0.11, governor 0.10 and jsonwebtoken 11 changed APIs recently); add each
  crate once to the root `[workspace.dependencies]` and use `name.workspace = true`.
- Migrations: new files only, named `<date -u +%Y%m%d%H%M%S>_identity_<description>.sql`, tables
  in schema `identity`, UUIDv7 ids from Rust, `timestamptz`, `citext` for e-mail and username.
- Values fixed by the spec: access token 15 min (`expires_in: 900`); refresh 30 days sliding,
  session 90 days absolute; verification link 24 h; reset link 30 min; ws ticket 30 s; unverified
  accounts deleted after 7 days; password 10–128 chars and `zxcvbn` score ≥ 3; `JWT_SECRET` ≥ 32
  bytes; JWT `iss` = `aud` = `"solaris"`, HS256 only, 30 s leeway; refresh cookie
  `solaris_refresh`, `HttpOnly; Secure; SameSite=Strict; Path=/api/auth; Max-Age=2592000`;
  mobile header `X-Client: mobile`.
- Error codes: `unauthorized` (401), `email_not_verified` (403), `account_suspended` (403),
  `validation` (422), `conflict` (409), `rate_limited` (429 + `Retry-After`), `not_found` (404).
- Never log passwords, tokens, cookies, links, hand-off codes or auth request bodies.
- Foreign keys (spec §5, `db/CLAUDE.md`): every user column CASCADE + indexed; `*_by` columns
  `SET NULL` with a `*_by_name` snapshot; functions `SET search_path = ''`.
- Each finished security measure flips its `docs/security.md` row to `done` with the real test
  name, in the part that implements it.
- Kernel and `services/api` changes need @cigdemahmet27's review (and @tahacali for
  `services/api`); `.devcontainer/`, `infra/caddy/`, root `Cargo.toml` need @akifdundar. List them in
  the task PR body.

## Review Focus

Spec-implied inputs no single happy-path test covers; each has a test in the owning task:

1. **Two refreshes racing with the same token** (two tabs) → exactly one succeeds, the other is
   treated as reuse and revokes the session; no 500 from a unique-key race (Task 13:
   `concurrent_refresh_with_same_token_revokes_session`, run under a row lock).
2. **E-mail case and whitespace** (`" Ada@Solaris.TEST "`) → same account for register, login,
   resend and rate-limit keys (Task 8 `email_is_trimmed`; Task 10
   `register_with_different_case_hits_the_same_account`).
3. **Password at the length boundaries, multibyte characters** (10 chars of `ğ`, 129 chars) →
   counted in characters, not bytes (Task 8 `password_length_counts_characters`).
4. **Expired access token on a route that takes `Option<Actor>`** → `401`, not anonymous
   (Task 3 `optional_actor_with_invalid_token_is_unauthorized`).
5. **Refresh after the session's absolute 90-day expiry while the token is younger than 30
   days** → `401` (Task 13 `refresh_after_absolute_expiry_is_unauthorized`).

---

# Session auth-core (detailed)

Task branch `feat/identity-auth-core`. Parts in order: `--design-sync` (docs only, spec §21),
`--kernel` (Tasks 1–3), `--foundation` (Tasks 4–6), `--limits` (Task 7), `--accounts`
(Tasks 8–14, 14a), `--contracts` (Tasks 15, 15a, 16), `--finish` (Tasks 17, 17a, 18).

## Design sync (2026-11-19): changes to the tasks below

The spec was updated with decisions taken after it merged (spec §21). Where a task below
disagrees with this list, this list wins.

- **Task 2:** `SessionId` and `SessionsRevoked` are copied byte-identical from #58 (doc comments
  and the kernel `CLAUDE.md` line included); skip them if #58 is on `develop`. Fix every literal
  `Actor { .. }` in the workspace (`crates/moderation/tests/contract.rs`, and after each
  `develop` merge the tests of profile, chat, recommender, verification).
- **Task 4:** FK rules of spec §5. `suspended_by` / `lifted_by` are `ON DELETE SET NULL` with
  `suspended_by_name` / `lifted_by_name`; every FK column indexed. The schema test also proves
  the `SET NULL` + snapshot. sqlx/`time` lines identical to #66.
- **Task 5:** templates E-01, E-02, E-04 (E-03 is auth-recovery's) copied from `design/email/`
  into `crates/identity/src/mail/templates/`. Remove `{{support_text}}`. Sender
  `Solaris Team <MAIL_FROM>`. `changed_at` is Istanbul time (fixed +03:00). NFR-37: send
  failures logged with the template and recipient domain only.
- **Task 6:** `MAIL_FROM` is a bare address (dev `no-reply@solaris.test`).
- **Task 7:** `Quota`, `KeyedLimit` and `ClientIp` are public and usable by other crates (spec
  §11.5). `ClientIp` reads the trusted proxies from a request extension. New rules:
  `AccountDeletePerUser` (5/15 min), `WebHandoffPerUser` (10/min), `WebHandoffRedeemPerIp`
  (30/min). Document the usage in `crates/identity/CLAUDE.md`.
- **Task 10:** the "attempt" mail (E-02) consumes `ResendPerEmail` (silent). Add
  `register_answers_202_when_the_mail_service_is_down` and
  `resend_works_after_the_mail_service_is_back`. `testing` also gets `log_in`, `suspend` and
  `set_role` (spec §11.6).
- **Task 14:** password change sends E-04.
- **Task 14a (new):** account deletion (spec §6.1).
- **Task 15:** add `ensure_session_active(&Actor)` (spec §11.3). auth-core does not wire `/ws`
  (@tahacali's follow-up after #58).
- **Task 15a (new):** web hand-off code (spec §8.6).
- **Task 16:** `Scope` has six variants (`Watchlist`); `twin_opt_outs()` returns an empty set.
- **Task 17:** the sweep also clears expired hand-off codes; the no-secrets test covers the
  hand-off code.
- **Task 17a (new):** `grant_admin` binary (spec §6.2).
- **Security register:** new rows are `SEC-ID-nn` (#68); flip each to `done` with its test.

## File structure

| File                                                                                  | Responsibility                                                                                                                              |
| ------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `crates/kernel/src/error.rs`                                                          | new variants, `Retry-After`                                                                                                                 |
| `crates/kernel/src/ids.rs`                                                            | `SessionId`                                                                                                                                 |
| `crates/kernel/src/actor.rs`                                                          | `Actor.session`, `ActorResolver`, `ActorResolverHandle`, extractors                                                                         |
| `crates/kernel/src/events.rs`                                                         | `SessionsRevoked`                                                                                                                           |
| `db/migrations/<ts>_identity_create_accounts.sql`                                     | types + `users`, `sessions`, `refresh_tokens`, `email_tokens`, `suspensions`                                                                |
| `services/api/src/config.rs`                                                          | new env vars, validation                                                                                                                    |
| `services/api/src/state.rs`, `lib.rs`, `main.rs`, `openapi.rs`                        | wiring                                                                                                                                      |
| `.devcontainer/compose.yaml`                                                          | Mailpit service, dev env values                                                                                                             |
| `infra/caddy/Caddyfile.dev`                                                           | `header_up X-Real-IP {remote_host}`                                                                                                         |
| `crates/identity/src/config.rs`                                                       | `IdentityConfig` (what identity needs from the env)                                                                                         |
| `crates/identity/src/domain.rs`                                                       | e-mail, username, password rules, effective expiry                                                                                          |
| `crates/identity/src/tokens.rs`                                                       | JWT encode/decode, random tokens, SHA-256                                                                                                   |
| `crates/identity/src/password.rs`                                                     | argon2 hash/verify in `spawn_blocking`, dummy hash                                                                                          |
| `crates/identity/src/mail.rs`                                                         | `Mailer`, `Mail`, `SmtpMailer`, `MemoryMailer`, mail texts                                                                                  |
| `crates/identity/src/rate_limit.rs`                                                   | `RateLimiter`, `Rule`, `ClientIp`                                                                                                           |
| `crates/identity/src/store.rs` → `store/{users,sessions,email_tokens,suspensions}.rs` | SQL                                                                                                                                         |
| `crates/identity/src/service.rs` → `service/{accounts,sessions,resolver,ws}.rs`       | use cases                                                                                                                                   |
| `crates/identity/src/policy.rs`                                                       | `AccessPolicy`, `Scope`, `PrivacyLevel`                                                                                                     |
| `crates/identity/src/http.rs` → `http/{auth,users}.rs`                                | routes, DTOs, cookies, `ApiDoc`                                                                                                             |
| `crates/identity/src/jobs.rs`                                                         | hourly cleanup                                                                                                                              |
| `crates/identity/src/testing.rs` (feature `test-util`)                                | `test_service`, `register_and_verify`                                                                                                       |
| `crates/identity/tests/*.rs`                                                          | use-case tests (`#[sqlx::test(migrator = "api::MIGRATOR")]` is not available here: use `#[sqlx::test(migrations = "../../db/migrations")]`) |
| `services/api/tests/{auth_http,protected_routes,no_secrets_in_logs}.rs`               | HTTP tests                                                                                                                                  |
| `db/seed/010_identity_users.sql`                                                      | demo users                                                                                                                                  |

## Part `--kernel`

### Task 1: Error variants

**Files:** Modify `crates/kernel/src/error.rs`; Test: same file (`mod tests`).

**Interfaces:**

- Produces: `AppError::EmailNotVerified`, `AppError::AccountSuspended`,
  `AppError::RateLimited { retry_after_secs: u64 }` (replaces the unit variant).

- [ ] **Step 1: Failing tests**

```rust
#[tokio::test]
async fn email_not_verified_is_403_with_its_own_code() {
    let (status, json) = body(AppError::EmailNotVerified).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(json["error"]["code"], "email_not_verified");
}
#[tokio::test]
async fn account_suspended_is_403_with_its_own_code() { /* code "account_suspended" */ }
#[tokio::test]
async fn rate_limited_sets_retry_after() {
    let response = AppError::RateLimited { retry_after_secs: 42 }.into_response();
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(response.headers()["retry-after"], "42");
}
```

- [ ] **Step 2:** `cargo test -p kernel` → FAIL (variants missing).
- [ ] **Step 3:** Add the variants; `status_and_code` maps them; `into_response` adds
      `Retry-After` for `RateLimited`. Messages: "e-mail address not verified", "account
      suspended", "too many requests".
- [ ] **Step 4:** `cargo test -p kernel` → PASS.
- [ ] **Step 5:** Commit `feat(kernel): add auth error variants and Retry-After`.

### Task 2: `SessionId`, `Actor.session`, `SessionsRevoked`

**Files:** Modify `crates/kernel/src/{ids.rs,actor.rs,events.rs,lib.rs}`.

**Interfaces:**

- Produces: `kernel::SessionId(Uuid)` (same `id!` macro);
  `Actor { id: UserId, role: Role, session: SessionId }`;
  `DomainEvent::SessionsRevoked { user: UserId, sessions: Vec<SessionId> }`.

- [ ] **Step 1:** Update the existing `actor()` test helper to set `session`; add
      `sessions_revoked_is_delivered` in `events.rs` (publish/receive like the existing test).
- [ ] **Step 2:** `cargo test -p kernel` → FAIL (compile).
- [ ] **Step 3:** Implement; re-export `SessionId` from `lib.rs`.
- [ ] **Step 4:** `cargo test -p kernel` and `cargo clippy --all-targets -- -D warnings` → PASS
      (no other crate builds an `Actor` yet).
- [ ] **Step 5:** Commit `feat(kernel): carry the session on Actor and add SessionsRevoked`.

### Task 3: Lazy `ActorResolver` extractors

**Files:** Modify `crates/kernel/src/actor.rs`, `crates/kernel/Cargo.toml` (`async-trait`,
`axum` already present); Test: `actor.rs` `mod tests` with a fake resolver.

**Interfaces:**

- Produces:

```rust
#[async_trait] pub trait ActorResolver: Send + Sync {
    async fn resolve(&self, bearer_token: &str) -> Result<Actor, AppError>;
}
#[derive(Clone)] pub struct ActorResolverHandle(pub Arc<dyn ActorResolver>);
impl<S: Send + Sync> FromRequestParts<S> for Actor { type Rejection = AppError; … }
impl<S: Send + Sync> OptionalFromRequestParts<S> for Actor { type Rejection = AppError; … }
```

- [ ] **Step 1: Failing tests** (build a `Router` with one route per case and a `FakeResolver`
      that maps `"good"` → actor, `"suspended"` → `AccountSuspended`, anything else →
      `Unauthorized`, and counts calls):
  - `actor_without_header_is_unauthorized` → 401
  - `actor_with_valid_token_reaches_the_handler` → 200, body has the actor id
  - `suspended_actor_is_forbidden_with_code` → 403 `account_suspended`
  - `optional_actor_without_header_is_none` → handler sees `None`, resolver called 0 times
  - `optional_actor_with_invalid_token_is_unauthorized` → 401
  - `non_bearer_scheme_is_unauthorized` (`Authorization: Basic …`) → 401
  - `resolver_runs_once_per_request` (handler takes `Actor` twice via two extractors) → count 1
  - `missing_resolver_extension_is_internal` → 500
- [ ] **Step 2:** `cargo test -p kernel` → FAIL.
- [ ] **Step 3:** Implement: read `Authorization`, require the `Bearer ` prefix
      (case-insensitive scheme), fetch `ActorResolverHandle` from extensions (missing →
      `AppError::internal("ActorResolverHandle missing")`), cache `Result<Actor>` success in
      extensions as `Actor`.
- [ ] **Step 4:** `cargo test -p kernel` → PASS.
- [ ] **Step 5:** Commit `feat(kernel): resolve Actor lazily through ActorResolver`. Merge part
      `--kernel`.

## Part `--foundation`

### Task 4: Accounts migration

**Files:** Create `db/migrations/<ts>_identity_create_accounts.sql`; Modify root `Cargo.toml`
(sqlx feature `time`); Test: `crates/identity/tests/schema.rs`.

**Interfaces:**

- Produces: types `identity.role`, `identity.email_token_kind`; tables `users`, `sessions`,
  `refresh_tokens`, `email_tokens`, `suspensions` exactly as spec §5 (columns, FKs with
  `ON DELETE CASCADE`, indexes listed there).

- [ ] **Step 1: Failing test** `migrations_create_the_accounts_schema`: inserts a user, a
      session, a refresh token, an e-mail token and a suspension with plain SQL; asserts a
      second user with the same e-mail in different case fails with a unique violation, and
      that deleting the user cascades to the four other tables.
- [ ] **Step 2:** `cargo test -p identity --test schema` → FAIL.
- [ ] **Step 3:** Write the migration; enable sqlx `time` (map `timestamptz` to
      `time::OffsetDateTime`).
- [ ] **Step 4:** Test PASS; `scripts/check-schema-boundaries.sh` PASS.
- [ ] **Step 5:** Commit `feat(identity): create the accounts schema`.

### Task 5: Mailer

**Files:** Create `crates/identity/src/mail.rs` (tests inline).

**Interfaces:**

- Produces: `Mailer` trait and `Mail` (spec §11.4); `SmtpMailer::new(smtp_url: &str, from:
&str) -> Result<Self, AppError>` (`lettre` `AsyncSmtpTransport::<Tokio1Executor>::from_url`,
  features `builder`, `smtp-transport`, `pool`, `tokio1`, `tokio1-rustls`, `ring`,
  `webpki-roots`, no default features); `MemoryMailer::sent() -> Vec<Mail>`; mail builders
  `verify_email_mail(to, link)`, `already_registered_mail(to, login_url, reset_url)`,
  `password_changed_mail(to)`.
- Rule: use cases call `mailer.send(mail).await` after the transaction commits.
  `SmtpMailer::send` hands the message to a spawned task and returns at once (the request never
  waits for SMTP; failures are logged with the recipient domain only); `MemoryMailer::send`
  records synchronously, so tests can read the mail right after the call.

- [ ] **Step 1: Failing tests:** `memory_mailer_records_mail`,
      `verify_mail_contains_the_link_and_ignore_notice` (text contains the link and "If you did
      not create this account, ignore this e-mail").
- [ ] **Step 2–4:** FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(identity): add the Mailer with SMTP and in-memory implementations`.

### Task 6: Configuration and wiring skeleton

**Files:** Modify `services/api/src/{config.rs,state.rs,main.rs}`, `services/api/tests/*`
(state construction), `.devcontainer/compose.yaml`; Create `crates/identity/src/config.rs`.

**Interfaces:**

- Produces:

```rust
// identity
pub struct IdentityConfig {
    pub jwt_secret: SecretBytes,          // ≥ 32 bytes; Debug prints "[redacted]"
    pub public_base_url: Url,             // origin used for links, Origin check, RP id
    pub trusted_proxies: Vec<IpNet>,
    pub google_client_ids: Vec<String>,   // empty until auth-google
}
pub trait Clock: Send + Sync { fn now(&self) -> OffsetDateTime; }   // SystemClock; testing::FixedClock (advance(secs))
impl IdentityService {
    pub fn new(db: PgPool, config: IdentityConfig, mailer: Arc<dyn Mailer>, events: EventBus) -> Self; // SystemClock
    pub fn with_clock(self, clock: Arc<dyn Clock>) -> Self;   // tests
}
// services/api
impl Config { pub fn from_env() -> anyhow::Result<Self> }  // + identity: IdentityConfig, smtp_url, mail_from
impl AppState { pub fn new(db: PgPool, config: &Config) -> anyhow::Result<Self> }
```

- [ ] **Step 1: Failing tests** in `config.rs`: `missing_jwt_secret_is_an_error`,
      `short_jwt_secret_is_an_error` (31 bytes), `trusted_proxies_parse_cidrs`,
      `unset_trusted_proxies_trust_nobody`, `debug_output_hides_the_secret`. Parse from a
      `HashMap` source so tests do not touch the process environment
      (`Config::from_vars(impl Fn(&str) -> Option<String>)`, `from_env` calls it).
- [ ] **Step 2:** FAIL.
- [ ] **Step 3:** Implement; `main.rs` builds `SmtpMailer` (Task 5) from `SMTP_URL`/`MAIL_FROM`;
      every expiry in later tasks reads `self.clock.now()`, never `OffsetDateTime::now_utc()`. Add to
      `compose.yaml` `workspace.environment`: `JWT_SECRET` (dev-only value, commented as such),
      `PUBLIC_BASE_URL=http://localhost:8080`, `SMTP_URL=smtp://mailpit:1025`,
      `MAIL_FROM=no-reply@solaris.test`,
      `TRUSTED_PROXIES=10.0.0.0/8,172.16.0.0/12,192.168.0.0/16`; add service
      `mailpit: image: axllent/mailpit:v1.33.0, ports: ['8025:8025']` (no volumes). Add the
      `MAIL`/`JWT` variables to the CI `rust` job env only if a test needs the real config.
- [ ] **Step 4:** `cargo test` (whole workspace) PASS.
- [ ] **Step 5:** Commit `feat(api): load identity configuration and add Mailpit`. Update
      `services/api/CLAUDE.md` (config list) and the README dev section (Mailpit UI). Merge part
      `--foundation`.

## Part `--limits`

### Task 7: Rate limiter and client IP

**Files:** Create `crates/identity/src/rate_limit.rs`; Modify services (calls),
`services/api/src/main.rs` (connect info), `infra/caddy/Caddyfile.dev`; Test:
`crates/identity/tests/{rate_limits.rs,client_ip.rs}`.

**Interfaces:**

- Produces:

```rust
pub enum Rule { LoginPerIp, LoginFailuresPerEmail, RegisterPerIp, ResendPerEmail, ResendPerIp,
                RefreshPerIp, PasswordChangePerUser, UsernameChangePerUser }
impl RateLimiter {
    pub fn new() -> Self;                                         // quotas from spec §12
    pub fn check(&self, rule: Rule, key: &str) -> Result<(), AppError>;   // RateLimited { retry_after_secs }
    pub fn peek(&self, rule: Rule, key: &str) -> Result<(), AppError>;    // for LoginFailuresPerEmail: check without consuming
    pub fn retain_recent(&self);
}
pub struct ClientIp(pub IpAddr);   // FromRequestParts<IdentityService>
```

`IdentityService` owns one `RateLimiter`. The use cases of Tasks 10–14 take `ip: IpAddr` where a
rule needs it and call `check` first; each of those tasks tests its own rules. `main.rs` serves
with `into_make_service_with_connect_info::<SocketAddr>()`. Caddyfile:
`reverse_proxy workspace:3000 { header_up X-Real-IP {remote_host} }` in both `/api/*` and
`/ws` handles.

- [ ] **Step 1: Failing tests** (`rate_limits.rs`, limiter only):
      `quota_allows_exactly_the_configured_number` (`LoginPerIp`: 10 Ok, 11th `RateLimited`
      with `retry_after_secs` in 1..=60), `keys_are_independent`, `peek_does_not_consume`,
      `retain_recent_keeps_active_keys`.
- [ ] **Step 2: Failing tests** (`client_ip.rs`, extractor on a tiny router):
      `peer_address_is_used_without_a_trusted_proxy`,
      `x_real_ip_is_used_from_a_trusted_proxy`, `x_real_ip_is_ignored_from_an_untrusted_peer`,
      `x_forwarded_for_is_ignored`, `missing_connect_info_falls_back_to_localhost`.
- [ ] **Step 3–5:** FAIL → implement (governor `RateLimiter::keyed` per rule; time until
      next permitted cell → `retry_after_secs` rounded up) → PASS.
- [ ] **Step 6:** Commit `feat(identity): add the keyed rate limiter and client IP`; flip
      SEC-41. Merge part `--limits`.

## Part `--accounts`

### Task 8: Pure account rules

**Files:** Modify `crates/identity/src/domain.rs` (tests inline).

**Interfaces:**

- Produces:

```rust
pub struct Email(String);            // normalised: trimmed; compare via citext
pub struct Username(String);         // lowercase
pub fn parse_email(raw: &str) -> Result<Email, AppError>;
pub fn parse_username(raw: &str) -> Result<Username, AppError>;
pub fn check_password(password: &str, email: &Email, username: &Username) -> Result<(), AppError>;
pub const RESERVED_USERNAMES: &[&str] = &["admin","administrator","api","auth","me","mod","moderator","root","settings","solaris","support","system","www"];
```

- [ ] **Step 1: Failing tests:** `email_is_trimmed`, `email_needs_one_at_and_a_dotted_domain`
      (`"a@b"`, `"a@@b.c"`, `"a b@c.d"` rejected), `email_longer_than_254_is_rejected`,
      `username_is_lowercased` (`"Ada_1"` → `"ada_1"`), `username_length_3_to_30`,
      `username_rejects_other_characters` (`"ada-1"`, `"ada.1"`, `"ğ"`),
      `reserved_usernames_are_rejected` (`"Admin"`), `password_shorter_than_10_is_rejected`,
      `password_longer_than_128_is_rejected`, `password_length_counts_characters`
      (`"ğ".repeat(10)` passes length), `common_password_is_rejected_with_a_hint`
      (`"password123"` → `Validation` with non-empty message),
      `password_containing_the_username_scores_low` (`"ada_lovelace"` + `"1990"` for user
      `ada_lovelace`), `strong_passphrase_is_accepted` (`"correct horse battery staple"`).
- [ ] **Step 2:** `cargo test -p identity domain` → FAIL.
- [ ] **Step 3:** Implement; zxcvbn with `&[email, username]`, require `Score::Three`; the
      message joins zxcvbn's warning and first suggestion when present, else "password is too
      weak".
- [ ] **Step 4:** PASS. **Step 5:** Commit `feat(identity): add e-mail, username and password rules`.

### Task 9: Tokens and password hashing

**Files:** Create `crates/identity/src/{tokens.rs,password.rs}` (tests inline).

**Interfaces:**

- Produces:

```rust
// tokens.rs
pub struct Claims { sub: UserId, sid: SessionId, iat: i64, exp: i64, iss: String, aud: String }
pub fn issue_access_token(secret: &SecretBytes, user: UserId, session: SessionId, now: OffsetDateTime) -> String; // exp = now + 900 s
pub fn verify_access_token(secret: &SecretBytes, token: &str, now: OffsetDateTime) -> Result<(UserId, SessionId), AppError>; // Unauthorized on any failure
pub struct OpaqueToken { pub plain: String /* base64url, 32 bytes */, pub hash: [u8; 32] /* SHA-256 */ }
pub fn new_opaque_token() -> OpaqueToken;
pub fn hash_opaque(plain: &str) -> [u8; 32];
// password.rs
pub async fn hash_password(password: String) -> Result<String, AppError>;            // spawn_blocking, Argon2::default()
pub async fn verify_password(password: String, phc: Option<String>) -> Result<bool, AppError>; // None → verify against DUMMY_HASH, return false
pub fn needs_rehash(phc: &str) -> bool;
```

- [ ] **Step 1: Failing tests:** `access_token_round_trips`, `expired_access_token_is_rejected`
      (now + 931 s), `token_signed_with_another_secret_is_rejected`,
      `alg_none_token_is_rejected` (hand-built `eyJhbGciOiJub25lIn0…`),
      `wrong_audience_is_rejected`, `opaque_tokens_are_unique_and_43_chars`,
      `hash_opaque_matches_the_issued_hash`, `password_hash_verifies`,
      `wrong_password_does_not_verify`, `missing_hash_verifies_false`,
      `hash_uses_argon2id_defaults` (PHC starts with `$argon2id$v=19$m=19456,t=2,p=1$`).
- [ ] **Step 2:** FAIL. **Step 3:** Implement (`jsonwebtoken` `Validation::new(Algorithm::HS256)`
      with `set_audience`, `set_issuer`, `leeway = 30`; `DUMMY_HASH` is a real argon2id hash of a
      random string, generated once and pasted as a constant).
- [ ] **Step 4:** PASS. **Step 5:** Commit `feat(identity): add token and password primitives`.

### Task 10: Register, verify, resend

**Files:** Create `crates/identity/src/store/{users.rs,email_tokens.rs}`,
`crates/identity/src/service/accounts.rs`, `crates/identity/src/http/auth.rs`,
`crates/identity/src/testing.rs` (feature `test-util`); Test:
`crates/identity/tests/{register.rs,verify_email.rs}`.

**Interfaces:**

- Consumes: Tasks 5–9 (`Mailer`, config/clock, `RateLimiter`/`ClientIp`, domain rules, tokens).
- Produces:

```rust
pub struct RegisterInput { pub email: String, pub username: String, pub password: String, pub ip: IpAddr }
impl IdentityService {
    pub async fn register(&self, input: RegisterInput) -> Result<(), AppError>;      // always Ok for e-mail cases; Conflict for username
    pub async fn verify_email(&self, token: &str) -> Result<(), AppError>;
    pub async fn resend_verification(&self, email: &str, ip: IpAddr) -> Result<(), AppError>;
}
// testing.rs (feature "test-util")
pub fn test_service(db: PgPool) -> (IdentityService, Arc<MemoryMailer>);
pub async fn register_and_verify(svc: &IdentityService, mailer: &MemoryMailer, email: &str, username: &str, password: &str) -> UserId;
pub fn link_token(mail: &Mail) -> String;   // text after "#token="
```

Routes: `POST /auth/register` → 202, `POST /auth/verify-email` → 204,
`POST /auth/verify-email/resend` → 202 (DTOs `RegisterRequest`, `VerifyEmailRequest`,
`ResendRequest`, all `ToSchema`, listed in `ApiDoc`).

- [ ] **Step 1: Failing tests** (`register.rs`):
  - `register_creates_an_unverified_user_and_sends_a_link`
  - `register_with_a_verified_email_sends_a_notice_and_creates_nothing`
  - `register_with_a_pending_email_replaces_the_pending_account` (old token no longer verifies)
  - `pending_account_username_is_free_for_its_replacement` (same e-mail + same username → Ok)
  - `register_with_a_taken_username_is_conflict`
  - `register_with_different_case_hits_the_same_account`
  - `weak_password_is_validation`
  - `sixth_registration_per_hour_from_one_ip_is_rate_limited`
- [ ] **Step 2: Failing tests** (`verify_email.rs`): `valid_link_verifies_once`
      (second use → `Validation`), `expired_link_is_rejected` (set `expires_at` in the past via
      SQL or `FixedClock::advance`), `resend_for_unknown_email_is_ok_and_sends_nothing`,
      `resend_invalidates_older_links`, `resend_over_the_limit_is_silent` (4th within an hour:
      `Ok`, no mail).
- [ ] **Step 3:** FAIL. **Step 4:** Implement (one transaction per use case; delete-and-replace a
      pending account inside the transaction; link =
      `{public_base_url}/verify-email#token={plain}`).
- [ ] **Step 5:** PASS. **Step 6:** Commit `feat(identity): register and verify e-mail addresses`;
      flip SEC-30 (register/resend), SEC-60, SEC-66 (verify), SEC-69 (register/resend).

### Task 11: Login

**Files:** Create `crates/identity/src/store/{sessions.rs,suspensions.rs}`,
`crates/identity/src/service/sessions.rs`; Modify `http/auth.rs`; Test:
`crates/identity/tests/login.rs`.

**Interfaces:**

- Produces:

```rust
pub struct LoginInput { pub email: String, pub password: String, pub user_agent: Option<String>, pub ip: IpAddr }
pub struct IssuedTokens { pub access_token: String, pub expires_in: i64, pub refresh_token: String, pub user: Me }
impl IdentityService { pub async fn login(&self, input: LoginInput) -> Result<IssuedTokens, AppError>; }
pub struct Me { id, email, username, role, has_password, google_linked: bool /* false */, passkey_count: i64 /* 0 */, created_at }
```

HTTP `POST /auth/login` → `200 TokenResponse` (spec §9.1); web: `Set-Cookie` and no
`refresh_token` in the body; `X-Client: mobile`: `refresh_token` in the body, no cookie.

- [ ] **Step 1: Failing tests:** `login_returns_tokens_for_a_verified_user`,
      `wrong_password_is_unauthorized`, `unknown_email_is_unauthorized_with_the_same_message`,
      `google_only_account_cannot_log_in_with_a_password` (insert with `password_hash = NULL`),
      `unverified_user_gets_email_not_verified`, `suspended_user_gets_account_suspended`,
      `login_rehashes_outdated_hashes` (seed a hash with `m=4096`),
      `eleventh_login_in_a_minute_is_rate_limited`,
      `five_failures_throttle_that_email_only` (6th attempt refused even with the right
      password; another e-mail from the same IP still works),
      `successful_logins_do_not_consume_the_failure_budget`.
- [ ] **Step 2–4:** FAIL → implement (order: credentials → verified → suspended; session
      `expires_at = now + 90 d`, refresh `expires_at = now + 30 d`) → PASS.
- [ ] **Step 5:** Commit `feat(identity): log in with e-mail and password`; flip SEC-10,
      SEC-30 (login timing), SEC-61, SEC-65.

### Task 12: Actor resolver

**Files:** Create `crates/identity/src/service/resolver.rs`; Modify `services/api/src/{lib.rs,
openapi.rs}`; Test: `crates/identity/tests/resolver.rs`.

**Interfaces:**

- Consumes: `kernel::ActorResolver` (Task 3).
- Produces: `impl ActorResolver for IdentityService` (spec §7.1: verify JWT, one query, errors);
  `/api` router layer `Extension(ActorResolverHandle(Arc::new(state.identity.clone())))`;
  OpenAPI `bearer` HTTP security scheme (JWT) registered by a utoipa `Modify` in `openapi.rs`.

- [ ] **Step 1: Failing tests** (`resolver.rs`): `valid_token_resolves_to_actor_with_session`,
      `revoked_session_is_unauthorized`, `expired_session_is_unauthorized`,
      `suspended_user_is_account_suspended`, `lifted_suspension_no_longer_blocks`,
      `role_change_takes_effect_on_the_next_request` (update `role` via SQL, resolve again).
- [ ] **Step 2–4:** FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(identity): resolve actors from access tokens`; flip SEC-02, SEC-12.

### Task 13: Refresh, logout, logout-all

**Files:** Modify `service/sessions.rs`, `http/auth.rs`; Test:
`crates/identity/tests/{refresh.rs,sessions.rs}`, `services/api/tests/auth_http.rs`.

**Interfaces:**

- Produces:

```rust
impl IdentityService {
    pub async fn refresh(&self, refresh_token: &str, ip: IpAddr) -> Result<IssuedTokens, AppError>;
    pub async fn logout(&self, refresh_token: Option<&str>) -> Result<(), AppError>;
    pub async fn logout_all(&self, actor: &Actor) -> Result<(), AppError>;
}
```

HTTP: token from the `solaris_refresh` cookie (then `Origin` must equal the
`public_base_url` origin, else `401`) or from the JSON body `{refresh_token}`; logout always
`204` and clears the cookie (`Max-Age=0`, same path).

- [ ] **Step 1: Failing tests** (`refresh.rs`): `refresh_rotates_the_token`,
      `reuse_revokes_session` (old token after rotation → 401; the new one → 401 too;
      `SessionsRevoked` published with that session; a warning is logged without the token),
      `concurrent_refresh_with_same_token_revokes_session` (two `tokio::join!` refreshes →
      one Ok, then both later tokens fail), `expired_refresh_token_is_unauthorized`,
      `refresh_after_absolute_expiry_is_unauthorized`, `refresh_for_suspended_user_is_forbidden`,
      `refresh_token_never_outlives_the_session` (`expires_at` capped),
      `thirty_first_refresh_in_a_minute_from_one_ip_is_rate_limited`.
- [ ] **Step 2: Failing tests** (`sessions.rs`): `logout_revokes_only_that_session` (publishes `SessionsRevoked` with it),
      `logout_without_token_is_ok`, `logout_all_revokes_every_session_and_publishes_once`.
- [ ] **Step 3: Failing tests** (`auth_http.rs`): `web_login_sets_a_strict_http_only_cookie`
      (all attributes of spec §7.3; body has no `refresh_token`),
      `mobile_login_returns_the_refresh_token_in_the_body`,
      `cookie_refresh_from_a_foreign_origin_is_unauthorized`,
      `cookie_refresh_without_origin_is_unauthorized`, `logout_clears_the_cookie`.
- [ ] **Step 4:** FAIL. **Step 5:** Implement: refresh selects the token row
      `FOR UPDATE`; used → revoke (`refresh_reuse`), commit, publish, return `Unauthorized`.
- [ ] **Step 6:** PASS. **Step 7:** Commit `feat(identity): rotate refresh tokens and log out`;
      flip SEC-11, SEC-13, SEC-62, SEC-63, SEC-64 (logout), SEC-100, SEC-101.

### Task 14: Me, password change, username change

**Files:** Create `crates/identity/src/http/users.rs`; Modify services; Test:
`crates/identity/tests/account_settings.rs`, `services/api/tests/protected_routes.rs`.

**Interfaces:**

- Produces: `me(&Actor) -> Me`; `change_password(&Actor, current: String, new: String)`;
  `change_username(&Actor, username: &str) -> Me`. Routes `GET /auth/me`,
  `POST /auth/password/change` (204), `PATCH /users/me/username` (200 `Me`), all
  `security(("bearer" = []))`.

- [ ] **Step 1: Failing tests:** `me_returns_the_current_user`,
      `password_change_keeps_only_the_current_session` (two logins; change from session A; A's
      refresh works, B's fails; `SessionsRevoked` lists B only; `password_changed_mail` sent),
      `wrong_current_password_is_unauthorized`, `weak_new_password_is_validation`,
      `username_change_frees_the_old_name` (another user can then take it),
      `username_change_to_a_taken_name_is_conflict`,
      `sixth_password_change_in_15_minutes_is_rate_limited`,
      `sixth_username_change_in_a_day_is_rate_limited`.
- [ ] **Step 2: Failing test** (`protected_routes.rs`):
      `every_bearer_route_rejects_requests_without_a_token` — load `api::openapi::document()`,
      for each path + method whose `security` contains `bearer`, substitute path params with
      `Uuid::nil()`, send a JSON body `{}` where the operation has a request body, assert `401`;
      also assert the set contains `GET /api/auth/me` (so an empty set cannot pass).
- [ ] **Step 3–5:** FAIL → implement → PASS. Run `yarn api:generate`.
- [ ] **Step 6:** Commit `feat(identity): add me, password change and username change`; flip
      SEC-01, SEC-64 (change).

### Task 14a: Account deletion (spec §6.1, ADR 0020)

**Files:** Create `crates/identity/src/service/delete.rs`; Modify `http/auth.rs`; Test:
`crates/identity/tests/delete_account.rs`, `services/api/tests/auth_http.rs`.

**Interfaces:**

- Produces: `delete_account(&Actor, DeleteAccountInput { password: Option<String>, username:
Option<String> }) -> Result<(), AppError>`; route `DELETE /auth/account` (bearer) → `204`,
  clears the cookie.

- [ ] **Step 1: Failing tests:** the eight tests of spec §6.1, plus HTTP
      `delete_account_clears_the_cookie`.
- [ ] **Step 2–4:** FAIL → implement (limit → Admin `409` → confirmation `422` → one transaction:
      read live session ids, `DELETE … WHERE id = $1 AND role <> 'admin'` → publish
      `SessionsRevoked` after commit) → PASS. `yarn api:generate`.
- [ ] **Step 5:** Commit `feat(identity): let users delete their account`; flip SEC-ID-02,
      SEC-ID-03, SEC-ID-09 (identity part). Merge part `--accounts`.

## Part `--contracts`

### Task 15: WebSocket ticket

**Files:** Create `crates/identity/src/service/ws.rs`; Modify `http/auth.rs`; Test:
`crates/identity/tests/ws_ticket.rs`.

**Interfaces:**

- Produces: `issue_ws_ticket(&Actor) -> WsTicket { ticket: String, expires_in: 30 }`;
  `redeem_ws_ticket(&self, ticket: &str) -> Result<Actor, AppError>` (spec §11.3; in-memory
  `Mutex<HashMap<[u8;32] /*hash*/, (Actor, OffsetDateTime)>>`; redemption removes the entry and
  re-checks session and suspension); `sweep_ws_tickets()`. Route `POST /auth/ws-ticket`
  (bearer).

- [ ] **Step 1: Failing tests:** `ticket_redeems_once`, `ticket_expires_after_30_seconds`
      (`FixedClock::advance(31)`),
      `ticket_for_a_revoked_session_is_unauthorized`,
      `ticket_for_a_suspended_user_is_account_suspended`, `unknown_ticket_is_unauthorized`.
- [ ] **Step 2–4:** FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(identity): issue single-use WebSocket tickets`; flip SEC-102
      (ticket part).

Also in Task 15: `ensure_session_active(&Actor)` with tests
`active_session_passes_the_recheck`, `revoked_session_fails_the_recheck`,
`suspended_user_fails_the_recheck`, `deleted_user_fails_the_recheck`.

### Task 15a: Web hand-off code (spec §8.6, ADR 0021)

**Files:** Create `crates/identity/src/service/handoff.rs` (shares the in-memory store type with
`ws.rs`); Modify `http/auth.rs`; Test: `crates/identity/tests/web_handoff.rs`,
`services/api/tests/auth_http.rs`.

**Interfaces:**

- Produces: `issue_web_handoff(&Actor) -> WebHandoff { code, expires_in: 60 }`;
  `redeem_web_handoff(code, user_agent, ip) -> IssuedTokens` (new session); routes
  `POST /auth/web-handoff` (bearer), `POST /auth/web-handoff/redeem` (`Origin` checked, web
  transport only).

- [ ] **Step 1: Failing tests:** the tests of spec §8.6.
- [ ] **Step 2–4:** FAIL → implement → PASS. `yarn api:generate`.
- [ ] **Step 5:** Commit `feat(identity): hand a mobile session over to the web`; flip SEC-ID-05.

### Task 16: `AccessPolicy` first version

**Files:** Create `crates/identity/src/policy.rs`; Test: `crates/identity/tests/policy.rs`.

**Interfaces:**

- Produces: `Scope`, `PrivacyLevel`, `AccessPolicy` with the six methods of spec §11.2,
  `IdentityService::policy() -> AccessPolicy`. Behaviour now: own content visible; staff see
  everything; suspended owner hidden (`NotFound`) from non-staff; everything else visible;
  `is_blocked` → `false`; `blocked_with` → empty; `visible_owners` keeps order-independent set
  semantics.

- [ ] **Step 1: Failing tests:** `anyone_sees_a_normal_users_content`,
      `anonymous_sees_public_content`, `suspended_owner_is_hidden_from_users`,
      `suspended_owner_is_visible_to_moderators`, `owner_sees_own_content_while_suspended`,
      `visible_owners_filters_suspended_owners`, `nobody_is_blocked_yet`.
- [ ] **Step 2–4:** FAIL → implement (one query per call; `visible_owners` uses
      `= ANY($1)`) → PASS.
- [ ] **Step 5:** Commit `feat(identity): add the AccessPolicy contract`. Merge part `--contracts`.

## Part `--finish`

### Task 17: Jobs and log hygiene

**Files:** Create `crates/identity/src/jobs.rs`; Modify `services/api/src/main.rs` (hourly
tokio interval); Test: `crates/identity/tests/cleanup.rs`,
`services/api/tests/no_secrets_in_logs.rs`.

**Interfaces:**

- Produces: `identity::jobs::cleanup(&IdentityService) -> Result<CleanupReport, AppError>`
  (deletes expired/used refresh and e-mail tokens older than their expiry, accounts unverified
  for 7 days; sweeps ws tickets and `RateLimiter::retain_recent`).

- [ ] **Step 1: Failing tests:** `cleanup_deletes_accounts_unverified_for_seven_days`
      (6-day-old kept, 8-day-old deleted, verified 8-day-old kept),
      `cleanup_deletes_expired_tokens`; `secrets_never_reach_the_logs` (`tracing-test`:
      register, verify, login, refresh, change password through HTTP; assert the logs contain
      neither the password, the refresh token, the access token nor the verification token).
- [ ] **Step 2–4:** FAIL → implement → PASS.
- [ ] **Step 5:** Commit `feat(identity): clean up expired tokens and unverified accounts`; flip
      SEC-32, SEC-80, SEC-81.

### Task 17a: First Admin (spec §6.2, ADR 0021)

**Files:** Create `crates/identity/src/operator.rs` (`Operator::new(db).grant_admin(email) ->
Result<GrantAdmin, AppError>`, `GrantAdmin::{Granted, AlreadyAdmin}`),
`services/api/src/bin/grant_admin.rs` (reads only `DATABASE_URL`), root `package.json` script
`admin:grant`; Test: `crates/identity/tests/grant_admin.rs`.

- [ ] **Step 1: Failing tests:** `grants_admin_to_a_verified_account`, `second_run_changes_nothing`,
      `unknown_or_unverified_email_is_refused`.
- [ ] **Step 2–4:** FAIL → implement → PASS (exit codes 0 / 0 / 1).
- [ ] **Step 5:** Commit `feat(api): add the grant_admin command for the first Admin`; flip
      SEC-ID-01 (operator part); README (staging step) and `services/api/CLAUDE.md`.

### Task 18: Demo seed, docs, task PR

**Files:** Create `db/seed/010_identity_users.sql`; Modify `docs/security.md`,
`crates/identity/CLAUDE.md` (Public API: planned → available), `services/api/CLAUDE.md`,
README (demo accounts, Mailpit), `docs/dev-log/`.

- [ ] **Step 1:** Add `#[test] #[ignore] fn print_demo_password_hash()` in `password.rs`; run
      `cargo test -p identity print_demo_password_hash -- --ignored --nocapture` to get the hash
      of `solaris-demo-2026`.
- [ ] **Step 2:** Write the seed: the eight users of spec §15 (fixed ids, verified, roles),
      header comment with the password and "development only".
- [ ] **Step 3:** Verify: `yarn db:reset`, then log in as `ada@solaris.test` through
      `curl -i -X POST localhost:8080/api/auth/login -H 'content-type: application/json'
-d '{"email":"ada@solaris.test","password":"solaris-demo-2026"}'` → `200`, cookie set;
      register a new user and see the mail at http://localhost:8025.
- [ ] **Step 4:** Flip every remaining auth-core row in `docs/security.md` to `done` with test
      names; update CLAUDE.md files; dev-log entry if setup changed (Mailpit, env vars).
- [ ] **Step 5:** Commit `feat(identity): seed demo accounts`; merge part `--finish`; open the
      task PR `feat(identity): authentication core` into `develop` (body: parts, kernel /
      services/api / devcontainer / Caddy / root Cargo.toml changes and their reviewers). Do not
      merge it.

**auth-core done when:** all tasks merged into `feat/identity-auth-core`; full checks green;
CI green on the PR; manual check of Step 3 above; `docs/security.md` rows for auth-core are
`done`.

---

# Session auth-recovery (outline)

Task branch `feat/identity-auth-recovery`, after auth-core is on `develop`.

1. **Forgot password** (`POST /auth/password/forgot`): `forgot_password(email, ip)`; rules
   `ForgotPerEmail` (3/h) and `ForgotPerIp` (10/h), silent; mail
   `{public_base_url}/reset-password#token=…`, 30 min; invalidates older reset tokens. Tests:
   unknown e-mail → 202, no mail; known → one mail; over the limit → 202, no mail; response
   time of unknown vs known within the same order (no DB-dependent early return before the
   hash-free path — assert both paths call the same helpers).
2. **Reset password** (`POST /auth/password/reset {token, new_password}`): zxcvbn, hash, revoke
   all sessions (publish `SessionsRevoked`), mark the token used, `password_changed_mail`. A
   Google-only user gets a password this way. Tests: valid, reused, expired, weak password, all
   sessions revoked, Google-only user can then log in with the password.
3. Flip SEC-30 (forgot), SEC-64 (reset), SEC-66 (reset). Web pages are in `auth-web`.

# Session auth-google (outline)

Task branch `feat/identity-auth-google`. Needs Google OAuth client ids (manual, see the PR).

1. Migration `<ts>_identity_create_oauth_identities.sql` (spec §5).
2. `GoogleVerifier`: fetch `https://www.googleapis.com/oauth2/v3/certs` with `reqwest` 0.13
   (rustls), cache keys until `Cache-Control: max-age` expires, verify RS256 with
   `jsonwebtoken`, `iss ∈ {accounts.google.com, https://accounts.google.com}`,
   `aud ∈ GOOGLE_CLIENT_IDS`, `exp`, `email_verified == true`. Put the key source behind a trait
   so tests use a local RSA key pair (no network in tests).
3. `POST /auth/google` (flows of spec §8.3; generated username from the e-mail local part,
   reduced to `[a-z0-9_]`, padded/truncated to 3–30, suffix `2`, `3`, … on conflict or reserved
   name) returns `TokenResponse` + `created`; `POST/DELETE /auth/google/link`.
4. `GOOGLE_CLIENT_IDS` unset → routes answer `404`, warning at startup. `Me.google_linked` real.
5. Tests: known sub, auto-link to verified account, pending account replaced, new account,
   wrong aud, unverified Google e-mail, expired token, unlink without password → 409, suspended
   user → 403. Flip SEC-31, SEC-67, SEC-70.

# Session auth-passkey (outline)

> **Not built** ([ADR 0032](../../decisions/0032-passkeys-not-built.md), 2026-12-08): passkeys
> are not part of this release. Draft #187 was closed; the branch `feat/identity-auth-passkey`
> is kept. The outline stays as the starting point if they come back.

Task branch `feat/identity-auth-passkey`. Web only; mobile after the domain (ADR 0014 checklist).

1. Migration for `passkeys` and `webauthn_challenges` (spec §5); sqlx `json` feature.
2. `webauthn-rs` 0.6 `Webauthn` built from `PUBLIC_BASE_URL` (RP id = host, origin = origin).
   Storing ceremony state in the database needs the crate's state-serialisation feature
   (check docs.rs for its current name); challenges expire after 5 minutes and are single use.
3. Routes of spec §9.2: register start/finish (bearer), login start/finish (discoverable
   credentials, no e-mail; same session issuing as password login, same suspension check and
   `RefreshPerIp`-style limit), list, delete. `Me.passkey_count` real.
4. Tests with webauthn-rs's software authenticator (if available in 0.6) or recorded ceremony
   fixtures. Flip SEC-68.
