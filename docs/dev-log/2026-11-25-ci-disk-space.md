# CI ran out of disk space in the Rust job

**What happened.** On #77 the Rust job failed in "API contract and generated types are up to
date" with `No space left on device`. The code was fine: a re-run passed.

**Why.** A GitHub runner has about 14 GB of free disk. `cargo test` builds every crate and more
than 70 test binaries with full debug info, and `yarn api:generate` then builds part of the
workspace a second time: tests enable `identity`'s `test-util` feature, the `openapi` binary
does not, so Cargo keeps two copies of those crates. Measured locally with the CI settings
(`CARGO_INCREMENTAL=0`):

| Build                         | Full debug info | `line-tables-only` |
| ----------------------------- | --------------- | ------------------ |
| `cargo test --no-run`         | 10.2 GB         | 4.4 GB             |
| `+ cargo build --bin openapi` | 10.8 GB         | 4.7 GB             |

With the Rust cache (~0.9 GB), the toolchain and the Postgres image, 10.8 GB was close enough
to the limit to fail now and then, and more often as the workspace grows.

**Fix.** The Rust job sets `CARGO_PROFILE_DEV_DEBUG` and `CARGO_PROFILE_TEST_DEBUG` to
`line-tables-only`. Panics and backtraces still show the file and line; only variable-level
debug info is gone, which nobody reads in CI. Local builds are unchanged.

**If it comes back.** Removing unused tools from the runner (`/usr/local/lib/android`,
`/opt/ghc`, `/usr/share/dotnet`) frees an estimated 20 GB more; we left it out because the
smaller build is enough today.
