# Passkeys (auth-passkey) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A logged-in web user adds, names, lists and removes passkeys in Account, and logs in
with one on Log in without typing an e-mail (FR-01.16, UC-01.2 A2, UC-01.5 A3).

**Architecture:** `identity` gets two tables (`passkeys`, `webauthn_challenges`), a
`service/passkeys.rs` use-case module around one `webauthn_rs::Webauthn` built from
`PUBLIC_BASE_URL`, and `http/passkeys.rs` routes. Login finish reuses `start_session(client)`
with a new `SessionProof::Passkey`. The web adds a passkey button and conditional UI to
W-AUTH-02 and the PASSKEYS group plus W-ACCOUNT-03 dialogs to Account.

**Tech Stack:** Rust (axum, sqlx, `webauthn-rs` 0.6.2, `serde_cbor_2`, `p256` for the test
authenticator), React + Vitest, Cucumber/Selenium acceptance.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md`, section 31 (all choices),
§5 (tables), §9.2 (routes), §12 (limits). Outline: `2026-11-07-identity-auth.md`, "Session
auth-passkey (outline)".

## Global Constraints

- Test-first per part: a `test(<scope>): …` commit with the failing tests alone, its red output
  noted, then the `feat` commit. Never rewrite pushed history.
- Rust commands always with `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`, one at a time, `free -m` ≥ 2000 MB
  first; `DATABASE_URL=postgres://postgres:postgres@127.0.0.1:56549/postgres`.
- Never log challenges, ceremony state, credentials, tokens or auth bodies.
- Every failure of login finish is the same `401 unauthorized` with the message "that passkey
  didn't work".
- Challenge lifetime 5 minutes, single use; at most 10 passkeys; names 1–64 characters.
- Limits: `PasskeyLoginPerIp` 30/minute, `PasskeyRegisterPerUser` 10/hour,
  `PasskeyChangePerUser` 30/hour.
- Texts from the frames (`design/web/auth-settings.dc.html`): "Sign in with a passkey", "That
  passkey didn't work", "Log in with your e-mail and password. You can add a passkey for this
  browser in Settings → Account.", "Passkeys let you log in with your fingerprint, face or
  screen lock instead of a password.", "Add a passkey", "Your browser will ask you to confirm
  with your fingerprint, face or screen lock.", "Passkey added", "Give it a name so you can
  recognise it later.", "Remove \"{name}\"?", "You won't be able to log in with this passkey any
  more. Your other ways to log in stay.", "Remove passkey".

## Review Focus

- The browser offers a passkey of another site's account or one made before a host change →
  `401` and the not-recognised banner, never a `500` (test: `an_unknown_passkey_is_unauthorized`).
- The user opens Log in in two tabs; the challenge of the first expires → the button in the
  first tab still works by asking for a new challenge (web test: `asks for a new challenge when
the first one expired`).
- The user cancels the browser dialog when adding → the add dialog closes, nothing is stored,
  no error toast (web test: `cancelling the browser dialog adds nothing`).
- The same authenticator is added twice → the browser refuses through `excludeCredentials`; a
  replayed finish is `422`, a duplicate credential `409` (test:
  `a_replayed_registration_adds_nothing`).
- A body with a huge or malformed `credential` → `422` in the error contract, nothing stored
  (test: `malformed_credentials_are_422`).

---

### Task 1 (`--plan`): spec §31 and this plan

Docs only. Done when §31 lists every choice and §9.2/§19 point at it.

### Task 2 (`--store`): migration, store, clean-up

**Files:**

- Create: `db/migrations/<now>_identity_create_passkeys.sql`
- Create: `crates/identity/src/store/passkeys.rs` (+ `mod passkeys` in `store/mod.rs`)
- Modify: `crates/identity/src/store/users.rs` (`COLUMNS` gains `passkey_count`),
  `crates/identity/src/service/sessions.rs` (`Me::from` uses it), `crates/identity/src/jobs.rs`
  (`CleanupReport.challenges`)
- Test: `crates/identity/tests/schema.rs`, `crates/identity/tests/cleanup.rs`,
  `crates/identity/tests/account_settings.rs`

**Interfaces (produces):**

- Tables: `identity.passkeys (id uuid PK, user_id uuid NOT NULL → users ON DELETE CASCADE,
credential_id bytea NOT NULL UNIQUE, passkey jsonb NOT NULL, name text NOT NULL CHECK
(char_length(name) BETWEEN 1 AND 64), aaguid uuid NULL, created_at, last_used_at NULL)`,
  index on `user_id`; `identity.webauthn_challenges (id uuid PK, user_id uuid NULL → users ON
DELETE CASCADE, kind text CHECK IN ('register','login'), state jsonb NOT NULL, created_at,
expires_at)`, index on `user_id` and on `expires_at`.
- `store::passkeys`: `insert_challenge(conn, id, user: Option<Uuid>, kind: &str, state_json:
&str, now, expires_at)`, `take_challenge(conn, id, kind, user: Option<Uuid>) ->
Option<(String /*state json*/, OffsetDateTime /*expires_at*/)>` (DELETE … RETURNING
  `state::text`), `delete_expired_challenges(conn, now) -> u64`, `list(conn, user) ->
Vec<PasskeyRow>`, `credential_ids(conn, user) -> Vec<Vec<u8>>`, `count(conn, user) -> i64`,
  `insert(conn, PasskeyRow-ish args) -> Result<(), sqlx::Error>`, `find_for_login(conn,
credential_id: &[u8], user: Uuid) -> Option<PasskeyRow>`, `update_after_login(conn, id,
passkey_json: Option<&str>, now)`, `rename(conn, id, user, name) -> Option<PasskeyRow>`,
  `delete(conn, id, user) -> bool`, `exists(conn, id, user) -> bool`. JSON is bound as text
  with `$n::jsonb` (the workspace's sqlx has no `json` feature).
- `UserRow.passkey_count: i64`; `Me.passkey_count` real.
- `CleanupReport.challenges: u64`.

- [ ] Failing tests: `tests/schema.rs::passkeys_and_challenges_go_with_the_account` (insert a
      user, a passkey and a challenge by SQL, delete the user, both gone),
      `::a_credential_id_is_unique`; `tests/cleanup.rs::expired_challenges_are_deleted` (one
      expired, one live; `cleanup` → `challenges == 1`, live one stays);
      `tests/account_settings.rs::me_counts_passkeys` (two rows by SQL → `me().passkey_count == 2`).
- [ ] Run → red (no tables / field); commit `test(identity): …`.
- [ ] Migration + store + `COLUMNS` + clean-up; tests green; commit `feat(identity): …`.

### Task 3 (`--api`): service, routes, contract

**Files:**

- Modify: `Cargo.toml` (workspace deps `webauthn-rs = { version = "0.6.2", default-features =
false, features = ["danger-allow-state-serialisation", "conditional-ui"] }`, `serde_cbor_2 =
"0.13"`, `p256 = { version = "0.14", features = ["ecdsa"] }` for test-util),
  `crates/identity/Cargo.toml`
- Create: `crates/identity/src/webauthn.rs` (builds `Webauthn` from `PublicBaseUrl`; `None` for
  an IP host), `crates/identity/src/service/passkeys.rs`, `crates/identity/src/http/passkeys.rs`,
  `crates/identity/src/testing/authenticator.rs` (`TestAuthenticator`)
- Modify: `domain.rs` (`parse_passkey_name`, `provider_of(aaguid)`, `aaguid_of(attestation_object)`),
  `rate_limit.rs` (three rules), `service/mod.rs` (`Inner.webauthn: Option<Arc<Webauthn>>`,
  `passkeys_enabled()`), `service/sessions.rs` (`SessionProof::Passkey(Uuid)`), `http/mod.rs`
  (routes + `ApiDoc`), `services/api/src/main.rs` (startup warning), `contracts/openapi.json`,
  `packages/api-types`, `apps/mobile/lib/api/generated`
- Test: `crates/identity/tests/passkeys.rs`, `services/api/tests/passkeys_http.rs`,
  `services/api/tests/protected_routes.rs` (automatic), `domain.rs` unit tests

**Interfaces (produces):**

- `IdentityService::start_passkey_registration(&Actor) -> Result<PasskeyChallenge, AppError>`
- `finish_passkey_registration(&Actor, PasskeyRegistrationInput { challenge_id: Uuid,
credential: serde_json::Value, name: Option<String> }) -> Result<PasskeyInfo, AppError>`
- `start_passkey_login(ip: IpAddr) -> Result<PasskeyChallenge, AppError>`
- `finish_passkey_login_from(SessionClient, PasskeyLoginInput { challenge_id, credential,
user_agent, ip }) -> Result<IssuedTokens, AppError>`
- `passkeys(&Actor) -> Vec<PasskeyInfo>`, `rename_passkey(&Actor, Uuid, &str) -> PasskeyInfo`,
  `remove_passkey(&Actor, Uuid) -> ()`
- DTOs (`ToSchema`): `PasskeyChallenge { challenge_id: Uuid, options: Object }`, `PasskeyInfo {
id, name, provider: Option<String>, created_at (rfc3339), last_used_at: Option }`, requests
  `PasskeyRegisterFinishRequest`, `PasskeyLoginFinishRequest`, `RenamePasskeyRequest` (all
  `deny_unknown_fields` except none needed).
- `testing::TestAuthenticator::new(origin: &str)`; `.register(&options) -> Value`,
  `.login(&options) -> Value`; knobs `with_rp_id`, `with_origin`, `without_user_verification`,
  `set_counter(u32)`, `with_user_handle(Uuid)`, `with_aaguid([u8;16])`; helpers
  `testing::add_passkey(svc, actor, &mut auth) -> PasskeyInfo`.

- [ ] Failing tests in `crates/identity/tests/passkeys.rs`:
      `registers_and_logs_in_without_an_email`, `registration_asks_for_a_discoverable_credential_with_user_verification`,
      `a_challenge_is_single_use`, `an_expired_challenge_is_refused`,
      `a_login_challenge_cannot_finish_a_registration`, `another_users_registration_challenge_is_refused`,
      `a_wrong_origin_is_refused`, `a_wrong_rp_id_is_refused`, `without_user_verification_is_refused`,
      `a_counter_that_goes_back_is_refused_and_logged_without_secrets`,
      `an_unknown_passkey_is_unauthorized` (same message as a bad signature),
      `a_user_handle_of_another_account_is_refused`, `suspended_user_gets_account_suspended_and_no_session`,
      `a_removed_passkey_no_longer_logs_in`, `others_passkeys_are_not_found`,
      `names_are_trimmed_and_checked`, `the_default_name_is_the_provider_or_passkey`,
      `at_most_ten_passkeys`, `a_replayed_registration_adds_nothing`,
      `login_start_is_rate_limited` (31st → `RateLimited`), `registration_start_is_rate_limited`
      (11th), `renames_and_removals_are_rate_limited` (31st), `logout_all_keeps_passkeys`,
      `passkeys_are_off_for_an_ip_host` (`NotFound`), `the_login_is_recorded_as_last_used`;
      `domain.rs` unit tests for `parse_passkey_name`, `provider_of`, `aaguid_of`.
- [ ] HTTP tests `services/api/tests/passkeys_http.rs`: `add_list_rename_remove_over_http`,
      `login_over_http_sets_the_refresh_cookie`, `mobile_login_gets_the_refresh_token_in_the_body`,
      `malformed_credentials_are_422`, `a_failed_login_is_401_in_the_error_contract`.
- [ ] Run → red (compile errors: missing types); commit `test(identity): …`.
- [ ] Implement; all green; `yarn api:generate` (no diff left after commit); commit
      `feat(identity): …`.
- [ ] Open the PR as a draft.

### Task 4 (`--web`)

**Files:**

- Create: `apps/web/src/features/identity/webauthn.ts` (+ test): `passkeysSupported()`,
  `toCreationOptions(json)`, `toRequestOptions(json)`, `credentialToJson(cred)` (base64url),
  `suggestedPasskeyName(userAgent)`.
- Create: `apps/web/src/features/identity/passkeySignIn.ts` (+ test): `usePasskeySignIn` (one
  challenge per page view, conditional request when available, the button's modal request,
  aborts, problems `not-recognised` / `limited` / `offline` / `failed`).
- Create: `apps/web/src/features/identity/PasskeysGroup.tsx` (+ `AccountPage.test.tsx` cases):
  list, empty state, add → W-ACCOUNT-03.add-a-passkey-browser → `.name-the-passkey`, remove →
  `.remove-a-passkey`.
- Modify: `LoginPage.tsx` (button under Google, `autocomplete="username webauthn"`, banner),
  `AccountPage.tsx` (group between SIGN-IN and CONNECTED ACCOUNTS), `testing.ts`
  (`fakeWebAuthn()`), `apps/web/CLAUDE.md`.

Test ids: `W-AUTH-02.passkey`, `W-AUTH-02.banner` (shared), `W-ACCOUNT-01.passkeys`,
`W-ACCOUNT-01.passkey` (each row), `W-ACCOUNT-01.add-passkey`, `W-ACCOUNT-01.remove-passkey`,
`W-ACCOUNT-03.add-a-passkey-browser`, `W-ACCOUNT-03.name-the-passkey`,
`W-ACCOUNT-03.name`, `W-ACCOUNT-03.save`, `W-ACCOUNT-03.skip`, `W-ACCOUNT-03.cancel`,
`W-ACCOUNT-03.remove-a-passkey`, `W-ACCOUNT-03.remove`.

- [ ] Failing Vitest cases (login: button hidden without WebAuthn; success starts the session;
      cancel → no banner and focus on the button; `401` → "That passkey didn't work"; `429` →
      Too many attempts; asks for a new challenge after expiry. Account: list with provider and
      dates; empty state; add → name → Save renames; Skip keeps the name; cancelling the browser
      dialog adds nothing; `409` limit message; remove asks first; group hidden without WebAuthn).
- [ ] Red, commit `test(web): …`; implement; green; commit `feat(web): …`.

### Task 5 (`--mobile`)

No frame mentions passkeys; the generated Dart client (Task 3) is the only change. Record it in
the PR; no commit unless a check finds something.

### Task 6 (`--docs`)

`docs/security.md` (SEC-68 done; SEC-ID-26… rows), `design/screen-map.md`, `design/copy.md`,
`design/id-map.json`, `design/open-questions.md` (differences + "Changes for the next export"),
`crates/identity/CLAUDE.md`, `apps/web/CLAUDE.md`, `docs/architecture.md` if it lists sign-in
methods, `docs/deployment.md`, `docs/dev-log/`, acceptance `features/auth/passkeys.feature` and
page constants; `accdry.sh` and `keycheck.py` clean. Appendix below: the Claude Design prompt
if the frames differ from the build.

### Task 7 (`--review-fixes`)

Fresh whole-branch review (superpowers:requesting-code-review); fix, re-run every check, mark
the PR ready.

## Appendix: Claude Design prompt for the next export

The frames (W-AUTH-02 B6, W-ACCOUNT-01, W-ACCOUNT-03 D5–D8) match what was built; `copy.md` was
aligned to them (`design/open-questions.md` item 38). These states have no frame yet. Paste into
the Claude Design project, then export and replace only `design/web/` (never edit it by hand):

> In `web/auth-settings`, keep every existing frame and add these desktop states, in the style of
> the neighbouring frames:
>
> 1. **W-ACCOUNT-01.passkeys-limit**: the Account page with ten passkey rows and the toast "You
>    can have up to 10 passkeys. Remove one to add another." after "Add a passkey".
> 2. **W-ACCOUNT-01.passkey-already-added**: the toast "This passkey is already added to your
>    account." (the browser refused a passkey the account has).
> 3. **W-ACCOUNT-01.passkey-removed**: the list after removing "Pixel 8", with the toast "Passkey
>    removed."
> 4. **W-ACCOUNT-03.name-the-passkey-empty**: the "Passkey added" dialog with an empty Name field
>    and the error "Enter a name." under it.
> 5. In the PASSKEYS rows, a passkey that was never used reads "Created 20 Oct 2026 · not used
>    yet"; a passkey without a known provider shows no provider line.
> 6. **W-AUTH-02.too-many-attempts**: the "Sign in with a passkey" button is disabled while the
>    countdown runs, like "Log in".
>
> Texts are in `design/copy.md` (W-ACCOUNT-01, W-ACCOUNT-03). Do not add passkeys to the mobile
> frames: passkeys are web only for now.
