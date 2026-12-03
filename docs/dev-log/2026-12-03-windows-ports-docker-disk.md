# Parallel sessions on one Windows laptop: reserved ports, Docker publishing, a full disk

**Where:** the authz-policy session (`feat/identity-authz-policy`), run next to two other
sessions (auth-web, auth-mobile) on one WSL 2 machine, each with its own worktree and test
database.

## What happened

1. A throwaway Postgres for `cargo test` would not start on ports 55442, 55443 and 55542:
   `EADDRINUSE`, although nothing listened there. At the same time Docker Desktop started the
   container but published no port (`docker port` was empty).
2. Later the machine ran out of disk. Each worktree's `target/` had grown to about 30 GB;
   the crash truncated `contracts/openapi.json` to an empty file in one worktree.

## Why

- With mirrored WSL networking, Windows reserves TCP ranges for Hyper-V. On this machine
  `netsh interface ipv4 show excludedportrange protocol=tcp` lists **55350–55449**; binds there
  fail in WSL as well. 555xx happened to collide with another session's port.
- Docker Desktop's port publishing was broken until Docker Desktop restarted; a Postgres 17
  from conda on the same port was the fallback.
- Cargo never deletes old build output. Every worktree keeps its own `target/`, incremental
  caches included, and the WSL virtual disk does not shrink by itself.

## What to do

- Pick test-database ports at **565xx**, one per session (56541, 56542, 56543 here), bound to
  `127.0.0.1`, and check the excluded ranges first if a bind fails without a listener.
- If Docker publishes nothing, restart Docker Desktop, or run Postgres 17 directly on the same
  port; only stop your own container, never `docker system prune`.
- In parallel sessions: `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`, one heavy step at a time, delete
  `target/debug/incremental` after each merge and `cargo clean` above about 12 GB. With these
  settings `target/` stayed under 7 GB for the whole workspace.
- After a crash, check generated files (`git diff --stat contracts packages apps/mobile/lib/api`)
  and restore an emptied one from git before regenerating with `yarn api:generate`.
