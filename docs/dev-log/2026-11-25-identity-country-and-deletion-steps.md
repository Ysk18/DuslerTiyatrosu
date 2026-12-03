# Identity: country setting and account deletion steps (2026-11-25)

Session `identity-requests` on `feat/identity-country-and-deletion-steps`: issue #75 (country
for "Where to watch") and the deletion step promised on #78 (ADR 0023).

## Setup changes

- **New port:** `identity::AccountDeletionStep` with `AfterCommit`, registered in
  `services/api/src/state.rs` with `IdentityService::with_deletion_step`. Chat registers
  `chat::AccountDeletion`. A step holds only the bus and hub, never a service (the reference
  cycle of 2026-11-22 applies here too; `tests/state_drop.rs` still passes).
- **New field on `Me`:** `country` is required, so every hand-written `Me` fixture in the
  clients needs it (the Flutter `token_refresher_test.dart` did; its tests failed on
  `json["country"] as String`). Search the clients' tests for `passkey_count` when `Me` grows.

## Pitfalls

- **No Docker on the WSL host.** Docker Desktop was not installed, so the throwaway
  `postgres:17-alpine` container could not start. A conda-forge `postgresql=17` in a scratch
  directory worked instead: `initdb -U solaris`, then
  `pg_ctl -o "-p 55432 -k '' -c max_connections=300"` (`-k ''` because the Unix socket path
  under a long scratch directory exceeds 107 bytes and Postgres refuses to start).
- **Flutter on the host.** `yarn api:generate` skips the Dart client when `dart` is not on
  `PATH`; the Mobile CI job then fails. `~/flutter/bin` has it: `PATH=$HOME/flutter/bin:$PATH`
  before `yarn api:generate`, and run `flutter test` in `apps/mobile` when a DTO changes.
- **Rebase onto the right base.** `git rebase -i --autosquash develop` in a worktree used the
  stale local `develop` and started replaying dozens of merged commits; `git rebase --abort`
  restored the branch. Use `origin/develop` for unpushed fixups.
- **GitHub answered `500` on push** twice in a row; a retry a few seconds later went through.
