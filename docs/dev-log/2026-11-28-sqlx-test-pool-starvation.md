# Parallel `#[sqlx::test]` tests waited 30 s for a connection

**Where:** `services/api/tests/ws.rs` (the `/ws` PR).

## What happened

The twelve `/ws` tests passed one by one in about a second each, but together they took
31 s, and one run failed with `failed to connect test pool: PoolTimedOut`. During the wait
Postgres had no client sessions at all, so nothing was slow in the database.

## Why

`#[sqlx::test]` gives every test its own pool of at most 5 connections, but all those pools
take their connections from one shared parent pool of **20**. Each `/ws` test starts a real
server, so several requests and background tasks use the pool at once. Twelve tests at once
asked for up to 60 connections; the rest waited, and a waiting test or the cleanup that drops a
test database gave up after sqlx's 30-second acquire timeout. Starting `api::jobs::spawn` made
it worse: the recommender's first refit runs in every test.

The `screenings` `nights` tests show the same signature (about 30 s, then missing group
suggestions, because `try_refresh` only logs its error), so this may be their cause too.

## Fix

- The `/ws` tests start only the task they need (`api::jobs::close_ended_connections`), not
  every job.
- A `tokio::sync::Semaphore` in the test file lets at most three tests run a server at once.
  The run takes about 4 s and passed every time.

## Rule

A test file whose tests start a server or background tasks limits how many run at once, and
starts only the jobs it tests.
