# Identity admin API: pitfalls of a shared router tree and a shared generated client

**Where:** the admin-api session (`feat/identity-admin-api`, #148), stacked on #145.

## What happened

1. The admin routes share `/api/admin/users/{…}` with #114's
   `/admin/users/{id}/revoke-verification`. Both routers are merged into one axum `Router`, and
   axum (matchit) panics at startup when two routes name the parameter at the same position
   differently (`{id}` and `{user_id}`).
2. `yarn api:generate` moved `UserRole` from `apps/mobile/lib/api/generated/auth/models/` to
   `…/admin/models/` once an `admin` operation used it: the Dart generator files a shared schema
   under the first tag (alphabetically) that uses it, and rewrites `me.dart`'s import.
3. A test user named `mod` failed to register: it is a reserved username, and the failure shows
   only as a panic in `testing::register_and_verify`.
4. One `yarn api:generate` run stopped with a bare Node.js error after `cargo run`; the next run
   with no change succeeded.

## What to do

- A user in a path is `{id}` in every identity router; a new router under an existing prefix
  checks the names already used there (`grep -rn '"/admin/' crates`).
- Import generated Dart models through `generated/exports.dart`, never by file path: shared
  schemas can move between tag folders when a new tag uses them.
- Pick test usernames that are not reserved (`maud`, not `mod`; see `domain.rs`).
- If `yarn api:generate` fails without a message, run it again before debugging; check that
  `contracts/openapi.json` is not empty afterwards.
