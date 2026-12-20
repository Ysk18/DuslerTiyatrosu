# `apps/web` (`@solaris/web`)

React 19 + Vite + TypeScript + Tailwind CSS v4 + Motion. Every user-facing feature plus the
admin and moderation screens (web only).

- **Shell (routing, API client, layout):** WBS-16.3, @cigdemahmet27
- **Design system (cinema theme, shared with Flutter):** WBS-16.5, whole team. The design is in
  `/design` (rules in `design/CLAUDE.md`): web, admin and moderation screens in `design/web/`
  (`W-…` IDs), tokens in `design/tokens/solaris.tokens.json`, texts in `design/copy.md`.
- **Feature screens:** each feature's owner (see `/CLAUDE.md`)

## Commands

`yarn dev` (from the repo root, API + web on http://localhost:8080), `yarn lint`,
`yarn typecheck`, `yarn workspace @solaris/web test` (unit tests; `test:watch` while coding),
`yarn workspace @solaris/web build`.

## Rules

- API types come from `@solaris/api-types` (`Schemas['HealthResponse']`), generated from
  `contracts/openapi.json`. Never write request/response types by hand; if one is missing, add
  it to the Rust DTO and run `yarn api:generate`.
- Call the API with relative paths (`/api/...`, `/ws`): Caddy serves web and API on the same
  origin, so no CORS and no hard-coded hosts.
- Organise code by area: `src/features/<area>/` with `identity` (AUTH, ACCOUNT, SETTINGS,
  PRIVACY, SAFETY), `discovery` (HOME, SEARCH, FILM, PERSON, SOON), `profile` (PROFILE, LISTS,
  DIARY, STATS), `social` (TWINS, VERIFIED, NOTIF), `chat`, `screenings` (NIGHT, EVENT) and
  `staff` (ADMIN, MOD). An area builder edits only their own folder. Shared code: `src/design/`
  (every `C-…` component, one file each, exported from `src/design/index.ts`), `src/auth/`
  (guards and session helpers), `src/safety/` (block and report), `src/notifications/` (the
  bell's data), `src/app/` (shell, router, `paths.ts`, the `W-SYSTEM` pages).
- Pages (React Router 8, data mode): each area exports `routes: RouteObject[]` from
  `src/features/<area>/routes.tsx` (identity also `fullScreenRoutes`, drawn without the shell,
  and with social `settingsRoutes`); `src/app/router.tsx` composes them inside the shell
  (`src/app/Shell.tsx`, C-WEB-SHELL). Build addresses with `paths` (`src/app/paths.ts`), never by
  hand. A screen not rebuilt yet is `<Placeholder id="W-…" />`. A page changes the shell with
  `useShellOptions(…)` (`src/app/shellOptions.ts`: collapsed sidebar, no top bar on every width
  (from 1024 px the bell and account menu then sit at the sidebar's foot), bleed (`'full'` also
  lifts the 1440 px cap), staff sub-navigation (drawn under its area's link), bare, a pushed
  page's phone `appBar` with Back, a desktop `topBarAction`). `RouterProvider` comes from
  `react-router/dom`, everything else from `react-router`.
- Dates and times typed by a user go through `DateTimeField` (C-DATE-FIELD: a typed date, a
  24-hour time, a Monday-first calendar, `min`/`max`), never a native `datetime-local`.
  Destructive confirmations use `Button variant="destructive-confirm"` (token `danger.fill`).
- Link every film, person and user with `FilmLink`, `PersonLink` and `UserLink`
  (`src/design/links.tsx`); `PosterCard` and `UserChip` already do. `/__design` (development
  builds only) shows every component in every state and the tokens.
- Call the API only through `api()` from `src/api/client.ts` (never `fetch` directly; the only
  exceptions are refresh and logout inside `src/api/session.ts`, which `api()` itself uses): it adds the
  token, refreshes once on `401`, and turns the error shape `{"error": {"code", "message"}}`
  into one `ApiError` (`status`, `code`, `retryAfterSeconds`). React to sign-in state with
  `useSession()` from `src/api/session.ts`.
- Auth (ADR 0013): keep the access token **in memory only** (never `localStorage`) and send it as
  `Authorization: Bearer`. The refresh token is an `HttpOnly` cookie: call
  `POST /api/auth/refresh` on startup and on `401`, single-flight across tabs with
  `navigator.locks.request('solaris-refresh', …)` (rotation is strict). `403 account_suspended`
  → suspended screen; `403 email_not_verified` → offer resend; `429` → honour `Retry-After`.
  `/verify-email` and `/reset-password` read the token from `location.hash`.
- Session (`src/api/session.ts`): `useSession()` gives `unknown` (startup refresh running),
  `anonymous`, `authenticated` (with `user: Me`) or `suspended`; `useCurrentUser()` gives the
  `Me` (username, role, country) or `null`. After a change to the user, pass the new `Me` to
  `setUser`. `logOut()` ends this browser's session, `endSession()` only clears it locally; both
  tell the other tabs (`BroadcastChannel('solaris-session')`). Before ending a session from a
  protected page, go to `/` with `leaveForHome(navigate)` (`src/auth/leave.ts`), or the
  page's guard sends the user to Log in.
- Protected pages: wrap the route element in `<RequireLogin>` (`src/auth/RequireLogin.tsx`):
  guests go to `/login?next=<path>`, and Log in sends them back. Never redirect to a `next` that
  did not pass `safeNext()` (`src/auth/next.ts`, same-site paths only).
- `api()` does not refresh on `401` for `/api/auth/*` (a wrong password is a `401` there). For an
  auth route that needs the Bearer token (password change, logout-all, account deletion), use
  `callWithFreshToken()` (`src/auth/bearer.ts`): it refreshes a token about to expire
  first, and on `401` refreshes once and sends again. Pass `{ retry: false }` when a `401` answers
  what the user typed and attempts are limited (password change).
- Block and report (FR-02.6, FR-02.8, FR-02.11): never build your own. Open `BlockDialog`
  (W-SAFETY-02) or `ReportDialog` (W-SAFETY-03) from `src/safety/`, or put both in a ⋯
  menu with `SafetyMenu` (C-SAFETY-MENU, as on a visited cinema), only for a signed-in
  user and never on their own content; show `blockedToast(username)` (`src/safety/safety.ts`)
  after `onBlocked`, and leave content that is now hidden. A hidden target answers `404`, shown
  as "no longer available" (`NotFound`, C-NOT-FOUND): never show anything that tells a user they
  were blocked.
- Pages the app opens in the browser get a one-time code in `#code=`: redeem it with
  `redeemHandoffCode()` (`src/auth/handoff.ts`) after reading it with
  `useFragmentValue('code')`, which removes it from the address. `/stats` does this for the
  statistics.
- Live updates (WBS-16.6): the app has **one** WebSocket, in `src/api/live.ts`; a screen never
  opens its own. Listen with `useLive({ frame, resync })` (or `listen()` outside React): it is
  open while the user is signed in and a screen listens, gets its ticket from
  `POST /api/auth/ws-ticket` and follows the close codes and reconnect waits of
  `crates/realtime/CLAUDE.md`. Frames are best effort: in `resync`, reload over REST what the
  screen shows. Frame `data` types come from the contract (chat's: `features/chat/data.ts`,
  `chatFrame`). Tests replace `WebSocket` with `fakeSockets()` from `src/test/fakeSocket.ts`.
- Works from 360 px wide screens up to desktop; WCAG AA contrast (usability NFR). The admin
  area is the exception: desktop only (below).
- **Staff areas** (`src/features/staff/`, ADMIN T-04, MOD T-15): admin pages are children of
  the `admin` route, wrapped in `RequireAdmin` (`src/auth/`: `RequireLogin` + `me.role ===
'admin'`, anyone else gets the ordinary `NotFound`, so the area does not reveal itself);
  moderation pages are under `RequireStaff` (Moderators and Admins). Phones, tablets (touch
  without hover) and windows under 1024 px get the W-SYSTEM-04 gate (`DesktopGate`) instead and
  request nothing. The client check only hides screens: the server checks the role on every call,
  and a page shows `NotFound` on `403` (`failedLoad()` in `src/auth/load.ts`).
- Everything in the bundle is public: `VITE_*` variables are not secrets. Public build values are
  committed in `apps/web/env.public.json` (`.env*` files are git-ignored and closed to AI tools);
  `vite.config.ts` copies them into the environment unless the variable is already set. Unit
  tests start with them empty (`test.env`), and turn one on with `vi.stubEnv`.
- Google sign-in (auth-google, spec §27): `VITE_GOOGLE_CLIENT_ID` (the web client id, in
  `env.public.json`). `GoogleButton` (C-GOOGLE-BUTTON) loads Google Identity Services on demand
  and draws Google's own button; it shows nothing without a client id or when the script cannot
  load. Its `onCredential` gets an ID token for `POST /api/auth/google` (`useGoogleSignIn`),
  `/api/auth/google/link` (the button in Account's CONNECTED ACCOUNTS row, no password: ADR 0027) or the deletion
  confirmation (`google_id_token`). There is no
  "cancelled" state on the web: GIS does not report a closed window. A first Google sign-in
  opens W-AUTH-06 (`/welcome/username`). Tests use `fakeGoogle()` from
  `src/test/google.ts`. The production Content-Security-Policy allows
  `accounts.google.com/gsi/` and sends `Cross-Origin-Opener-Policy: same-origin-allow-popups`
  (ADR 0028); keep both if the policy changes.
- Production sends a Content-Security-Policy (ADR 0028, `docs/deployment.md`), and development
  sends none, so a break shows up only on staging. No inline `<script>` or `style=` in
  `index.html`, no `eval`. React's `style` prop and Motion are fine (they set styles through
  the CSSOM). Images, scripts or requests from a new external host need that host in
  `infra/caddy/Caddyfile` and in `scripts/check-caddy-headers.sh` (CI checks the built app).
- Style only with the design tokens: `src/design/tokens.css` is a Tailwind `@theme` generated
  from `design/tokens/solaris.tokens.json` by `yarn tokens:generate` (never edit it by hand).
  Semantic names only (`bg-surface-1`, `text-text-secondary`, `type-title-m`, `rounded-m`,
  `laptop:`); Tailwind's default palette is switched off, and `src/design/palette.test.ts` fails
  on palette classes, hex colours and pixel font sizes outside the tokens. Fonts and Material
  Symbols are self-hosted in `public/fonts/` (OFL / Apache 2.0, licences next to them); icons
  through `<Icon name="…" />`. Motion for animations, respecting `prefers-reduced-motion`.
- Unit tests (ADR 0018): Vitest + Testing Library, in `<name>.test.ts(x)` next to the code, written
  before the code. Never call a real server: stub `fetch` and browser APIs with `vi.stubGlobal`
  (reset after each test). Helpers in `src/test/`: `fakeApi({ 'GET /api/…': json(…) })`,
  `renderApp(path, { as: user(), width })` (the whole app at a path, signed in or not),
  `screenIs({ width, touch })` (jsdom has no layout: the default is a 1440 px desktop). Full user flows against the running app are the acceptance tests'
  (`tests/acceptance/`, ADR 0024).
- **Test ids** (the same convention as `apps/mobile`): every page root and every control an
  acceptance test touches carries `data-testid` with the page's design ID (`W-HOME-01`) and
  `<page ID>.<element>` in kebab case for what is inside it (`W-AUTH-02.log-in`). Shared parts use
  the component ID (`C-…`). A page without a design ID mirrors the mobile one with `W-`
  (`W-SYSTEM-01`, page not found). Tests find the element by this id, so never change one
  without changing the acceptance test that uses it.
