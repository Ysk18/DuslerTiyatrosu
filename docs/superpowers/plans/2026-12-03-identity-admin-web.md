# Identity admin web Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking. This run: executed natively in the admin-web session,
> one part after another (WSL memory), each part test-first.

**Goal:** the admin screens on the web (T-04, WBS-4.2): statistics, users, a user's page with
role changes, suspensions and lifts, under `/admin`, for Admins only, on desktop.

**Architecture:** `apps/web/src/features/admin/`, routes exported as `adminRoutes` and added to
`featureRoutes` (the same pattern as #141's `moderationRoutes`), inside the shared `Layout`.
`RequireAdmin` = `RequireLogin` + `me.role === 'admin'` (else the app's `NotFoundPage`) + the
desktop gate (W-SYSTEM-04). `AdminLayout` draws the staff area (sidebar, breadcrumbs, "Staff area
· actions are logged"). All calls go through `api()` with generated `Schemas[...]` types.

**Tech stack:** React 19, React Router 8 (data mode), Tailwind v4, Vitest + Testing Library.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` §25 (admin API) and §27
(admin web choices, written in the docs part); design `design/web/admin.dc.html` W-ADMIN-01…08,
`design/web/shell.dc.html` W-SYSTEM-04; texts `design/copy.md`.

## Global constraints

- Texts from `design/copy.md`; new texts are added there in the docs part.
- Test ids: page `W-ADMIN-0n`, elements `W-ADMIN-0n.<kebab>`; gate `W-SYSTEM-04.<state>`; menu
  `W-SYSTEM-05.admin`.
- Never hand-write DTOs: `Schemas['UserPage']`, `AdminUserDetail`, `HistoryPage`,
  `PlatformStatistics`, `ChangeRoleRequest`, `SuspendRequest`, `LiftSuspensionRequest`.
- The server decides: a `403` from any admin call shows the not-found page; the client role check
  only hides the area.
- Never log tokens or bodies. Tests stub `fetch` (`features/identity/testing.ts`), never a server.
- Desktop only: phones and tablets (`(hover: none) and (pointer: coarse)`) get "Use a computer";
  windows under 1024 px get "Make the window wider".
- Each part: `test(web)` commit alone, red run noted, then `feat(web)`.

## Review focus

1. A Moderator or User opening `/admin…` sees "Page not found", with no admin request sent.
2. An Admin on their own page: Change role and Suspend are disabled with the reason as text.
3. `429` shows the wait from `Retry-After` in minutes; `409` (already suspended, no longer
   suspended, staff for a suspended user) says what happened and reloads the page's data.
4. A refused suspend (no reason, past custom date) sends nothing and focuses the field.
5. Stale URL params (`?page=0`, `?role=boss`) are dropped before the request, so no `422` page.

---

### Task 1: `--shell`

**Files:** create `features/admin/{routes.tsx,RequireAdmin.tsx,AdminLayout.tsx,DesktopGate.tsx,
gate.ts,admin.test.tsx,testing.ts}`; modify `app/router.tsx` (`...adminRoutes`),
`features/identity/AccountMenu.tsx` (Admin link).

**Interfaces:** `adminRoutes: RouteObject[]`; `useScreenClass(): 'phone-or-tablet' |
'too-narrow' | 'desktop'` (matchMedia; `desktop` when matchMedia is missing);
`AdminLayout` renders `<Outlet />` with `crumbs` from each child route's `handle.crumb`.

- [ ] Tests: guest → `/login?next=/admin`; User and Moderator → `W-SYSTEM-01`, no `/api/admin`
      call; Admin → `W-ADMIN-01`; coarse pointer → `W-SYSTEM-04.admin-on-phone-or-tablet`; under
      1024 px → `W-SYSTEM-04.admin-window-too-narrow`; the account menu shows `W-SYSTEM-05.admin`
      for Admins only. Commit `test(web)`, run red.
- [ ] Implement, run green, run the five web checks, merge `--no-ff`, push.

### Task 2: `--users` (W-ADMIN-02, W-ADMIN-03)

**Files:** `features/admin/{UsersPage.tsx,UserPage.tsx,History.tsx,data.ts,parts.tsx}` + tests.

**Interfaces:** `data.ts`: `paths.users(query)`, `paths.user(id)`, `paths.history(id, page)`,
`readQuery(URLSearchParams): UserQuery` (drops invalid values), `formatDay`, `formatDateTime`,
`statusLabel(user)`, `ROLE_LABELS`, `actionError(error, username, kind)`.

- [ ] Tests: list with search (submit), filters, sort toggle (`aria-sort`), page size, next page,
      loading skeleton, search-no-results with Clear search, error with Reload; user page header,
      facts and badges for suspended / verified / own page; history texts (role change, suspension
      "from the moderation queue", lift with reason, deleted decider, operator, "Account created");
      Show older for a full page of 50.
- [ ] Implement, green, checks, merge, push.

### Task 3: `--actions` (W-ADMIN-04, 05, 06)

**Files:** `features/admin/{ChangeRoleDialog.tsx,SuspendDialog.tsx,LiftDialog.tsx}` + tests.

- [ ] Tests: role dialog confirm names the result and is disabled on the current role; `PUT
…/role` body; inline "@x is now a Moderator…" without Undo (decisions are final, `design/open-questions.md`);
      suspend: chips prefix the reason, missing reason → error + focus + no call, 7 days sends now +
      7 d, Until lifted sends `null`, custom date sends 23:59 local of that day and refuses the past;
      success toast and history reload; failure keeps the dialog filled with "Try again"; `409`,
      `429` (Retry-After) texts; lift: reason required, `DELETE` body `{reason}`, toast; own page
      sends nothing.
- [ ] Implement, green, checks, merge, push.

### Task 4: `--statistics` (W-ADMIN-01)

- [ ] Tests: seven counts with labels, `0` muted, Reload refetches and says "Updated just now",
      error block with Reload and no numbers, quick link to Users.
- [ ] Implement, green, checks, merge, push.

### Task 5: `--verification` (W-ADMIN-07, 08), only if #114 is on develop or merges cleanly with

its generated types; otherwise a leftover in the PR.

### Task 6: `--docs`: `apps/web/CLAUDE.md`, `features/README.md`, spec §27, `docs/security.md`

`SEC-WEB-` rows, `design/copy.md` new texts, dev log, acceptance scenarios if owners add theirs.

### Task 7: `--review-fixes` after a fresh whole-branch review.

## Leftovers after #150

- W-ADMIN-07 (Revoke blue tick), W-ADMIN-08 (Verification requests), the pending-requests link on
  Statistics and verification decisions in the history: @Ysk18 builds them on top of this branch
  (T-03, #114's routes).
- The staff nav links to `/moderation` (`AdminLayout.tsx`), which is not found until #141 lands.
  Check the link once both are on `develop`.
- Focus after a successful lift or suspension: the opener button is replaced, so the focus is not
  moved anywhere.
- A demoted Admin who gets a `403` sees "Page not found" inside the staff layout instead of the
  plain one. Cosmetic: they already knew the area exists.
- `features/admin/admin-panel.feature` has passed only the dry run; it still needs a live web run.
