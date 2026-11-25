# 2026-11-19: The Flutter app shell

WBS-16.4 on `feat/mobile-shell`: the Flutter project in `apps/mobile` with navigation, theme, API
client, test ids and the toolchain.

## What changed

- `apps/mobile`: `flutter create` (Android, iOS), go_router with the four tabs of the design,
  the session in secure storage, a Dio client with the refresh rules of ADR 0013, the theme
  generated from `design/tokens/solaris.tokens.json`, bundled fonts, `TestId` for test ids.
- Dev container: Flutter 3.47.9 in the image (`.devcontainer/Dockerfile`), Dart extension.
  Takes effect after **Rebuild Container**.
- CI: a Mobile job (format, analyze, test, generated client and tokens up to date).
- `yarn api:generate` also regenerates the Dart client (`scripts/api-generate-dart.sh`, skipped
  without Flutter).
- After #69 reached `develop`: the Dart client now has the auth routes, and `ApiTokenRefresher`
  refreshes over the generated `AuthClient` on a Dio without the session interceptor.

## Problems and fixes

- Flutter publishes Linux archives for x64 only; the container is arm64 on Apple-silicon Macs.
  The Dockerfile clones the Flutter tag instead, which downloads the matching Dart SDK.
- `openapi-generator` needs Java and handles OpenAPI 3.1 poorly. `swagger_parser` 2.x with
  `http_client: dio` and `serializer: plain` generates plain Dart from our 3.1 contract with no
  build step. It is pinned exactly (2.3.0), because its output must match in CI.
- `dart format lib` also reformatted the generated client, which then differed from the
  generator's output. The generated folder is never formatted; CI formats everything else.
- The Flutter template asks for the INTERNET permission only in debug and profile builds; a
  release build could not have reached the API. Added to the main manifest.

## Action items

- Feature owners: build screens under `lib/features/<area>/`, with `TestId` on screens and
  controls (`apps/mobile/CLAUDE.md`, "Test ids").
- After #56: the CI token check runs; regenerate the tokens with the next export.
