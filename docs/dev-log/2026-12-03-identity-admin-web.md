# Identity admin web: the admin screens on a stack of open PRs

**Date:** 2026-12-03 · **Session:** admin-web (overnight run) · **PRs:** #150 (this), #148
(`--lift-reason` part)

## What changed

- The admin panel on the web (T-04, WBS-4.2): `/admin` statistics, `/admin/users`,
  `/admin/users/{id}` with role changes, suspensions and lifts (`apps/web/src/features/admin/`).
- `DELETE /api/admin/users/{id}/suspension` now takes a required `{reason}` (new migration
  `identity_add_suspension_lift_reason`), shown in the user's history.

## Pitfalls

- **Two stacks, one spec section number.** auth-web (#143) and authz-policy (#145) both added
  "section 24" to the identity spec. Merging both into one branch kept authz-policy's 24 and
  admin-api's 25 and renumbered auth-web's notes to 26; whoever merges #143 and #145 into
  `develop` meets the same conflict. Resolved on 2026-12-03 when they landed: `develop` has §24
  auth-web and §25 authz-policy; the open PRs take §26 authz-web, §27 auth-google, §28
  authz-hardening, §29 admin-api and §30 this one.
- **Parallel register ids.** #146 (authz-web) already uses `SEC-WEB-05`/`06`, not on this stack;
  the admin rows took `07`/`08` so the PRs do not collide.
- **Time zones in unit tests.** This laptop runs in UTC+3: a fixture at `21:17Z` shows the next
  day. Use midday UTC for dates a test reads as a day, and compare times by pattern.
- **`react-hooks/purity`** refuses `Date.now()` in anything the compiler thinks may run during
  render, even a click handler declared in the component: read the time in a module-level helper
  (`clickTime()`) or in a `useState` initializer.
- **Flutter is in `~/flutter/bin`**, not on the `PATH` of a fresh shell: `yarn api:generate` then
  skips the Dart client. Run `PATH=$HOME/flutter/bin:$PATH scripts/api-generate-dart.sh`.
