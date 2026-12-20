# Frontend rebuild from the design (web and mobile)

Date: 2026-12-15 · Branch: `feat/frontend-rebuild` (local only, from `main` 160fb382) · Owner of the
decision: the coordinator

## Why

The web and mobile screens do not follow `design/`. The UI/UX review of 2026-12-15 (PR #324,
`docs/ui-review-2026-12/`) found 197 problems, and its root causes are structural:

- The web never got its design layer. ADR 0019 required a token generator "before themed
  screens"; it was left as an ownerless follow-up. `apps/web/src/index.css` is one line
  (`@import 'tailwindcss';`), the fonts and icons are not loaded, and screens use Tailwind's
  default greys (`text-neutral-400` 245 times).
- The web shell predates the design (2026-11-14 vs 2026-11-15) and stayed "interim".
- Screens were built from the text of `screen-map.md`, never compared with the drawn frames, and
  "done" meant tests and lint only. Each area invented its own buttons, cards and spacing.
- Film, person and user mentions are not links almost anywhere (Home, profile, nights, twins,
  chat).

Patching 197 findings on top of this code keeps the wrong base. The coordinator decided to rewrite every
screen of both clients from the design.

## Goal

Every web and mobile screen in `design/screen-map.md` (83 `W-` and 71 `M-` IDs) is rebuilt so
that it matches its frames in `design/web/*.dc.html` and `design/mobile/*.dc.html`: layout,
tokens, typography, components, texts (`copy.md`), states and flows (`screen-map.md` "from/to").
A user can move through the app the way the flows in `screen-map.md` describe, and every film,
person and user shown opens its page.

Success: a re-run of the UI/UX review (same walkers, same widths, native pass) finds no critical
or high problem, and each screen's screenshot next to its frame reads as the same screen.

## Non-goals

- No backend change: no crate, route, migration or contract change. Where a frame needs data the
  API does not give, the screen shows the frame's nearest honest state and the gap is listed in
  `docs/superpowers/specs/2026-12-15-frontend-rebuild-backend-gaps.md` for the coordinator to decide.
- No design change. Where a frame is wrong or missing, follow `screen-map.md`/`copy.md`, and list
  it under "Frame changes still to draw" in `design/open-questions.md`.
- No push, no PR, no change to anyone else's branch. Commits stay on the local branch until the coordinator
  says otherwise. Open PRs (#325, #326, #329, #331–#334) are ignored (the coordinator's decision): the
  rebuild targets the API and contract of `main` 160fb382. If they reach `main`/`develop` later,
  bringing their API additions into the rebuilt screens is a separate step for the coordinator to decide.

## Anti-goals (failure even if it "works")

- A screen that passes its tests but does not look like its frame.
- A hex value, font size or spacing in a screen instead of a token.
- A component re-invented inside a feature when a `C-…` component exists.
- A film, person or user shown as plain text where the frame or flow implies it opens something.
- Broken acceptance tests: a test id that the acceptance suite uses disappears or moves.
- Weakened security: the auth/session code, the access token kept in memory, the refresh cookie,
  role-gated screens and `NotFound` handling must behave exactly as today.

## Constraints

- Stack stays: web React 19 + Vite + TypeScript + Tailwind v4 + Motion + React Router (data
  mode); mobile Flutter 3.47 + go_router + dio + the generated client. No new UI library (no
  component kit); new small dependencies only with a reason in the commit (an icon set that the
  design names is fine).
- Repo rules hold (`CLAUDE.md`, `apps/web/CLAUDE.md`, `apps/mobile/CLAUDE.md`, `design/CLAUDE.md`):
  Conventional Commits, part branches merged into the task branch with `--no-ff`, never rebase.
  Prototype code in `*.dc.html` is a reference, never imported.
- Checks before a part is merged: `yarn lint`, `yarn typecheck`,
  `yarn workspace @solaris/web test`, `flutter analyze`, `flutter test` (in `apps/mobile`),
  the acceptance dry run, and `~/DuslerTiyatrosu-worktrees/.tools/keycheck.py` on the merged tree.
- Machine: 7.6 GB RAM, WSL. At most three build-heavy agents at once; one Chrome per agent; the
  Android emulator only when nothing else builds.
- Agents run on Opus 5.5 with high effort (the coordinator's choice).
- Time: code delivery is 2026-12-25; the rebuild should be integrated by 2026-12-21 to leave
  time for the re-review and the team's manual tests.

## What is kept (backend connections)

Kept as they are, fixed only where the review found a bug in them:

- Web: `src/api/` (`client.ts`, `errors.ts`, `live.ts`, `session.ts`), `features/identity/bearer.ts`,
  the Google sign-in hook logic, `@solaris/api-types`, `src/test/` helpers (fake API, fake socket).
  Known fix: UI-159 (a `429` or network error on the start-up refresh signs the user out,
  `session.ts`).
- Mobile: `lib/core/` (API client, interceptors, token refresher, token store, live connection,
  session controller, Google auth, `test_id.dart`), `lib/api/generated/`, `lib/theme/tokens.g.dart`
  and `tool/generate_tokens.dart`, `theme/font_licenses.dart`.
- The per-feature data helpers (web `features/*/data.ts`, mobile `*_data.dart`) may be reused or
  rewritten by the area builder; the old screens may be read for API edge cases (error codes,
  paging, rate-limit answers) but never as a UI reference.

Security logic in the web identity and admin folders is kept as logic and only its visuals are
rebuilt (orchestrator's call, to keep the anti-goal "behave exactly as today"): `RequireLogin` and
`safeNext()` (open-redirect guard), `RequireAdmin` and the admin `failedLoad()` (403 → NotFound),
`redeemHandoffCode` and `useFragmentValue` (the `#code=` hand-off), `leaveForHome`, and the
behaviour of `BlockDialog`, `ReportDialog` and `SafetyMenu`. They move into the foundation;
area builders use them and do not change them. Their existing tests are kept.

Everything else under `apps/web/src/app`, `apps/web/src/features` and `apps/mobile/lib/app`,
`apps/mobile/lib/features`, `apps/mobile/lib/theme/solaris_theme.dart` is deleted and rewritten,
with its tests.

## Approaches considered

1. **Foundation first, then one builder per area for both platforms, in waves (chosen).** The
   design system, both shells and the full route table are built once; area builders then only
   fill their own screens with shared components. Web and mobile of an area share the frames,
   flows and API, so one builder learns them once. Waves of three keep the machine alive.
2. **One builder per platform.** Consistent within a platform, but every area's API and flows
   are learned twice, and the two clients drift apart in behaviour.
3. **One builder, screen by screen.** The most consistent, far too slow for 154 screens in the
   time left.

## Design

### Phase 0: foundation (one part, built first, reviewed by eye before anything else starts)

The orchestrator approves the foundation by comparing its screenshots (component demo page,
both shells at every breakpoint) with the frames; wave 1 starts the same day. The coordinator is shown the
screenshots but is not a gate (orchestrator's call).

Accent colour: open question 11 is resolved by the team (#56): `accent.fill` is #C0242F
(3.3:1). The foundation applies that decision to `design/tokens/solaris.tokens.json` and
regenerates `tokens.g.dart`; this applies an agreed decision and is not a new design change
(orchestrator's call). The frames keep the old red until someone redraws them.

Web:

- A token generator (`scripts/generate-web-tokens.mjs`, run by `yarn tokens:generate`, checked
  in CI style like the API generator) that writes `apps/web/src/design/tokens.css` as a Tailwind
  v4 `@theme` from `design/tokens/solaris.tokens.json`: colours (dark first, light as in the
  file), typography scale, spacing, radius, elevation, motion, breakpoints. Semantic names only.
- Fonts from the token file (Google Fonts families named there, self-hosted under
  `apps/web/public/fonts` so the production CSP needs no new host; check with
  `scripts/check-caddy-headers.sh`), and the icon set the design uses.
- `src/design/`: every `C-…` component from `components.md` that the web uses, with its
  variants, states, props and accessibility notes, each with a unit test and a demo route
  (`/__design`, dev builds only) showing all variants.
- `C-WEB-SHELL`: the top bar / sidebar layout as drawn in `design/web/shell.dc.html` at every
  breakpoint (360, 768, 1024, 1280, 1600), including the phone menu, search, bell, account menu,
  and the staff entries (Moderation for moderators, Admin for admins).
- `FilmLink`, `PersonLink`, `UserLink` and a poster tile that is always a link; nothing in the
  app shows a film, person or user without one of them (except where the frame says otherwise).
- The full route table: every `W-` screen gets its route now, pointing at a placeholder that
  names the screen ID, so area builders never touch the router.

Mobile:

- `solaris_theme.dart` rebuilt from `tokens.g.dart` (ThemeData + a ThemeExtension), fonts
  bundled as assets, the icon set.
- `lib/design/`: the `C-…` components the app uses, with widget tests.
- App shell: splash and launcher icon from the design (UI-177), `C-BOTTOM-NAV`, `C-APP-BAR`,
  Back handling on tab roots (UI-179), keyboard-safe forms (UI-180), offline banner hook (UI-178).
- `FilmLink`/`UserLink` equivalents and the full go_router table with placeholders for every
  `M-` screen.

Visual check tool (used by every builder):

- Web: `~/DuslerTiyatrosu-worktrees/.tools/uiwalk/` already screenshots any frame of a
  `.dc.html` page (`designShots`) and any app route at a given width, and audits overflow,
  overlap, clipped text, small tap targets and links without `href`.
- Mobile: a `flutter test` harness (`test/visual/`) that pumps a screen with fake data at the
  frame's size with the real fonts loaded and writes a PNG outside the repo, so a builder can
  put it next to the frame without starting an emulator.

### Phases 1–3: areas (waves of three builders)

Each builder owns one area on both platforms, works in its own worktree on a part branch
`feat/frontend-rebuild--<area>` from the task branch, and never edits the foundation (it asks
for a missing component in its report instead; the orchestrator adds it to the foundation).

| Wave | Area                                                             | Screens                                                                                                                           |
| ---- | ---------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| 1    | identity: auth, account, settings, privacy, safety, system pages | W: AUTH 9, ACCOUNT 3, SETTINGS 1, PRIVACY 1, SAFETY 3, SYSTEM 5 · M: AUTH 8, ACCOUNT 4, SETTINGS 2, PRIVACY 2, SAFETY 3, SYSTEM 2 |
| 1    | discovery: home, search, film, person, coming soon               | W/M: HOME, SEARCH, FILM, PERSON, SOON                                                                                             |
| 1    | profile: cinema, lists, diary, stats                             | W: PROFILE 6, LISTS 4, DIARY 4, STATS 1 · M: PROFILE 5, LISTS 4, DIARY 5                                                          |
| 2    | social: twins, verified, notifications                           | W/M: TWINS, VERIFIED, NOTIF                                                                                                       |
| 2    | chat                                                             | W: CHAT 8 · M: CHAT 10                                                                                                            |
| 2    | screenings: Movie Night, Film Event                              | W: NIGHT 5, EVENT 3 · M: NIGHT 8, EVENT 3                                                                                         |
| 3    | staff: admin, moderation (web only)                              | W: ADMIN 8, MOD 8                                                                                                                 |

A screen is done when:

1. every state listed in `screen-map.md` for it exists (loading, empty, error, not found,
   rate-limited, the role and relation variants);
2. its texts come from `copy.md`;
3. its test ids follow the existing conventions and keep every id the acceptance suite uses;
4. every film, person and user on it is a link to the right screen, and its "to" flows work;
5. its screenshot at the frame's width (web: also 360, 390, 820, 1280, 1440) sits next to the
   frame's screenshot in the builder's report with the differences listed and fixed, and the
   uiwalk audit is clean;
6. the review findings of `docs/ui-review-2026-12/` for that screen are fixed or marked not
   applicable with a reason;
7. unit/widget tests cover its behaviour (fake API answers, ADR 0018), including every rule that
   hides data or depends on a role.

Acceptance tests (orchestrator's calls): the page objects use about 840 test ids plus some CSS,
`aria-label` and `href` locators. Builders keep every id and locator the suite uses where the
frame allows it. Where the frame changes the structure (for example a nav entry moving into the
phone menu), the builder updates the page object or step in `tests/acceptance` in the same part,
without changing what a scenario checks. Each part runs the dry run plus a grep check that every
locator in the page objects of its area still exists in the new code. A live Selenium run (web,
headless Chrome in WSL against the local stack) and a live Appium run (emulator) happen once in
Phase 4; if Appium cannot run here, that is reported, not hidden.

### Phase 4: integration and re-review

All part branches merged into `feat/frontend-rebuild`; full checks; then the local review stack
(API + seed, web production build, Flutter web build, debug APK on the emulator) and a re-run of
the review: each of the 197 findings gets fixed / still there / partly, plus new findings. Fixes
go in before the coordinator is told it is done.

## Left to the builders

Component internals, file layout inside an area folder, state management inside a screen,
animation details within the motion tokens, test structure, commit granularity on part branches.

## Open (for the coordinator, not blocking the start)

- Backend gaps found during the rebuild (listed in the gaps file as they appear).
- When the branch is pushed and how it reaches the team (the decision is the coordinator's; nothing is
  pushed until then).
