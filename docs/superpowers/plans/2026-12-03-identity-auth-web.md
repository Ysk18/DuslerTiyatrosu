# Identity on the web (auth-web) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this
> plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Log in, sign up, recovery and account settings in `apps/web`, so every web screen can
rely on a signed-in user (T-01, WBS-1.2).

**Architecture:** `src/api/session.ts` keeps the access token and `Me` in memory and tells tabs
about a logout (`BroadcastChannel`). The pages live in `src/features/identity/` with their own
`routes.tsx`; `RequireLogin` guards routes, `/` picks Landing or Home by session state, and a
gate around the layout replaces the app with the suspended screen.

**Tech Stack:** React 19, React Router 8 (data mode), Tailwind v4, Vitest + Testing Library;
Cucumber/Selenium acceptance scenarios (ADR 0024).

**Spec:** `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§6, §6.1, §7, §8.5, §8.6,
§9, §13, §20); design `design/web/auth-settings.dc.html`, `design/web/shell.dc.html` (C, D, E),
`design/copy.md` (AUTH, ACCOUNT / SETTINGS).

## Global Constraints

- Access token in memory only; never `localStorage`, `sessionStorage`, a URL or a log line.
- Every call through `api()` (`credentials: 'same-origin'`), types from `Schemas[...]` only.
- `next` accepts only same-site relative paths (`/x`, never `//x`, `/\x` or a scheme); else `/`.
- Link tokens and hand-off codes come from `location.hash`, are read once and removed from the
  address with a replace navigation right after reading (the request may start first; a
  fragment never reaches a server or a `Referer`).
- Paths the e-mails link to: `/login`, `/register`, `/verify-email`, `/forgot-password`,
  `/reset-password`; hand-off at `/stats#code=`; settings under `/settings/...`.
- Texts from `design/copy.md`; test ids `W-…` / `W-….<element>` (`apps/web/CLAUDE.md`).
- No Google button, no passkey entries (W-AUTH-06, W-ACCOUNT-03 are later).

## Review Focus

- A second tab after a logout: it must leave protected pages and show "You were logged out in
  another tab." (test in Task 1).
- A refresh that answers `401` while signed in: the user lands on Log in with "You've been
  logged out", not on a blank page (Task 1).
- `next=//evil.example` or `next=https://…`: always `/` (Task 1).
- A verify or reset link opened twice by React's StrictMode: one request only (Task 2).
- A Google-only account deleting itself: the username confirmation, never a password field
  (Task 3).

---

### Task 1: Session, sign-out and protected routes (`--session`)

**Files:** modify `src/api/session.ts`, `src/api/client.ts`, `src/api/client.test.ts`,
`src/app/router.tsx`, `src/app/Layout.tsx`; create `src/features/identity/{next.ts,
RequireLogin.tsx, HomeOrLanding.tsx, AccountMenu.tsx, SuspendedGate.tsx, routes.tsx}` and tests.

**Interfaces (produced):**

- `Session`: `unknown` | `anonymous { ended?: 'other-tab' | 'elsewhere' }` |
  `authenticated { user?: Me }` | `suspended`.
- `signIn(token: string, user?: Me)`, `startSessionWith(answer: TokenResponse)`,
  `setUser(user: Me)`, `logOut(): Promise<void>`, `endSession()` (local + other tabs),
  `markSuspended()`, `useSession()`, `useCurrentUser(): Me | null`.
- `safeNext(raw: string | null): string`, `loginPath(next: string): string`.
- `<RequireLogin />` (layout route: guests → `/login?next=…`), `<HomeOrLanding />`,
  `<AccountMenu />` (header), `<SuspendedGate>`.

- [ ] Failing tests (`test(web): …` commit alone): refresh/login keeps `user`; 401 refresh while
      signed in → `ended: 'elsewhere'`; logout posts `/api/auth/logout` and tells other tabs;
      any `403 account_suspended` → `suspended`; `safeNext` table; guest at a protected route →
      `/login?next=`; `/` shows W-AUTH-01 for guests and W-HOME-01 for users; header links.
- [ ] Implement; `feat(web): …`; checks; merge `--no-ff` with the red result in the body.

### Task 2: Entry pages (`--entry`)

W-AUTH-01 Landing, W-AUTH-02 Log in (wrong password, not verified + resend, too many attempts
with countdown, session ended, other tab), W-AUTH-03 Create account (client checks, `409`,
server `422` under its field), W-AUTH-04 Check your inbox (verify and reset, resend cooldown
60 s), W-AUTH-05 Forgot password, W-AUTH-07 `/verify-email`, W-AUTH-08 `/reset-password`,
W-AUTH-09 Suspended. Acceptance: `auth/log-in.feature`, `auth/create-account.feature`, web tag on
`welcome.feature`, `home/lobby.feature` logs in first.

### Task 3: Account settings (`--account`)

`/settings/account` W-ACCOUNT-01 (e-mail, username change, password change W-ACCOUNT-02 or
"Set a password" by mail, log out, log out everywhere, delete account with password or username,
disabled for Admins), `/settings/region` W-SETTINGS-01 (`PATCH /api/users/me/country`).

### Task 4: Hand-off (`--handoff`)

`redeemHandoffCode()` reads `#code=`, removes it, posts `/api/auth/web-handoff/redeem`, starts
the session; `/stats` uses it and goes to the user's own statistics (`/u/{username}?tab=stats`),
or to `/login?next=/stats` when the code is used or expired.

### Task 5: Docs (`--docs`) and Task 6: review fixes (`--review-fixes`)

`apps/web/CLAUDE.md` (session API, `RequireLogin`), `src/features/README.md`, dev-log entry,
spec §20 note; then a fresh whole-branch review and its fixes.
