# Identity web: privacy, blocking and reporting (2026-12-03)

Task branch `feat/identity-authz-web` (T-02, WBS-2.2), stacked on #143 (auth-web) and #145
(authz-policy). Choices are in the identity spec, section 26.

## What happened

- **Two sections 24.** #143 and #145 each added a "section 24" to the identity spec. Merging both
  into this branch kept auth-web's web notes as section 24 and renumbered authz-policy's as
  section 25 (with its references in the spec, `crates/identity/CLAUDE.md` and
  `crates/identity/tests/blocks.rs`). Whichever of the two PRs reaches `develop` second meets the
  same conflict; resolving it the same way keeps this branch's merge clean.
- **The design's unblock copy contradicted decision 6.** "Earlier matches, conversations and match
  requests won't come back." is not true any more (a block hides, unblocking restores).
  `design/copy.md` now says so; the web leaves the sentence out. The app's M-SAFETY-03 should do
  the same.
- **`Intl` and "Sept".** `Intl.DateTimeFormat('en-GB', { month: 'short' })` writes "Sept" for
  September in current ICU; the design writes "Sep". Dates of the blocked list use fixed month
  names. Other screens that format with `en-GB` short months meet the same difference.
- **`vitest --minWorkers` does not exist** in this Vitest version (`CACError: Unknown option`);
  `--maxWorkers=2` alone keeps memory low.

## Pitfalls

- `LobbyDto`, `FilmReviewDto` and `ListDto` carry usernames, not user ids, so a page cannot
  block from them (`PUT /api/users/me/blocks/{user_id}`). The cinema ⋯ menu waits for profile to
  add the owner's id.
