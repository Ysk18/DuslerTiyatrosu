# 0018. Unit tests for web code with Vitest

- **Status:** Proposed, amended by 0024 (the E2E level is Cucumber, Selenium and Appium, not Playwright)
- **Date:** 2026-11-14
- **Deciders:** @cigdemahmet27 (quality owner, web shell); to be agreed by the team in the web-shell PR

## Context

The test levels in `docs/architecture.md` (section 9) cover the Rust backend and end-to-end tests
(Playwright for the web, WBS-17.2), but nothing for the logic inside the web app. Some of that
logic must be proven before the backend it talks to exists, and cannot be reached from a browser
test at all: the API client refreshes the access token on `401`, and two parallel refreshes log
the user out because refresh rotation is strict (identity auth spec, section 20). Such rules need
fast tests with fake API answers, run on every pull request, the same way `cargo test` checks the
backend. The project is test-first (NFR-24), so the tool has to exist before the shell's code.

## Decision

- Web unit tests use **Vitest** with **jsdom** (a simulated browser in Node) and **Testing
  Library** (`@testing-library/react`, `jest-dom`, `user-event`) for components.
- Test files sit next to the code they test: `src/**/<name>.test.ts(x)`. The shared setup is
  `src/test/setup.ts`; the configuration is the `test` block of `apps/web/vite.config.ts`.
- They never call a real server: `fetch` and browser APIs are replaced with fakes
  (`vi.stubGlobal`), which are reset after every test.
- Commands: `yarn workspace @solaris/web test` (once) and `test:watch` (while coding). CI runs
  the first in the web job, so a failing web unit test blocks the merge.
- End-to-end flows against the running app stay with Playwright (WBS-17.2); unit tests do not
  replace them.

## Consequences

- Client logic (API client, form rules, state) is proven in milliseconds without the backend,
  from the first commit of each feature.
- Vitest reads `vite.config.ts`, so tests use the same plugins and module resolution as the app;
  there is no second build configuration to keep in sync.
- Every web feature owner is expected to write unit tests for their screen logic, next to the
  E2E scenarios of their flows.
- Six dev dependencies are added to `apps/web` (Vitest, jsdom and four Testing Library packages).

## Alternatives considered

- **Jest:** needs its own TypeScript and ESM transform setup next to Vite's; Vitest uses Vite's
  directly.
- **Only Playwright:** too slow for every rule, needs the backend running, and cannot force the
  parallel-refresh case.
- **No web unit tests:** the riskiest client rule (single-flight refresh) would only be found
  broken when users get logged out.
