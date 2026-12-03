# Identity auth-google Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Sign in, sign up, link and unlink with Google (ID tokens only) on the API, the web and
the app, and confirm a Google-only account's deletion with a fresh Google ID token.

**Architecture:** `identity` verifies Google ID tokens itself (RS256 against Google's JWKS, cached
per `Cache-Control`) behind a `GoogleKeys` trait, so tests sign tokens with a key made in the test.
`oauth_identities` maps `(provider, subject)` to a user. The web uses Google Identity Services
(GIS) buttons; the app uses `google_sign_in`. Both send the ID token to the API; the client
secret is never used.

**Tech Stack:** Rust (axum, sqlx, `jsonwebtoken` 11 `rust_crypto`, `reqwest` 0.12, `rsa` 0.9 for
test keys, `wiremock` for the HTTP key source), React + Vitest, Flutter + `google_sign_in`.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (D8, §5 `oauth_identities`,
§6.1, §8.3, §9, §12, §14, §19) and the outline "Session auth-google" in
`docs/superpowers/plans/2026-11-07-identity-auth.md`. Design: W-AUTH-02/03/06, W-ACCOUNT-01,
M-AUTH-01/05/06, M-ACCOUNT-01, `design/copy.md`.

## Global Constraints

- `iss ∈ {accounts.google.com, https://accounts.google.com}`, `aud ∈ GOOGLE_CLIENT_IDS`, `exp`
  checked against the service clock (60 s leeway), `email_verified == true`, RS256 only.
- JWKS from `https://www.googleapis.com/oauth2/v3/certs`, cached until `Cache-Control: max-age`
  ends (no header: 5 minutes); an unknown `kid` refetches once, at most once per 60 s.
- `GOOGLE_CLIENT_IDS` unset or empty → `POST /api/auth/google` and `POST /api/auth/google/link`
  answer `404`; the API logs a warning at startup.
- Rate limits: `google` sign-in 30/minute per IP (spec §12, with refresh and passkey login);
  link and unlink 10/hour per user _(designer's call)_.
- Auto-link only to a **verified** account; a pending (unverified) account with the e-mail is
  deleted and replaced by a verified Google account (§8.3).
- Generated username: e-mail local part, lowercased; characters outside `[a-z0-9_]` become `_`,
  runs of `_` collapse, `_` trimmed at both ends; at most 30 characters; shorter than 3 is padded
  with `_`; a reserved or taken name gets the suffix `2`, `3`, … (base cut so the total stays ≤ 30).
- Never log ID tokens, access or refresh tokens, or auth request bodies. No client secret, no
  variable or placeholder for one.
- Web client id `819688777968-vcsf4hi9geh2q0ub4hsiq2mhmli9c3q2.apps.googleusercontent.com`;
  iOS client id `819688777968-oui3om6l5tuk4meg0uqg883c6pi6lk7u.apps.googleusercontent.com`.
- Test-first: each behaviour part commits its failing tests alone (`test(<scope>): …`) first.
- Checks run one at a time with `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`; `free -m` ≥ 2000 MB available first.

## Review Focus

1. Two first sign-ins with the same Google account at once → one user, both get tokens (retry
   once on the `oauth_identities` primary key). Test `concurrent_first_sign_ins_make_one_account`.
2. A verified account that already has another Google account linked, signed into with a second
   Google account carrying its e-mail → `409`, nothing changes. Test
   `auto_link_refuses_an_account_linked_to_another_google_account`.
3. An unlink racing a Google sign-in of the same account → the sign-in fails `401` instead of
   creating a session on a link that no longer exists (`SessionProof::GoogleLink`). Test
   `a_session_needs_the_link_to_still_exist`.
4. A Google e-mail like `Ece.Yılmaz+films@x` or `a@x` → a valid username (`ece_y_lmaz_films`,
   `a__`). Unit tests in `domain.rs`.
5. A deletion confirmed with a Google token of a **different** Google account, or an old token
   (issued more than 10 minutes ago) → `422`, nothing deleted. Tests in `delete_account.rs`.

---

### Task 1: `--verify` — Google ID token verification

**Files:**

- Create: `crates/identity/src/google.rs`, `crates/identity/tests/google_verify.rs`
- Modify: `crates/identity/Cargo.toml` (`reqwest`; optional `rsa` for `test-util`),
  `Cargo.toml` (`rsa` workspace dependency), `crates/identity/src/lib.rs`,
  `crates/identity/src/testing.rs`

**Interfaces:**

- Produces: `pub struct GoogleIdentity { pub subject: String, pub email: String, pub issued_at: OffsetDateTime }`;
  `#[async_trait] pub trait GoogleKeys: Send + Sync { async fn fetch(&self) -> Result<GoogleKeySet, AppError>; }`;
  `pub struct GoogleKeySet { pub keys: Vec<GoogleKey>, pub max_age: Option<std::time::Duration> }`,
  `pub struct GoogleKey { pub kid: String, pub n: String, pub e: String }` (base64url);
  `pub struct HttpGoogleKeys` (`new(url)`, `google()`); `pub struct GoogleVerifier`
  (`new(client_ids, Arc<dyn GoogleKeys>)`, `async fn verify(&self, token: &str, now: OffsetDateTime) -> Result<GoogleIdentity, AppError>`,
  `Unauthorized` for every invalid token, `Internal` when the keys cannot be fetched).
  `testing::GoogleTestKeys` (a `GoogleKeys` with a key made in the test; `sign(claims)`,
  `claims(sub, email, aud, now)`, `rotate()`, `fetches()`), `testing::TEST_GOOGLE_CLIENT_ID`.

- [ ] Step 1: tests in `tests/google_verify.rs`: `a_valid_token_gives_subject_and_email`,
      `wrong_issuer_is_refused`, `wrong_audience_is_refused`, `expired_token_is_refused`,
      `unverified_google_email_is_refused`, `bad_signature_is_refused`, `other_algorithms_are_refused`
      (HS256 header), `unknown_kid_refetches_once`, `unknown_kid_right_after_a_fetch_does_not_refetch`,
      `keys_are_cached_until_max_age`, `http_keys_read_max_age_from_cache_control` (wiremock).
- [ ] Step 2: run, expect compile failure (no `google` module); commit `test(identity): …`.
- [ ] Step 3: implement; `jsonwebtoken::Validation::new(RS256)` with `validate_exp = false`
      (checked against `now`), audience and issuer sets; claims `{sub, email, email_verified, iat, exp}`.
- [ ] Step 4: run `cargo test -p identity --test google_verify`; PASS. Commit `feat(identity): …`.

### Task 2: `--sign-in` — `POST /api/auth/google`

**Files:**

- Create: `db/migrations/<ts>_identity_create_oauth_identities.sql`,
  `crates/identity/src/store/oauth.rs`, `crates/identity/src/service/google.rs`,
  `crates/identity/src/http/google.rs`, `crates/identity/tests/google_sign_in.rs`,
  `services/api/tests/google_http.rs`
- Modify: `domain.rs` (`username_base`, `username_candidate`), `rate_limit.rs`
  (`Rule::GooglePerIp`, `Rule::GoogleLinkPerUser`), `service/mod.rs` (`google: Option<Arc<GoogleVerifier>>`,
  `with_google_keys`), `service/sessions.rs` (`SessionProof::GoogleLink(String)`; `Me.google_email`),
  `store/users.rs` (`insert_verified_without_password`, `google_email` column), `http/transport.rs`
  (`GoogleTokenResponse`), `services/api/src/main.rs` (startup warning), `tests/schema.rs`.

**Interfaces:**

- Produces: `IdentityService::google_sign_in(GoogleSignInInput { id_token, user_agent, ip }) -> Result<(IssuedTokens, bool /* created */), AppError>`;
  `IdentityService::google_enabled() -> bool`; `GoogleTokenResponse` = `TokenResponse` fields + `created: bool`;
  `Me.google_email: Option<String>`, `Me.google_linked` real.
- Migration: `identity.oauth_identities (provider text, subject text, user_id uuid NOT NULL REFERENCES identity.users(id) ON DELETE CASCADE, email citext NOT NULL, created_at timestamptz NOT NULL, PRIMARY KEY (provider, subject), UNIQUE (user_id, provider), CHECK (provider IN ('google')))`.

- [ ] Step 1: tests: domain unit tests for the username rules; `tests/google_sign_in.rs`:
      `a_new_google_user_gets_a_verified_account_without_password`, `known_subject_logs_into_the_same_account`,
      `google_email_of_a_verified_account_links_to_it`, `a_pending_account_is_replaced_by_a_verified_google_account`,
      `generated_username_skips_taken_and_reserved_names`, `suspended_user_gets_account_suspended_and_no_session`,
      `invalid_token_is_unauthorized`, `google_disabled_is_not_found`, `sign_in_is_rate_limited_per_ip`,
      plus the Review Focus tests 1–3; `services/api/tests/google_http.rs`: `created_is_in_the_answer`,
      `mobile_gets_the_refresh_token_in_the_body`, `web_gets_the_cookie`, `not_configured_is_404`,
      `me_shows_the_linked_google_account`; schema test for the new table's FK and index.
- [ ] Step 2: run, expect compile failure; commit the tests alone.
- [ ] Step 3: implement (§8.3 order: limit → enabled → verify → transaction → suspended → session).
- [ ] Step 4: full identity and api test suites PASS; commit.

### Task 3: `--link` — link, unlink, Google re-auth for deletion, contract

**Files:** `service/google.rs`, `http/google.rs`, `service/delete.rs`, `http/users.rs`,
`tests/google_link.rs`, `tests/delete_account.rs`, `services/api/tests/google_http.rs`,
`contracts/openapi.json`, `packages/api-types`, `apps/mobile/lib/api/generated`.

**Interfaces:**

- Produces: `link_google(&Actor, &str) -> Result<(), AppError>` (`409` linked to another
  account, `409` this account already has another Google account; same one → `Ok`);
  `unlink_google(&Actor) -> Result<(), AppError>` (`409` without a password; nothing linked → `Ok`);
  `DeleteAccountInput { password, google_id_token }` (the `username` field is removed): a
  password-less account confirms with a Google ID token of its linked subject issued at most
  10 minutes ago, else `422`.
- [ ] Steps: failing tests (`link_adds_google_to_my_account`, `linking_a_google_account_of_someone_else_is_conflict`,
      `linking_a_second_google_account_is_conflict`, `linking_the_same_one_again_is_ok`,
      `unlink_without_password_is_conflict`, `unlink_removes_the_link`, `link_is_rate_limited`;
      deletion: `google_only_account_confirms_with_a_fresh_google_token`,
      `google_only_account_refuses_the_username`, `another_google_account_cannot_confirm`,
      `an_old_google_token_cannot_confirm`) → commit → implement → `yarn api:generate` → commit.

### Task 4: `--web`

GIS loader (`src/features/identity/google.ts`: loads `https://accounts.google.com/gsi/client`
once, `renderButton` with the dark pill theme), `GoogleButton` component hidden when
`import.meta.env.VITE_GOOGLE_CLIENT_ID` is empty; value in the committed
`apps/web/env.public.json`, copied into `process.env` by `vite.config.ts` when the environment
does not set it. Log in and Create account: button + "or with e-mail" divider; `W-AUTH-02.google-failed`
banner, cancelled toast; `created` → `/welcome/username` (W-AUTH-06) else `next`. Account:
"Connected accounts" Google row (connect via GIS button, disconnect, disabled without password),
delete dialog for Google-only accounts confirms with a GIS button. Vitest tests first.

### Task 5: `--mobile`

`google_sign_in` (version from pub), `GoogleAuth` wrapper interface (tests use a fake), Welcome
button with `.google-loading`, `.google-cancelled`, `.google-failed`; M-AUTH-06 after `created`;
Account and security Google row and Google-only deletion; `Info.plist` `GIDClientID`,
`GIDServerClientID` and the reversed iOS client id URL scheme. Widget tests first.

### Task 6: `--config-docs`

`GOOGLE_CLIENT_IDS` in `.devcontainer/compose.yaml`, `docs/deployment.md`, the three `CLAUDE.md`
files, spec §27 (auth-google choices) and §6.1/§9 updates, `docs/security.md` `SEC-ID-` rows,
`design/copy.md` new texts, dev log, acceptance scenario for the Google button's presence, the CSP
note for authz-hardening.

### Task 7: `--review-fixes`

Fresh whole-branch review; fix what it finds, test-first where behaviour changes.
