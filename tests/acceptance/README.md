# Acceptance tests (Solaris)

The acceptance tests of Solaris (WBS-17.2, ADR 0024): Gherkin scenarios that drive the real web app
in a browser and the real mobile app on an emulator or phone. They are written by each feature's
owner, before the screens, from the acceptance criteria in the Requirements Specification.

**Part 1 (this section)** is everything a Solaris teammate needs. **Part 2** (sections 1–7 below) is
the reference of the framework underneath; there, "the repository root" means this folder,
`tests/acceptance/`.

## Solaris quick start

### What is where

```
tests/acceptance/
├── mvnw, mvnw.cmd                 ← Maven wrapper: no Maven install needed
├── config/                        ← framework defaults, device profiles (chrome, android-emulator, ...)
│   └── local.properties           ← YOUR machine's settings (git-ignored; copy local.properties.example)
├── framework-core/                ← the engine and its generic steps: do not change it for one feature
└── projects/solaris/
    ├── project.properties         ← web address, app files
    ├── testdata.properties        ← values for ${...} placeholders
    └── src/test/
        ├── java/.../solaris/pages/<area>/   ← one class per screen, one constant per element
        ├── java/.../solaris/hooks/          ← platform tags (@web, @android, @ios)
        └── resources/features/<area>/       ← .feature files
```

### One-time setup on your computer

Acceptance tests run on your own computer, **not in the dev container**: they drive a real browser
and real devices. The app they test still runs in the dev container (`yarn dev`).

| For        | Install                                                                                                                                                                                                            |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Everything | **Java 17 or newer** (`java -version`; for example Eclipse Temurin). Maven is not needed: `./mvnw` downloads it on the first run.                                                                                  |
| Web        | **Google Chrome**. Selenium Manager downloads the matching driver on the first run (needs internet once).                                                                                                          |
| Android    | **Android Studio** (SDK + an emulator, `ANDROID_HOME` set), **Node.js 20+**, `npm i -g appium`, `appium driver install uiautomator2`, and **Flutter** on your computer to build the app (`apps/mobile/README.md`). |
| iOS        | macOS only: Xcode, `appium driver install xcuitest`, Flutter.                                                                                                                                                      |

On Windows use `mvnw.cmd` instead of `./mvnw` in every command below.

### Run the web tests

1. Start Solaris in the dev container: `yarn dev`, then check http://localhost:8080.
2. On your computer, in a terminal:

   ```bash
   cd tests/acceptance
   ./mvnw test -pl projects/solaris -am -Dplatform=web                       # Chrome opens
   ./mvnw test -pl projects/solaris -am -Dplatform=web -Dweb.headless=true   # no window
   ```

Scenarios tagged only for other platforms are skipped (shown as skipped, not failed).

### Run the Android tests

1. Start an emulator (Android Studio → Device Manager), and Solaris with `yarn dev`: the debug app
   calls the API at `10.0.2.2:8080`, which is your computer as the emulator sees it.
2. Build the debug app once per change: `cd apps/mobile && flutter build apk --debug`.
   `project.properties` points at `apps/mobile/build/app/outputs/flutter-apk/app-debug.apk`.
3. Run, letting the framework start and stop Appium:

   ```bash
   cd tests/acceptance
   ./mvnw test -pl projects/solaris -am -Dplatform=android -Dappium.autoStart=true
   ```

The Solaris app is built with Flutter. Its test ids (`TestId` in `apps/mobile`) set the Flutter
`Semantics(identifier:)`, which Android shows as the `resource-id` that `Locator.testId` looks for
(checked in the first live Android run, 2026-12-10). On the phone, typing taps the field first (a
Flutter text field takes text only while it has the focus) and closes the keyboard afterwards (a field
the keyboard covers is not on screen, so Flutter leaves it out of what Appium sees). On Android it
closes the keyboard with Back, not with Appium's hideKeyboard: that sends Escape first, and Flutter
closes a bottom sheet or dialog on Escape. If an id is not
found, see the screen XML that a failure saves in `target/failure-evidence/`.

The emulator needs free space for the debug app (about 200 MB, more while installing): with
`INSTALL_FAILED_INSUFFICIENT_STORAGE`, give the virtual device more internal storage (Device Manager →
Edit → Internal storage, which takes effect after a wipe), or build for the emulator only:
`flutter build apk --debug --target-platform android-x64`.

### Run the iOS tests (Mac only)

iOS needs macOS: the iOS Simulator and Xcode exist only there.

1. Once: install **Xcode** from the App Store, run `xcode-select --install`, open Xcode once to
   finish its setup, then `appium driver install xcuitest`. Java, Node.js, Appium and Flutter as
   in the table above.
2. Start Solaris with `yarn dev`: on the simulator the debug app calls the API at `localhost:8080`.
3. Build the app for the simulator once per change:
   `cd apps/mobile && flutter build ios --simulator --debug`. `project.properties` points at
   `apps/mobile/build/ios/iphonesimulator/Runner.app`.
4. The simulator is **iPhone 16** by default (`config/devices/ios-simulator.properties`). If your
   Xcode has another one (`xcrun simctl list devices`), set it for your Mac only in
   `config/local.properties`: `capability.deviceName=iPhone 17`.
5. Run:

   ```bash
   cd tests/acceptance
   ./mvnw test -pl projects/solaris -am -Dplatform=ios -Dappium.autoStart=true
   ```

The first run takes several minutes: Appium builds its helper app (WebDriverAgent) on the
simulator. A real iPhone also works (`-Ddevice=ios-real`), but needs Apple code signing
(`config/devices/ios-real.properties`); the simulator is enough for the acceptance tests.

### Check without a browser or device

```bash
./mvnw test -pl projects/solaris -am -Dcucumber.execution.dry-run=true
```

It checks that every step of every scenario exists, in a few seconds. CI runs it, together with the
framework's unit tests, on every pull request.

Reports: `projects/solaris/target/cucumber-reports/report.html`, with a screenshot and the page or
screen source of every failure.

### Write the tests of your feature

Write the scenario **before** the screen (test-first, WBS-17.1); it fails until the screen exists.

1. **Test ids first.** Use the design IDs from `design/screen-map.md` (design hand-off, #56):
   - web: `data-testid="W-AUTH-02"` on the page root, `data-testid="W-AUTH-02.log-in"` on a control
     (`apps/web/CLAUDE.md`);
   - mobile: `TestId('M-AUTH-04', ...)` and `TestId('M-AUTH-04.log-in', ...)` (`apps/mobile/CLAUDE.md`).

   Same screen, same element name on both: only the `W-`/`M-` screen ID differs.

2. **A page class per screen** in `pages/<area>/`, for example `pages/profile/MyCinemaPage.java`
   (My cinema: `M-PROFILE-02` in the app, `W-PROFILE-05` on the web):

   ```java
   public class MyCinemaPage {
       @PageAnchor
       public static final Locator SCREEN = Locator.testId("M-PROFILE-02").web(Locator.testId("W-PROFILE-05"));
       public static final Locator FAVORITES = Locator.testId("M-PROFILE-02.favorites")
               .web(Locator.testId("W-PROFILE-05.favorites"));
   }
   ```

   The constant name (`FAVORITES`) is what the scenario uses. A screen that exists on one platform
   only needs only that locator.

3. **A feature file** in `features/<area>/`, with tags:
   - the platforms it runs on: `@web`, `@android`, `@ios` (none = all platforms);
   - the requirement it proves, for example `@FR-08.1`;
   - `@smoke` for the few scenarios that show the app works at all.

   Use the generic steps (section 3): `I open`, `I use … page`, `I should be on … page`, `I tap on`,
   `I send … to …`, `I scroll to …`, `I verify page for following items`, `… should not be visible`, `I press …`,
   `… should have the keyboard focus`, `I go back/forward in the browser`. A step only your feature needs goes in
   `projects/solaris/src/test/java/.../solaris/steps/`.

4. **Test data:** use the seeded demo accounts (`yarn db:reset`: `ada@solaris.test` and the others,
   password `solaris-demo-2026`, root `README.md`). Put values in `testdata.properties` with a
   **prefixed** key (`login.email`) and write `${login.email}` in the scenario: a bare key like
   `${user}` is read from your environment variables first and silently becomes your `$USER`.
5. Run the dry run, then the live run on each platform you tagged, and commit the scenario with your
   feature's pull request.

### Rules

- Never commit `config/local.properties`, an `.apk`/`.app`, or `--no-sandbox` as a default browser
  argument.
- `framework-core` is shared: change it only for every project's sake, with its unit tests
  (`./mvnw test -pl framework-core`).

---

# Part 2: framework reference

A general-purpose UI automation framework for mobile apps and web apps:
**Java + Appium (Android/iOS) + Selenium (web) + Cucumber (Gherkin) + Maven**.

- **Many projects in one repository.** Each app under test is a small module under `projects/` that holds
  only its page classes (locators), feature files and test data. All the logic is shared in `framework-core`.
- **Generic Gherkin steps.** Scenarios are written with a handful of reusable steps; no Java per screen.
- **Android, iOS and web** from the same feature files and page classes. The platform and device (or
  browser) are picked from configuration.
- **Runs on any computer.** No absolute paths; anything machine-specific goes in a git-ignored file.

---

## 1. Requirements

| Tool               | Notes                                                                                                                                                                                              |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Java 17+           | `java -version`                                                                                                                                                                                    |
| Maven 3.9+         | `mvn -v`                                                                                                                                                                                           |
| Node.js + Appium 3 | `npm i -g appium`                                                                                                                                                                                  |
| Android            | `appium driver install uiautomator2`, Android SDK with `ANDROID_HOME` set, an emulator or a phone with USB debugging                                                                               |
| iOS (macOS only)   | `appium driver install xcuitest`, Xcode                                                                                                                                                            |
| Web                | Chrome, Firefox or Edge. No Appium needed. Selenium Manager downloads the matching driver (and Chrome for Testing if Chrome is not installed) on the first run, so that run needs internet access. |

Node.js/Appium and the Android/iOS tools are only needed for mobile runs. Cucumber/Gherkin is **not**
installed separately; Maven downloads it. Android Studio is optional (only a
convenient way to manage the SDK and emulators).

---

## 2. Create your first project, from scratch

### Step 1: generate the project

From the repository root:

```bash
java scripts/NewProject.java my-app
```

This copies `projects/_project-template` to `projects/my-app`, renames its Java package to
`com.automation.projects.myapp`, and registers it in the root `pom.xml`. (Works on Windows, macOS and Linux.)

```
projects/my-app/
├── project.properties          ← app file / package, pages.package
├── testdata.properties         ← values for ${...} placeholders
└── src/test/
    ├── java/com/automation/projects/myapp/
    │   ├── pages/              ← one class per screen (sub-folders allowed)
    │   │   ├── login/LoginPage.java
    │   │   └── home/HomePage.java
    │   ├── steps/ProjectSteps.java   ← optional project-only steps
    │   └── runner/RunCucumberTest.java
    └── resources/
        ├── features/           ← .feature files
        └── junit-platform.properties ← Cucumber glue and reports
```

### Step 2: point it at your app

Edit `projects/my-app/project.properties`:

```properties
# install from a file (path relative to the repo root)
android.capability.app=apps/my-app.apk

# ...or start an app that is already installed
# android.capability.appPackage=com.example.app
# android.capability.appActivity=.MainActivity
```

Put the `.apk` in `apps/` (git-ignored).

For a web app, set its address instead (see [section 4](#4-web-platformweb)):

```properties
web.baseUrl=http://localhost:3000
```

### Step 3: fill the page classes

Each screen is a class with one constant per element. The **constant name** is what you write in Gherkin.

```java
public class LoginPage {
    @PageAnchor                                   // proves the page is shown
    public static final Locator USERNAME_FIELD = Locator.accessibilityId("username_input");
    public static final Locator PASSWORD_FIELD = Locator.accessibilityId("password_input");
    public static final Locator LOGIN_BUTTON   = Locator.accessibilityId("login_button");
}
```

- Leave a value empty (`Locator.accessibilityId("")`) until you know it; the test then fails with
  _"LoginPage.LOGIN_BUTTON has no locator value yet"_.
- No accessibility id? Use `Locator.id("com.app:id/login")`, `Locator.androidUiAutomator("new UiSelector().text(\"Login\")")`,
  `Locator.iosPredicate("label == 'Login'")`, `Locator.iosClassChain(...)` or `Locator.xpath(...)` (last resort).
- Different on iOS? `Locator.accessibilityId("login").ios(Locator.iosPredicate("label == 'Log in'"))`.
  `.android(...)` and `.web(...)` work the same way.
- **One page class for web and mobile:** give each element the same test id in every app and use
  `Locator.testId("login_button")`. It matches `data-testid="login_button"` on web, the resource-id
  `login_button` on Android and the accessibility identifier on iOS (see [section 4](#4-web-platformweb)).
- Web-only locators: `Locator.css("form button[type=submit]")`; `Locator.id(...)`, `Locator.xpath(...)` and
  `Locator.className(...)` also work on web (HTML id, XPath, CSS class).
- A page's name in Gherkin is its class name; `@Page("Login")` renames it.
- Shared elements: put them in an abstract base class; pages that extend it inherit them.

**Finding the ids:** use Appium Inspector, or run a scenario once: when it fails, the framework saves the
screen's XML to `target/failure-evidence/` with every element's `content-desc` (= accessibility id on
Android), `resource-id` and `text`. With the device connected, `adb shell uiautomator dump` does the same.

### Step 4: write scenarios

`projects/my-app/src/test/resources/features/login.feature`:

```gherkin
Feature: Login

  Scenario: Successful login
    Given I use "LoginPage" page
    Then I verify page for following items
      | USERNAME_FIELD |
      | PASSWORD_FIELD |
      | LOGIN_BUTTON   |
    When I send "${valid.username}" to "USERNAME_FIELD"
    And I send "${valid.password}" to "PASSWORD_FIELD"
    And I tap on "LOGIN_BUTTON"
    Then I should be on "HomePage" page
```

### Step 5: run

```bash
# terminal 1 (or set appium.autoStart=true and skip this)
appium

# terminal 2, from the repository root
mvn test -pl projects/my-app -am
```

Always keep `-am`: it builds `framework-core` together with your project.

Reports: `projects/my-app/target/cucumber-reports/report.html` (screenshots and screen XML, or page HTML on
web, of failures are attached).

---

## 3. Step reference

| Step                                        | What it does                                                                                                                                                                                                    |
| ------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `I use "LoginPage" page`                    | Switch the current page. Use it as often as needed in one scenario.                                                                                                                                             |
| `I should be on "HomePage" page`            | Switch **and** wait until the page's `@PageAnchor` element is visible.                                                                                                                                          |
| `I verify page for following items` + table | All listed elements must be visible (one shared timeout; all missing ones reported together).                                                                                                                   |
| `I send "text" to "KEY"`                    | Clear the field and type. `${key}` placeholders come from test data.                                                                                                                                            |
| `I tap on "KEY"`                            | Wait until visible and enabled, then tap (click on web).                                                                                                                                                        |
| `I scroll to "KEY"`                         | Scroll until the element is on screen: on a phone, rows below the screen are not visible until scrolled to (a Flutter app leaves them out). Web: scrolls it into view.                                          |
| `I open "/login"`                           | **Web only.** Load `web.baseUrl` + path, or a full URL (`I open "https://..."`). `${key}` placeholders work.                                                                                                    |
| `"KEY" should not be visible`               | No matching element is shown (missing or hidden). Passes at once if absent, else waits for it to go. Web and app. Check something that **is** on the screen first: a screen still loading shows nothing either. |
| `I go back in the browser`                  | **Web only.** The browser's Back button. Follow it with `I should be on "..." page`.                                                                                                                            |
| `I go forward in the browser`               | **Web only.** The browser's Forward button.                                                                                                                                                                     |
| `I press "Tab"`                             | **Web only.** Press a key on whatever has the focus: `Tab`, `Enter`, `Escape`, `Space`, `ArrowDown`, `F5`, a single character, or `Shift+Tab` / `Ctrl+a`.                                                       |
| `"KEY" should have the keyboard focus`      | **Web only.** Wait until that element has the keyboard focus; the failure names the focused element.                                                                                                            |

`KEY` is a constant on the current page, or `Page.KEY` to use another page without switching
(`I tap on "HomePage.MENU_BUTTON"`). Every action waits up to `timeout.explicit` seconds (default 15),
so no sleeps are needed. `Given/When/Then/And` are interchangeable.

**Test data** (`${valid.password}`) is looked up in this order: `-Dvalid.password=...` → environment variable
`VALID_PASSWORD` → `projects/<name>/testdata.properties` → `config/local.properties`. Keep real passwords out
of git: leave them blank in `testdata.properties` and set them locally or on CI. Logs show the placeholder,
never the value.

**Project-specific steps:** add classes under `projects/<name>/src/test/java/.../steps/` (see `ProjectSteps.java`);
they can use `ElementActions`, `ElementRef`, `TestData` and `CurrentPage` from the framework.

**Tags:** `mvn test -pl projects/my-app -am -Dcucumber.filter.tags="@smoke and not @wip"`.
**Some files or lines only:** `-Dcucumber.features=classpath:features/shell/app-shell.feature:12,classpath:features/system`
plus `-Dsurefire.excludeJUnit5Engines=cucumber`; without it every scenario runs twice (once by the suite
runner, once by the Cucumber engine itself).
Scenarios tagged `@no-driver` run without opening a driver session. Tag web-only and mobile-only
scenarios (e.g. `@web`, `@mobile`) and filter by tag when one feature file serves both.

---

## 4. Web (`platform=web`)

The same features and page classes run in a browser. Only the configuration changes:

```bash
mvn test -pl projects/my-app -am -Dplatform=web                       # Chrome, window visible
mvn test -pl projects/my-app -am -Dplatform=web -Dweb.headless=true   # no window (CI, Docker)
mvn test -pl projects/my-app -am -Ddevice=chrome                      # same: the profile sets platform=web
mvn test -pl projects/my-app -am -Dplatform=web -Dweb.browser=firefox
```

**How it fits the configuration:** `chrome` is a device profile like `android-emulator`
(`config/devices/chrome.properties`, with `platform=web`). `-Dplatform=web` picks it through `web.device=chrome`
in `framework.properties`; `-Ddevice=chrome` picks it directly and the profile sets the platform. Copy it to
e.g. `config/devices/firefox.properties` for another default browser. The app's address is project
configuration: put `web.baseUrl` in `projects/<name>/project.properties` (or `-Dweb.baseUrl=...` per run).

| Key                     | Default    | Meaning                                                                          |
| ----------------------- | ---------- | -------------------------------------------------------------------------------- |
| `web.baseUrl`           | -          | address that `I open "/path"` is relative to                                     |
| `web.browser`           | `chrome`   | `chrome`, `firefox` or `edge`                                                    |
| `web.headless`          | `false`    | `true`: no browser window                                                        |
| `web.windowSize`        | `1366x900` | browser window size, `WIDTHxHEIGHT`                                              |
| `web.arguments`         | -          | extra browser arguments separated by spaces, e.g. `--lang=en-US`                 |
| `web.remoteUrl`         | -          | run on a Selenium Grid (e.g. `http://localhost:4444`) instead of a local browser |
| `web.capability.<name>` | -          | W3C/browser capability, e.g. `web.capability.acceptInsecureCerts=true`           |

The generic `capability.*` keys are Appium settings and are **not** sent to browsers; on web only
`web.capability.*` is used. Appium settings (`appium.url`, `appium.autoStart`) are ignored on web.

**Test ids across platforms.** Put one id on each element in every app and use `Locator.testId("x")`:

| App                | Code                                     | Found as                                                  |
| ------------------ | ---------------------------------------- | --------------------------------------------------------- |
| React / HTML       | `data-testid="x"`                        | CSS `[data-testid="x"]`                                   |
| React Native       | `testID="x"`                             | Android resource-id `x`, iOS accessibility identifier `x` |
| Flutter (see note) | `Semantics(identifier: 'x', child: ...)` | Android resource-id `x`, iOS accessibility identifier `x` |
| Native Android     | `android:id` is `com.app:id/x`           | use `Locator.id("com.app:id/x")` instead (the full id)    |

On Android, `testId` matches the resource-id **exactly** (UiAutomator `resourceId("x")`), so it fits ids
without a package prefix. Elements that differ per platform get an override:
`Locator.testId("title").web(Locator.css("h1"))`.

> **Flutter (untested).** Flutter apps are driven like native apps through Appium's UiAutomator2/XCUITest
> drivers, not appium-flutter-driver. `Semantics(identifier: 'x')` (Flutter 3.19+) should show up as
> resource-id `x` on Android and accessibility identifier `x` on iOS, so `Locator.testId("x")` should find
> it; `Semantics(label: ...)` shows up as content-desc (`Locator.accessibilityId`). This has not been tried
> on a real Flutter app yet: check with `adb shell uiautomator dump` or Appium Inspector first.

**Failure evidence on web** is a screenshot plus the page's current HTML (`.html` instead of `.xml`).

**Typing on web** clears a field with select-all + Backspace (real key events), so pages that keep form
state in JavaScript, such as React controlled inputs, see the change.

**CI / Docker:** use `-Dweb.headless=true`. Chrome refuses to start as root without `--no-sandbox`
(`-Dweb.arguments=--no-sandbox`), or point `web.remoteUrl` at a Selenium Grid container
(`selenium/standalone-chrome`).

---

## 5. Configuration

All settings are `key=value` lines. Later layers override earlier ones:

| #   | Source                               | Use it for                                                                                 |
| --- | ------------------------------------ | ------------------------------------------------------------------------------------------ |
| 1   | `config/framework.properties`        | shared defaults (Appium URL, timeouts, evidence)                                           |
| 2   | `config/devices/<device>.properties` | one device type: `android-emulator`, `android-real`, `ios-simulator`, `ios-real`, `chrome` |
| 3   | `projects/<name>/project.properties` | the app under test, `pages.package`                                                        |
| 4   | `config/local.properties`            | **this computer only** (git-ignored); copy `config/local.properties.example`               |
| 5   | environment variables                | CI; `appium.url` → `APPIUM_URL`                                                            |
| 6   | `-D` on the command line             | one run; `-Dappium.url=...`                                                                |

Every run logs the effective value of each key and the file it came from.

**Platform and device**

```bash
mvn test -pl projects/my-app -am                           # android-emulator (default)
mvn test -pl projects/my-app -am -Dplatform=ios            # ios-simulator
mvn test -pl projects/my-app -am -Ddevice=android-real     # profile decides the platform
mvn test -pl projects/my-app -am -Dplatform=web            # chrome (section 4)
mvn test -pl projects/my-app -am -Dcapability.udid=R58N12345XY
```

Contradictions (e.g. `-Dplatform=android -Ddevice=ios-real`) stop the run with an explanation.

**Appium capabilities:** any `capability.<name>=value` becomes an Appium capability (the `appium:` prefix is
added for you). `android.capability.<name>` / `ios.capability.<name>` apply to one platform and win over the
generic key. `true`/`false` and numbers are converted; wrap a value in quotes to keep it as text.

**Useful keys**

| Key                                             | Default                 | Meaning                                                                              |
| ----------------------------------------------- | ----------------------- | ------------------------------------------------------------------------------------ |
| `appium.url`                                    | `http://127.0.0.1:4723` | Appium server                                                                        |
| `appium.autoStart`                              | `false`                 | `true`: the framework starts/stops Appium itself (log in `target/appium-server.log`) |
| `timeout.explicit`                              | `15`                    | seconds each action/verification waits                                               |
| `driver.reuseBetweenScenarios`                  | `false`                 | `true`: keep one session for the whole run (faster, less isolated)                   |
| `screenshot.onFailure` / `pageSource.onFailure` | `true`                  | failure evidence in `evidence.dir` and the report                                    |
| `capability.noReset`                            | `false`                 | `true` keeps app data between sessions                                               |
| `capability.enforceAppInstall`                  | `true`                  | installs `capability.app` even when the device has the same version                  |

> `.properties` files do not support comments at the end of a line: `key=value # note` makes
> `value # note` the value. Put comments on their own line.

---

## 6. Troubleshooting

| Message                                                                                              | Fix                                                                                                                                                                                                                                                                                                                                          |
| ---------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Appium server is not reachable at ...`                                                              | Start `appium`, or set `appium.autoStart=true`.                                                                                                                                                                                                                                                                                              |
| `App file not found: .../apps/x.apk`                                                                 | Put the app there or fix `android.capability.app`.                                                                                                                                                                                                                                                                                           |
| `Appium could not start the android session`                                                         | Is the emulator/phone running? Check `adb devices`.                                                                                                                                                                                                                                                                                          |
| `X is not an element of LoginPage. Elements: ...`                                                    | Typo, or the element is on another page: switch with `I use "..." page` or use `Page.KEY`.                                                                                                                                                                                                                                                   |
| `... has no locator value yet`                                                                       | Fill in that constant in the page class.                                                                                                                                                                                                                                                                                                     |
| `Page 'X' not found ... Available pages: ...`                                                        | Check the class name / `@Page`, and `pages.package` in `project.properties`.                                                                                                                                                                                                                                                                 |
| Scenario starts on the wrong screen                                                                  | With `noReset=true` the app resumes where it was. Add `android.capability.forceAppLaunch=true` and `android.capability.shouldTerminateApp=true`, or keep `noReset=false`.                                                                                                                                                                    |
| The app behaves like an older build (old screens, "No connection")                                   | Appium keeps an installed app of the same version unless `capability.enforceAppInstall=true` (the default). If you turned it off, run `adb install -r` with the new build or `adb uninstall <package>`.                                                                                                                                      |
| `Could not find artifact com.automation:framework-core`                                              | Add `-am` to the Maven command.                                                                                                                                                                                                                                                                                                              |
| `accessibilityId locators only work on android, ios; add .web(...)`                                  | Use `Locator.testId(...)`, or add `.web(Locator.css(...))` to that constant.                                                                                                                                                                                                                                                                 |
| `'I open "..."' only works on web` (also `I press`, focus, back/forward)                             | Tag that scenario (e.g. `@web`) and run it only with `-Dplatform=web`.                                                                                                                                                                                                                                                                       |
| `'/login' is relative, but web.baseUrl is not set`                                                   | Set `web.baseUrl` in `project.properties` or `-Dweb.baseUrl=...`.                                                                                                                                                                                                                                                                            |
| `Could not start chrome ... Chrome instance exited`                                                  | Run Chrome yourself to see why. Ubuntu 23.10+ blocks the sandbox of a Chrome that Selenium downloaded ("No usable sandbox!"): install Google Chrome from its `.deb`, or add `web.arguments=--no-sandbox` to `config/local.properties`. In Docker as root, `--no-sandbox` is needed too.                                                      |
| `Could not start firefox ... binary is not a Firefox executable` or `Failed to read marionette port` | Ubuntu's Firefox is a snap: `/usr/bin/firefox` is only a launcher script, and the snap cannot read the profile geckodriver puts in `/tmp`. Run with `SE_BROWSER_PATH=/snap/firefox/current/usr/lib/firefox/firefox` and `TMPDIR=$HOME/snap/firefox/common/tmp` (create that folder first), or install Firefox from Mozilla's `.deb`/tarball. |
| `Could not start chrome ... Selenium Manager` / download errors                                      | The first run downloads the driver/browser into `~/.cache/selenium`: it needs internet access (or a proxy). Offline, install the browser and driver yourself or use `web.remoteUrl`.                                                                                                                                                         |

Start an Android emulator without Android Studio:
`$ANDROID_HOME/emulator/emulator -list-avds`, then `$ANDROID_HOME/emulator/emulator -avd <name>`.

---

## 7. How it works

```
.feature ──► generic steps (framework-core/steps) ──► ElementRef: "KEY" → current page's Locator
                                                          │
             PageRegistry: scans pages.package ◄──────────┘
                                                          ▼
             ElementActions (wait + tap/type) ──► DriverManager (one session per thread)
                                                          ▲
             FrameworkConfig (6 layers) ──► DriverFactory ─┬─► CapabilityBuilder + AppiumServerManager ──► Appium ──► device
                                                           └─► WebOptionsBuilder ──► Selenium ──► browser
```

| Package (`framework-core`) | Responsibility                                                                                  |
| -------------------------- | ----------------------------------------------------------------------------------------------- |
| `config`                   | layered configuration, repo-root detection, platform (android, ios, web)                        |
| `driver`                   | Appium capabilities and server, browser options, per-thread driver                              |
| `pages`                    | `Locator`, page discovery, current page, element resolution                                     |
| `actions`                  | waiting, tap, type, visibility, key presses, focus                                              |
| `data`                     | `${...}` test data                                                                              |
| `steps`, `hooks`           | Gherkin steps (incl. web `I open`, back/forward, keys); session start/stop and failure evidence |

Framework unit tests: `mvn test -pl framework-core`.
