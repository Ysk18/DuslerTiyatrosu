# Identity web: log in, sign up, recovery and account settings

**Where:** `apps/web/src/features/identity/`, `apps/web/src/api/` (task branch
`feat/identity-auth-web`).

## Pitfalls found

- **`202 Accepted` with an empty body.** Register, resend and forgot answer `202` without a
  body; `api()` called `response.json()` on every OK answer and threw `Unexpected end of JSON
input`. It now reads the text and parses it only when it is not empty.
- **Ending a session from a protected page landed on Log in.** React Router renders a
  navigation in a transition, so after `navigate('/')` and `endSession()` the protected page was
  still on screen when the session changed, and its `RequireLogin` redirected to
  `/login?next=…`. `leaveForHome()` navigates with `flushSync: true` first, then the session
  ends.
- **Countdowns stopped under fake timers.** A chain of `setTimeout`s scheduled from renders
  stopped after one tick; `useCountdown` uses one `setInterval` per countdown.
- **Bearer calls to `/api/auth/*` do not refresh.** `api()` skips the refresh there (a wrong
  password is also a `401`), so an expired access token made "Change password" say the password
  was wrong. `callWithFreshToken()` refreshes once and retries.
- **Flaky test elsewhere:** `features/profile/StatsTab.test.tsx` ("W-STATS-01: a visitor sees
  …") failed in about 1 of 4 full `vitest` runs (`getByText('Films')` before the data loads)
  and passed every time alone. Not changed in this task; reported to its owner.

## Environment

The machine crashed once on a full Windows C: drive (it holds the WSL disk). Keep an eye on
`(Get-PSDrive C).Free` and on `target/` folders of other worktrees; WSL had 7.6 GB of RAM, so
avoid running several test or dev servers at once. The acceptance dry run needs a JDK (`javac`);
a JRE alone fails with `release version 17 not supported`.
