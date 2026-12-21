# 0033. The web refresh cookie is locked to the host

- **Status:** Accepted
- **Date:** 2026-12-21
- **Deciders:** @eemreyazc (identity owner)
- **Amends:** [0013](0013-authentication-and-sessions.md) (only the cookie in "Transport"); the
  rest of 0013 stays
- **Finding:** SR-51 of the 2026-12 security review (#304); `docs/security.md` SEC-100

## Context

ADR 0013 keeps the web's refresh token in an `HttpOnly; Secure; SameSite=Strict;
Path=/api/auth` cookie named `solaris_refresh`, with an `Origin` check on refresh and logout.

Staging runs on Azure's free name `solaris-staging.swedencentral.cloudapp.azure.com` (ADR 0025,
0031). `cloudapp.azure.com` is not on the Public Suffix List, so browsers treat every Azure
customer's `*.cloudapp.azure.com` host as the same site as ours. Such a host can set a cookie
named `solaris_refresh` with `Domain=azure.com` and a longer path. The browser then sends it
before ours, and the victim's next refresh signs them in to the attacker's account (login CSRF)
or, with many such cookies, pushes ours out. `SameSite=Strict` does not help between sibling
hosts, and the `Origin` check passes, because our own page makes the request.

## Decision

1. The cookie is **`__Host-solaris_refresh`**: `HttpOnly; Secure; SameSite=Strict; Path=/;
Max-Age=2592000`, without `Domain`. Browsers accept a `__Host-` cookie only from the host
   itself, only with `Secure` and `Path=/`, and never with `Domain`, so no other host can plant or
   shadow it.
2. **`Path=/` is required by the prefix.** The browser now sends the cookie with every request
   to the site, but the server reads it only in refresh, logout and the suspension notice, each
   with the `Origin` check (SEC-100). Caddy does not log cookies (`log_credentials` stays off) and
   the API logs only method and path.
3. **The old name is not read.** A cookie named `solaris_refresh` is exactly what a sibling host
   can plant, so reading it as a fallback would keep the hole open. Web sessions made before the
   change end once: those users log in again.

## Consequences

- The planting in SR-51 is closed on staging and on any host name we share with others.
- The cookie travels with every request to the site, which adds about 70 bytes per request.
- Old `solaris_refresh` cookies stay in browsers until they expire (30 days) or the user logs
  out: logout and account deletion also expire the old name. Nothing reads them.
- Production still needs a bought domain (ADR 0014, ADR 0025): the prefix fixes the cookie, not
  the shared site for other purposes.

## Alternatives considered

- **`__Secure-` prefix with `Path=/api/auth`:** it requires `Secure` but still allows `Domain`, so
  a sibling host could still set it.
- **Read both names during a transition:** keeps the planting possible for as long as it lasts.
- **Wait for a bought domain:** leaves staging open until then, and the domain is not bought yet.
