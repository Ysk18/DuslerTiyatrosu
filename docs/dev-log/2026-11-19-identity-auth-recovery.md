# Identity auth-recovery (2026-11-19)

Session `auth-recovery` built password forgot/reset (spec §8.5) and fixed the minors #69
deferred, on `feat/identity-auth-recovery` (parts `--reset`, `--core-fixes`, `--finish`; ADR
0012). Choices: spec section 22. No migration, no new environment variable.

## Setup changes

- None for the dev container. `jsonwebtoken` lost its unused `use_pem` feature (three fewer
  crates in `Cargo.lock`).
- `PUBLIC_BASE_URL` is normalised on startup (lowercase, no default port), so a value like
  `http://LOCALHOST:8080/` now works for the `Origin` check.

## Pitfalls found

- **Lock order.** Account deletion locked sessions and then the user, whose cascade then needed
  the refresh-token rows; refresh locked the token and then the session. Racing each other they
  deadlocked (`40P01`, answered as 500). Every transaction that touches a user's sessions or
  tokens now takes the `users` row lock first. Race tests reproduce such bugs deterministically
  by holding a row lock in the test, polling `pg_stat_activity` until the request waits
  (`wait_for_lock_waiters` in `crates/identity/tests/common`), then committing.
- **Peek-then-count limits overshoot.** Ten parallel wrong logins all passed `peek` before any
  failure was counted. Count first, `refund` on success.
- **Fixtures on the database clock.** `lifted_or_ended_suspension_no_longer_blocks` passed
  without testing the lift: the suspension started at the database's `now()`, after the
  `FixedClock`. Assert the "before" state too.
- **Process-wide statics in tests.** A test about a `static` (the dummy hash) needs its own test
  binary (`tests/dummy_hash.rs`), or another test may have initialised it first.
- **Mailpit search API.** `GET /api/v1/search?query=subject:"…"` needs the query URL-encoded.
