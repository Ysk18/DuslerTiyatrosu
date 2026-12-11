# 0014. E-mail delivery over SMTP

- **Status:** Accepted; the passkey parts of the domain checklist (items 2 and 3) no longer
  apply: passkeys are not built ([0032](0032-passkeys-not-built.md))
- **Date:** 2026-11-07
- **Deciders:** @eemreyazc
- **Related:** [0013](0013-authentication-and-sessions.md) (mandatory e-mail verification)

## Context

Registration requires e-mail verification and password reset sends a link, so the API must send
e-mail from the first auth session on. The project has no domain yet; it will be bought at
deployment (WBS-16.2). Supabase's built-in mailer belongs to Supabase Auth, which we do not use
(ADR 0004), and is limited to a few test mails per hour. Free transactional providers differ in
quotas and most need a verified domain for good deliverability.

## Decision

- The API sends e-mail with **`lettre` over SMTP** behind an `identity::Mailer` trait. The
  provider is configuration only: `SMTP_URL` (secret in production) and `MAIL_FROM`.
- Mails are sent after the transaction commits, from a spawned task; failures are logged without
  links or tokens. Every mail has a plain-text body.
- **Development:** a Mailpit service (`axllent/mailpit`, pinned version) in
  `.devcontainer/compose.yaml`, no bind mount, inbox at http://localhost:8025;
  `SMTP_URL=smtp://mailpit:1025`.
- **Tests and CI:** an in-memory `Mailer` that keeps sent mails so tests can follow the link.
- **Staging before the domain:** a project Gmail account with an app password
  (`smtps://…@smtp.gmail.com:465`).
- **With the domain:** Resend over SMTP.
- E-mail verification is never bypassed in any environment.

### When the domain is bought (checklist)

1. Add the domain to Resend, publish its SPF, DKIM and DMARC records, switch `SMTP_URL` and
   `MAIL_FROM`.
2. Set `PUBLIC_BASE_URL` to the domain; passkey RP ID and origin follow from it.
3. Publish `/.well-known/apple-app-site-association` and `/.well-known/assetlinks.json` for
   mobile passkeys and deep links.

## Consequences

- Changing provider never touches code.
- Every developer sees mails locally without sending real ones; tests do not need a mail server.
- The Gmail sender looks less professional and is capped (~500/day), acceptable until the
  domain exists.
- The Gmail app password and later the Resend key are secrets (GitHub Actions secrets, server
  environment), set up by hand.

## Alternatives considered

- **Supabase Auth mails:** only available inside Supabase Auth; test-only rate limits.
- **A provider's HTTP API (Resend SDK):** slightly richer features, but ties code to one
  provider and needs a separate client for the dev mail catcher.
- **Brevo (300/day):** works, but adds branding on the free plan and still wants a domain.
- **Skipping verification until the domain exists:** saves little (password reset needs SMTP
  anyway) and would weaken Google account linking and risk shipping the bypass.
