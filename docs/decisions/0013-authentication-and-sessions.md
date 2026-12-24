# 0013. Authentication and sessions

- **Status:** Accepted, amended by [0021](0021-auth-additions.md),
  [0027](0027-link-google-without-password.md), [0032](0032-passkeys-not-built.md)
  (passkeys are not built), [0034](0034-host-locked-refresh-cookie.md) (the refresh cookie is
  `__Host-solaris_refresh` with `Path=/`) and
  [0037](0037-staff-role-confirmation-and-verify-with-password.md) (verifying an e-mail needs the
  account's password; staff role changes need the Admin's)
- **Date:** 2026-11-07
- **Deciders:** @eemreyazc (identity owner)
- **Design:** [`docs/superpowers/specs/2026-11-07-identity-auth-design.md`](../superpowers/specs/2026-11-07-identity-auth-design.md)

## Context

T-01 asks us to build registration, login, Google sign-in, password reset and access/refresh
tokens ourselves (ADR 0004 keeps Supabase to PostgreSQL and Storage). Every other area needs a
way to know who is calling, and the Security NFR asks for hashed passwords, short-lived access
tokens, rotating refresh tokens, server-side checks and rate limiting. Web and API share one
origin behind Caddy; the Flutter app talks to the same API. The security measures are part of
the final presentation.

## Decision

- **Accounts:** the e-mail address (citext) is the login name; `username` (citext, unique,
  changeable) is the public handle. Other areas reference users only by `UserId`.
- **Sign-in methods:** sign up with e-mail + password or with Google; log in with a password,
  Google or a passkey. Passkeys (WebAuthn, `webauthn-rs`) are an optional extra added from
  settings; there is no passkey-only sign-up. Passkeys are an addition to the Project Plan's
  scope.
- **Passwords:** 10–128 characters, no composition rules, `zxcvbn` score ≥ 3 with the e-mail and
  username as user inputs; argon2id with the `argon2` crate defaults (OWASP parameters).
- **E-mail verification is mandatory** before a password account can log in. Google sign-ups are
  verified by Google. Unverified accounts are deleted after 7 days. There is no bypass switch.
- **Access token:** JWT, HS256 (`JWT_SECRET`, ≥ 32 bytes), 15 minutes, claims `sub`, `sid`,
  `iat`, `exp`, `iss`, `aud`; no role in the token. Resolving it does one indexed query (session
  alive, suspension, current role), so logout, suspension and role changes act immediately.
- **Refresh token:** opaque 32 random bytes, stored as SHA-256, rotated on every use, strict reuse
  detection (any reuse revokes the session family), 30 days sliding, 90 days absolute per
  session. Logout revokes one session, "log out of all devices" all; a password reset revokes
  all, a password change all but the current one.
- **Transport:** web keeps the refresh token in an `HttpOnly; Secure; SameSite=Strict;
Path=/api/auth` cookie (plus an `Origin` check) and the access token in memory, sent as
  `Authorization: Bearer`. Mobile sends `X-Client: mobile` and gets both tokens in the JSON body.
- **Google:** the client obtains an ID token, the backend verifies it against Google's JWKS
  (`iss`, `aud`, `exp`, `email_verified`) and keys the identity by Google's `sub`. A Google
  sign-in with the e-mail of an existing verified account links to it automatically.
- **Password reset and verification links** carry a single-use, hashed token in the URL fragment
  (reset 30 minutes, verification 24 hours). No endpoint reveals whether an e-mail has an
  account.
- **Actor resolution:** `services/api` attaches an `ActorResolver` (implemented by `identity`) to
  every request; the kernel extractors `Actor` / `Option<Actor>` resolve the token only when a
  handler asks. Protected handlers declare `security(("bearer" = []))`, and a test calls every
  such route without a token and expects `401`.
- **WebSocket:** clients get a single-use, 30-second ticket from `POST /api/auth/ws-ticket` and
  connect with `/ws?ticket=…`; it is redeemed before the upgrade.
- **Privacy contract:** `identity::AccessPolicy` is the only implementation of block, privacy and
  suspension rules; privacy is per section (`Scope::{Profile, Diary, Reviews, Lists, Stats}`,
  `public` / `matches_only` / `private`), the stricter of section and profile wins. Hidden
  resources answer `404`.
- **Kernel:** `AppError` gains `EmailNotVerified` (403 `email_not_verified`), `AccountSuspended`
  (403 `account_suspended`) and `RateLimited { retry_after_secs }` (`Retry-After`); `ActorResolver`
  and the extractors are added; `Actor` gains `session: SessionId`; `DomainEvent` gains
  `SessionsRevoked { user, sessions }`. These are made once
  (ADR 0016).

## Consequences

- Other crates authenticate with one parameter (`actor: Actor`) and never parse tokens.
- Every authenticated request costs one indexed query; public routes cost nothing.
- Web clients must make refresh single-flight across tabs (Web Locks), mobile clients within the
  app, because strict rotation logs out a user whose two refreshes race.
- E-mail delivery is a prerequisite of registration (ADR 0014).
- Production passkeys and mobile deep links need the project domain (ADR 0014 checklist).
- `JWT_SECRET` must be protected; a leaked key lets an attacker mint tokens for sessions whose
  id they know.

## Alternatives considered

- **Supabase Auth:** less code, but T-01 is our graded work, authorization would still live in
  our API (two sources of truth for users and suspension), local development and `#[sqlx::test]`
  would need the Supabase stack, and its built-in mailer is limited to a few mails per hour.
- **Stateless JWT with the role inside:** no query per request, but suspension and role changes
  would take up to 15 minutes, against the rule that suspension is checked on every request.
- **Opaque access tokens:** equivalent security, but every malformed token reaches the database.
- **Both tokens in cookies:** CSRF protection on every mutating route and two authentication
  paths (cookie for web, bearer for mobile). **localStorage:** one XSS steals a 30-day token.
- **Refresh grace window:** fewer accidental logouts, more logic; strict rotation plus
  single-flight clients is enough for this project.
- **Soft verification (use the app before verifying):** smoother onboarding, but Google
  auto-linking and the "verified e-mail" assumption of other features would be weaker.
- **Extractor in identity with `FromRef` state, or explicit `authenticate()` calls:** the first
  spreads state plumbing into every crate, the second can be forgotten.
- **WebSocket token in the first frame or in the query string:** unauthenticated sockets, or a
  15-minute token in proxy logs.
