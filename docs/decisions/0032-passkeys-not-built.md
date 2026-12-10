# 0032. Passkeys are not built in this release

- **Status:** Accepted (Emre decided on 2026-12-08; Ysk18 confirmed as Product Owner on 2026-12-09)
- **Date:** 2026-12-08
- **Deciders:** @eemreyazc (identity owner), @Ysk18 (Product Owner: the scope of FR-01.16)
- **Amends:** [0013](0013-authentication-and-sessions.md) (only its "log in with … a passkey"
  and "Passkeys … are an optional extra"); the rest of 0013 stays
- **Design:** identity auth spec, section 31; `docs/security.md` SEC-68

## Context

ADR 0013 added passkeys (WebAuthn, `webauthn-rs`) as an optional extra on top of the Project
Plan: log in with a passkey, added from the account settings, on the web first and in the app
once the project has a domain. The requirements list them as FR-01.16 with priority **Could**
(UC-01.2 A2, UC-01.5 A3). The design draws them: the passkey button and
`.passkey-not-recognised` on W-AUTH-02, the passkey row and `.google-only-no-passkeys` on
W-ACCOUNT-01, and the Passkeys screen W-ACCOUNT-03.

Work on them started on 2026-12-06 (`feat/identity-auth-passkey`). Two days before the feature
freeze (2026-12-10) it was still a web-only draft. Passkeys in the app also need more than
code:

- a fixed Android signing key and `/.well-known/assetlinks.json` on the project's host;
- a paid Apple developer account for iOS;
- the project domain, because a passkey is bound to its host.

## Decision

1. **Passkeys are not part of this release.** FR-01.16 (Could) is not met; no route, table,
   screen or test for them is built. Draft PR #187 is closed, but the branch
   `feat/identity-auth-passkey` stays on GitHub as the starting point if they come back.
2. **Sign-in methods are e-mail + password and Google**, on the web and in the app. Every other
   part of 0013 (tokens, sessions, verification, limits) is unchanged.
3. **The design keeps its passkey frames.** They show what FR-01.16 would look like. The screen
   map, the copy table and the open questions mark them "not built (ADR 0032)". The build
   leaves them out: the web shows neither the passkey button nor the Passkeys row, and the app
   never had them.
4. **`Me.passkey_count` stays in the contract and is always `0`.** Removing it would change the
   contract and both generated clients after the freeze for no user-visible gain.
5. **The requirements stay as they are.** FR-01.16 is a Could; this record and SEC-68 say it is
   not met in this release.

## Consequences

- A phished or reused password is not countered by a passkey. SEC-68 is an accepted risk. What
  stands instead:
  - strong passwords (SEC-60);
  - sign-in rate limits (SEC-61);
  - a password change or reset ends the other sessions (SEC-64);
  - Google sign-in, where the user's Google account can have its own two-factor login.
- The passkey parts of the domain checklist in ADR 0014 (item 2's RP ID, item 3's "mobile
  passkeys") and of ADR 0025's host name note no longer apply. The `.well-known` files are
  still needed for deep links.
- The spec sections about passkeys (D2, the `passkeys` and `webauthn_challenges` tables, the
  passkey routes, the "passkey login" rate limit) describe a feature that is not built;
  section 31 of the spec says so.

## Alternatives considered

- **Finish passkeys on the web only before the freeze:** possible, but it would take the last
  two days that the team's reviews and the acceptance runs need. Passkeys on the web alone would
  also leave the app without them.
- **Remove the passkey frames from the design:** the design would then match the build exactly,
  but it would lose the drawn answer to FR-01.16. A "not built" note keeps both.
