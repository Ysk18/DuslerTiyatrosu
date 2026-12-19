# `tests/acceptance` (acceptance tests)

The Solaris acceptance tests (WBS-17.2, ADR 0024): Cucumber scenarios on the UI automation framework
(Java 17, Selenium for web, Appium for Android and iOS, Maven). Owner: @cigdemahmet27 (quality owner);
each feature owner writes the scenarios of their own screens. Team guide: `README.md`, part 1.
In this file, paths are relative to `tests/acceptance/` (the framework root).

## Ground rules

- **`framework-core` stays app-agnostic**: nothing Solaris-specific in it. Solaris pages, features, test data
  and project-only steps or hooks live in `projects/solaris/`. `projects/_project-template` is not a Maven
  module; `java scripts/NewProject.java <name>` copies it, renames the package and registers the module in
  `pom.xml`. To verify the template end to end, create a throwaway project that way and delete it (folder +
  `<module>` line) afterwards.
- **Never hardcode absolute paths**: teammates run this on Linux, macOS and Windows. User-facing docs live in
  `README.md`; keep them in sync with behavior changes.
- **Test ids are the design IDs**: `Locator.testId("M-…")` with `.web(Locator.testId("W-…"))`, matching
  `TestId` in `apps/mobile` and `data-testid` in `apps/web` (their `CLAUDE.md`). Never locate Solaris
  elements by text or XPath when a test id can be added to the screen.
- **Platform tags**: a scenario tagged `@web`, `@android` or `@ios` runs only there
  (`projects/solaris/.../hooks/PlatformTagHook`); untagged runs everywhere.
- **`@pending` and `@phone-width` are skipped by default in Solaris** (`cucumber.filter.tags=not @pending and
not @phone-width` in its `junit-platform.properties`, not in core); `-Dcucumber.filter.tags=...` replaces it, so
  add `and not @pending`. Run `@phone-width` with `-Dweb.windowSize=390x844`: it checks the phone header.
- **Runs on the host, not in the dev container**: it drives a real browser and devices; the app under test is
  `yarn dev` in the container (http://localhost:8080; the Android emulator reaches it at 10.0.2.2:8080).

## Commands

```bash
./mvnw test -pl framework-core                                # framework unit tests (no device needed)
./mvnw test -pl framework-core -Dtest=FrameworkConfigTest     # one unit test class
./mvnw test -pl projects/solaris -am                          # run a project; -am is REQUIRED (core is not installed)
./mvnw test -pl projects/solaris -am -Dcucumber.filter.tags="@smoke"
./mvnw test -pl projects/solaris -am -Dcucumber.execution.dry-run=true   # all steps defined, no device (CI)
./mvnw test -pl projects/solaris -am -Dcucumber.features=classpath:features/shell -Dsurefire.excludeJUnit5Engines=cucumber
#   ^ some files/lines only; without the exclude every scenario runs twice (suite runner + Cucumber engine)
./mvnw test -pl projects/solaris -am -Dplatform=android -Dappium.autoStart=true   # framework starts/stops Appium
./mvnw test -pl projects/solaris -am -Dplatform=web -Dweb.headless=true          # web: headless Chrome, no Appium
```

Live mobile runs need an Appium server (or `appium.autoStart=true`) and a device: an Android emulator
(`$ANDROID_HOME/emulator/emulator -list-avds`, then `-avd <name> -no-window`) or a phone, and the debug build of
`apps/mobile` (`flutter build apk --debug`). Inspect a screen with `adb shell uiautomator dump`. iOS needs macOS +
Xcode, but the code must keep supporting it. Web runs need no device: with Chrome installed, Selenium Manager
downloads the driver into `~/.cache/selenium`. Never make `--no-sandbox` a committed default (only a Chrome for
Testing download needs it on Ubuntu, where AppArmor blocks its sandbox). Snap Firefox on Ubuntu needs
`SE_BROWSER_PATH=/snap/firefox/current/usr/lib/firefox/firefox TMPDIR=$HOME/snap/firefox/common/tmp`.

## Architecture

```
.feature → steps (ElementSteps/PageSteps) → ElementRef → PageRegistry/CurrentPage → Locator.toBy(platform)
         → ElementActions (Waits) → DriverManager (ThreadLocal<WebDriver>) ← DriverFactory
         ← mobile: CapabilityBuilder + AppiumServerManager | web: WebOptionsBuilder (Selenium) ← FrameworkConfig
```

- **Platforms:** `Platform` is `ANDROID`, `IOS`, `WEB`; `isMobile()` splits Appium from Selenium.
  `DriverManager.get()` returns a `WebDriver`; `DriverManager.appium()` is the checked cast for mobile-only commands.
- **Glue:** steps (`com.automation.core.steps`) and hooks (`com.automation.core.hooks`) live in `framework-core/src/main`;
  each project's `junit-platform.properties` lists them plus its own package in `cucumber.glue`. Step classes
  are stateless; per-scenario state is in ThreadLocals (`DriverManager`, `CurrentPage`), reset by `Hooks`.
- **Pages:** every top-level non-abstract class under `pages.package` (comma-separated, sub-packages scanned
  by `ClassScanner`) with `public static final Locator` fields is a page; name = simple class name or
  `@Page`. Inherited fields count; a subclass's `@PageAnchor` replaces the base's. Duplicate page names fail.
  Empty locator values are valid placeholders and produce "has no locator value yet" errors.
- **Locators:** each `Locator.Strategy` lists the platforms it works on (`accessibilityId`: mobile; `css`: web;
  `testId`: all, i.e. web `[data-testid="x"]`, Android UiSelector `resourceId("x")` exact, iOS accessibility id).
  `.android/.ios/.web(...)` overrides; a strategy on the wrong platform fails with a hint to add an override.
- **Element keys:** `"KEY"` resolves on the current page, `"Page.KEY"` on another page without switching.
- **Waiting:** Appium java-client 11 does **not** ship Selenium's `support` package (no `WebDriverWait`);
  use `actions.Waits.until`. All `ElementActions` wait up to `timeout.explicit`. The verify step shares one
  deadline across the table and reports all problems together.
- **Test data:** `${key}` in step arguments → `-D` → env (`FrameworkConfig.envName`) → `testdata.file`
  (default `projects/<project>/testdata.properties`) → config. Log the placeholder, never the resolved value.
- **Failure evidence:** `Hooks` saves a screenshot + page source (XML on mobile, HTML on web) to `evidence.dir`
  and attaches them to the report.
- **Absence and keyboard steps:** `"KEY" should not be visible` (web + app) passes at once when nothing matches,
  else waits `timeout.explicit` for it to go; an empty placeholder locator still fails. `I press "<key>"`
  (`actions.KeyPress`: Selenium `Keys` names, aliases, `Shift+Tab`), `"KEY" should have the keyboard focus`
  and `I go back/forward in the browser` are web only (`StepGuards.requireWeb`): the app has no keyboard focus
  WebDriver reads the same way on Android and iOS.
- **Web typing:** `ElementActions.type` clears with select-all + Backspace on web (plain `clear()` fires no input
  event, so React-style JS form state kept the old text; found in the live check).

## Configuration (`com.automation.core.config`)

`ConfigManager.get()` returns the shared immutable `FrameworkConfig`. Layers, later overrides earlier:

`config/framework.properties` → `config/devices/<device>.properties` → `projects/<project>/project.properties`
→ `config/local.properties` (git-ignored) → environment variables (`appium.url` → `APPIUM_URL`) → `-D` system
properties.

Non-obvious rules (covered by `FrameworkConfigTest`):

- **Selection order:** `project` first (explicit, else inferred from a working dir under `projects/<name>/`,
  which is how surefire runs modules), then `device` (explicit, else `<platform>.device`). The device profile
  sets `platform`; an explicit contradicting platform is a `ConfigException`.
- **Blank = not set:** a blank value never overrides a lower layer.
- **Capabilities:** `capability.<name>`; `<platform>.capability.<name>` wins regardless of layer. Never write
  the `appium:` prefix in properties files (`:` is a separator); `BaseOptions` adds it. `CapabilityBuilder`
  converts booleans/integers except `ALWAYS_TEXT` keys (platformVersion, udid, ...) and resolves/validates `app`.
  On web only `web.capability.<name>` is used (the generic keys are Appium settings that browsers reject).
- **Web keys:** `web.device=chrome` selects `config/devices/chrome.properties` (`platform=web`, `web.browser`,
  `web.headless`, `web.windowSize`, `web.arguments`); `web.baseUrl` is per project; `web.remoteUrl` = Selenium Grid.
- `${key}` references resolve (cycles fail). Env vars only override keys present in a file; `-D` can add new
  `capability.*` keys.
- `.properties` files don't support end-of-line comments.
- Unit tests use `FrameworkConfig.load(Properties, Map, Path)` with a `@TempDir` root, never the real `config/`.
- Root detection (`PathResolver`): `-Dframework.root` (set by surefire from the root POM) → `FRAMEWORK_ROOT` →
  working dir, each walking up to the folder containing `config/framework.properties`.

## Gotchas

- Cucumber 8 needs a JSON library for reports: `tools.jackson.core:jackson-databind` is a runtime dependency of
  `framework-core`; don't remove it.
- Java release level is 17: no Java 21 APIs (e.g. `HttpClient` is not `AutoCloseable`).
- Selenium browser drivers come from the `selenium-bom` (`selenium.version` in the root POM). Keep it within the
  `selenium-api` range Appium's java-client accepts. `AppiumDriver` extends Appium's own `AppiumRemoteWebDriver`,
  not Selenium's `RemoteWebDriver`, so the shared driver type is `WebDriver`.
- Selenium stores `platformName` as its `Platform` enum in `asMap()`; compare case-insensitively.
- With `noReset=true` the app resumes its previous screen; `forceAppLaunch` + `shouldTerminateApp` restart it.
  Activities from other packages on top of the app's task (e.g. Settings search) survive even that.
- Flutter on Android (first live run 2026-12-10): `Semantics(identifier:)` (Solaris `TestId`) → Android
  `resource-id` → `Locator.testId` works. A Flutter text field ignores text sent while it has no focus,
  and widgets under the keyboard are not in the accessibility tree: on mobile `ElementActions.type` taps
  the field first and hides the keyboard after typing. On Android that is Back, not Appium's hideKeyboard:
  it sends Escape first, which closes a Flutter bottom sheet or dialog (2026-12-16). iOS is still unchecked. appium-flutter-driver is
  not supported.
- `${key}` reads environment variables before `testdata.properties`: `${user}` became `$USER`. Solaris test
  data keys are always prefixed (`login.email`).
- A Gherkin description line starting with `@` is parsed as a tag and breaks the whole feature file.
- Solaris login is limited to 10 per minute per IP (`identity` `Rule::LoginPerIp`, not configurable). A live web
  run of many logging-in scenarios hits it ("Too many attempts", then `HomePage` not visible): rerun the
  failed ones a minute later.
