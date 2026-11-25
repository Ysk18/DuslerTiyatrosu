# 2026-11-14: Recommender scalable engine

Sessions with Claude Code, 2026-11-13 and 2026-11-14 (plan
`docs/superpowers/plans/2026-11-13-recommender-scalable-engine.md`, PR #44).

## What changed

- The twin engine now works at 100 000+ users. It uses a sparse rating matrix, a randomized SVD,
  fold-in for changed users and a twin index in memory. Twin lists are no longer stored: the
  fitted model is (`recommender.models`, `film_vectors`, `user_vectors`).
- A rating is folded in when its event arrives. The model is refitted at most every hour, and
  only when ratings changed.
- Every engine change is measured with `examples/quality_check.rs` (MovieLens 100k, downloaded
  into `target/`) and `examples/scale_check.rs`. Numbers are in
  `docs/recommender-design-choices.md`.

## Pitfalls

- **CI "Formatting" runs Prettier on the whole repository.** A JSON fixture that was never
  formatted failed it. Run `yarn format:check` before pushing, not only the files you changed.
- **sqlx 0.9 rejects SQL built with `format!`.** `query(&format!(...))` does not compile: wrap a
  string you have checked in `sqlx::AssertSqlSafe(...)`, or bind parameters.
- **Bit-exact floats through Postgres.** Write `f64` with Rust's `{}` (shortest exact text) via
  `COPY` and read `double precision`: the loaded model equals the fitted one. With `real` it
  would not.
- **Tests that write `recommender.*` need their own database.** `#[sqlx::test]` gives one per
  test. `scale_check` section D creates `scale_check_<pid>` and drops it, so the dev data stays.
- **`std::sync::RwLock` in async code** is fine for short sections; never hold the guard across
  an `.await` (the engine lock in `service/engine.rs`).
- **Code that is used only from a later part** fails `clippy -D warnings` (dead code). Use
  `#[cfg_attr(not(test), allow(dead_code))]` for the time between, and remove it when the
  caller lands.
- **Comparing with Surprise needs the same folds.** Published tables use another protocol and
  other hardware. `quality_check` writes its folds, and `surprise_compare.py` reads them with
  `PredefinedKFold` (`data.folds()` was removed in Surprise 1.1). On Windows,
  `pip install scikit-surprise` has a wheel for Python 3.13. The dev container's Python has no
  pip.
- **Git Bash on Windows:** a heredoc with an apostrophe in its text can break the command
  (`unexpected EOF while looking for matching`). Write the script to a file instead.

## Lessons

- Measure before and after each part, with the numbers in the commit. Part 2's first settings
  looked fine on synthetic data and lost accuracy on MovieLens. Only the measurement showed it.
