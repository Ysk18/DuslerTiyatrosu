# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Ground rules

- **Do not create app-specific projects or commit them.** `framework-core` must stay app-agnostic, and
  `projects/` contains only `_project-template` (not a Maven module). The user creates their own projects with
  `java scripts/NewProject.java <name>`, which copies the template, renames the package and registers the
  module in the root `pom.xml`. To verify end-to-end, create a throwaway project the same way and delete it
  (folder + `<module>` line) afterwards.
- **Never hardcode absolute paths**: the repo runs on different machines. User-facing docs live in `README.md`;
  keep them in sync with behavior changes.

## Commands

```bash
mvn test -pl framework-core                                   # framework unit tests (no device needed)
mvn test -pl framework-core -Dtest=FrameworkConfigTest        # one unit test class
mvn test -pl projects/<name> -am                              # run a project; -am is REQUIRED (core is not installed)
mvn test -pl projects/<name> -am -Dcucumber.filter.tags="@smoke"
mvn test -pl projects/<name> -am -Dcucumber.execution.dry-run=true   # check all steps have definitions, no device
mvn test -pl projects/<name> -am -Dappium.autoStart=true      # framework starts/stops Appium itself
mvn test -pl projects/<name> -am -Dplatform=web -Dweb.headless=true   # web: headless Chrome, no Appium
```

Live runs need an Appium server (or `appium.autoStart=true`) and a device: on this Linux machine, Android
emulator `Medium_Phone_API_37.0` (`$ANDROID_HOME/emulator/emulator -avd Medium_Phone_API_37.0 -no-window`).
Inspect a screen with `adb shell uiautomator dump`. iOS needs macOS + Xcode, but the code must keep supporting it.
Web runs need no device: Google Chrome is installed here and Selenium Manager downloads the driver into
`~/.cache/selenium`. Never make `--no-sandbox` a committed default (only a Chrome for Testing download needs it on
Ubuntu, where AppArmor blocks its sandbox). Firefox here is the snap: run it with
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
- **Web typing:** `ElementActions.type` clears with select-all + Backspace on web (plain `clear()` fires no input
  event, so React-style JS form state kept the old text; found in the live check).

## Configuration (`com.automation.core.config`)

`ConfigManager.get()` returns the shared immutable `FrameworkConfig`. Layers, later overrides earlier:

1. `config/framework.properties` → 2. `config/devices/<device>.properties` →
2. `projects/<project>/project.properties` → 4. `config/local.properties` (git-ignored) →
3. environment variables (`appium.url` → `APPIUM_URL`) → 6. `-D` system properties.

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
- Flutter apps are untested: README documents `Semantics(identifier:)` → `Locator.testId` as an expectation,
  not a verified fact. appium-flutter-driver is not supported.
