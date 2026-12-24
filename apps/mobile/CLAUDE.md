# `apps/mobile`

Flutter app for iOS and Android with every user-facing feature (admin and moderation are web
only, FR-04.8, FR-15.10). The screens are designed in `design/` (`M-*` IDs, see
`design/CLAUDE.md`).

- **Shell (project, navigation, API client, theme, test setup):** WBS-16.4,
  @itu-itis23-ciftcia22
- **Feature screens:** each feature's owner, within two weeks after its web part (plan rule)
- **Design:** `/design` (rules in `design/CLAUDE.md`): mobile screens in `design/mobile/`
  (`M-…` IDs, prototype `app.dc.html`), tokens in `design/tokens/solaris.tokens.json`, texts in
  `design/copy.md`. Icons: Material Symbols Rounded (`material_symbols_icons`).

## Commands (run in `apps/mobile`)

| Command                                    | Does                                                       |
| ------------------------------------------ | ---------------------------------------------------------- |
| `flutter test`                             | widget and unit tests (CI runs them); skips `visual`       |
| `flutter test --tags visual --run-skipped` | screenshots to `$VISUAL_OUT` and the brand images (below)  |
| `flutter analyze`                          | lints; CI requires "No issues found"                       |
| `dart format …` (below)                    | formatting of everything except `lib/api/generated`        |
| `dart run tool/generate_tokens.dart`       | regenerate `lib/theme/tokens.g.dart` from `design/tokens/` |
| `yarn api:generate` (repository root)      | also regenerates the Dart client in `lib/api/generated`    |
| `flutter run` (host, not the container)    | run on a simulator or phone; see `README.md`               |

Format with `dart format $(git ls-files -co --exclude-standard '*.dart' | grep -v '^lib/api/generated/')`: the generated client
stays exactly as generated, because CI compares it with the generator's output.

The dev container has the Flutter SDK (same version as CI) for tests, analysis and code
generation. Simulators and phones need Flutter on the host.

## Layout

```
lib/
  main.dart            session, API client, ConnectionMonitor, AppScope, SolarisApp
  app/                 app.dart (MaterialApp.router), router.dart (redirect + area routes),
                       paths.dart (Paths), app_shell.dart (C-BOTTOM-NAV, Back, ShellBadges),
                       connection.dart (offline banner, OnReconnect), notification_center.dart,
                       launch_screen.dart (M-SYSTEM-02), not_found_screen.dart (M-SYSTEM-01),
                       placeholder_screen.dart, shell_actions.dart (bell, settings),
                       screen_ids.dart, app_scope.dart, live_updates.dart
  design/              the C-… components, one file each, all exported by design.dart
  safety/              Report and Block sheets and the ⋯ menu (FR-02.11), used by every area
  api/generated/       Dart client from contracts/openapi.json: never edit by hand
  core/
    api/               createDio, AuthInterceptor, ApiTokenRefresher, ApiError, ApiConfig
    live/              LiveConnection: the one `/ws` connection (WBS-16.6)
    session/           SessionController, TokenStore (secure storage)
    test_id.dart       TestId
  features/<area>/     routes.dart (`<area>Routes`) and the area's screens: identity,
                       discovery, profile, social, chat, screenings
  theme/               tokens.g.dart (generated), solaris_theme.dart, font_licenses.dart
tool/                  token generator (tokens.dart, generate_tokens.dart)
test/                  mirrors lib/; support/ (TestApp, pumpDesign, findText), visual/ (shoot)
assets/fonts/          bundled fonts with their OFL licenses
assets/brand/          launcher icon and splash images, rendered by test/visual/brand_assets_test
```

## Rules

- **Test ids (the tester's request).** Every screen root and every control a test touches
  carries a stable id through `TestId`: the screen's design ID (`M-HOME-01`), and
  `<screen ID>.<element>` in kebab case for what is inside it (`M-AUTH-01.log-in`,
  `M-NIGHT-04.card.yes`). Shared shell parts use the component ID (`C-BOTTOM-NAV.rooms`).
  `TestId` sets the widget key (`find.byKey(ValueKey('M-AUTH-01.log-in'))`) and the semantics
  identifier (Android `resource-id`, iOS `accessibilityIdentifier`) for device-level tools. A
  debug build asserts the format. Add new screens to `app/screen_ids.dart`.
- **Screens follow the design.** Build from the frames and texts of `design/` (`copy.md`), with
  the screen ID in a short comment on the widget. Never import prototype code.
- **Theme only from tokens.** `context.colors` (`SolarisColors`: every semantic colour by token
  name), `context.type` (`SolarisType`: `displayXl…`, `bodyM…`, `monoS…`; display text goes
  through `DisplayText`, which uppercases and keeps the real text for screen readers),
  `SolarisSpacing`, `SolarisRadius`, `SolarisSize`, `context.motion(...)` (0 under reduced
  motion). Never hard-code a colour, size or font. Icons: `Symbols.<name>_rounded`
  (`fill: 1` for the filled form). `tokens.g.dart` is generated; change
  `design/tokens/solaris.tokens.json` (ADR 0029), then run the generator.
- **Components first.** Build screens from `lib/design/design.dart` (`import
'package:solaris/design/design.dart';`): `SolarisScaffold` (screen id, app bar, offline banner,
  docked primary button above the keyboard, UI-180), `SolarisAppBar`, `Button`, `SolarisTextField`,
  `PosterCard` (always a link to the film; `PosterImage` is the poster without the link, its
  address from `tmdbImage`), `FilmLink` / `PersonLink` / `UserLink`, `Shelf`,
  `UserChip`, sheets (`showSolarisSheet`, `showConfirmation`, `confirmDiscard`), `showToast`,
  `EmptyState`, `ErrorState`, `NotFound`, `ChatBubble`, `SolarisTabs`, `BlueTick(explainFor:)`
  (opens M-VERIFIED-05), `showSolarisDatePicker` (en-GB, Monday first; the drawn sheet when the
  last day is today; never `showDatePicker` directly), … Each takes an optional `id` (a test id). A screen never draws its own version of
  a component; a missing variant goes into `lib/design/`. Open a private conversation with
  `openConversation(client, userId)` (`lib/core/api/conversations.dart`; the API answers `200`
  with `created`, BG-CHAT-02).
- **Links:** every film, person and user on screen opens its page: `PosterCard(filmId: …)`,
  `FilmLink(filmId:, title:, child:)`, `PersonLink`, `UserLink(username:)`; paths come from
  `Paths` (`Paths.film(id)`, `Paths.cinema(username)`, …), never string literals.
- **Offline (UI-178):** `ConnectionMonitor` (`AppScope.of(context).connection`) is offline when a
  request cannot connect or the live connection drops; `SolarisScaffold` shows the banner. Mix
  `OnReconnect` into a screen's `State` and override `onReconnect()` to reload when it is back.
- **Data changed elsewhere:** mix `OnDataChange` (`app/data_changes.dart`) into a screen that shows
  what another screen can change (a rating, a watchlist mark, a block): it is told when it is shown
  again after a write.
- **Toasts:** `showToast` decides the place: above the tab bar, the page's `Composer` or the
  scaffold's docked `bottomAction` (`ToastClearance`), at the top when a sheet is open. Do not call
  `ScaffoldMessenger` yourself.
- **API calls only through the generated client** (`AppScope.of(context).api`). Never hand-write
  DTOs; when the contract changes, run `yarn api:generate`. Show failures with
  `ApiError.from(error).message`: the API's messages are written for users.
- **Routes:** an area adds its paths to `app/paths.dart` and its `GoRoute`s to its own
  `features/<area>/routes.dart`; `app/router.dart` only collects the lists. The four tab roots
  (`homeTab`, `searchTab`, `roomsTab`, `profileTab`) are branches of the shell; every other screen
  is pushed above the tabs. Back on a tab root goes to Home first, then leaves the app (UI-179).
  A button that opens another pushed screen uses `context.push`, never `context.go`: the routes
  outside the tabs are flat, so `go` leaves the new screen alone, without Back or bottom bar
  (#451). To return to a screen that may be below (the room of a night), use screenings'
  `openWithBack`: it goes back when the screen is below, and pushes it otherwise.
  The session redirect decides who may open what; screens never check the login themselves. An
  unknown path or a hidden resource shows `NotFoundScreen` (M-SYSTEM-01).
- **Placeholders:** `PlaceholderScreen(id: 'M-…')` stands for a screen not built yet. Replace it,
  keep the ID and the path.
- **Live updates:** screens never open their own socket. Mix `LiveUpdates` (`app/live_updates.dart`)
  into the screen's `State` and override `onLiveFrame` (a `{type, data}` frame such as
  `chat.message`) and `onLiveResync` (the connection (re)opened: reload over REST, since frames
  may have been missed). `LiveConnection` (in `AppScope.live`) is open while the user is signed
  in, the app is in the foreground and a screen listens; it follows the close codes of
  `crates/realtime/CLAUDE.md` and shows its state in `live.state` for a "Reconnecting…" line.
- **Notifications:** the unread counter lives in `AppScope.notifications` (`NotificationCenter`,
  `app/notification_center.dart`); it listens to the live connection while signed in. The bell
  (`NotificationsBell` in `app/shell_actions.dart`) shows it on the tab roots, and
  `SocialOverlay` (`features/social/overlay.dart`) around the router is where live arrivals show
  over every screen (M-NOTIF-02). The Rooms tab's unread badge is `AppScope.badges.rooms`. Use
  `AppScope.maybeOf` in widgets that sit above or outside the screens.
- **Splash and icon (UI-177):** `assets/brand/*.png` are rendered from `SolarisLogo` by
  `flutter test --tags visual --run-skipped test/visual/brand_assets_test.dart`; then
  `dart run flutter_launcher_icons` and `dart run flutter_native_splash:create` write the
  Android and iOS resources (config at the end of `pubspec.yaml`). After the splash generator,
  revert its changes to `ios/Runner/Info.plist` and `project.pbxproj`,
  and keep `NormalTheme`'s `windowBackground` at `#0D0A0A` in the four `styles.xml`.
- **Visual check:** `shoot(tester, screen, name, {size, around, then})`
  (`test/visual/visual_harness.dart`) loads the bundled fonts and the icon font, pumps the screen in
  the app theme and writes `$VISUAL_OUT/<name>.png`; `around` wraps the whole app (put `AppScope`
  there so sheets on the root navigator find it), `then` acts before the picture. Tag such tests `@Tags(['visual'])`; compare the PNG with the frame.
- **State:** `ChangeNotifier`/`ValueNotifier` with `AppScope`; propose a state library in a PR
  before adding one.

## Auth (ADR 0013)

- The client sends `X-Client: mobile` on every call, so the API returns the refresh token in the
  JSON body instead of a cookie. Both tokens live in `flutter_secure_storage` (`SecureTokenStore`,
  SEC-MOB-01), never in preferences; `Tokens` never prints them (SEC-MOB-03).
- `AuthInterceptor`: one shared refresh for parallel 401s (refresh tokens rotate strictly and a
  second use logs the user out), no refresh for a token another request already replaced, one
  retry per request. A rejected refresh signs out; `403 account_suspended` shows M-AUTH-08; a
  network error keeps the session.
- `ApiTokenRefresher` calls the generated `AuthClient.refresh` with `{refresh_token}` over
  `createBaseDio` (same settings, no session), so the refresh call carries no access token and
  never starts another refresh. `401` → `RefreshRejected`, `403 account_suspended` →
  `AccountSuspended`, an answer without a new refresh token → `RefreshRejected` (the old one is
  spent); anything else (network, `429`, `5xx`) is rethrown and keeps the session.
- `SessionController` owns the session: `logIn` (`POST /api/auth/login`, tokens into secure
  storage), `logOut` (clears the phone first, then tells the API; a failure there is ignored) and
  `end(SessionEnd)`. `markSuspended` keeps a flag (no token, no personal data) in the token
  store, so a restart opens M-AUTH-08 again until Log out there or a login (UI-162). The reason a session ended picks where the router sends the user:
  `expired` and `loggedOutEverywhere` → Log in (the expired banner only for `expired`),
  `loggedOut` and `deleted` → Welcome ("Your account was deleted."). `updateMe` keeps the
  account (`Me`) for the settings screens. The router refreshes only when the login state or
  that reason changes, not on `updateMe` (a refresh would put back a screen just popped).
- Screens: `features/identity/` (M-AUTH-_, M-SETTINGS-_, M-ACCOUNT-_, M-PRIVACY-_,
  M-SAFETY-03). Settings open from the settings icon on the Profile tab (`SettingsAction`).
  The `/inbox` (M-AUTH-03) and privacy preview (M-PRIVACY-02) routes need their `extra`
  guards back when the screens are built (see the note in `features/identity/routes.dart`).
- API errors on these screens: `401` wrong e-mail or password, `403 email_not_verified` offers
  a resend, `403 account_suspended` → M-AUTH-08, `429` counts down `Retry-After`
  (`ApiError.retryAfter`), no network → the `.network-error` banner.
- E-mail links (verify, reset) open the web app; the app has no deep links. Set a password
  (M-ACCOUNT-04) sends the reset link, because the API sets no first password directly.
- Statistics live on the web (FR-01.20): the app gets a one-time code from
  `POST /api/auth/web-handoff` and opens `{WEB_BASE_URL}/stats#code=…`. The code stays in the
  fragment and is never logged (SEC-MOB-05). The way in is the "Your year in film" card on the
  own cinema (FR-08.9). (The frontend rebuild removed the old `web_handoff.dart`; the profile
  area brings it back, see `git show main:apps/mobile/lib/features/account/web_handoff.dart`.)
- Google sign-in (auth-google, identity spec §27): `GoogleAuth` (`core/session/google_auth.dart`)
  reaches screens as `AppScope.of(context).google`; `main.dart` gives `PluginGoogleAuth`
  (`google_sign_in` 7.2), tests `FakeGoogle` (`test/support/google.dart`) and `TestApp.pump`
  defaults to `NoGoogle` (no Google button anywhere). `serverClientId` is the **web** client id
  (`googleServerClientId`, `--dart-define=GOOGLE_SERVER_CLIENT_ID=` overrides it): Credential
  Manager on Android requires it and issues tokens for it, so no Android id is configured; Google
  still needs an Android OAuth client (package + SHA-1) in its console. iOS reads `GIDClientID`,
  `GIDServerClientID` and the reversed client id URL scheme from `ios/Runner/Info.plist`.
  `SessionController.signInWithGoogle` stores the tokens; after a first sign-in
  (`choosingUsername`, dropped by every other session change) the router holds M-AUTH-06
  (`Paths.chooseUsername`). M-ACCOUNT-01 has CONNECTED ACCOUNTS (Connect opens
  Google's picker at once, no password: ADR 0027); a Google-only account confirms deletion with Google. The ID token is never
  logged or stored. Deep links wait for the project domain; passkeys are not built (ADR 0032). No guest browsing in the app (#56, question 7): signed-out users
  see Welcome, log in, create account and recovery only.

## Privacy and safety (T-02; identity spec §11.2 and "Blocks, privacy levels and suspensions")

- Screens: M-PRIVACY-01 Privacy settings, M-PRIVACY-02 Profile preview and M-SAFETY-03 Blocked
  users in `features/identity/`; they open from the settings hub's PRIVACY AND SAFETY rows. The
  Report and Block sheets (M-SAFETY-01/02) are in `lib/safety/`.
- Privacy changes save one field per `PATCH /api/users/me/privacy`, one after another, so an
  earlier answer never undoes a later change, and keep saving after the user leaves the screen. A
  failed change returns its control to the saved level and "Try again" resends it (a toast once
  the screen is closed); the controls lock while a `429` counts down.
- The safety sheets open with `enableDrag: false`: a swipe closes a bottom sheet past `PopScope`,
  so a block or report on its way would look cancelled. Blocked users rows are keyed by user id
  (`M-SAFETY-03.row.<id>`), since usernames like `_abc` make no valid test id.
- **Report and Block on other owners' screens (FR-02.11):** never build your own. Put
  `SafetyMenuButton(id: '<screen ID>.<element>.more', target: ReportTarget.review(...), onBlocked: …)`
  in the ⋯ of a cinema, review, list, conversation, room, Movie Night or Film Event, or call
  `showReportSheet(context, target)` and `showBlockSheet(context, userId:, username:)` from your
  own sheet (a message's long-press). Block is offered only for what a user wrote (user, review,
  list, message); rooms, nights and events get Report only. Never on my own cinema or content.
  `onBlocked` (or `BlockResult.blocked`, `ReportResult.sentAndBlocked`) means: leave the author's
  content now (close the cinema, drop the review or message, no placeholder).
- What the sheets show is fixed so nothing reveals a block: blocking answers the same for every
  existing account; an account that is gone opens M-SYSTEM-01; a report target that is gone or
  hidden shows `.report-content-no-longer-available`; `429` counts down "Try again in {m:ss}".

## API address

`--dart-define=API_BASE_URL=https://…` at build time. Debug builds without it use the dev proxy
(`http://10.0.2.2:8080` on the Android emulator, `http://localhost:8080` on the iOS simulator);
plain HTTP is allowed only in debug builds (SEC-MOB-02). A release build without it, or with an
address that is not `https://` (also `WEB_BASE_URL`), does not start: `ApiConfig` checks it,
because Flutter lets Dart's HTTP client and WebSocket reach any `http://` address whatever the
Android manifest or iOS ATS say.
`--dart-define=WEB_BASE_URL=https://…` is the web app's address for pages opened in the browser
(the statistics hand-off); without it the app uses the API address, since Caddy serves both.

## Release builds (WBS-16.8)

`scripts/mobile-release.sh android https://<production address>` builds the signed APK
(`build/app/outputs/flutter-apk/app-release.apk`); `scripts/mobile-release.sh ios https://…`
builds the iOS archive on a Mac, which Xcode installs on the test devices. Both refuse an
address that is not `https://` (SEC-MOB-02); `WEB_BASE_URL=https://…` is passed on when set.
They need the Android SDK or Xcode, so they run on the host, not in the dev container.

The APK is signed with the release key named in `android/key.properties`:

```properties
storeFile=/Users/<you>/keys/solaris-release.jks
storePassword=…
keyAlias=solaris
keyPassword=…
```

Create the key once with `keytool -genkey -v -keystore ~/keys/solaris-release.jks -keyalg RSA
-keysize 2048 -validity 10000 -alias solaris`. The keystore and `key.properties` are git-ignored
and never committed or pasted anywhere (SEC-MOB-09). Keep one backup of the keystore and its
passwords in the team's shared password manager, and nowhere else: not in Drive, chat, e-mail or
the repository. A lost key means no update can ever be installed over the old APK; a leaked one
lets anyone sign a forged update. Without `key.properties` the script refuses to build, and
Gradle signs `flutter run --release` with the debug key and warns that it did. A `key.properties`
missing an entry fails the build with the entry's name.

Google sign-in on Android (after the freeze) needs this key's SHA-1 in the Android OAuth client
(`keytool -list -v -keystore ~/keys/solaris-release.jks -alias solaris`): send it to the identity
owner. The SHA-1 is not a secret; the keystore and passwords are.
