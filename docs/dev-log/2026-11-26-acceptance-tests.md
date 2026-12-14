# Acceptance tests: the UI automation framework in `tests/acceptance/`

**What changed.** The UI automation framework (Java 17, Cucumber, Selenium, Appium) is now in
`tests/acceptance/` with a `solaris` project, replacing Playwright and Flutter integration tests as
the E2E level (ADR 0024). Setup and commands: `tests/acceptance/README.md`, part 1.

**Pitfalls found while setting it up:**

- **It runs on the host.** The dev container has no Java and no browser, and cannot reach an emulator.
  The app under test is still `yarn dev` in the container: the browser opens
  http://localhost:8080, the Android emulator reaches the same Caddy at `10.0.2.2:8080`.
- **No Maven install:** `tests/acceptance/mvnw` (Maven 3.9.12, script only) downloads Maven into
  `~/.m2/wrapper` on the first run. `mvnw.cmd` is kept CRLF by `tests/acceptance/.gitattributes`.
- **`${user}` became `$USER`.** Test data placeholders are looked up in environment variables before
  `testdata.properties`, so keys are always prefixed (`login.email`).
- **A description line starting with `@`** in a `.feature` file is read as a tag and the whole file
  fails to parse ("Failed to parse resource"). Reword the line.
- **Platform tags.** Without a tag filter, an `@android` scenario ran in Chrome and failed. The
  `PlatformTagHook` of `projects/solaris` now skips a scenario tagged only for other platforms.
- **Flutter is not verified yet.** `TestId` sets `Semantics(identifier:)`, which should be the Android
  `resource-id` the framework looks for. Nobody could build the debug APK on the machine that set
  this up (no host Flutter), so the first live Android run is still to come.
- **Prettier renumbers lists** across a line break in Markdown: "1. … → 2. …" on one line followed
  by "3. …" was rewritten. Write such sequences as plain text.
