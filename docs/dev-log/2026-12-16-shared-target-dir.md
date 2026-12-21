# Two checkouts sharing one `target/` ran a stale test binary

**Where:** the backend gaps round, `feat/backend-gaps--moderation` (BG-STAFF-03).

## What happened

The dev container's disk was full (59 GB, 0 MB free): `cargo test` failed to link with
`No space left on device`. `target/` alone held 13 GB of old test binaries; `cargo clean`
freed 13.3 GB. To avoid a second 7 GB build for a `git worktree` of another part branch, the
worktree's tests were run with `CARGO_TARGET_DIR` pointing at the main checkout's `target/`.
`cargo test -p api --test moderation_http` then reported 11 tests, all passing, while the
worktree's file had 13: the two new tests were never built.

## Why

Cargo names the test binaries of path crates by a hash that does not include the checkout's
absolute path, so both checkouts produce the same `moderation_http-<hash>`. The fingerprint is
based on file modification times: the binary built earlier from the main checkout was newer than
the worktree's edited file, so cargo took it as up to date and ran the other checkout's code.

## Fix

The worktree was removed and the part branch checked out in the main checkout; switching
branches touches the changed files, so cargo rebuilds exactly them.

## Rule

Never share one `CARGO_TARGET_DIR` between two checkouts of this repository. Use one checkout
and switch branches, or give a worktree its own `target/` (and the disk for it). When the disk
fills up, `cargo clean` is safe: `target/` is only a build cache.
