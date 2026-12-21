# Frontend rebuild Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rewrite every web and mobile screen of Solaris from `design/` so each matches its frames,
on the local branch `feat/frontend-rebuild`.

**Architecture:** A foundation part per platform (tokens, fonts, icons, `C-…` components, shell,
links, full route table with placeholders, kept security logic) is built and checked first. Area
parts then replace their placeholders, one builder per area for both platforms, in waves of
three, each in its own worktree and part branch merged into the task branch with `--no-ff`.

**Tech Stack:** React 19, Vite, TypeScript, Tailwind v4, Motion, React Router (data mode), Vitest;
Flutter 3.47, go_router, dio + generated client, flutter_test.

**Spec:** `docs/superpowers/specs/2026-12-15-frontend-rebuild-design.md`

## Global Constraints

- Branch `feat/frontend-rebuild` from `main` 160fb382; part branches `feat/frontend-rebuild--<part>`;
  merge parts with `git merge --no-ff`; never push, never rebase.
- Conventional Commits with scope `web` or `mobile` (`feat(web): …`), commit trailers as the session
  gives them.
- No change outside `apps/web`, `apps/mobile`, `scripts/` (token generator only), `package.json`
  scripts, `design/tokens/solaris.tokens.json` (accent.fill only), `design/open-questions.md`,
  `tests/acceptance` page objects/steps (locators only), and the gaps file. No backend, contract,
  migration or seed change.
- Tokens only by semantic name (`color.dark.surface.0` → `--color-surface-0`, `bg-surface-0`;
  Flutter `SolarisColors.surface0`); no hex, px font size or spacing literal in a screen.
- Fonts: Big Shoulders Display (titles, uppercase), Instrument Sans (text), IBM Plex Mono (data),
  self-hosted. Icons: Material Symbols Rounded (web: self-hosted font; Flutter:
  `material_symbols_icons`).
- Texts from `design/copy.md`; screen and element ids follow the existing test id conventions
  (`apps/web/CLAUDE.md`, `apps/mobile/CLAUDE.md` "Test ids", `lib/core/test_id.dart`).
- Breakpoints 360, 768, 1024, 1280, 1600; web works from 360 px; WCAG AA contrast.
- `accent.fill` = #C0242F (open question 11, resolved).
- Kept code: web `src/api/*`, `features/identity/bearer.ts`, Google sign-in logic, `src/test/*`;
  mobile `lib/core/*`, `lib/api/generated/*`, `lib/theme/tokens.g.dart`, `tool/generate_tokens.dart`,
  `theme/font_licenses.dart`. Kept as logic (moved, visuals rebuilt): `RequireLogin`, `safeNext`,
  `RequireAdmin`, admin `failedLoad`, `redeemHandoffCode`, `useFragmentValue`, `leaveForHome`,
  and the behaviour of `BlockDialog`, `ReportDialog`, `SafetyMenu`, with their tests.
- Agents: Opus 5.5, high effort. At most three build-heavy agents at once.

## Review Focus

- A signed-out visitor opening any deep link (film, cinema, night, list) sees the page or the
  guest prompt of `W-SYSTEM-05.guest-*`, never a blank page or a loop: each area adds a
  signed-out route test.
- A user who is blocked, hidden by privacy or not found gets the `NotFound` screen (C-NOT-FOUND),
  never the other user's data: each area keeps or adds a test per hiding rule.
- A `429` with `Retry-After` shows the rate-limited button state ("Try again in 0:42") and never
  signs the user out (UI-159): foundation test on the session plus one per form area.
- A long name, title or e-mail (40+ characters, no spaces) does not overflow at 360 px: each area
  adds one long-text render test and checks it in the visual pass.
- Keyboard: every dialog traps focus and closes on Esc; every icon button has a label: foundation
  component tests.

---

### Task 0: Frame library (orchestrator)

**Files:**

- Create: `~/DuslerTiyatrosu-worktrees/.tools/uiwalk/frames.mjs` (outside the repo)
- Output: `~/DuslerTiyatrosu-worktrees/.rebuild/frames/<full-id>.png`, `index.json`

**Interfaces:**

- Produces: `frames/index.json` = `[{ id, full, platform, area, path, png, width, height }]` for
  every `design/id-map.json` entry with platform `web` or `mobile`.

- [ ] Render each `.dc.html` page once (anchors.js gives each frame `id=<full>`), screenshot
      `document.getElementById(full)` per entry.
- [ ] Verify: number of PNGs equals the web + mobile entries of `id-map.json`; open five at random.

### Task 1: Local stack for visual checks (orchestrator)

- [ ] `docker start uir-pg uir-mail`; start `~/DuslerTiyatrosu/target/debug/api` with the env in
      `~/DuslerTiyatrosu-worktrees/.tools/uiwalk/RERUN.md`; `curl localhost:3000/api/health` → `ok`.
- [ ] Each builder serves its own build: web `yarn build` then
      `node ~/DuslerTiyatrosu-worktrees/.tools/uiwalk/serve.mjs <port> <worktree>/apps/web/dist`
      (port 56590 + wave slot), signed in with the seed accounts (`solaris-demo-2026`).

### Task 2: Web foundation (part `web-foundation`)

**Files:**

- Create: `scripts/generate-web-tokens.mjs`, `apps/web/src/design/tokens.css` (generated),
  `apps/web/public/fonts/*`, `apps/web/src/design/*.tsx` (one file per component),
  `apps/web/src/design/links.tsx`, `apps/web/src/app/paths.ts`, `apps/web/src/app/Shell.tsx`,
  `apps/web/src/app/DesignPage.tsx` (`/__design`, dev only), `apps/web/src/features/<area>/routes.tsx`
  (placeholders), `apps/web/src/auth/*`, `apps/web/src/safety/*` (moved kept logic)
- Modify: `apps/web/src/index.css`, `apps/web/src/app/router.tsx`, `package.json` (`tokens:generate`)
- Delete: every other file under `apps/web/src/app` and `apps/web/src/features`

**Interfaces:**

- Produces:
  - Tailwind theme names `--color-*`, `--font-display|body|mono`, `--text-*`, `--spacing-*`,
    `--radius-*`, `--shadow-*`, `--ease-*`, `--duration-*`, breakpoints `phone|tablet|laptop-compact|laptop|wide`.
  - Components named after their IDs in PascalCase, exported from `src/design/index.ts`:
    `AppBar, Banner, Bell, BlueTick, BottomSheet, Button, ChatBubble, Chip, Composer, Confirmation,
Countdown, DataTable, Dialog, EmptyState, ErrorState, EventCard, MatchBadge, NightCard,
NotFound, NotifRow, PosterCard, RatingInput, RelationButton, ReportSheet, ReviewCard,
SafetyMenu, Segmented, SensitiveVeil, Shelf, Skeleton, SpoilerVeil, StatusBadge, TextField,
TicketCard, Toast, UserChip, WebShell, Icon` (mobile-only `BottomNav`, `SwipeCard` skipped).
  - `FilmLink({ id: number, children })`, `PersonLink({ id: number, children })`,
    `UserLink({ username: string, children })`; `PosterCard` always renders a `FilmLink`.
  - `paths`: `home(), film(id), person(id), cinema(username), list(id), diary(username),
night(id), event(id), room(id), chat(conversationId?), twins(), notifications(), search(q?),
soon(), settings(), admin(), moderation()` (exact path strings kept from the current router).
  - Each `features/<area>/routes.tsx` exports `routes: RouteObject[]` with one placeholder
    element per screen ID: `<Placeholder id="W-FILM-01" />`.

- [ ] Write failing tests: generator output contains `--color-surface-0` and `--color-accent-fill: #C0242F`;
      `PosterCard` renders an `<a href="/film/27205">`; `WebShell` at 360 px shows the menu button
      and no horizontal overflow (jsdom width check of the layout classes); `Dialog` closes on Esc and
      traps focus; `Button` rate-limited shows the countdown; every route in the old router still
      resolves (no 404 for an old path).
- [ ] Run `yarn workspace @solaris/web test` → the new tests fail.
- [ ] Implement; update `design/tokens/solaris.tokens.json` accent.fill (both themes per decision 11) and regenerate mobile `tokens.g.dart`.
- [ ] Visual check: `/__design` and the shell at 360/390/820/1024/1280/1440/1600 next to
      `W-SYSTEM-05.*` and `W-AUTH-01.*` frames; fix differences.
- [ ] `yarn lint && yarn typecheck && yarn workspace @solaris/web test`, all pass.
- [ ] Commit, merge the part into `feat/frontend-rebuild` with `--no-ff`.

### Task 3: Mobile foundation (part `mobile-foundation`, parallel to Task 2)

**Files:**

- Create: `apps/mobile/lib/design/*.dart`, `apps/mobile/lib/app/paths.dart`,
  `apps/mobile/lib/features/<area>/routes.dart` (placeholders), `apps/mobile/test/visual/visual_harness.dart`
- Modify: `apps/mobile/lib/theme/solaris_theme.dart` (rewritten), `apps/mobile/lib/app/*` (rewritten),
  `pubspec.yaml` (`material_symbols_icons`, `flutter_native_splash`/launcher icon assets),
  Android/iOS splash and icon resources
- Delete: everything else under `apps/mobile/lib/features`, old feature tests

**Interfaces:**

- Produces:
  - `SolarisTheme.dark()` / `.light()`; `context.colors` (ThemeExtension `SolarisColors`),
    `context.type` (text styles by token name).
  - Widgets with the same names as the web list plus `BottomNav`, `SwipeCard`, exported from
    `lib/design/design.dart`.
  - `FilmLink`, `PersonLink`, `UserLink` widgets that wrap a child and push the route.
  - `Paths` with the same names as web; each `features/<area>/routes.dart` exports
    `List<RouteBase> <area>Routes` with `PlaceholderScreen(id: 'M-FILM-01')`.
  - `Future<void> shoot(WidgetTester tester, Widget screen, String name, {Size size = const Size(390, 844)})`
    loads the real fonts and writes `$VISUAL_OUT/<name>.png`.
- [ ] Failing widget tests: Back on a tab root goes to Home first and only then leaves (UI-179);
      forms keep the submit button above the keyboard (UI-180, `viewInsets` 300); offline banner shows
      when `LiveConnection` reports offline (UI-178); `PosterCard` tap pushes the film route.
- [ ] Implement; splash and launcher icon from the design (UI-177).
- [ ] Visual check with `shoot` against `M-HOME-01` shell frames and `design-system.dc.html`.
- [ ] `flutter analyze` and `flutter test` (in `apps/mobile`), all pass; commit; merge `--no-ff`.

### Tasks 4–10: Areas (one task each, same procedure)

| Task | Part         | Wave | Screens (web / mobile)                                                                                                             |
| ---- | ------------ | ---- | ---------------------------------------------------------------------------------------------------------------------------------- |
| 4    | `identity`   | 1    | W-AUTH, W-ACCOUNT, W-SETTINGS, W-PRIVACY, W-SAFETY, W-SYSTEM-01..04 / M-AUTH, M-ACCOUNT, M-SETTINGS, M-PRIVACY, M-SAFETY, M-SYSTEM |
| 5    | `discovery`  | 1    | W/M-HOME, SEARCH, FILM, PERSON, SOON                                                                                               |
| 6    | `profile`    | 1    | W-PROFILE, W-LISTS, W-DIARY, W-STATS / M-PROFILE, M-LISTS, M-DIARY                                                                 |
| 7    | `social`     | 2    | W/M-TWINS, VERIFIED, NOTIF                                                                                                         |
| 8    | `chat`       | 2    | W-CHAT / M-CHAT                                                                                                                    |
| 9    | `screenings` | 2    | W/M-NIGHT, EVENT                                                                                                                   |
| 10   | `staff`      | 3    | W-ADMIN, W-MOD                                                                                                                     |

**Files:** only `apps/web/src/features/<area>/**`, `apps/mobile/lib/features/<area>/**`, their
tests, and the area's page objects in `tests/acceptance` (locators only).

**Interfaces:** Consumes Task 2 and Task 3 exports; produces nothing for other areas. A missing
component or link is reported, not built locally.

- [ ] Read the area's rows in `design/screen-map.md`, its frames in `frames/index.json`, its
      `copy.md` sections, its findings in `docs/ui-review-2026-12/findings-<area>.md` (branch
      `origin/docs/ui-review-2026-12`), the area's acceptance page objects, and the old screens on
      `main` for API calls and error codes only.
- [ ] Per screen: failing tests first (behaviour, each state of the screen map, each hiding rule,
      the signed-out route, one long-text render), then the screen, replacing its placeholder.
- [ ] Visual pass per screen: web at the frame's width and 360/390/820/1280/1440 with the uiwalk
      audit clean; mobile via `shoot`; each screenshot compared with its frame, differences fixed.
- [ ] Every locator in the area's page objects exists in the new code (grep), or the page object is
      updated without changing what the scenario checks; acceptance dry run passes.
- [ ] Gaps that need the backend go to `docs/superpowers/specs/2026-12-15-frontend-rebuild-backend-gaps.md`.
- [ ] `yarn lint && yarn typecheck && yarn workspace @solaris/web test`; `flutter analyze && flutter test`.
- [ ] Commit on the part branch; report screens done, screenshots folder, findings fixed/not
      applicable, gaps, missing foundation pieces.
- [ ] Orchestrator spot-checks screenshots, merges the part `--no-ff`, re-runs all checks on the
      task branch.

### Task 11: Integration and re-review (orchestrator)

- [ ] All checks on `feat/frontend-rebuild`; `keycheck.py`; acceptance dry run.
- [ ] Live Selenium run (web, headless Chrome, local stack) and Appium run (emulator) if it can run
      here; failures fixed or reported.
- [ ] Re-run the UI/UX review against the branch (scripts in `.ui-review-2026-12/workflows/`) with a
      verdict per old finding; fix critical/high; report to the coordinator.
