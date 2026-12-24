# Architecture Decision Records

One file per decision that changes how the project is built. Each record says what we decided,
why, and what we gave up. Read them before proposing to change something they cover.

| #                                                                | Decision                                                                        | Status                                                                       |
| ---------------------------------------------------------------- | ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| [0001](0001-monorepo.md)                                         | One monorepo for web, mobile, backend and database                              | Accepted                                                                     |
| [0002](0002-rust-axum-backend.md)                                | Backend in Rust with Axum and sqlx                                              | Accepted                                                                     |
| [0003](0003-modular-monolith.md)                                 | Modular monolith: one crate per area, no microservices                          | Accepted, extended by 0017                                                   |
| [0004](0004-supabase.md)                                         | Supabase as managed PostgreSQL and Storage only                                 | Accepted                                                                     |
| [0005](0005-openapi-contract.md)                                 | OpenAPI as the API contract, clients generated                                  | Accepted                                                                     |
| [0006](0006-dev-container.md)                                    | One dev container environment for every OS                                      | Accepted                                                                     |
| [0007](0007-web-stack.md)                                        | Web: React, Vite, TypeScript, Tailwind, Motion                                  | Accepted                                                                     |
| [0008](0008-flutter-mobile.md)                                   | Mobile app in Flutter                                                           | Accepted                                                                     |
| [0009](0009-git-workflow.md)                                     | develop/main branches, Conventional Commits, squash merge                       | Superseded by 0011 (merge method), amended by 0012                           |
| [0010](0010-kernel-conventions.md)                               | Ids, errors and roles in the shared kernel                                      | Accepted, amended by 0016                                                    |
| [0011](0011-merge-commits.md)                                    | PRs are merged with a merge commit, not squash or rebase                        | Accepted                                                                     |
| [0012](0012-task-branches.md)                                    | Task branches with part branches; task PRs wait for review                      | Accepted                                                                     |
| [0013](0013-authentication-and-sessions.md)                      | Own auth: JWT + rotating refresh, verified e-mail, Google (passkeys: 0032)      | Accepted, amended by 0021, 0027, 0032 and 0037                               |
| [0014](0014-email-delivery.md)                                   | E-mail over SMTP: Mailpit in dev, Gmail then Resend                             | Accepted (passkey items: see 0032)                                           |
| [0015](0015-rate-limiting-and-client-ip.md)                      | Keyed in-memory rate limits; client IP from trusted Caddy only                  | Accepted, amended by 0021, 0035 and 0038                                     |
| [0016](0016-closed-kernel.md)                                    | Kernel changes need an ADR (events and ids stay free)                           | Accepted                                                                     |
| [0017](0017-same-layer-ports.md)                                 | Same-layer crates talk through ports and adapters in `services/api`             | Accepted                                                                     |
| [0018](0018-web-unit-tests.md)                                   | Unit tests for web code with Vitest, jsdom and Testing Library                  | Proposed, amended by 0024                                                    |
| [0019](0019-design-handoff.md)                                   | The design lives in `design/`: one token source, frozen screen IDs              | Proposed, partly superseded by 0029                                          |
| [0020](0020-account-deletion.md)                                 | Deleting an account removes the user row at once (CASCADE, name snapshots)      | Accepted, amended by 0023 and 0036                                           |
| [0021](0021-auth-additions.md)                                   | First Admin binary, web hand-off code, privacy additions, shared limiter        | Accepted, amended by 0036                                                    |
| [0022](0022-json-body-extractor.md)                              | Request bodies use `kernel::JsonBody` (rejections in the error contract)        | Accepted                                                                     |
| [0023](0023-account-deletion-steps.md)                           | Account deletion runs other areas' steps in its transaction (chat ownership)    | Accepted                                                                     |
| [0024](0024-acceptance-tests.md)                                 | Acceptance tests with Cucumber, Selenium and Appium in `tests/acceptance/`      | Proposed                                                                     |
| [0025](0025-staging-on-azure.md)                                 | Staging on a pay-as-you-go Azure VM                                             | Accepted, amended by 0031 and 0039 (passkeys: 0032)                          |
| [0026](0026-admin-statistics-port.md)                            | Admin statistics through an identity port that each area implements             | Proposed                                                                     |
| [0027](0027-link-google-without-password.md)                     | Connecting Google asks for no password; every link sends a notice e-mail        | Accepted, amended by 0037 and 0038                                           |
| [0028](0028-limits-for-every-request.md)                         | Limits for every request (per-IP budget, JSON body, timeout); CSP and COOP      | Accepted, amends 0015, partly amended by 0030; CSP amended 2026-12-22 (#432) |
| [0029](0029-design-source-in-the-repository.md)                  | The repository's copy of the design is the source; frames are edited here       | Accepted, supersedes part of 0019                                            |
| [0030](0030-longer-time-limit-for-uploads.md)                    | Uploads get 120 s instead of the 30 s request limit (`UPLOAD_ROUTES`)           | Accepted, amends part of 0028                                                |
| [0031](0031-staging-size-and-region.md)                          | Staging VM in Sweden Central on 1 GiB; the API's own database role              | Proposed, amends 0025, partly amended by 0033                                |
| [0032](0032-passkeys-not-built.md)                               | Passkeys are not built in this release (FR-01.16, a Could, is not met)          | Accepted, amends 0013                                                        |
| [0033](0033-separate-role-for-migrations.md)                     | The migrations have their own database role; the API only reads and writes rows | Proposed, amends part of 0031                                                |
| [0034](0034-host-locked-refresh-cookie.md)                       | The web refresh cookie is `__Host-solaris_refresh` with `Path=/` (SR-51)        | Accepted, amends 0013                                                        |
| [0035](0035-identity-limits-count-failures.md)                   | Identity limits count failures, per e-mail and address (SR-10, SR-07)           | Accepted, amends 0015                                                        |
| [0036](0036-handoff-sessions-and-deletion-cooling-off.md)        | App-bound hand-off sessions; no account switch; 30-day hold after deletion      | Accepted, amends 0020 and 0021                                               |
| [0037](0037-staff-role-confirmation-and-verify-with-password.md) | Staff role changes and e-mail verification need the password (SR-08, SR-04)     | Accepted, amends 0013 and 0027, amended by 0038                              |
| [0038](0038-undo-an-unwanted-google-link.md)                     | Reset removes the Google link; Disconnect ends other sessions (SR-01)           | Accepted, amends 0015, 0027 and 0037                                         |
| [0039](0039-the-site-runs-main.md)                               | The one server is the production site and runs `main` (WBS-16.7)                | Accepted, amends 0025                                                        |

## Writing a new record

1. Copy `0000-template.md` to the next number with a short slug.
2. Keep it to one page: context, decision, consequences, alternatives.
3. Add it to the table above in the same PR as the change it describes.
4. To reverse a decision, write a new record and set the old one's status to
   `Superseded by NNNN`. Do not rewrite history in an accepted record.
