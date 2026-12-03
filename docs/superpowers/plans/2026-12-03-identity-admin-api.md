# Identity admin-api Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The admin backend (T-04, WBS-4.1): role changes with their audit, direct suspensions
and lifting, the user list and search, a user's history and the platform statistics, every
route Admin-only (FR-04.1–FR-04.5, FR-04.7, FR-04.9).

**Architecture:** A new public `identity::AdminService` (holds `IdentityService` and
`VerificationService`, both in this crate) is the only door for the admin use cases;
`identity::admin_router(AdminService)` mounts every route under `/api/admin/…`, and each
handler calls `actor.require(Role::Admin)` before it reads the path, query or body. Statistics
use a port, `identity::StatsSource`, implemented with a pool-only struct by each owning crate
(profile, chat, screenings, moderation) and registered in `services/api/src/state.rs`
(ADR 0026). Stacked on #145 (authz-policy: `suspend`, `users::lock_for_update`).

**Tech Stack:** Rust, axum 0.8, sqlx (PostgreSQL 17), utoipa; `#[sqlx::test]`.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` §5, §6.2, §16 q2, §24; new
§25 (this plan's choices). Requirements FR-04.1–FR-04.9, UC-04.1, UC-04.2, UC-04.4, FR-02.10,
FR-15.7. Design `design/web/admin.dc.html` W-ADMIN-01…07 (data needs only).

## Global Constraints

- Every route under `/api/admin/…`; `actor.require(Role::Admin)?` is the handler's first line;
  path/query/body are taken as `Result<…>` and read after it (guest `401`, User and Moderator
  `403` whatever they send).
- Path parameter of a user is named `{id}` (#114 mounts `/admin/users/{id}/revoke-verification`;
  matchit panics on two names in one position). No route of #114 is rebuilt.
- Hidden or unknown user → `404`; unverified accounts do not exist for the admin API either.
- Locks: target `users` row first (`users::lock_for_update`); a role change locks the actor and
  the target rows together in id order.
- `*_by` columns `ON DELETE SET NULL` with a `*_by_name` snapshot; deleted deciders read
  "<name> (deleted)".
- Migrations: new files only, `<UTC ts>_identity_<what>.sql`, user FKs indexed.
- Test-first in history: `test(<crate>): …` alone with the red result noted, then `feat`/`fix`.
- Cargo prefix: `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=4 CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`; one heavy step at a time.

## Review Focus

1. **Two Admins demote each other at once** → at least one Admin remains (actor row re-checked
   under lock). Test: a stale Admin `Actor` whose role was taken away cannot change a role.
2. **Promoting a suspended user** would make a suspended Moderator → `409`, lift first. Test.
3. **Search with `%`, `_` or `\`** matches literally, never everything. Test.
4. **A suspension whose end passed** is not active anywhere: resolver, detail, list filter, lift
   (`409`). Test with `FixedClock`.
5. **A garbage body or query from a non-admin** answers `403`, not `422`. Role-matrix test over
   every `/api/admin` path of the OpenAPI document.

---

### Task 1 (`--roles`): role changes, the audit table, the admin router

**Files:** Create `db/migrations/<ts>_identity_create_role_changes.sql`,
`crates/identity/src/admin/{mod.rs,roles.rs}`, `crates/identity/src/store/role_changes.rs`,
`crates/identity/src/http/admin.rs`, `crates/identity/tests/admin_roles.rs`,
`services/api/tests/admin_http.rs`. Modify `operator.rs`, `lib.rs`, `store/users.rs`,
`services/api/src/{state.rs,lib.rs,main.rs}`.

**Interfaces (produces):**

- `pub struct AdminService` — `new(identity: IdentityService, verification: VerificationService)`,
  `retain_recent(&self)`, `change_role(&self, actor: &Actor, user: UserId, role: Role) ->
Result<RoleChange, AppError>` with `pub enum RoleChange { Changed, Unchanged }`.
- `pub fn admin_router(service: AdminService) -> Router`, `pub struct AdminApiDoc`.
- `AppState.admin: AdminService`.
- Table `identity.role_changes (id, user_id CASCADE, old_role, new_role, changed_by SET NULL,
changed_by_name, changed_at)`, `CHECK (old_role <> new_role)`,
  `CHECK (changed_by IS NULL OR changed_by_name IS NOT NULL)`, indexes `(user_id, changed_at
DESC)` and `(changed_by) WHERE NOT NULL`.

Route: `PUT /api/admin/users/{id}/role` body `{ "role": "user"|"moderator"|"admin" }` → `204`
(changed or already that role; no row when unchanged). Own role `403`. Unknown/unverified
`404`. Target with an active suspension and a staff role asked `409`. Unknown role `422`.
`429` after 30 per hour per admin (`admin_role_changes_per_admin`).

- [ ] Tests (red first): `an_admin_promotes_and_demotes_with_a_history_row`,
      `the_same_role_changes_nothing_and_writes_no_row`, `own_role_is_forbidden`,
      `a_demoted_admin_cannot_change_roles_with_an_old_actor`,
      `a_suspended_user_cannot_be_made_staff`, `unknown_and_unverified_users_are_not_found`,
      `users_and_moderators_cannot_change_roles`, `role_changes_are_rate_limited`;
      `grant_admin` test `grants_admin_to_a_verified_account` asserts one row with null
      `changed_by`, second run none. HTTP: `every_admin_route_refuses_guests_users_and_moderators`
      (iterates the OpenAPI paths under `/api/admin`, garbage body and query → `403`, no token →
      `401`), `a_new_role_applies_from_the_next_request` (moderation queue `403` → promote →
      same token `200` → demote → `403`).
- [ ] Implement, run the two test files, commit `feat(identity)`, merge `--no-ff`.

### Task 2 (`--suspensions`): suspend and lift from the admin panel

**Files:** Create `db/migrations/<ts>_identity_add_suspension_origin.sql`,
`crates/identity/src/admin/suspensions.rs`, `crates/identity/tests/admin_suspensions.rs`.
Modify `service/suspend.rs`, `store/suspensions.rs`, `http/admin.rs`, `admin_http.rs`.

**Interfaces:** `AdminService::suspend(&self, actor, user, reason: &str, ends_at:
Option<OffsetDateTime>) -> Result<(), AppError>` (calls the shared core with
`Origin::AdminPanel`; `IdentityService::suspend` keeps its signature and records
`moderation_queue`); `AdminService::lift_suspension(&self, actor, user) -> Result<(), AppError>`.
Columns `suspensions.origin text NULL CHECK IN ('moderation_queue','admin_panel')`,
`suspended_by_role identity.role NULL` (null: older rows).

Routes: `POST /api/admin/users/{id}/suspension` `{ reason, ends_at? }` → `204`; `422` reason
or past end; `403` oneself or staff; `409` already suspended. `DELETE …/suspension` → `204`;
`409` not suspended. Moderators get nothing here (FR-04.4: they suspend from the queue only).
No route changes an end or reason (not asked by FR-04.4 / UC-04.2). 60 per hour per admin.

- [ ] Tests (red first): `an_admin_suspends_without_an_end`, `the_admin_route_records_the_panel_and_the_role`,
      `the_queue_records_the_queue`, `lifting_restores_access_and_names_the_admin`,
      `lifting_without_an_active_suspension_conflicts`, `a_suspension_ends_by_itself`
      (`FixedClock`: active before, resolver ok and lift `409` after), `admin_suspension_rules`
      (self, staff, empty reason, past end); HTTP `suspend_and_lift_over_http`.
- [ ] Implement, run, commit, merge.

### Task 3 (`--users`): list, search and one user

**Files:** Create `crates/identity/src/admin/users.rs`, `crates/identity/src/store/admin_users.rs`,
`crates/identity/tests/admin_users.rs`. Modify `http/admin.rs`.

**Interfaces:** `AdminService::users(&self, actor, UserQuery) -> Result<UserPage, AppError>`,
`AdminService::user(&self, actor, UserId) -> Result<AdminUserDetail, AppError>`.
`UserQuery { q: Option<String>, role: Option<UserRole>, verified: Option<bool>, status:
Option<UserStatus /* active|suspended */>, sort: Option<RegisteredSort /* newest|oldest */>,
page: u32 /* 1..=10000 */, per_page: u32 /* 1..=100, default 25 */ }`.
`UserPage { users: Vec<AdminUser>, total: u64, page, per_page }`;
`AdminUser { id, username, email, role, verified, suspension: Option<SuspensionSummary>,
registered_at }`; `SuspensionSummary { ends_at: Option<…> }`; `AdminUserDetail` = `AdminUser`

- `suspension: Option<ActiveSuspension { reason, starts_at, ends_at, origin, by: Decider }>`.
  `Decider { id: Option<UserId>, name: String /* "<name> (deleted)" when gone */, role:
Option<UserRole>, deleted: bool }`.

Search: trimmed, 1–254 chars (`422` otherwise), case-insensitive **contains** on username or
e-mail, `%`/`_`/`\` escaped. Verified accounts only. Verified shown through
`VerificationService::is_verified`; the `verified` filter uses the same V1 rule in SQL
(approved, not revoked).

- [ ] Tests (red first): `search_by_part_of_a_username_or_email` (FR-04.2 acceptance),
      `wildcards_are_literal`, `filters_and_sort`, `pages_and_total`, `bounds_are_validation`,
      `unverified_accounts_are_not_listed`, `the_verified_filter_agrees_with_verification`,
      `detail_shows_the_active_suspension_and_who`, `a_deleted_decider_reads_deleted`;
      HTTP `list_and_detail_over_http`.
- [ ] Implement, run, commit, merge.

### Task 4 (`--history`)

**Files:** Create `crates/identity/src/admin/history.rs`, `crates/identity/src/store/history.rs`,
`crates/identity/tests/admin_history.rs`.

**Interfaces:** `AdminService::history(&self, actor, UserId, page: u32) -> Result<HistoryPage,
AppError>`; `HistoryPage { entries: Vec<HistoryEntry>, page, page_size: 50 }`;
`HistoryEntry { at, kind: HistoryKind /* role_changed|suspended|suspension_lifted */, by:
Option<Decider> /* None: the operator */, old_role, new_role, reason, ends_at, origin }`
(optional fields per kind). One `UNION ALL` query, newest first, `(at, id)` tiebreak.

- [ ] Tests (red first): `history_lists_role_changes_and_suspensions_with_who_and_when`
      (FR-04.5 acceptance), `the_operator_is_named_as_such`, `deleted_deciders_read_deleted`,
      `history_pages`, `unknown_user_is_not_found`; HTTP check in `admin_http.rs`.
- [ ] Implement, run, commit, merge.

### Task 5 (`--stats`): the statistics port

**Files:** Create `crates/identity/src/stats.rs`, `crates/identity/tests/admin_stats.rs`,
`crates/{profile,chat,screenings,moderation}/src/counts.rs` and `tests/counts.rs`,
`services/api/tests/admin_stats_http.rs`, `docs/decisions/0026-admin-statistics-port.md`.
Modify each crate's `lib.rs` and store (one count function), `state.rs`.

**Interfaces:** `pub enum PlatformCount { LoggedFilms, Reviews, Rooms, MovieNights,
FilmEvents, Reports }`; `#[async_trait] pub trait StatsSource: Send + Sync { async fn
counts(&self) -> Result<Vec<(PlatformCount, u64)>, AppError>; }`;
`AdminService::with_stats_source(self, Arc<dyn StatsSource>) -> Self`;
`AdminService::statistics(&self, actor) -> Result<PlatformStatistics, AppError>` with
`PlatformStatistics { users, logged_films, reviews, rooms, movie_nights, film_events,
reports }` (all `u64`). Users = verified accounts (identity). Each crate: `ProfileCounts`,
`ChatCounts`, `ScreeningsCounts`, `ModerationCounts`, each `new(db: PgPool)`. A count with no
source or with two sources is `500` (a wiring error, logged).

Counts: logged films = `profile.diary_entries`; reviews = `profile.reviews` not removed;
rooms = `chat.rooms` public and private, not removed; Movie Nights / Film Events = rows not
removed; reports = `moderation.reports`.

- [ ] Tests (red first): identity `statistics_add_up_every_source`,
      `a_missing_or_doubled_count_is_an_error`, `only_admins_see_statistics`; each crate
      `counts_its_own_records`; HTTP `every_count_equals_the_seeded_records` (FR-04.7 acceptance)
      through `AppState`.
- [ ] Implement, ADR 0026, spec §16 q2, run, commit, merge.

### Task 6 (`--docs`) and Task 7 (`--review-fixes`)

Spec §5 (suspension columns), §9.2 admin routes, new §25; `docs/security.md` (SEC-04 done,
SEC-ID-18…); identity and services/api `CLAUDE.md`; dev log; `yarn api:generate`. Then a
fresh whole-branch review and its fixes.
