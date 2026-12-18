# Several worktrees with one cargo target dir: a red test passed

**Where:** local checks of the backend gaps part branches (#358, #359, #360), each in its own git
worktree.

## What went wrong

The three part branches were checked in three worktrees at once, all with the same
`CARGO_TARGET_DIR` to save disk space. The chat branch's full `cargo test` then reported every test
green, although three of its tests had to fail: they wait for code from other PRs (#357, #358)
that was not on that branch yet.

Cargo had reused crates it built from another worktree's sources instead of building this
worktree's. We did not dig into why its freshness check let that through; the result looked like a
pass, but it was not a run of this branch's code.

## What we do now

- One target dir per worktree (`target-<worktree>`), never a shared one. A full test build takes
  about 60 GB, so delete a worktree's target dir when the branch is done.
- When tests that should be red come out green, rerun with a clean target dir before believing it.
  The rerun of the chat branch showed exactly the three expected failures.
- CI was never affected: every job starts with a clean checkout.
