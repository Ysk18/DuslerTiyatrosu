# The rebuilt frontend in the live acceptance run

The first live Selenium run of the web app rebuilt from `design/` (local branch
`feat/frontend-rebuild`, plan Task 11). Unit tests, lint and the acceptance dry run were green; the
live run still found these.

## Pitfalls

- **`login_per_ip` (10 a minute) stops a full run.** The suite logs in once or more per scenario,
  back to back from one address, so after the first minute the logins answer `429` and the
  scenarios wait for Home in vain. Run the suite through a proxy that gives each
  `POST /api/auth/*` its own `X-Real-IP` (the API trusts it from `TRUSTED_PROXIES`), or run the
  features in smaller groups. The limit is right for users; do not raise it for tests.
- **A reload asked the API before the startup refresh answered.** Requests went without the token
  and pages kept the guest's answer: a blocker still saw the cinema they had just blocked, an owner
  saw their own cinema as a visitor's. `api()` now waits for a startup refresh that is answering
  (not for one that only waits to try again, UI-159).
- **A sticky column is a stacking context.** The sidebar's sticky column had no z-index, so the
  settings navigation (also sticky, later in the page) painted over the account menu that opens
  from the sidebar's foot: "Log out" looked clickable but the click hit the navigation. The column
  now has the top bar's `z-30`.
- **A test id on a visually hidden radio cannot be tapped.** Selenium only taps what is shown; the
  report reasons put their id on the `sr-only` input. Put the id on the visible label.
- **Screens that changed with the design need their page objects changed too.** The landing page
  and the settings have no top-bar search, the lobby shows lists as a section, `?tab=lists` is the
  Lists page, "Report list" is in the list's ⋯ menu and Delete in its editor, Home ticket ids are
  `W-HOME-01.ticket.<id>`. The dry run and `keycheck.py` cannot see these; only the live run does.
- **Appium tested an older build on the emulator.** Every login on Android showed "No connection"
  and no request reached the proxy, though `nc 10.0.2.2 <port>` worked from `adb shell`. The app
  was fine (installed by hand it logs in): every debug build is version `0.1.0+1`, and Appium skips
  installing `capability.app` when that version is already on the device
  (`There is no need to install/upgrade` in `target/appium-server.log`), so the run drove a build
  left from an earlier session, whose API address had no server. `capability.enforceAppInstall=true`
  is now a framework default. On a setup without it, `adb install -r` the new build before the run.
- **Appium's hideKeyboard closed a bottom sheet on Android.** It sends Escape before Back, and
  Flutter closes a modal bottom sheet or dialog on Escape (`DismissIntent`): the delete-account
  sheet was gone when the scenario tapped Delete. The framework now presses Back while the keyboard
  is shown (the keyboard takes it); iOS keeps Appium's hideKeyboard.
- **Rows below the screen are not in the app's tree.** The rebuilt screens are taller, so rows that
  used to fit (the For you hint, the lower Privacy rows) were "not visible". Scroll to them with the
  new step `I scroll to "KEY"` before tapping or checking them.
- **The live connection announces the end before the API answers.** After "Log out of all devices"
  or deleting the account, the WebSocket's `4001` arrived first and the app treated its own ending
  as an expired session (Log in with "You've been logged out"; Log in instead of Welcome after
  deleting). These calls go through `SessionController.endWith`, which takes such an expiry as the
  ending asked for.
- **go_router never completes a replaced push.** `await context.push(...)` followed by a reload
  never reloads when the pushed screen is replaced with `pushReplacement` (joining or creating a
  room opens the room in place of the screen that offered it), so Rooms missed the new room after
  Back. Rooms now reloads whenever the router shows it again.
