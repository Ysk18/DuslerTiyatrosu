# 0001. One monorepo

- **Status:** Accepted
- **Date:** 2026-10-17 (confirmed 2026-11-05)
- **Deciders:** team

## Context

Six students build a web app, a mobile app, a Rust backend and a database in about nine weeks.
Each member owns features end to end (backend, web and mobile parts), so most features touch
every part at once.

## Decision

Everything lives in one repository (`Ysk18/DuslerTiyatrosu`): `apps/web`, `apps/mobile`,
`services/api`, `crates/*`, `db/`, `contracts/`, `packages/*`. Yarn workspaces for JavaScript,
a Cargo workspace for Rust.

## Consequences

- A feature (migration + API + web + mobile) is one PR and one CI run.
- The API contract and generated client types change in the same commit as the backend.
- One dev environment, one CI pipeline, one place to look.
- Ownership is expressed with `.github/CODEOWNERS` and per-folder `CLAUDE.md` files instead of
  repository permissions.

## Alternatives considered

- **One repository per app / service** (analysed for 15 repositories): 4–5 PRs per feature with
  ordered merges, a separately versioned contract package, duplicated tooling. No benefit at
  this team size.
