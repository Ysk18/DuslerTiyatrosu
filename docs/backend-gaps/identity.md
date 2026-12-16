# Backend gaps: identity (auth, account, settings, privacy, safety)

Source: section "Identity" of the gap list (`backend-gaps-source.md`, kept with the frontend rebuild, not in this repository). Code base: `main` 160fb382
(this branch's base). Implementer of every item here: **@akifdundar**
(takes over `identity` from @eemreyazc). Read `crates/identity/CLAUDE.md` first: rate limits only
through `RateLimiter` / `Rule`, client IP only through `ClientIp`, never log passwords, tokens,
links or auth bodies, lock order user → sessions → tokens.

Every new security measure gets its row in `docs/security.md` in the same PR. The ids are fixed by
the plan (`README.md`, "Security register"): SEC-ID-26 (BG-ID-01), SEC-ID-27 (BG-ID-02), SEC-ID-28
(BG-ID-03), SEC-ID-29 (BG-ID-04); BG-ID-06 adds its consistency test to the existing SEC-03 row.

> **Reconciled 2026-12-16 (coordinator).** Decision 3 accepts BG-ID-04 as specified. Decision 12
> sets the suspended page's support e-mail to solaris.sinema@gmail.com (frontend and design only). Test file paths are corrected to the files
> that exist (`auth_http.rs`, `users_http.rs`, `privacy_http.rs`, `suspension_http.rs`,
> `password_reset.rs`, `account_settings.rs`). The migration has its fixed name. @akifdundar also
> implements the identity parts of the staff items (staff.md: the `ProfileCards` port of
> BG-STAFF-02 and the `staff_user_cards` lookup of BG-STAFF-04); their hours are in the plan. Commit types: `feat(identity): …` for every
> item here (all are new fields or routes); cite the frame and finding ids in the message, for
> example `feat(identity): suspension notice for a suspended session (UI-014, W-AUTH-09, M-AUTH-08)`.

> **Builder check 2026-12-16.** The `ProfileCards` port of BG-STAFF-02 is already complete from the
> contract stage (`crates/identity/src/profile_cards.rs`): nothing to build. `staff_user_cards`
> (BG-STAFF-04) goes first, alone, on `feat/backend-gaps--identity-providers` (moderation cannot fake a
> concrete method). BG-ID-07 reads TMDB's regions from `crates/identity/src/countries.json`, committed
> by @akifdundar before the agent starts. `crates/identity/src/verification/` is @Ysk18's. The new
> domain functions use types declared in `service/` (`UsernameProblem`, `PasswordStrength`,
> `PrivacySettings`, `PreviewViewer`): import them through the crate's re-exports (`crate::…`), as
> `domain.rs` already does with `crate::PrivacyLevel`; do not move them.

## Items

| Id       | What                                             | Frames                                                                      | Findings                                                                  |
| -------- | ------------------------------------------------ | --------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| BG-ID-01 | Username availability check                      | W-AUTH-03, M-AUTH-02 (`.username-checking`), W-ACCOUNT-01 (username change) | none given                                                                |
| BG-ID-02 | Password strength preview                        | W-AUTH-03, M-AUTH-02 (strength meter), W-AUTH-08, W-ACCOUNT-01              | none given                                                                |
| BG-ID-03 | Check a reset link without using it              | W-AUTH-08 (`.expired` before typing)                                        | UI-060                                                                    |
| BG-ID-04 | Suspension reason and end for the suspended user | W-AUTH-09, M-AUTH-08 (`.suspended-with-reason`)                             | UI-014                                                                    |
| BG-ID-05 | `password_changed_at` on `Me`                    | W-ACCOUNT-01, M-ACCOUNT-01 ("Last changed …")                               | none given                                                                |
| BG-ID-06 | Preview my cinema as visitor / logged in / match | W-PRIVACY-01, M-PRIVACY-02                                                  | UI-015                                                                    |
| BG-ID-07 | Every "Where to watch" country TMDB covers       | W-SETTINGS-01 (`.searching`), M-SETTINGS-01 region                          | none given (UI-011 is the client not sending `?country=`, a frontend fix) |

W-AUTH-07 verify link: nothing to add. The verify page already uses the link on open
(`POST /api/auth/verify-email`), so "expired" shows before any typing. Only the reset page needs a
check (BG-ID-03).

---

## BG-ID-01 · Username availability

**Frames:** W-AUTH-03, M-AUTH-02 `.username-checking`; W-ACCOUNT-01 username change ("uses the same
availability check"). **Findings:** none in the source row. **Owner:** @akifdundar.

**Contract.** New route in `crates/identity/src/http/users.rs`, listed in `ApiDoc`:

```
GET /api/users/username-available?username=<text>     anonymous (Option<Actor>), tag "users"
200 UsernameAvailability
422 validation   -- only when the `username` parameter is missing
429 rate_limited -- with Retry-After
401 unauthorized -- an invalid bearer token (Option<Actor> behaviour)
```

```rust
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct UsernameQuery { username: String }

/// Whether a username can be taken now (W-AUTH-03, W-ACCOUNT-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct UsernameAvailability {
    pub available: bool,
    /// Why not; `null` when `available`.
    pub reason: Option<UsernameProblem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum UsernameProblem {
    /// Not 3–30 characters of a–z, 0–9 and _ (after lowercasing).
    InvalidFormat,
    /// One of `RESERVED_USERNAMES`.
    Reserved,
    /// Another account has it (verified or still waiting for its e-mail check).
    Taken,
}
```

Take the query as `Result<Query<UsernameQuery>, QueryRejection>` and map the rejection to
`AppError::Validation("`username` is required".into())` (error contract, not axum's plain 400).

**Behaviour.**

- Domain: split `parse_username` into `pub fn check_username(raw: &str) -> Result<Username,
UsernameProblem>` (lowercase, length/charset → `InvalidFormat`, reserved → `Reserved`) and keep
  `parse_username` as a wrapper that maps `InvalidFormat` → `Validation("use 3–30 lowercase letters,
numbers or _")` and `Reserved` → `Validation("that username is not available")` (messages unchanged).
- Service: `IdentityService::username_available(&self, actor: Option<&Actor>, raw: &str, ip: IpAddr)
-> Result<UsernameAvailability, AppError>`. Order: limit (`Rule::UsernameCheckPerIp`, key = IP) →
  `check_username` (a format problem answers `available: false` with the reason, no query) →
  `users::username_taken(conn, name, except)` with `except = actor.map(|a| a.id.0)`: a logged-in
  caller's own current name is available, exactly as `change_username` treats it. No trimming
  (registration does not trim either).
- A name held by an unverified account counts as taken: `register` answers `409` for it too unless the
  same e-mail registers again, and this route knows no e-mail.
- Suspended callers: `Option<Actor>` answers `403 account_suspended` for a suspended token; fine.

**Access.** Anonymous. No new disclosure: `register` already says `409` for a taken name. The limit
only slows enumeration.

**Security register.** New row SEC-ID-26 "Username availability: anonymous, 60 per minute per IP; no
disclosure beyond `register`'s 409".

**Limit.** New `Rule::UsernameCheckPerIp` = `("username_check_per_ip", Quota::per_minute(60))`. Add it
to `Rule::ALL` (array length 19 → 21 with BG-ID-02).

**Data.** None. Reads `identity.users.username` (citext, unique index).

**Cross-crate.** None.

**Tests.**

- `domain.rs`: `check_username_reports_invalid_format` (`"ab"`, `"a-b"`, 31 chars), `check_username_reports_reserved` (`"Admin"` → `Reserved`), `parse_username_messages_unchanged`.
- `crates/identity/tests/username_available.rs` (`#[sqlx::test]`): `free_name_is_available`; `taken_name_is_taken_in_any_case` (`"ADA"` vs `ada`); `unverified_accounts_name_is_taken`; `own_name_is_available_to_its_owner` (actor given); `own_name_is_taken_for_others`; `reserved_and_invalid_answer_reasons_without_query`; `sixty_first_check_in_a_minute_is_rate_limited`.
- `services/api/tests/users_http.rs`: `username_available_is_anonymous` (200 without token), `missing_username_is_422_json`, `rate_limited_check_has_retry_after`.

**Contract placeholder.** Handler returns `UsernameAvailability { available: true, reason: None }`.

**Frontend use.** W-AUTH-03 / M-AUTH-02 and the username field of W-ACCOUNT-01 call it 400 ms after
typing stops and show `.username-checking`, then "That username is taken." / format / reserved copy.

---

## BG-ID-02 · Password strength preview

**Frames:** W-AUTH-03, M-AUTH-02 meter ("STRONG · 4/4"), W-AUTH-08 new password, W-ACCOUNT-01 change
password. **Findings:** none given. **Owner:** @akifdundar.

**Contract.** New route in `crates/identity/src/http/auth.rs`:

```
POST /api/auth/password-strength      anonymous, tag "auth", body PasswordStrengthRequest (JsonBody)
200 PasswordStrength
422 validation   -- email over 254 or username over 30 characters, or bad JSON
429 rate_limited
```

```rust
#[derive(Deserialize, ToSchema)]
pub(crate) struct PasswordStrengthRequest {
    password: String,
    /// The e-mail being registered (or the account's own); used only as a zxcvbn hint.
    email: Option<String>,
    /// The username being registered (or the account's own); a zxcvbn hint only.
    username: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PasswordStrength {
    /// zxcvbn's score, 0 (weakest) to 4.
    #[schema(minimum = 0, maximum = 4)]
    pub score: u8,
    /// The password would be accepted by register, reset and change: 10–128 characters and a
    /// score of at least 3 with these hints.
    pub ok: bool,
    /// The same message the server's `422` would give; `null` when `ok`.
    pub reason: Option<String>,
}
```

**Behaviour.**

- Domain: new `pub fn password_strength(password: &str, hints: &[&str]) -> PasswordStrength`. Over 128
  characters: `score 0, ok false, reason "use at most 128 characters"` without running zxcvbn (cost
  bound). Otherwise run `zxcvbn::zxcvbn(password, hints)`; under 10 characters: `ok false`, reason
  `"use at least 10 characters"`, score is zxcvbn's (the meter still moves); score < 3: `ok false`,
  reason = the warning + first suggestion text `check_password` builds today, or `"password is too
weak"`. Rewrite `check_password(password, email, username)` as
  `password_strength(password, &[email.as_str(), username.as_str()])` → `Ok(())` when `ok`, else
  `Validation(reason)`, so the two can never disagree. Messages stay byte-identical.
- Service: `IdentityService::password_strength(&self, input: PasswordStrengthInput, ip) ->
Result<PasswordStrength, AppError>`: limit (`Rule::PasswordStrengthPerIp`) first; then hints = the
  given e-mail trimmed and the given username lowercased (no format validation: they are hints; only
  the length caps → `Validation`). Nothing is stored or logged; the handler must not appear in any
  `tracing` field and the request body is never logged (add it to the "never log" list in the crate
  CLAUDE.md).

**Access.** Anonymous; it answers about a string the caller already has.

**Limit.** `Rule::PasswordStrengthPerIp` = `("password_strength_per_ip", Quota::per_minute(60))`.

**Security register.** New row SEC-ID-27 "Password strength preview: anonymous, 60 per minute per IP,
nothing stored, body never logged; the same scoring function as register/reset/change".

**Data.** None.

**Tests.**

- `domain.rs`: `strength_matches_check_password_on_a_table` (for 10 passwords incl. short, long,
  common, e-mail-like: `password_strength(..).ok == check_password(..).is_ok()` and the reason equals
  the `Validation` message); `over_128_chars_skips_scoring`; `hints_lower_the_score` (`"ada.lovelace@x.io"`
  as password with that e-mail hint).
- `crates/identity/tests/password_strength.rs`: `sixty_first_request_is_rate_limited`.
- HTTP (`auth_http.rs`): `password_strength_is_anonymous_and_json`; `password_strength_body_is_not_logged`
  (`tracing-test` with `no-env-filter`: the password string never appears in captured logs).

**Contract placeholder.** `PasswordStrength { score: 0, ok: false, reason: None }`.

**Frontend use.** The meter under the password field (W-AUTH-03, M-AUTH-02, W-AUTH-08, W-ACCOUNT-01)
posts after a 300 ms pause and shows `score`/4 and `reason`; Save stays enabled (the server decides).

---

## BG-ID-03 · Check a reset link before the form

**Frames:** W-AUTH-08 `.expired` (shown before typing). **Findings:** UI-060. **Owner:** @akifdundar.

**Contract.** New route in `crates/identity/src/http/auth.rs`:

```
POST /api/auth/password/reset/check     anonymous, tag "auth", body ResetCheckRequest (JsonBody)
204  the link is valid now (unused, not expired, newest of its kind)
422  validation "invalid or expired link"   -- same message as reset
429  rate_limited
```

```rust
#[derive(Deserialize, ToSchema)]
pub(crate) struct ResetCheckRequest {
    /// The token from the link's fragment (`#token=…`).
    token: String,
}
```

POST with the token in the body, never in the URL (the token must not reach access logs).

**Behaviour.** `IdentityService::check_reset_link(&self, token: &str, ip) -> Result<(), AppError>`:
`Rule::ResetPerIp` check (shares the reset budget, 30/minute per IP), then
`email_tokens::find_valid(conn, Kind::ResetPassword, &hash_opaque(token), now)` → `Some(_)` → `Ok`,
`None` → the same `invalid_link()` error as `reset_password`. It never consumes, extends or
invalidates the token. A link older than a newer one is already invalidated by `forgot_password`, so
it answers 422. The page still handles 422 from `reset` (the link can expire between check and save).

**Access.** Anonymous; tokens are 32 random bytes, so the route is no oracle.

**Security register.** New row SEC-ID-28 "Reset link check: token in the body (never the URL), never
consumes or extends the token, shares the reset limit (30/minute per IP)".

**Data.** None.

**Tests.** `crates/identity/tests/password_reset.rs` (extend): `check_accepts_a_fresh_link_and_does_not_use_it`
(check, then reset succeeds); `check_refuses_used_expired_and_superseded_links` (FixedClock past 30 min;
second forgot); `check_shares_the_reset_rate_limit`. HTTP (`auth_http.rs`): `reset_check_204_and_422_json`.

**Contract placeholder.** `204`.

**Frontend use.** W-AUTH-08 posts the fragment token on open and shows `.expired` at once on 422.

---

## BG-ID-04 · Suspension notice (reason and end)

**Frames:** W-AUTH-09, W-AUTH-09 `.while-using-the-app-phone`, M-AUTH-08 `.suspended-with-reason`.
**Findings:** UI-014. **Owner:** @akifdundar.

**Why a route and not the `403` body.** `account_suspended` is `kernel::AppError::AccountSuspended`,
which carries no data, and the kernel is closed (ADR 0016: a payload on an error variant needs an ADR).
The resolver also has no place to look the reason up. So the client, after any `account_suspended`
answer, asks one identity route that proves who it is without becoming an `Actor`.

**Contract.** New route in `crates/identity/src/http/auth.rs` (under `/api/auth`, so the web's
`HttpOnly` refresh cookie, `Path=/api/auth`, is sent):

```
POST /api/auth/suspension     no bearer; tag "auth"; body Option<SuspensionProofRequest>
200 SuspensionNotice
401 unauthorized   -- the proof fails (wrong password, unknown e-mail, invalid/used/expired refresh
                      token, bad Google token, cookie with a foreign Origin)
404 not_found      -- the proven account is not suspended now (or is unverified)
422 validation     -- no proof, or more than one kind of proof in the body
429 rate_limited
```

```rust
/// Exactly one proof. The web sends no body: its refresh cookie is the proof (with `Origin`).
#[derive(Deserialize, ToSchema)]
pub(crate) struct SuspensionProofRequest {
    /// The app's refresh token (`X-Client: mobile` sessions).
    refresh_token: Option<String>,
    /// After a login answered `account_suspended`: the same e-mail and password.
    email: Option<String>,
    password: Option<String>,
    /// After a Google sign-in answered `account_suspended`: the same ID token.
    google_id_token: Option<String>,
}

/// The suspension the caller is under (FR-02.10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SuspensionNotice {
    /// The reason staff gave (1–1000 characters). Plain text.
    pub reason: String,
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    /// `null`: no end date (only an Admin can give one).
    #[serde(with = "time::serde::rfc3339::option")]
    pub ends_at: Option<OffsetDateTime>,
}
```

Handler: read the body as `Bytes` like `refresh`; if the `solaris_refresh` cookie is present, call
`require_site_origin` and use it (body ignored); otherwise parse the JSON body.

**Behaviour.** `IdentityService::suspension_notice(&self, proof: SuspensionProof, ip: IpAddr) ->
Result<SuspensionNotice, AppError>` with `pub enum SuspensionProof { RefreshToken(String),
Password { email: String, password: String }, Google(String) }`. It **never issues tokens and never
starts, rotates or ends a session**.

- `RefreshToken`: `Rule::RefreshPerIp` check, then new `store::sessions::user_of_refresh_token(conn,
hash, now) -> Option<Uuid>`: the token's row is the current one (not used/rotated, not expired) and
  its session is alive (not revoked, within its absolute end). A rotated (old) token → `401` with no
  side effect (this route issues nothing, so it does not run refresh's reuse revocation).
- `Password`: the login path's checks without the session: `LoginPerIp` (IP) and
  `LoginFailuresPerEmail` (check before, `refund` after correct credentials), unknown e-mail burns the
  dummy argon2 hash as `login` does, wrong password `401`, unverified e-mail → `404`.
- `Google`: `Rule::GooglePerIp`, `GoogleVerifier` as `google_sign_in`; the linked account (by
  `oauth_identities`), else `401`. Google routes `404` when `GOOGLE_CLIENT_IDS` is unset: same here
  for this proof kind.
- Then new `store::suspensions::active(conn, user, now) -> Option<(String, OffsetDateTime,
Option<OffsetDateTime>)>` (`lifted_at IS NULL AND starts_at <= now AND (ends_at IS NULL OR ends_at >
now)`, newest `starts_at` first, `LIMIT 1`) → `SuspensionNotice`, else `404`.
- A suspension that ended or was lifted meanwhile → `404`; the client then tries a normal refresh.
- Log nothing of the body; a refusal logs only the limit name (existing rule).

**Access.** Only the suspended user, by a credential that already identifies them. The reason is
written by staff for the user (the W-ADMIN-05 / W-MOD-03 dialogs say the user sees it), so no new
disclosure. It does not reveal who suspended or from where (`suspended_by`, `origin` stay staff-only).

**Data.** No migration (`identity.suspensions` has `reason`, `starts_at`, `ends_at`; index
`suspensions_by_user` serves the lookup).

**Tests.** `crates/identity/tests/suspension_notice.rs` (`#[sqlx::test]`, `FixedClock`). Suspensions
with an end come from `IdentityService::suspend` (`service/suspend.rs`) by a Moderator actor, with an
`ends_at`; `testing::suspend` gives only an indefinite one that starts at the database's `now()`, so
use it only for `indefinite_suspension_has_null_end` (or add a `testing::suspend_until(db, user,
starts_at, ends_at)` helper next to it):

- `refresh_token_proof_returns_reason_and_end`; `refresh_token_proof_issues_and_rotates_nothing`
  (afterwards, after lifting, the same token still refreshes once);
- `old_rotated_refresh_token_is_401_and_revokes_nothing`;
- `password_proof_returns_notice`; `wrong_password_is_401_and_counts_as_a_login_failure`;
  `unknown_email_is_401`;
- `google_proof_returns_notice` (`google_test_service`);
- `not_suspended_is_404`; `lifted_or_ended_suspension_is_404`; `indefinite_suspension_has_null_end`.
  HTTP (`services/api/tests/suspension_http.rs`): `cookie_proof_needs_site_origin` (foreign Origin →
  401); `notice_route_never_sets_a_cookie`; `notice_body_is_json`; `two_proofs_or_none_is_422` (the
  handler parses the proofs, `http/auth.rs`; `SuspensionProof` cannot hold zero or two, so this is an
  HTTP test; it is green by placeholder).

**Contract placeholder.** Handler returns `Err(AppError::NotFound)`.

**Frontend use.** On any `account_suspended`, W-AUTH-09 / M-AUTH-08 call this once (web: no body;
app: refresh token; login form: the typed e-mail/password; Google: the ID token) and show
`.suspended-with-reason` with `reason` (and the end date), else `.suspended-no-reason`.

**Security register.** New row SEC-ID-29 "Suspension notice: proof without a session; no tokens issued;
shares login/refresh/Google limits; answers like login for a wrong password or unknown account; body
never logged" (decision 3).

---

## BG-ID-05 · `password_changed_at` on `Me`

**Frames:** W-ACCOUNT-01, M-ACCOUNT-01 ("Last changed …"). **Findings:** none given. **Owner:** @akifdundar.

**Contract.** New field on `Me` (`crates/identity/src/service/sessions.rs`), so also on
`TokenResponse.user` and `GoogleTokenResponse.user`:

```rust
/// When the password was last set (register, change, reset). `null`: no password (Google-only)
/// or set before this was recorded (2026-12).
#[serde(with = "time::serde::rfc3339::option")]
pub password_changed_at: Option<OffsetDateTime>,
```

**Behaviour.** Written in the same statement that writes the hash: `users::insert` (register, `= now`),
`users::set_password_hash` (change and reset, `= now`), `users::set_demo_password_hash` (staging demo,
`= now`). **Not** by `replace_password_hash` (argon2 rehash after login: the password did not change).
`insert_verified_without_password` leaves it `NULL`. Unlinking Google needs a password and changes
nothing here. Add `password_changed_at` to `UserRow` and the `COLUMNS` constant.

**Data.** Migration `db/migrations/20261216130000_identity_add_password_changed_at.sql` (fixed name, plan order 1):

```sql
-- When the password was last set (W-ACCOUNT-01). NULL: no password, or set before this column.
ALTER TABLE identity.users ADD COLUMN password_changed_at timestamptz;
```

Backfill: none on purpose. No stored record tells when existing passwords were set (a change that
revoked no other session leaves no trace), and a guess would be wrong data. Existing accounts show no
date until their next change.

**Tests.** `crates/identity/tests/account_settings.rs` (extend): `register_sets_password_changed_at`;
`change_and_reset_move_it`; `login_rehash_does_not_move_it` (store an old-params hash, log in, compare);
`google_only_account_has_null`; `demo_passwords_set_it`. HTTP (`users_http.rs`): `me_has_password_changed_at`.

**Contract placeholder.** `password_changed_at: None` in `From<&UserRow> for Me`.

**Frontend use.** W-ACCOUNT-01 / M-ACCOUNT-01 password row: "Last changed {date}" when set, else no date.

---

## BG-ID-06 · Preview my cinema as visitor / logged in / match

**Frames:** W-PRIVACY-01 ("Preview my cinema as"), M-PRIVACY-02 `.preview-as-visitor`,
`.preview-as-visitor-profile-private`, `.preview-as-match`. **Findings:** UI-015. **Owner:** @akifdundar.

**Decision.** The server answers which parts a given kind of viewer would see; the client renders the
owner's own cinema (which the owner always sees whole) and leaves out the hidden parts ("Hidden sections
are simply not rendered"). The rule stays in one place (`domain::access`), so the preview can never
drift from what `AccessPolicy` really does. No profile-crate change is needed.

**Contract.** New route in `crates/identity/src/http/privacy.rs`:

```
GET /api/users/me/privacy/preview?viewer=visitor|logged_in|match    bearer; tag "users"
200 PrivacyPreview
401 unauthorized; 403 account_suspended
422 validation   -- missing or unknown `viewer`
```

```rust
/// Who the preview pretends to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PreviewViewer {
    /// Not logged in.
    Visitor,
    /// Logged in, not a mutual match, no block either way.
    LoggedIn,
    /// A mutual match (film twins approved both ways), no block.
    Match,
}

/// What that viewer would see of the caller's cinema now. `profile: false` means the whole cinema
/// answers "not found" (every section is then `false` too).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct PrivacyPreview {
    pub viewer: PreviewViewer,
    /// The lobby: name, photo, bio, favorites.
    pub profile: bool,
    pub diary: bool,
    pub reviews: bool,
    pub lists: bool,
    pub watchlist: bool,
    pub stats: bool,
}
```

Query struct `PreviewQuery { viewer: PreviewViewer }` (`IntoParams`); map the rejection to
`Validation("`viewer` must be visitor, logged_in or match")`.

**Behaviour.** Domain: `pub fn preview(settings: &PrivacySettings, viewer: PreviewViewer) ->
PrivacyPreview`: for each `Scope`, `access(false, false, false, effective_level(settings.level(scope),
settings.profile), viewer == Visitor)`; `Visible` → true, `Hidden` → false, `IfMatched` → `viewer ==
Match`. Service: `IdentityService::privacy_preview(&self, actor: &Actor, viewer) ->
Result<PrivacyPreview, AppError>` = `preview(&self.privacy(actor).await?, viewer)`. Under the current
rules `Visitor` and `LoggedIn` give the same answer (matches-only hides both); keep both, the design
offers both and a future rule may differ. Blocked users, suspension of the owner and staff are not
previewable (the owner is never suspended while calling; a blocked user sees nothing, which needs no
preview).

**Access.** The caller's own settings only; nothing about any other user.

**Data.** None.

**Tests.** `domain.rs`: `preview_table` (profile × section level × viewer, 3×3×3 rows, including
`profile = private` → all false; section `matches_only` under `profile = public` → only `Match`).
`crates/identity/tests/privacy.rs` (extend): `preview_follows_the_stored_levels`; and a consistency test
`preview_agrees_with_access_policy` (for each level combination: set the levels, then
`policy().ensure_can_view` for a guest, a stranger and a bound `Matches` pair must agree with the preview).
HTTP (`privacy_http.rs`): `preview_requires_bearer` is covered by `protected_routes.rs`; `unknown_viewer_is_422_json`.
Security register: add `preview_agrees_with_access_policy` to the tests of the existing SEC-03 row.

**Contract placeholder.** All booleans `true`, `viewer` echoed.

**Frontend use.** W-PRIVACY-01 "Preview my cinema as" rows and M-PRIVACY-02 call it per segment and hide
the sections that are `false`; `profile: false` shows the "not found" state.

---

## BG-ID-07 · Every "Where to watch" country

**Frames:** W-SETTINGS-01 `.searching` (Argentina, Australia, …), M-SETTINGS-01 region. **Findings:** none
given. **Owner:** @akifdundar (identity and catalog).

**Decision.** The supported countries are the countries TMDB has watch-provider data for (TMDB
`GET /3/watch/providers/regions`, JustWatch's coverage). Catalog already stores providers for **every**
country TMDB returns (`jobs::details_rows` loops over all `watch_providers.results`), and
`catalog::domain::country` accepts any two capital letters, so catalog needs no change. Only identity's
list grows, and the clients get it from the server instead of hard-coding eight codes.

**Contract.**

- **The source.** `crates/identity/src/countries.json` is TMDB's
  `GET /3/watch/providers/regions?language=en-US` answer (`{"results": [{"iso_3166_1": "AR",
"english_name": "Argentina", "native_name": …}, …]}`), committed by @akifdundar before the agent
  starts as `chore(identity): TMDB watch-provider regions` (he runs the `curl` in his own terminal with
  his token, then `prettier --write` on the file; the token never reaches the agent). If the file is
  missing, the agent stops and asks for it. Identity never calls TMDB, has no TMDB client and must not
  get one. To refresh the list later, rerun the same step.
- `crates/identity/src/domain.rs`: replace `SUPPORTED_COUNTRIES: [&str; 8]` with
  `pub static COUNTRIES: LazyLock<Vec<(String, String)>>` = `(ISO 3166-1 alpha-2 code, English
name)`, sorted by code: `include_str!("countries.json")`, parsed once with `serde_json` (already an
  identity dependency) into private `#[derive(Deserialize)]` structs that read only `iso_3166_1` and
  `english_name`; codes that are not two capital letters are dropped. A malformed file panics on first
  use, so the unit tests below catch it before CI passes. Keep `parse_country` (trim, uppercase, must
  be in the list, else the same `Validation`).
- New route in `crates/identity/src/http/users.rs`:

```
GET /api/users/countries      anonymous; tag "users"
200 [Country]   -- sorted by name
```

```rust
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Country { pub code: String, pub name: String }
```

The domain newtype is already `CountryCode` (renamed by the contract stage), and `Country` with
`IdentityService::countries()` is in `service/settings.rs`; the placeholder there lists the eight
old codes. Build `countries()` from `COUNTRIES`, sorted by name.

- `ChangeCountryRequest` doc: "One of `GET /api/users/countries`; case and surrounding spaces do not
  matter." Update the `422` description of `PATCH /api/users/me/country` and the `crates/identity/CLAUDE.md`
  sentence that lists the eight codes.

**Behaviour.** Static list; no database. `TR` stays the default for new accounts. Existing users keep
their value (all eight old codes are in TMDB's list; a test proves it).

**Data.** None. `users.country` is `text` with only the format check `users_country_check CHECK
(country ~ '^[A-Z]{2}$')` (migration `20261125153847_identity_add_user_country.sql`), so no migration.

**Tests.** `domain.rs`: `countries_sorted_unique_two_capitals`, `countries_include_the_old_eight`,
`parse_country_accepts_ar_and_au`. `crates/identity/tests/account_settings.rs`: `change_country_to_ar`.
HTTP (`users_http.rs`): `countries_is_anonymous_and_sorted_by_name`. Catalog (`crates/catalog/tests/film_api.rs`,
on the catalog branch `feat/backend-gaps--catalog`, which owns that file, not on `--identity`):
`film_page_shows_platforms_of_any_stored_country` (seed `film_providers` for `AR`, ask `?country=AR`;
green by placeholder, since catalog already stores every country).

**Contract placeholder.** Route returns the eight existing codes with English names.

**Frontend use.** W-SETTINGS-01 / M-SETTINGS-01 region pickers load the list and search it by name.

---

## Order of work and estimate

0. BG-STAFF-04's `staff_user_cards`, alone on `feat/backend-gaps--identity-providers` (moderation
   waits for it) — 1.5 h
1. BG-ID-05 (migration + one field; touches `Me`, so do it first to settle the contract) — 1.5 h
2. BG-ID-01 and BG-ID-02 together (both add `Rule`s, both refactor a domain check) — 3 h
3. BG-ID-03 — 1 h
4. BG-ID-06 — 2 h
5. BG-ID-07 — 1.5 h
6. BG-ID-04 (largest: three proof kinds, new store queries, security row) — 4 h

Total about **13 h** for a coding agent, test-first commits included (plus 2.5 h for the staff items'
identity parts, counted in the plan).

## Not in this round

- Passkeys (W-ACCOUNT-01 passkey rows, W-ACCOUNT-03, W-AUTH-02): ADR 0032 decided not to build them;
  changing that needs a new ADR.
- App links / deep links (W-AUTH-07 "Open the Solaris app"): need a verified domain and app signing,
  infrastructure outside this branch.
- Store listings (W-AUTH-01 badges, UI-126): the app is not published.
- About, community rules and terms pages (W-SETTINGS-01 nav "About", M-SETTINGS-01): content with no copy in
  `design/copy.md`.
- The city in the Home greeting (HOME-01 kicker): would need new personal data.
- The support e-mail line on the suspended page (W-AUTH-09): no backend change; decision 12 sets
  it to solaris.sinema@gmail.com in `design/copy.md`, the design pages, web and mobile.

## Docs in the same PR

- `crates/identity/CLAUDE.md`: the new routes (`GET /api/users/username-available`,
  `POST /api/auth/password-strength`, `POST /api/auth/password/reset/check`,
  `POST /api/auth/suspension`, `GET /api/users/me/privacy/preview`, `GET /api/users/countries`) with
  their limits; the two new `Rule`s; the password-strength and suspension-notice bodies in the
  "never log" list (BG-ID-02, BG-ID-04); the sentence that lists the eight countries (BG-ID-07) now
  points to `countries.json` and how it is refreshed; `password_changed_at` and which writers set it
  (BG-ID-05); `staff_user_cards` among the lookups for other areas (BG-STAFF-04).
- `docs/security.md`: SEC-ID-26 … SEC-ID-29 filled and `done`; SEC-03 gets
  `preview_agrees_with_access_policy`.

## Needs the coordinator

- Resolved. BG-ID-04 accepted by decision 3 (same proof as login, shared limits, no tokens, login's
  answers for a wrong password or an unknown account, body never logged).

## Cross-crate calls this spec relies on

None from identity into other crates for BG-ID-01..07. The staff items add one identity trait
implemented by profile (`identity::ProfileCards`, staff.md BG-STAFF-02, decision 6) and one lookup used by
moderation (`IdentityService::staff_user_cards`, staff.md BG-STAFF-04); both are @akifdundar's and are
specified in staff.md. Catalog needs no change for BG-ID-07 (it already stores every
country; a catalog test is added).
