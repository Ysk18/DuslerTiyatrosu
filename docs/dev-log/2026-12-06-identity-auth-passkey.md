# Passkeys on the web (2026-12-06)

Task branch `feat/identity-auth-passkey` (T-01, FR-01.16), PR #187. Choices are in the identity
spec, section 31; the plan is `docs/superpowers/plans/2026-12-06-identity-auth-passkey.md`.

## What happened

- **webauthn-rs 0.6.2 needs no OpenSSL.** With `default-features = false` it builds on RustCrypto
  (`rsa` 0.10, `p256`), so the API image, `cargo audit` and CI need nothing new. Its state types
  are serialisable only with `danger-allow-state-serialisation`, which the database challenges
  need.
- **The tests play the browser.** `identity::testing::TestAuthenticator` (feature `test-util`)
  answers registration and login options with a P-256 key, "none" attestation and a real
  signature, so the service and HTTP tests run the whole ceremony without a browser. Its setters
  make a wrong origin, RP id, user handle, a missing user verification or a counter going back.
- **Free-form JSON in the contract.** `#[schema(value_type = Object)]` became
  `Record<string, never>` in the TypeScript types; `value_type = HashMap<String, Value>` gives
  `{ [key: string]: unknown }` and a `Map<String, Object?>` in Dart.
- **The design and `copy.md` disagreed** on the passkey texts. The web follows the frames;
  `copy.md` now has their wording (open question 38).

## Pitfalls

- **Passkeys need a host name.** WebAuthn refuses an IP address as RP id, so
  `PUBLIC_BASE_URL=http://127.0.0.1:8080` turns passkeys off (routes `404`, startup warning). Open
  the dev site at `http://localhost:8080` to try them.
- **A passkey belongs to its host.** Moving staging to another host name breaks every passkey made
  there (`docs/deployment.md`, Passkeys).
- **A ceremony failure must still use the challenge up.** The challenge is deleted outside the
  transaction that adds the passkey or starts the session; inside it, the rollback after a failed
  check would put the challenge back for a replay.
- **`AppError` has no `PartialEq`**, and its `Unauthorized` message is fixed by the kernel: tests
  compare with `matches!`, and "That passkey didn't work" is only the web's banner.
- **`FixedClock` and SQL fixtures.** `testing::suspend` writes the suspension at the database's
  `now()`, which can be later than the service's fixed clock; advance the clock after it.
- **A `*/` inside a TypeScript doc comment** (`/api/auth/passkeys/*/start`) ends the comment; the
  file then fails to parse with an unrelated-looking "Expected a semicolon".
- **Acceptance:** framework-core has no WebAuthn virtual authenticator, so the scenarios that add,
  use or remove a passkey are `@pending`; Chrome's `HasVirtualAuthenticator` would make them run.
