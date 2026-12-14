# Identity in the app: log in, sign up, recovery and account settings

**Where:** `apps/mobile` (`feat/identity-auth-mobile`, T-01 / WBS-1.3).

## What changed

- The app has a real session: log in, create account, check your inbox, forgot password,
  suspended, the settings hub, account and security (log out, log out of all devices, delete
  account), change username and password, set a password, and region.
- `OpenStatsOnWebButton` opens the web statistics page with a one-time hand-off code. Nothing on
  `develop` links to statistics yet; the profile owner places it.
- Widget tests use the app's real API clients (`createDio`, `createBaseDio`,
  `ApiTokenRefresher`) with a fake HTTP adapter, so interceptor behaviour (a refresh on `401`)
  is part of every screen test.

## Pitfalls

- **go_router refresh after a pop.** With `refreshListenable: session`, saving the username
  (`updateMe` → notify) re-ran the router's location after `context.pop()` and put the popped
  screen back. The router now listens to a `ValueNotifier` of `(status, ended)` only.
- **`dart format lib test` rewrites `lib/api/generated/`.** Format only the hand-written files;
  restore the generated client with `git checkout` if it was touched.
- **The session was interrupted by a full Windows C: drive** (worktree `target/` dirs and
  emulator images). After the crash: check `git status`, `.git/index.lock` and `MERGE_HEAD`, then
  re-run the checks before continuing. Keep `apps/mobile/build` small (`flutter clean` past
  3 GB) and do not build Rust in an app-only session.
- **Windows reserves TCP 55350–55449** on this machine: a throwaway Postgres published there
  fails to start. Use a 565xx port (`127.0.0.1:56543` for this session).
- The host has no Android SDK, emulator or JDK; the acceptance dry run needs a JDK 17
  (`JAVA_HOME` to a portable Temurin is enough for `./mvnw … -Dcucumber.execution.dry-run=true`).

## Rule

A screen that changes the account calls `session.updateMe`; only the login state moves the
router.
