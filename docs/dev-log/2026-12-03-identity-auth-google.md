# Sign in with Google on the API, the web and the app

**Where:** `crates/identity`, `apps/web`, `apps/mobile` (`feat/identity-auth-google`, T-01,
identity auth spec §8.3 and §27).

## What changed

- `POST /api/auth/google` signs in (or up) with a Google ID token; `POST` / `DELETE
/api/auth/google/link` connect and disconnect Google in the settings. A Google-only account
  confirms its deletion with a fresh Google ID token instead of its (public) username.
- Web: Google's own button (Google Identity Services) on Log in and Create account, W-AUTH-06
  "Pick your username" after a first Google sign-in, CONNECTED ACCOUNTS in Account. The web
  client id is committed in `apps/web/env.public.json`.
- App: `google_sign_in` 7.2 behind `GoogleAuth`, the same screens as the web, iOS ids in
  `Info.plist`.
- `GOOGLE_CLIENT_IDS` (web and iOS ids) is set in `.devcontainer/compose.yaml` and
  `infra/deploy/.env.example`. No client secret exists anywhere: nothing needs it.

- After the branch review: linking Google needs the password, and auto-link needs Google to be
  authoritative for the address (gmail.com, or a Workspace `hd` of the address's domain).

## Pitfalls

- **Yarn 4 cuts redirected output at 128 KiB.** `yarn api:generate` ran
  `cargo run --bin openapi > contracts/openapi.json`; once the contract passed 128 KiB the file
  ended mid-string (exactly 131 072 bytes) and every generator after it failed. Yarn's built-in
  shell, not cargo, does it (`yarn exec "head -c 200000 /dev/zero > f"` gives 131 072 bytes). The
  printer now writes the file named by its argument. Never redirect large output inside a
  `package.json` script.
- **Testing Google without Google.** The API tests sign their own ID tokens with an RSA key made
  at run time (`identity::testing::GoogleTestKeys`, feature `test-util`) and serve the JWKS with
  `wiremock`; nothing calls Google. Web tests replace `window.google.accounts.id` with
  `fakeGoogle()`; app tests give `FakeGoogle` to `TestApp.pump`.
- **Android tokens carry the web id.** `google_sign_in_android` 7.2.20 uses Credential Manager
  with `serverClientId` (the web id) and refuses to start without it, so the token's `aud` is the
  web id. The Android OAuth client (package + SHA-1) must still exist in the Google console, or
  the picker fails; it is not created yet.
- **GIS keeps one callback per page.** `GoogleButton` initialises GIS once per client id and
  sends the token to the button mounted last.
- **Long settings lists in widget tests.** A `ListView` builds only rows near the screen; the
  Account tests scroll to a row (`scrollUntilVisible`) before tapping it, since CONNECTED
  ACCOUNTS pushed Delete account out of the built range.

## Check by hand (no real Google sign-in in the dev container)

At `http://localhost:8080` with `yarn dev`: Log in shows "Sign in with Google" above "or with
e-mail"; a new Google account lands on "Pick your username", then Home; Account shows "Connected
· your Gmail" with Disconnect (disabled without a password); Disconnect, then Connect (no
password, ADR 0027) links Google again and Mailpit (`http://localhost:8025`) shows E-05 "Google
was connected to your Solaris account"; a non-Gmail address without Workspace does not open an
existing account; deleting a Google-only account asks for Google again.

## Link notice (2026-12-03, ADR 0027)

Emre decided that Connect Google asks for no password; every new link (manual or auto-link)
sends E-05 instead. Pitfalls of that session:

- **`yarn api:generate` skips the Dart client when Flutter is not on `PATH`** (it only prints a
  note). Run `scripts/api-generate-dart.sh` with `~/flutter/bin` on `PATH`, or the committed
  `GoogleLinkRequest` in `apps/mobile/lib/api/generated` stays stale until CI's Mobile job fails.
- **A removed request field is still accepted** unless the DTO refuses it: serde ignores
  unknown fields by default, so a client that still sent `password` got `204`.
  `GoogleLinkRequest` has `#[serde(deny_unknown_fields)]`; `JsonBody` turns that into `422`.
- **Do not edit a crate while its red test run is still compiling:** cargo may pick up the new
  source and the red evidence is lost. Draft the change outside the crate (or wait).
- **E-mail templates are not formatted:** `.prettierignore` covers
  `crates/identity/src/mail/templates/*.html` and `design/email/`, so the lint-staged hook leaves
  them byte-for-byte.
