# `apps/mobile`

Flutter app for iOS and Android with every user-facing feature (admin and moderation are web
only). **Not scaffolded yet.**

- **Shell (project, navigation, API client, theme):** WBS-16.4, @itu-itis23-ciftcia22
- **Feature screens:** each feature's owner, within two weeks after its web part (plan rule)
- **Design:** `/design` (rules in `design/CLAUDE.md`): mobile screens in `design/mobile/`
  (`M-…` IDs, prototype `app.dc.html`), tokens in `design/tokens/solaris.tokens.json`, texts in
  `design/copy.md`. Icons: Material Symbols Rounded (`material_symbols_icons`).

## When scaffolding

- Create the Flutter project here (`flutter create`), keep generated platform folders as Flutter
  creates them.
- Make the toolchain available to everyone: add the Flutter SDK to the dev container
  (`.devcontainer/Dockerfile`) or document the host install in the README, and add a CI job
  (`flutter analyze`, `flutter test`).
- Generate the Dart API client from `contracts/openapi.json` (e.g. `openapi-generator` with the
  `dart-dio` generator) into a generated folder that nobody edits by hand, and add the command
  to `yarn api:generate` so CI keeps it in sync.
- Auth (ADR 0013): send `X-Client: mobile` on `/api/auth/*` calls, so the API returns the refresh
  token in the JSON body instead of a cookie. Store both tokens in `flutter_secure_storage`
  (WBS-1.3), never in plain preferences. Refresh is single-flight (one shared in-flight future):
  refresh tokens rotate strictly and a second parallel refresh logs the user out.
  `403 account_suspended` → suspended screen, stop refreshing. Google sign-in: `google_sign_in`
  ID token → `POST /api/auth/google`. Passkeys and deep links wait for the project domain.
- Organise by feature like the web app (`lib/features/<area>/`) and use the shared design tokens
  from `design/tokens/solaris.tokens.json` (WBS-16.5); never hard-code design values.
- Update this file and the root `CLAUDE.md` with the real commands once the app exists.
