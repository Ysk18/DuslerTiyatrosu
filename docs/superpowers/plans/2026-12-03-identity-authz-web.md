# Identity authz-web Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The web privacy and safety screens of T-02 (WBS-2.2): Privacy (W-PRIVACY-01), Blocked
users (W-SAFETY-01), the Block dialog (W-SAFETY-02) and the Report dialog (W-SAFETY-03), plus
their entry points on the pages that exist (FR-02.3, FR-02.4, FR-02.6–02.8, FR-02.11, FR-02.12).

**Architecture:** Everything lives in `apps/web/src/features/identity/`. The two settings pages
are children of the `settings` route (behind `RequireLogin`, from #143). The dialogs are
standalone components that other areas import; they call the API through `api()` and tell the
caller what happened through callbacks, so each page keeps its own toast and navigation.

**Tech Stack:** React 19, React Router 8 (data mode), Tailwind v4, Vitest + Testing Library,
`@solaris/api-types` (generated, from #145's branch).

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` §11.2 and §25 (blocks,
privacy; §24 is the web client notes of #143); `crates/moderation` contract
(`docs/superpowers/specs/2026-11-13-moderation-contract-design.md`) for `POST /api/reports`.
Design: `design/web/auth-settings.dc.html` frames D10–D14 and E1–E6; texts `design/copy.md`
(PRIVACY / SAFETY).

## Global Constraints

- Texts from `design/copy.md`; test ids `<design ID>.<element>` in kebab case (`apps/web/CLAUDE.md`).
- API types only from `@solaris/api-types` (`Schemas['PrivacySettings']`, `PrivacyChange`,
  `PrivacyLevel`, `BlockedPage`, `BlockedUser`, `NewReport`, `ReportReason`, `ContentKind`).
- Routes: `GET`/`PATCH /api/users/me/privacy`; `GET /api/users/me/blocks?page=` (50 a page,
  newest first); `PUT`/`DELETE /api/users/me/blocks/{user_id}` → `204`; `POST /api/reports` →
  `204`, `404` hidden or gone, `422` own content or bad comment, `429` with `Retry-After`.
- A hidden target is `404`: show "This content is no longer available." Never show anything
  that would tell the user someone blocked them (blocking answers `204` for every existing account).
- `429`: the action button reads "Try again in {m:ss}" (`formatWait`, `useCountdown`) and is
  disabled until then.
- No Rust build, no `yarn api:generate` tonight. Web tests with `--maxWorkers=2 --minWorkers=1`.
- Decision 6 (spec §25): a block hides matches and requests; unblocking brings them back. Copy
  that says otherwise is not used.

## Review Focus

1. Two privacy changes in a row while the first is still saving: a change made during a save is
   not sent, so answers cannot arrive out of order (test in Task 1). (Review fix: the controls
   stay enabled; disabling the focused radio threw keyboard users out of the group.)
2. A failed privacy save must show the previous level again, not the one the user clicked
   ("Your previous levels are kept.") (Task 1).
3. Unblocking the last user on the page, and "Load more" after an unblock: the server pages by
   offset, so an unblock moves later users _up_. Load more reads the page that holds the first
   user not shown yet (from the number of rows shown) and keeps each user once (Task 2). (Review
   fix: the first version read the next page number and skipped the users who moved up.)
4. Reporting with no reason chosen must not send (Task 3).
5. Report buttons must not appear for guests or on one's own review or list (Task 4).

---

### Task 1: `--privacy` (W-PRIVACY-01)

**Files:**

- Create: `apps/web/src/features/identity/PrivacyPage.tsx`, `PrivacyPage.test.tsx`,
  `safety.ts` (copy and small helpers shared by the safety screens)
- Modify: `routes.tsx` (child `privacy`), `SettingsLayout.tsx` (sections Account, Privacy,
  Blocked users, Region)

**Interfaces:**

- Produces: `safety.ts` exports `safetyCopy` (texts), `actionFailure(error: unknown): string`.

- [ ] Tests (`PrivacyPage.test.tsx`), each against `fakeApi`:
  - loads `GET /api/users/me/privacy`; heading "Privacy"; `W-PRIVACY-01.profile` radio group
    "My cinema" with Public / Matches only / Private checked per answer; five section groups
    (Diary, Reviews, Lists, Watchlist, Statistics) map to `diary`, `reviews`, `lists`,
    `watchlist`, `stats`; the switch `W-PRIVACY-01.use-ratings-for-twins` (`role="switch"`).
  - choosing a level sends only that field (`PATCH` body `{ reviews: 'private' }`), applies the
    answer, toast "Privacy settings saved"; a change made while saving is not sent.
  - a failed save shows "Couldn't save. Your previous levels are kept." with Try again, shows
    the previous level, and Try again sends the same change.
  - `429` with `Retry-After: 42` shows "Try again in 0:42" on the disabled retry button.
  - `.limited-by-profile`: profile `private`, diary `public` → the Diary group says "Limited by
    profile: Private" and keeps its own choice checked.
  - help under My cinema for matches only / private (copy rows "Help").
  - the switch off sends `{ use_ratings_for_twins: false }` and shows the "Off" text.
  - a failed load shows "Couldn't load this. Check your connection and try again." and Try again.
- [ ] Run: red (`Failed to resolve import "./PrivacyPage.tsx"`). Commit `test(web): …`.
- [ ] Implement; run green; checks; commit `feat(web): …`; merge the part.

### Task 2: `--blocks` (W-SAFETY-01, W-SAFETY-02)

**Files:** Create `BlockedUsersPage.tsx`, `BlockDialog.tsx`, tests for both; modify `routes.tsx`
(child `blocked`).

**Interfaces:**

- Produces: `BlockDialog({ user: { id: string; username: string }, onClose(): void,
onBlocked(username: string): void })`, test id `W-SAFETY-02`; `blockedToast(username)` and
  `unblockedToast(username)` in `safety.ts`.

- [ ] Tests:
  - list: rows `W-SAFETY-01.blocked-user` with "@name" and "Blocked 3 Nov 2026"; intro text;
    empty state; Load more asks `?page=2` and drops duplicates.
  - unblock: `W-SAFETY-01.unblock` opens "Unblock @name?" with the decision-6 text; Unblock sends
    `DELETE /api/users/me/blocks/{id}`, removes the row, toast "@name is unblocked."; Cancel sends
    nothing; failure keeps the row with "Couldn't send. Try again."
  - BlockDialog: title "Block @name?", the copy text, Cancel / Block; Block sends `PUT` and calls
    `onBlocked('name')`; `404` → "This content is no longer available."; `429` → "Try again in
    m:ss".
- [ ] Red, commit tests; implement; green; checks; merge.

### Task 3: `--report` (W-SAFETY-03)

**Files:** Create `ReportDialog.tsx`, `ReportDialog.test.tsx`.

**Interfaces:**

- Produces: `ReportDialog({ target: { kind: ContentKind; id: string }, username?: string,
context?: string, quote?: { text: string; author: string }, blockable?: { id: string;
username: string }, onClose(): void, onBlocked?(username: string): void })`, test id
  `W-SAFETY-03`. Title per kind ("Report @{username}", "Report review", "Report list", "Report
  message", "Report room", "Report Movie Night", "Report Film Event").

- [ ] Tests: titles per kind; six reasons as radios; Send without a reason says "Choose a reason
      to send." and sends nothing; comment optional, counter "n / 500", trimmed, `null` when empty;
      body `{ target, reason, comment }`; success → "Thanks for reporting" + "Moderators will review
      it. They won't know it was you." + Done; with `blockable`, "Also block @name" opens the Block
      dialog; `404` → "This content is no longer available." + "It may have been removed already, so
      there's nothing left to report."; `429` → "Try again in m:ss"; other → "Couldn't send. Try
      again."; `422` → the server's message as a sentence.
- [ ] Red, commit tests; implement; green; checks; merge.

### Task 4: `--entry-points` (FR-02.11)

**Files:** Modify `apps/web/src/features/profile/FilmReviews.tsx` (Report on others' reviews,
logged in only) and `ListPage.tsx` (Report on others' lists), with tests next to them.

- [ ] Tests first (report button present for a logged-in other user, absent for guests and own
      content, opens `W-SAFETY-03` with the review/list id). Red, commit, implement, green, merge.
- Not wired (no page or no user id on develop): profile ⋯ menu (`LobbyDto` has no user id),
  chat messages and rooms, Movie Nights, Film Events. Listed in the PR for their owners.

### Task 5: `--docs`

`apps/web/CLAUDE.md` (safety components), `src/features/README.md`, spec §26 web notes,
`docs/security.md` (web rows), `design/copy.md` (unblock text per decision 6), dev log, acceptance
scenarios (`features/privacy/privacy-settings.feature`, `blocked-users.feature`, page classes; the
same files as authz-mobile #147).

### Task 6: `--review-fixes`

A fresh whole-branch review (`requesting-code-review`), fixes test-first.
