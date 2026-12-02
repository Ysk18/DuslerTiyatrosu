# Mobile log in, sign up, recovery and account settings: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give the Flutter app a real session (log in, refresh, log out, suspended, not verified)
and the screens of the e-mail account flows, account settings, account deletion, region and the
statistics hand-off to the web (T-01, WBS-1.3).

**Architecture:** `SessionController` (core) owns the session: it logs in and out through an
`AuthClient` over `createBaseDio` (no session, like the token refresher), keeps the account
(`Me`) in memory and remembers why the last session ended, which the router uses to choose
Welcome or Log in. Screens live in `lib/features/auth/` (signed-out flows) and
`lib/features/account/` (settings hub, account and region); Bearer calls go through
`AppScope.of(context).api`. Nothing in the API contract changes.

**Tech Stack:** Flutter 3.47.9, go_router, dio, flutter_secure_storage, url_launcher, the
generated Dart client (`lib/api/generated`). Acceptance: Cucumber + Appium (`tests/acceptance`).

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` §6, §6.1, §7–§9, §8.5,
§8.6, §12, §20; design `design/mobile/auth.dc.html`, `design/mobile/notifications.dc.html#M-SETTINGS-01`,
`design/mobile/discovery.dc.html#M-SETTINGS-02`; texts `design/copy.md` (AUTH, ACCOUNT / SETTINGS).

## Global constraints

- Every visible text comes from `design/copy.md`, else from the design frame. Ids from
  `design/id-map.json` and `lib/app/screen_ids.dart`: screen root `M-…`, elements `M-…​.<kebab>`.
- Theme only from tokens (`Theme.of(context)`, `context.palette`, `Solaris*` constants).
- API calls only through the generated client; never hand-written DTOs; contract unchanged.
- `X-Client: mobile` on every call (already in `createBaseDio`); both tokens only in
  `flutter_secure_storage`; no token or hand-off code in logs; no token in URLs; the hand-off
  code only in the URL fragment.
- Google sign-in is hidden completely (no button, no Connected accounts section).
- No new pub dependency (pubspec is shell-owned and every open mobile PR touches the router).
- Smallest change to `router.dart` / `routes.dart` / `screen_ids.dart`.
- Each behaviour part: a `test(mobile): …` commit alone first, red run recorded, then
  `feat(mobile): …`. Gate before each part merge: `dart format --set-exit-if-changed` (generated
  client excluded), `flutter analyze` ("No issues found"), `flutter test`, `yarn format:check`.

## Decisions taken from the spec and design (recorded in the PR)

| Topic                         | Decision                                                                                                                                                                                                                                                                                                |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Session end                   | `SessionEnd { loggedOut, expired, loggedOutEverywhere, deleted }`. Signed out with `expired` or `loggedOutEverywhere` → a protected path redirects to Log in (E6 banner only for `expired`, S7 "no banner"); `loggedOut` / `deleted` → Welcome (`deleted` shows the toast "Your account was deleted."). |
| Logout                        | Local tokens are cleared first (the router moves at once), then `POST /api/auth/logout {refresh_token}`; its failure is ignored (the server session then ends at its expiry).                                                                                                                           |
| Suspended                     | `403 account_suspended` from login, refresh or any call → M-AUTH-08. The API sends no end date or reason, so only `.suspended-no-reason` ("Until it's lifted.").                                                                                                                                        |
| Not verified                  | Login `403 email_not_verified` → E2 banner with "Resend verification e-mail" → `POST /verify-email/resend` → M-AUTH-03 for that e-mail.                                                                                                                                                                 |
| Rate limits                   | `ApiError.retryAfter` reads `Retry-After` (seconds). Log in: "Try again in {m:ss}" countdown button (E3). Delete: "Too many attempts. Try again in {minutes} minutes."                                                                                                                                  |
| Client checks                 | Mirror the server rules with copy texts, on leaving a field or on submit: e-mail shape, username `[a-z0-9_]{3,30}` (input lowercased), password ≥ 10. Strength (zxcvbn) is the server's: its `422` message is shown under the password.                                                                 |
| Not built                     | Password strength meter and live username availability (no client zxcvbn, no availability route); "Open mail app" (no plugin for the inbox intent); poster wall; Terms line (no pages yet).                                                                                                             |
| Set a password (M-ACCOUNT-04) | No API sets a first password directly: the screen sends the reset link (`POST /password/forgot` with the account's e-mail, copy "We'll e-mail you a link to set a password.") and says so inline.                                                                                                       |
| Settings hub                  | Built minimal: Account, Region, Log out (with "Log out?" confirmation). Verified account, Privacy, Blocked users and About are their owners' rows. Reached from a settings icon on the Profile tab (`M-PROFILE-02.settings`).                                                                           |
| Region                        | M-SETTINGS-02 lists the API's countries (DE, ES, FR, GB, IT, NL, TR, US), Turkey first and marked Default; `PATCH /api/users/me/country`; toast "Saved."                                                                                                                                                |
| Hand-off                      | `openStatsOnWeb`: `POST /api/auth/web-handoff`, then `{WEB_BASE_URL}/stats#code=…` in the browser. `WEB_BASE_URL` (dart-define) defaults to the API address (Caddy serves both). Not wired: no screen links to web stats on `develop`; exported for @cigdemahmet27.                                     |

## Review focus

1. A 401 on `password/change` with a valid token (wrong current password): the interceptor
   refreshes once and retries; the screen must still show "Your current password is incorrect."
   and the user stays logged in. Test in Task 3.
2. Logging out offline: the user must end on Welcome even when `/logout` cannot be reached.
   Test in Task 1.
3. Double taps on submit buttons (log in, delete): one request only. Tests in Tasks 2 and 3.
4. App restart after "log out of all devices" on another phone: the stored refresh token is
   rejected → Log in with the "You've been logged out" banner, not Welcome. Test in Task 1
   (interceptor) and Task 2 (banner).
5. The hand-off code must never reach a log line or the query string. Test in Task 4 (the opened
   URI has no query, the code only in the fragment).

---

### Task 1 (`--session`): real login, refresh and logout in the session

**Files:** modify `lib/core/session/session_controller.dart`, `lib/core/api/auth_interceptor.dart`,
`lib/core/api/api_error.dart`, `lib/app/router.dart` (`redirectFor`), `lib/main.dart`; tests in
`test/core/session/session_controller_test.dart`, `test/core/api/auth_interceptor_test.dart`,
`test/core/api/api_error_test.dart`, `test/app/router_test.dart`.

**Produces:**

- `enum SessionEnd { loggedOut, expired, loggedOutEverywhere, deleted }`
- `SessionController(TokenStore store, {AuthClient? auth})`; `Me? get me`; `SessionEnd? get ended`;
  `String? get lastEmail`; `Future<Me> logIn({required String email, required String password})`
  (stores tokens, sets `me`, signed in; on `403 account_suspended` marks suspended; rethrows the
  `DioException`); `Future<void> logOut()`; `Future<void> end(SessionEnd reason)` (clear tokens
  locally); `Future<void> expire()` (= `end(SessionEnd.expired)`); `void updateMe(Me me)`;
  `void clearEnded()`.
- `ApiError.retryAfter` (`Duration?`).
- `redirectFor(SessionStatus status, String path, {SessionEnd? ended})`.

- [ ] Tests (red first): login stores both tokens and `me`; login without a refresh token in the
      answer fails and stores nothing; `403 account_suspended` on login → `suspended`; `401` → still
      signed out, tokens untouched; logout clears tokens and sends `{refresh_token}` to
      `/api/auth/logout`; logout when the API is unreachable still ends signed out; `expire()` sets
      `ended == expired`, keeps `lastEmail`; interceptor: rejected refresh → `ended == expired`;
      `retryAfter` reads `Retry-After: 42`; router: signed out + `expired` → `/login`, + `loggedOut` →
      `/welcome`.
- [ ] Implement; `main.dart` builds one `AuthClient(createBaseDio(...))` for the refresher and the session.
- [ ] Gate, merge `--no-ff`, push, delete the part branch.

### Task 2 (`--entry`): Welcome, Create account, Check your inbox, Log in, Forgot password, Suspended

**Files:** `lib/features/auth/{welcome,create_account,check_inbox,log_in,forgot_password,suspended}_screen.dart`,
`lib/features/auth/auth_parts.dart` (form scaffold, banner, password field, validators,
`formatWait`), routes `forgotPassword = '/login/forgot'`, `checkInbox = '/inbox'` (public; the
e-mail and kind travel as `extra`, never in the path); ids `checkInbox = 'M-AUTH-03'`,
`forgotPassword = 'M-AUTH-07'`. Acceptance: `tests/acceptance/projects/solaris/src/test/java/.../pages/auth/{LogInPage,CreateAccountPage,CheckInboxPage}.java`,
`features/auth/{log-in,create-account}.feature` (`@android @ios`), `testdata.properties`.

**Element ids:** `M-AUTH-01.log-in`, `.create-account`; `M-AUTH-04.email`, `.password`,
`.show-password`, `.log-in`, `.forgot-password`, `.create-account`, `.back`, `.resend`, banners
`.wrong-e-mail-or-password` (field error), `.e-mail-not-verified`, `.too-many-attempts`,
`.network-error`, `.session-expired`; `M-AUTH-02.email`, `.username`, `.password`,
`.show-password`, `.create-account`, `.log-in`; `M-AUTH-03.resend`, `.log-in`, `.change-email`,
`.back-to-log-in`; `M-AUTH-07.email`, `.send-link`; `M-AUTH-08.log-out`.

- [ ] Widget tests (red first), per screen, against a `FakeAdapter`: texts from copy; Log in
      `401` → "E-mail or password is incorrect." with the password kept; `403 email_not_verified` →
      banner, Resend → `/verify-email/resend` with the e-mail → M-AUTH-03; `429 Retry-After: 42` →
      button "Try again in 0:42", disabled, enabled at 0:00; network error → "No connection" banner,
      typed values kept; while logging in the fields are read-only and a second tap sends nothing;
      success → Home. Create account: client errors on submit; `409` → "That username is taken.";
      `422` password message under the password; `202` → M-AUTH-03 with the e-mail. Inbox: "Resend
      link" cools down 60 s ("Resend link in 0:59"). Forgot: `202` (and any answer except network) →
      M-AUTH-03 `.reset`. Suspended: "Until it's lifted.", Log out → Welcome. Welcome after deletion
      shows "Your account was deleted.". Acceptance dry run lists the new steps as defined.
- [ ] Implement; gate; merge.

### Task 3 (`--account`): settings hub, account and security, username, password, set a password, delete, region

**Files:** `lib/features/account/{settings_screen,account_screen,change_username_screen,change_password_screen,set_password_screen,delete_account_sheet,region_screen,account_parts}.dart`;
routes `settings = '/settings'`, `account = '/settings/account'`, `changeUsername = '/settings/account/username'`,
`changePassword = '/settings/account/password'`, `setPassword = '/settings/account/set-password'`,
`region = '/settings/region'` (all above the tabs, `parentNavigatorKey: root`); ids `settings = 'M-SETTINGS-01'`,
`region = 'M-SETTINGS-02'`, `account = 'M-ACCOUNT-01'`, `changeUsername = 'M-ACCOUNT-02'`,
`changePassword = 'M-ACCOUNT-03'`, `setPassword = 'M-ACCOUNT-04'`; `SettingsButton(screenId:)`
in `app_shell.dart` on the Profile tab placeholder.

- [ ] Widget tests (red first): hub rows and "Log out?" confirmation → Welcome; account shows
      e-mail, username, password row by `has_password`; log out (no confirmation) → Welcome; log out
      of all devices sheet → `/api/auth/logout-all` → Log in without banner; change username `200` →
      pops and shows the new name, `409` → "That username is taken."; change password `204` → toast
      "Password changed. Other devices were logged out.", `401` → "Your current password is
      incorrect." (user stays signed in); set a password sends `/password/forgot` with the account's
      e-mail; delete: password field (or username without password), `422` → copy text per kind,
      `429` → minutes text, `204` → Welcome + toast, a second tap sends nothing; Admin → button
      disabled with the Admin text; region lists 8 countries, Turkey Default, picking one sends
      `PATCH /api/users/me/country` and shows "Saved.".
- [ ] Implement; gate; merge.

### Task 4 (`--handoff`): statistics on the web (FR-01.20)

**Files:** `lib/features/account/web_handoff.dart`, `lib/core/api/api_config.dart`
(`webBaseUrl()`), test `test/features/account/web_handoff_test.dart`.

**Produces:** `Uri statsOnWebUri(String webBaseUrl, String code)`;
`Future<void> openStatsOnWeb(BuildContext context, {OpenLink openLink = openExternally})`
(shows the API error as a snack bar); `OpenStatsOnWebButton({required String id})`.

- [ ] Tests (red first): URI is `{base}/stats#code=<code>` with no query, trailing slash of the
      base ignored; the button posts `/api/auth/web-handoff` once and opens that URI; an API failure
      opens nothing and shows the message.
- [ ] Implement; gate; merge.

### Task 5 (`--docs`)

`apps/mobile/CLAUDE.md` (Auth section: session ends, Google hidden, screens, hand-off),
`docs/security.md` (SEC-MOB rows: status and the hand-off code), `docs/dev-log/2026-12-03-identity-auth-mobile.md`,
this plan's checkboxes. `yarn format:check`.

### Task 6 (`--review-fixes`)

Fresh whole-branch review (`superpowers:requesting-code-review`), fix what holds, test-first
where it changes behaviour.
