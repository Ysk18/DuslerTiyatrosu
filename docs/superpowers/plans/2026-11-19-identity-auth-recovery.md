# Identity auth-recovery Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Password forgot/reset (spec §8.5) and the deferred auth-core minors from #69.

**Architecture:** Everything stays in `identity` (service use cases, `store/` SQL, thin
`http/auth.rs` handlers) on top of auth-core's helpers: `RateLimiter`/`Rule`, `email_tokens`,
`new_opaque_token`/`hash_opaque`, `check_password`, `hash_password`, `send_mail`,
`publish_revoked`. No migration: the `reset_password` token kind already exists.

**Tech Stack:** Rust 2024, axum 0.8, sqlx 0.9 (PostgreSQL 17), utoipa, tokio, argon2, zxcvbn.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§6, §7.2, §8.5, §9, §12,
§13, §17, §18). Outline: `2026-11-07-identity-auth.md`, "Session auth-recovery".

## Global Constraints

- Branches (ADR 0012): task `feat/identity-auth-recovery`; parts `--reset`, `--core-fixes`,
  `--finish` (+ `--review-fixes`), each merged with `git merge --no-ff`.
- Reset link `{PUBLIC_BASE_URL}/reset-password#token=…`, 30 minutes, 32 random bytes stored as
  SHA-256, single use; a new link invalidates older unused ones.
- Forgot: `202` always (also over the limit, nothing sent); `422` only for a malformed e-mail;
  3/hour per e-mail and 10/hour per IP.
- Reset: `204`; `422 validation` for an invalid/expired/used token or a weak password; `429` +
  `Retry-After`. Password rule = `domain::check_password` (10–128 chars, zxcvbn ≥ 3).
- Mails E-03 `reset` (`expires_in` "30 minutes") and E-04 `changed` (Istanbul time).
- Never log tokens, links, passwords or addresses (NFR-37 failure log: template + domain).
- Error codes unchanged: no new `AppError` variant, no new response on an existing route.

## Review Focus

1. Forgot for an unknown e-mail must not differ in shape or noticeably in time → both branches
   run one SQL statement (`issue_reset_token`); test `forgot_for_unknown_email_is_ok_and_sends_nothing`.
2. A weak new password must not burn the link → token consumed only after the password passed;
   test `weak_password_keeps_the_link_usable`.
3. Two resets with the same token at once → consume is one `UPDATE … WHERE used_at IS NULL`;
   test `concurrent_resets_with_one_token_succeed_once`.
4. An unverified account resets → reset marks it verified (the link proves the address);
   test `reset_verifies_an_unverified_account`.
5. Reset over the mail outage still `204`; test `reset_answers_as_usual_when_the_mail_service_is_down`.

---

### Task 1 (`--reset`): forgot and reset use cases

**Files:** Create `crates/identity/src/service/recovery.rs`, `crates/identity/tests/password_reset.rs`.
Modify `service/mod.rs`, `store/email_tokens.rs` (`Kind::ResetPassword`), `rate_limit.rs`,
`mail.rs` (+ `RESET` template), `tests/rate_limits.rs`.

**Interfaces (produces):**

- `IdentityService::forgot_password(&self, email: &str, ip: IpAddr) -> Result<(), AppError>`
- `IdentityService::reset_password(&self, token: &str, new_password: String, ip: IpAddr) -> Result<(), AppError>`
- `Rule::ForgotPerEmail` (3/h, `forgot_per_email`), `Rule::ForgotPerIp` (10/h, `forgot_per_ip`),
  `Rule::ResetPerIp` (30/min, `reset_per_ip`; the spec lists none, modelled on the other
  anonymous single-use-token route, hand-off redeem).
- `mail::reset_password_mail(to, username, link) -> Mail` (template `reset`).
- `store::email_tokens::issue_reset_token(conn, email, hash, now, expires) -> Option<(email, username)>`:
  one statement (CTE) that finds the user, invalidates their unused reset tokens and inserts the
  new one; `email_tokens::find_valid(conn, kind, hash, now) -> Option<UserRow>`.

- [ ] Tests first (`#[sqlx::test]`): happy path (mail E-03 with `/reset-password#token=`, 43-char
      token, "30 minutes"; reset → new password logs in, old fails; E-04 sent); unknown e-mail → `Ok`,
      no mail; malformed → `Validation`; expired (30 min + 1 s), used, replaced (second forgot) token
      → `Validation`; weak password → `Validation` and the link still works; all sessions revoked +
      one `SessionsRevoked` with every session; Google-only (hash NULL) sets a password and logs in;
      unverified account → verified after reset; forgot 4×/hour per e-mail → 3 mails, all `Ok`;
      10/hour per IP → 11th silent; reset 31st/min per IP → `RateLimited`; mail down → `Ok`, log
      has no token/address; concurrent double reset → exactly one `Ok`.
- [ ] Run, watch them fail (missing methods), implement, run green.

### Task 2 (`--reset`): HTTP routes, contract, logs, register

**Files:** `crates/identity/src/http/{auth.rs,mod.rs}`, `services/api/tests/auth_http.rs`,
`services/api/tests/no_secrets_in_logs.rs`, `contracts/`, `packages/api-types/`, `docs/security.md`.

- `POST /api/auth/password/forgot` `ForgotPasswordRequest { email }` → `202`;
  `POST /api/auth/password/reset` `ResetPasswordRequest { token, new_password }` → `204`.
  `JsonBody`, `ClientIp`, `#[utoipa::path]` without bearer, listed in `ApiDoc`.
- [ ] HTTP tests: shapes (`202` empty, `204`, `422` code `validation`, `429` + `Retry-After`);
      no-secrets test extended with forgot + reset (token, third password).
- [ ] `yarn api:generate`; flip SEC-30, SEC-64, SEC-66, SEC-69 to `done` with test names.

### Task 3 (`--core-fixes`): the nine deferred items

Each gets a test that fails first, then the fix:

1. `concurrent_deletions_both_answer_ok` + `delete_with_an_account_already_gone_is_ok`: lock the
   user row first (`users::lock_for_delete`); a missing user → `Ok` (idempotent `204`).
2. `deletion_racing_refresh_never_fails_internally` (deterministic with a held row lock) and
   `login_racing_deletion_is_unauthorized`: lock order user → session → token on refresh
   (`FOR KEY SHARE` on the user first); FK violation on `insert_session` → `Unauthorized`.
3. `concurrent_wrong_passwords_never_exceed_the_failure_limit`: count before verifying
   (`check`), give the slot back after correct credentials (`KeyedLimit::refund`).
4. `refresh_for_an_unverified_user_is_unauthorized` + resolver twin: one shared
   `session_state` check (alive, suspended, verified) for both paths; unverified → `401`
   (no contract change).
5. Weak tests: `cleanup_…_keeps_reuse_evidence`, `garbage_token_…_without_a_query`,
   `lifted_or_ended_suspension_no_longer_blocks`.
6. `sql_lives_only_in_store` (source scan); move clean-up SQL into `store/`.
7. `public_base_url_is_normalised` (case, default port, trailing slash).
8. Drop `use_pem` from `jsonwebtoken` (build + tests prove nothing used it).
9. `tests/dummy_hash.rs::service_construction_prepares_the_dummy_hash` (own binary, fresh static):
   `DUMMY_HASH` becomes a `OnceLock` warmed in `IdentityService::new`.

### Task 4 (`--finish`)

`crates/identity/CLAUDE.md`, spec §19 + "auth-recovery notes", dev-log, manual check with
Mailpit, whole-branch review, PR.
