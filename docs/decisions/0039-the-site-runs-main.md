# 0039. The one server is the production site and runs `main`

- **Status:** Accepted
- **Date:** 2026-12-24
- **Deciders:** @akifdundar (deployment owner, WBS-16.7)
- **Amends:** [0025](0025-staging-on-azure.md) ("Production is decided with WBS-16.7"; its bought
  domain for production)

## Context

The Project Plan promises that production runs the main branch (D-05, WBS-16.7) and that the demo
runs on production (D-06). Until now only `develop` was deployed, to the staging server. ADR 0025
left two ways open: the same server also serves `main`, or a second one is made. The codebase
deadline is 2026-12-25. A second server needs its own database, secrets, catalogue and Google
sign-in origin, and costs about as much again every month.

## Decision

- **The existing server is the production site.** The deploy workflow runs on a push to `main`
  and no longer on a push to `develop`. The address, the database and the accounts stay.
- **There is no separate staging.** Changes are tried in the dev container and by CI, reach
  `develop` as before, and go live with a reviewed `develop` → `main` PR.
- **Names stay:** the host name, the `staging` GitHub environment and the `STAGING_*` settings.
  Renaming them changes the address that installed apps use and gains nothing.
- **The `staging` environment accepts only `main`.** Allow `main` before the first deploy from it,
  then remove `develop`.
- **The weekly dependency audit checks `main`**, the code that is deployed.

## Consequences

- WBS-16.7 is met by its own rule: the main branch runs in production.
- `main` holds the current code, also for someone who opens the repository.
- A mistake that CI does not find is first seen on the live site. The way back is the older image
  (`docs/deployment.md`, "How it works").
- **No bought domain.** The site keeps Azure's free name, so the residuals of ADR 0025 stay:
  e-mail comes from the project's Gmail account, and the name must be given up in order
  (SEC-OPS-13). The refresh cookie no longer depends on it (ADR 0034).
- The demo accounts are on the live site (SEC-OPS-11). Their password stays inside the team.

## Alternatives considered

- **A second server for production:** keeps a place to try changes, but needs a second database,
  secrets and catalogue one day before the deadline, and about USD 14 a month more.
- **No production, and a change of the plan:** least work, but it breaks a promise of D-05 and
  D-06 that this decision keeps without a new server.
- **Deploy both branches to the server:** each deploy would replace the other's version.
