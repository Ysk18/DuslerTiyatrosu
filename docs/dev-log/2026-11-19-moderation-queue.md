# Moderation queue (2026-11-19)

Session `moderation-queue` built the first backend part of WBS-15.1 on `feat/moderation-queue`
(parts `--names`, `--store`, `--routes`, ADR 0012). Design:
`docs/superpowers/specs/2026-11-19-moderation-queue-design.md`.

## Setup changes

- `ModerationService::new(db, identity)` takes the identity service (usernames for the name
  snapshots of ADR 0020). Code that builds it in tests adds `identity::testing::test_service`.
- `crates/moderation` has a `build.rs` like identity's, because its tests embed `db/migrations`.
- `services/api` runs `moderation::jobs::hourly` next to identity's clean-up.

## Problems and fixes

- **Query strings broke the error contract.** Axum's `Query` and `Path` extractors answer a bad
  value with a plain-text `400`, not `{"error": …}`. The queue route takes
  `Result<Query<_>, QueryRejection>` and maps it to `Validation` (`422`). A shared extractor like
  `kernel::JsonBody` would be a kernel change (ADR 0016), so it is not added here; if more areas
  need query parameters, propose one in an ADR.
- **The linker was killed while building `services/api`.** Linking all test binaries of the
  workspace at once ran out of memory in the dev container (`ld terminated with signal 9`).
  Build with fewer jobs: `cargo test -j2` or `CARGO_BUILD_JOBS=2`.

## Action items

- Branches that call `ModerationService::new(db)` (chat on #60) add the identity service after
  merging `develop`.
- The mobile shell (#71) regenerates the Dart client once this contract is on `develop`.
