# 0024. Acceptance tests with Cucumber, Selenium and Appium

- **Status:** Proposed
- **Date:** 2026-11-26
- **Deciders:** @cigdemahmet27 (quality owner, WBS-17.1); to be agreed by the team in the PR that adds
  `tests/acceptance/`

## Context

The Project Plan asks every owner to write the end-to-end (E2E) scenarios of their own flows before
the screens, and to run the full suite on web, Android and iOS after the feature freeze (WBS-17.2,
2026-12-10). `docs/architecture.md` (section 9) and ADR 0018 named two tools for this: Playwright for
the web and Flutter integration tests for the mobile app.

Two tools mean every flow is written twice, in TypeScript and in Dart, against two kinds of
locators, and the scenarios cannot be read by anyone who does not read code. The quality owner
already had a working UI automation framework (Java 17, Cucumber, Selenium, Appium) that runs the
same Gherkin scenarios on web, Android and iOS from one set of page classes, with generic steps, so
writing a scenario needs no code. Both apps already follow the same test id convention (`TestId` in
`apps/mobile`, now `data-testid` in `apps/web`), which is what the framework needs to share one page
class between platforms.

## Decision

- **Acceptance (E2E) tests live in `tests/acceptance/`**: the framework (`framework-core`, its unit
  tests, config, Maven wrapper) and one project, `projects/solaris/` (page classes, `.feature` files,
  test data).
- **One scenario for every platform**: each screen is one page class whose elements are
  `Locator.testId("<mobile design ID>").web(Locator.testId("<web design ID>"))`. Test ids are the
  design IDs (`M-AUTH-01.log-in`, `W-HOME-01.api-status`), set by the screen's owner. Platform tags
  (`@web`, `@android`, `@ios`) limit a scenario to the platforms it applies to; untagged runs
  everywhere. Requirement tags (`@FR-08.1`) link a scenario to the requirement it proves.
- **Each feature owner** writes the scenarios of their screens, test-first, in the same pull request
  as the feature. The quality owner owns `tests/acceptance/` and the framework core.
- **Where it runs**: on each member's own computer (Java 17+, Chrome; Appium, the Android SDK and
  Flutter for mobile), against Solaris running in the dev container (`yarn dev`). Not in the dev
  container: it drives a real browser and real devices. Maven comes from the wrapper (`./mvnw`).
- **CI** compiles the framework, runs its unit tests and a Cucumber dry run (every step of every
  scenario has a definition) on every pull request. Live runs stay local until staging exists.
- This replaces Playwright and Flutter integration tests as the E2E level in `docs/architecture.md`.
  Flutter widget tests and web unit tests (ADR 0018) are unchanged.

## Consequences

- One Gherkin scenario per acceptance criterion covers web and mobile; the scenarios read like the
  acceptance criteria of the Requirements Specification, so the Test Report can quote them.
- Every screen needs test ids on the elements its scenarios touch. Owners add them as they build
  the screen; changing an id means changing the page class in the same PR.
- A new toolchain in the repository: Java and Maven (through the wrapper). Members need Java 17+ on
  their computer; mobile runs also need Appium and a local Flutter to build the debug app.
- The framework has not driven a Flutter app before: that Flutter's `Semantics(identifier:)` appears
  as the Android `resource-id` is expected, not yet verified. The first live Android run checks it;
  if it fails, the page classes can fall back to `Locator.androidUiAutomator(...)`.
- CI proves the scenarios are well formed, not that they pass. The final regression (WBS-17.2,
  WBS-17.3) runs them live on all three platforms.
- The Project Plan's WBS-17.2 basis ("Playwright and Flutter integration tests") is updated to this
  stack in the next Plan change.

## Alternatives considered

- **Playwright for web, Flutter integration tests for mobile** (the earlier plan): two languages and
  two suites for every flow, readable only by developers, and nobody had started them.
- **Maestro for mobile**: simple YAML flows, but web would still need a second tool and scenarios.
- **Running the tests inside the dev container**: needs Chromium and `--no-sandbox` in the container
  and cannot reach an emulator or phone on the host, so the mobile half would still run outside.
