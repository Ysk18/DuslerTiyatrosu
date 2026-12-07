# Identity authz-mobile Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** The Flutter app gets the privacy settings with their preview, the blocked users list,
and a reusable block sheet, report sheet and ⋯ safety menu for the teammates' screens (T-02,
WBS-2.3; FR-02.3–02.8, FR-02.11, FR-02.12).

**Architecture:** Two feature folders. `features/privacy/` holds the pure rules (effective level,
what a viewer sees, the preview sentence) and the two screens. `features/safety/` holds the block
and report sheets as functions any screen can call, the blocked users screen and the ⋯ menu. All
calls go through the generated client (`api.users.*`, `api.moderation.report`); stacked on #144
(session, settings hub) and #145 (routes and generated Dart client).

**Tech Stack:** Flutter, go_router, dio, the generated `SolarisApi`; widget tests with the
`TestApp` fake network from #144.

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` §11.2 and §25; design
`design/mobile/privacy-safety.dc.html` (M-PRIVACY-01/02, M-SAFETY-01/02/03), `design/copy.md`
(PRIVACY / SAFETY), `design/screen-map.md` (flows "Block from a cinema", "Unblock", "Report a
review").

## Global Constraints

- Every text from `design/copy.md`; labels, titles and empty states from the design frames.
- Every screen root and touched control has a `TestId`: `<design ID>` or `<ID>.<element>`; new
  screens go into `lib/app/screen_ids.dart`.
- Theme only from tokens (`Theme.of`, `context.palette`, `Solaris*` constants).
- API only through `AppScope.of(context).api`; failures through `ApiError.from`.
- A hidden target is `404`: report → `M-SAFETY-02.report-content-no-longer-available`; block →
  M-SYSTEM-01. Blocking shows the same result for every existing account (the API answers `204`).
- `429` → the action's button counts down "Try again in {m:ss}" from `Retry-After`.
- No Rust build, no `yarn api:generate`; checks: `dart format --set-exit-if-changed`,
  `flutter analyze`, `flutter test --concurrency=2`, `yarn format:check`.

## Review Focus

1. Two privacy changes in quick succession: the second must not be undone by the first answer
   (changes are sent one after another; the screen shows saved + pending).
2. A failed change returns only that control to its previous value; "Try again" resends it.
3. A section stricter than the profile stays selectable when the profile limits the others
   (only options more open than the profile are greyed; changed in `--review-fixes`).
4. Report with only spaces as a comment sends no comment; 500 characters is the limit.
5. A report or block on a target that vanished (`404`) never says "blocked".

---

### Task 1: `--privacy` (M-PRIVACY-01, M-PRIVACY-02)

**Files:**

- Create: `lib/features/privacy/privacy_rules.dart`, `privacy_screen.dart`,
  `privacy_preview_screen.dart`
- Modify: `lib/app/routes.dart` (`privacy = '/settings/privacy'`,
  `privacyPreview = '/settings/privacy/preview'`), `lib/app/router.dart`,
  `lib/app/screen_ids.dart` (`privacy = 'M-PRIVACY-01'`, `privacyPreview = 'M-PRIVACY-02'`),
  `lib/features/account/settings_screen.dart` (PRIVACY section, row `M-SETTINGS-01.privacy`)
- Test: `test/features/privacy/privacy_rules_test.dart`, `privacy_screen_test.dart`

**Interfaces (produces):**

- `enum Section { diary, reviews, lists, watchlist, stats }` with `label`
  (Diary, Reviews, Lists, Watchlist, Statistics) and `levelOf(PrivacySettings)`,
  `change(PrivacyLevel) -> PrivacyChange`.
- `PrivacyLevel effectiveLevel(PrivacyLevel profile, PrivacyLevel section)` (the stricter).
- `enum Viewer { visitor, loggedIn, match }`; `bool canSee(Viewer, PrivacyLevel effective)`;
  `List<Section> visibleSections(PrivacySettings, Viewer)` (empty when the profile is hidden).
- `String previewSentence(PrivacySettings, Viewer)`; `String levelLabel(PrivacyLevel)`;
  `String sectionExplain(PrivacyLevel profile, PrivacyLevel section)`.
- `PrivacyPreview(settings, viewer)` as the preview route's `extra`.

- [x] **Step 1: failing tests** — rules: stricter wins (all 9 pairs); visitor and logged-in see
      only public; match sees public + matches_only; private profile → no sections; sentences:
      `"Diary and Statistics are for matches and Watchlist is private, so visitors don't see them."`,
      `"Film twins see everything except your private Watchlist."`,
      `"Your profile is Private, so visitors get this screen."`. Screen: loads `GET`, shows the
      levels; a tap sends one `PATCH` with only that field; "Saving" while it is in flight; toast
      "Privacy settings saved"; failure → control back + banner "Couldn't save. Your previous
      levels are kept." + "Try again" resends; `429` → "Try again in 0:30"; limited sections show
      "Limited by profile: Private." and grey only the options as open as the profile; switch
      sends `use_ratings_for_twins`; preview rows open M-PRIVACY-02 with the viewer; the banner
      switches viewer; settings hub row opens Privacy.
- [x] **Step 2:** run, record red; commit `test(mobile): …`.
- [x] **Step 3:** implement; changes go through a queue sent one at a time; display = last
      answer + queued changes.
- [x] **Step 4:** checks green; commit `feat(mobile): …`; merge `--no-ff` into the task branch.

### Task 2: `--blocks` (M-SAFETY-03, M-SAFETY-01)

**Files:** create `lib/features/safety/block_sheet.dart`, `blocked_users_screen.dart`,
`safety_parts.dart` (sheet frame, initials avatar, `formatDay`); modify routes
(`blockedUsers = '/settings/blocked'`), router, screen ids (`blockedUsers = 'M-SAFETY-03'`,
`blockSheet = 'M-SAFETY-01'`), settings hub row `M-SETTINGS-01.blocked-users`. Tests:
`test/features/safety/block_sheet_test.dart`, `blocked_users_screen_test.dart`.

**Interfaces (produces):** `enum BlockResult { blocked, cancelled, notFound }`;
`Future<BlockResult> showBlockSheet(BuildContext context, {required String userId, required String username})`
— shows "Block @x?", on `204` pops and shows the toast "@x is blocked"; on `404` opens
M-SYSTEM-01; `429` counts down on the Block button.

- [x] Failing tests: list (handle, "Blocked 3 Nov 2026", newest first, next page when
      `has_more`), empty state, unblock asks, `DELETE`, toast, row leaves; block sheet copy,
      `PUT`, toast, cancel sends nothing, `404` → M-SYSTEM-01, `429` countdown.
- [x] Red, commit test; implement; green; commit feat; merge.

### Task 3: `--report` (M-SAFETY-02)

**Files:** create `lib/features/safety/report_sheet.dart`; screen id
`reportSheet = 'M-SAFETY-02'`; test `test/features/safety/report_sheet_test.dart`.

**Interfaces (produces):** `class ReportTarget { ContentKind kind; String id; String? subtitle; ({String id, String username})? author; }`
with `ReportTarget.user(...)`, `.review(...)`, `.list(...)`, `.message(...)`, `.room(...)`,
`.movieNight(...)`, `.filmEvent(...)`; `enum ReportResult { sent, sentAndBlocked, notFound, cancelled }`;
`Future<ReportResult> showReportSheet(BuildContext context, ReportTarget target)`.

- [x] Failing tests: titles per kind; Send disabled + "Choose a reason to send." until a reason;
      body `{target:{kind,id}, reason, comment?}` (blank comment left out); counter "n / 500",
      limit 500; sending locks; thanks frame; "Also block @x" only for user, review, list,
      message and opens the block sheet; `404` → "This content is no longer available"; `429`
      countdown; other failure "Couldn't send. Try again."
- [x] Red, commit test; implement; green; commit feat; merge.

### Task 4: `--entry-points` (FR-02.11)

No teammate screen with a cinema, review, message, room, night or event is on `develop` or in
#144, so the entry point ships as a widget for the owners.

**Files:** create `lib/features/safety/safety_menu.dart`; test `safety_menu_test.dart`.

**Interfaces (produces):** `SafetyMenuButton({required String id, required ReportTarget target, List<SafetyMenuItem> extra = const []})`
— ⋯ with "Report …" (the report sheet's title) and, when `target.author` is set and the kind is
user-written (user, review, list, message), "Block @x" in the danger color; ids `<id>`,
`<id>.report`, `<id>.block`. `Future<void> showMessageActions(...)` is not built (chat owns its
long-press sheet; it calls the two functions).

- [x] Failing tests: items per kind, report opens M-SAFETY-02, block opens M-SAFETY-01, no
      Block for rooms/nights/events. Red, commit; implement; green; commit; merge.

### Task 5: `--docs`

`apps/mobile/CLAUDE.md` (Privacy and safety section, the functions owners call),
`docs/security.md` (mobile entries), dev log entry + index, this plan's checkboxes, acceptance
scenarios (`tests/acceptance/…/features/privacy/*.feature`, page classes) tagged `@android @ios`.

### Task 6: `--review-fixes`

A fresh whole-branch review (`requesting-code-review`); fix what it finds, test-first where it
is behaviour.
