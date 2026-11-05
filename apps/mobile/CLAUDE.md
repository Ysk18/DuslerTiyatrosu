# `apps/mobile`

Flutter app for iOS and Android with every user-facing feature (admin and moderation are web
only). **Not scaffolded yet.**

- **Shell (project, navigation, API client, theme):** WBS-16.4, @itu-itis23-ciftcia22
- **Feature screens:** each feature's owner, within two weeks after its web part (plan rule)

## When scaffolding

- Create the Flutter project here (`flutter create`), keep generated platform folders as Flutter
  creates them.
- Make the toolchain available to everyone: add the Flutter SDK to the dev container
  (`.devcontainer/Dockerfile`) or document the host install in the README, and add a CI job
  (`flutter analyze`, `flutter test`).
- Generate the Dart API client from `contracts/openapi.json` (e.g. `openapi-generator` with the
  `dart-dio` generator) into a generated folder that nobody edits by hand, and add the command
  to `yarn api:generate` so CI keeps it in sync.
- Store tokens in secure storage (WBS-1.3), never in plain preferences.
- Organise by feature like the web app (`lib/features/<area>/`) and use the shared design tokens
  from WBS-16.5.
- Update this file and the root `CLAUDE.md` with the real commands once the app exists.
