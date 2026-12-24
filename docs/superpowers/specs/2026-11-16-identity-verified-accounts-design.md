# Identity: verified accounts design (T-03, WBS-3.1)

- **Date:** 2026-11-16
- **Owner:** @Ysk18 (`crates/identity/src/verification/`, T-03); `identity` crate: @eemreyazc
- **Status:** Decisions agreed with the product owner on 2026-11-16
- **Requirements:** FR-03.1–FR-03.6, UC-03.1, UC-03.2, and the T-03 side of FR-04.6 and UC-04.3
  (`docs/RequirementsSpec.md`, with the changes of PR #47)
- **Builds on:** the identity design
  ([`2026-11-07-identity-auth-design.md`](2026-11-07-identity-auth-design.md)), which leaves
  `verification_requests` to T-03 (sections 5 and 20)

This document describes how a user applies for the blue tick, how an admin decides, and how
other areas ask whether a user is verified. It is written so that any part can be built without
the conversation that produced it.

## 1. What is built now and what waits

When this spec was written, identity's auth-core (WBS-1.1) was not on `develop`, so the work
was split as below. auth-core has been on `develop` since then: the HTTP routes and the
`401` test came with #114, and the table references `identity.users(id)`. The verified demo
users are in `db/seed/035_identity_demo_verification.sql` (`deniz` verified, `ece` pending).

| Now                                                                                 | After auth-core                                                      |
| ----------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| Rules (`domain.rs`), migration, store, `VerificationService` use cases with `Actor` | HTTP routes (`/api/verification/*`, admin routes) and the `401` test |
| `is_verified(&[UserId])` for profiles, chat and public rooms (FR-03.4, FR-03.6)     | Foreign key `user_id → identity.users(id)` (a new migration)         |
| Use-case tests (`#[sqlx::test]`) with actors built in the test                      | Demo seed: verified demo users (`db/seed/`)                          |

## 2. Decisions at a glance

| #   | Decision                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Status      |
| --- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| V1  | "Verified" is not a column of `identity.users`: a user is verified when they have an approved application that is not revoked. T-03 owns its table only, and auth-core's `users` table stays untouched.                                                                                                                                                                                                                                                                                                                                                                                                                                 | Decided     |
| V2  | One application at a time: a user with a pending application cannot apply again (UC-03.1 A2, `409`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Decided     |
| V3  | After a rejection the user may apply again at once (UC-03.1).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | Decided     |
| V4  | After a revocation the user may apply again, as after a rejection.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | Decided     |
| V5  | An admin cannot decide on their own application (`403`). Separation of duties: one admin cannot give themselves the blue tick.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | Decided     |
| V6  | The applicant sees `pending`, `approved`, `rejected` (FR-03.2) and also `revoked` after a revocation, so the account settings can say why the tick is gone.                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | Decided     |
| V7  | A rejection may carry an optional reason from the admin (at most 500 characters, line breaks allowed), shown to the applicant (PR #56, question 23). Approvals and revocations carry none.                                                                                                                                                                                                                                                                                                                                                                                                                                              | Provisional |
| V8  | Field rules: account type one of `film_club`, `independent_cinema`, `festival`, `critic`; description 20–500 characters after trimming (BG-SOC-06, UI-151: the server, the web frame and the app frame said 1000 / 500 / 600; stored older applications up to 1000 stay, the database check is unchanged); link `https` only (review of #66, like FR-14.1) with a host, at most 500 characters (UC-03.1 E1). At most 3 applications per user per day (`429`, SEC-VER-03).                                                                                                                                                               | Provisional |
| V9  | A decision on an application that is no longer pending changes nothing and answers `409` with the current status (UC-04.3 E1). Two admins deciding at once: the update is conditional on `status = 'pending'`.                                                                                                                                                                                                                                                                                                                                                                                                                          | Decided     |
| V10 | The applicant is notified of an approval, a rejection and a revocation (PR #56): identity publishes an event after the commit and `notification` creates the notification. Pending FR-12.1 (@tahacali) and the kernel event; built in a later part. Access still never depends on the event: other areas ask `is_verified` on each request (`/CLAUDE.md`). Rooms already public stay public after a revocation (FR-03.5).                                                                                                                                                                                                               | Pending     |
| V11 | A verified account keeps its username: `PATCH /api/users/me/username` answers `403 forbidden` while the tick holds (its own code since #407; before, `409` with the reason, which clients could only tell from a taken name by its text), and nothing changes. The tick was approved for the account under that name, so a rename could carry it to the name of another club, festival or critic (SR-34, #287, product owner 2026-12-16). An Admin revokes the tick if the name must change; after that the user may rename and apply again (V4). A pending application does not block a rename: the admin decides on the current name. | Decided     |

## 3. Data model (schema `identity`)

The migration (`db/migrations/*_identity_create_verification_requests.sql`) uses `text` columns
with `CHECK` lists instead of enum types (simpler to map in sqlx, same rule) and also checks the
field lengths of V8. In short:

```sql
CREATE TABLE identity.verification_requests (
    id           uuid PRIMARY KEY,                -- Uuid::now_v7()
    user_id      uuid NOT NULL,                   -- identity.users, ON DELETE CASCADE
    account_type text NOT NULL,                   -- film_club, independent_cinema, festival, critic
    description  text NOT NULL,
    link         text NOT NULL,
    status       text NOT NULL DEFAULT 'pending', -- pending, approved, rejected
    created_at   timestamptz NOT NULL DEFAULT now(),
    decided_at   timestamptz,
    decided_by   uuid,                            -- the admin; identity.users, ON DELETE SET NULL
    decided_by_name text,                         -- the admin's username at decision time
    rejection_reason text,                        -- optional, rejected only, 1–500 characters (V7)
    revoked_at   timestamptz,
    revoked_by   uuid,                            -- ON DELETE SET NULL
    revoked_by_name text,
    CHECK ((status = 'pending') = (decided_at IS NULL)),
    CHECK (revoked_at IS NULL OR status = 'approved')
);
-- At most one pending and one live approved application per user (V2, V1).
CREATE UNIQUE INDEX ON identity.verification_requests (user_id) WHERE status = 'pending';
CREATE UNIQUE INDEX ON identity.verification_requests (user_id)
    WHERE status = 'approved' AND revoked_at IS NULL;
-- The admin list of pending applications, oldest first.
CREATE INDEX ON identity.verification_requests (created_at) WHERE status = 'pending';
```

The partial unique indexes enforce V1 and V2 in the database, so two requests at the same time
cannot create two pending applications. Rows are kept after a decision (history for the admin).

Foreign keys follow ADR 0020 (review of #66): deleting an account deletes its applications
(`CASCADE`); deleting an admin clears `decided_by` / `revoked_by` (`SET NULL`) but keeps the
`*_by_name` snapshot, so the record still shows who gave or removed a tick ("<name> (deleted)").
The `CHECK` pairs follow the name, not the key, and both key columns are indexed. The migration
runs after auth-core's `identity_create_accounts`, because it references `identity.users`.
The migration needs @eemreyazc's review (`identity` schema) and @akifdundar's (`db/`).

Timestamps need sqlx's `time` feature, which the identity design adds at the root with auth-core
(spec section 14). This work added it first; auth-core uses the same crate.

## 4. Service (`identity::VerificationService`)

A separate public type in `src/verification/`, so the work does not collide with auth-core's
changes to `IdentityService`. `services/api/src/state.rs` builds it with the pool.

```rust
// Applicant (UT-02)
pub async fn apply(&self, actor: &Actor, form: ApplicationForm) -> Result<Application, AppError>;
pub async fn my_status(&self, actor: &Actor) -> Result<Option<Application>, AppError>;
// Admin (UT-05, FR-04.6 / UC-04.3)
pub async fn pending(&self, actor: &Actor, page: Page) -> Result<Vec<Application>, AppError>;
pub async fn application(&self, actor: &Actor, id: ApplicationId) -> Result<Application, AppError>;
pub async fn approve(&self, actor: &Actor, id: ApplicationId) -> Result<Application, AppError>;
pub async fn reject(&self, actor: &Actor, id: ApplicationId, reason: Option<&str>) -> Result<Application, AppError>;
pub async fn revoke(&self, actor: &Actor, user: UserId) -> Result<(), AppError>;
// Other areas (profile, chat, screenings): no actor, the answer is public (the tick is shown)
pub async fn is_verified(&self, users: &[UserId]) -> Result<HashSet<UserId>, AppError>;
```

- `my_status` returns the latest application (V6: `revoked` when its approval was revoked),
  with `decided_at` but without `decided_by`: which admin decided is for admins only.
- `Application` carries `decided_at` and `decided_by` (the admin), so the admin screen can
  show who decided and when (#56, W-ADMIN-08). The `409` of a second decision names them:
  `the application is already approved (decided by <admin id> at <RFC 3339 time>)`.
- Admin calls start with `actor.require(Role::Admin)` (`403` otherwise; FR-03.3 acceptance).
- `apply` when already verified → `409` (UC-03.1 pre-condition); when pending → `409` (V2).
- `revoke` of a user who is not verified → `404`.
- `pending` pages by `created_at` (page size at most 50).
- `ApplicationId(Uuid)` is defined in `src/verification/`: only identity uses it, so `kernel`
  stays untouched.

## 5. HTTP (after auth-core)

| Route                                                                | Actor | Use case            |
| -------------------------------------------------------------------- | ----- | ------------------- |
| `POST /api/verification/applications`                                | user  | `apply`             |
| `GET /api/verification/me`                                           | user  | `my_status`         |
| `GET /api/admin/verification/applications`                           | admin | `pending`           |
| `GET /api/admin/verification/applications/{id}`                      | admin | `application`       |
| `POST /api/admin/verification/applications/{id}/approve` / `/reject` | admin | `approve`, `reject` |
| `POST /api/admin/users/{id}/revoke-verification`                     | admin | `revoke`            |

The blue tick reaches clients inside other areas' DTOs (profile header, chat member list) as a
`verified: bool` filled from `is_verified`.

## 6. Security pass

- **Input:** every field validated in `domain.rs` (V8); the link is stored as text and never
  fetched by the server (no SSRF); clients must render it as a link with `rel="noopener noreferrer"`.
- **Access:** applicants see only their own application; admin calls check the role; an
  application id of another user is not reachable by an applicant (`my_status` takes no id).
  V5 stops self-approval.
- **Abuse:** V2 allows one pending application per user; the routes fall under the shared rate
  limit (ADR 0015) once it exists, recorded as a `planned` row in `docs/security.md`.
- **Data:** bound SQL only; descriptions and links are not logged.

## 7. Tests

- `domain`: field rules (V8), status changes.
- `crates/identity/tests/verification.rs` (`#[sqlx::test]`): apply stores a pending application
  (FR-03.1); a second application while pending is refused; approve makes `is_verified` true and
  reject leaves it false (FR-03.3 acceptance); a non-admin's approve, reject and revoke are
  `403`; revoke makes `is_verified` false (FR-03.5); the applicant's status follows each
  decision (FR-03.2); a second decision is `409` (UC-04.3 E1); an admin cannot approve their own
  application (V5); apply again after rejection and after revocation (V3, V4).
- After auth-core: route tests (`401` without a token, `403` for a non-admin).
- FR-03.6 (public rooms only for verified users) is tested in `chat`, which calls `is_verified`.
