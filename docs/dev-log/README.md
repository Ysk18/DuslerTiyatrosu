# Development log

Short notes from working sessions, newest first: what changed in the setup, what went wrong
and how it was fixed. The goal is that nobody (human or Claude) has to rediscover the same
problem. Write an entry when a session changes the repository's setup or uncovers a pitfall.

File name: `YYYY-MM-DD-<topic>.md`. Keep each entry under a page; link PRs.

| Date       | Entry                                                                                                                   |
| ---------- | ----------------------------------------------------------------------------------------------------------------------- |
| 2026-12-24 | [The web app was a black page after a deploy](2026-12-24-black-page-after-a-deploy.md)                                  |
| 2026-12-18 | [Several worktrees with one cargo target dir: a red test passed](2026-12-18-worktree-target-dir.md)                     |
| 2026-12-16 | [The rebuilt frontend in the live acceptance run](2026-12-16-frontend-rebuild-live-run.md)                              |
| 2026-12-16 | [Two checkouts sharing one `target/` ran a stale test binary](2026-12-16-shared-target-dir.md)                          |
| 2026-12-16 | [Backend gaps: one round to give the design what the API lacks](2026-12-16-backend-gaps.md)                             |
| 2026-12-15 | [Mobile foundation: visual tests, splash and icon generators](2026-12-15-mobile-foundation.md)                          |
| 2026-12-09 | [The first staging catalogue import: deadlocks and a full pooler](2026-12-09-staging-catalog-import.md)                 |
| 2026-12-06 | [Editing the design pages by hand](2026-12-06-design-hand-edits.md)                                                     |
| 2026-12-06 | [Uploads get 120 s instead of the 30 s request limit](2026-12-06-upload-time-limit.md)                                  |
| 2026-12-03 | [Identity web: log in, sign up, recovery and account settings](2026-12-03-identity-auth-web.md)                         |
| 2026-12-03 | [Identity admin web: the admin screens on a stack of open PRs](2026-12-03-identity-admin-web.md)                        |
| 2026-12-03 | [Identity admin API: a shared router tree and a shared generated client](2026-12-03-identity-admin-api.md)              |
| 2026-12-03 | [Privacy, blocking and reporting in the app](2026-12-03-identity-authz-mobile.md)                                       |
| 2026-12-03 | [Sign in with Google](2026-12-03-identity-auth-google.md)                                                               |
| 2026-12-03 | [Identity web: privacy, blocking and reporting](2026-12-03-identity-authz-web.md)                                       |
| 2026-12-03 | [Identity in the app: log in, sign up, recovery and account settings](2026-12-03-identity-auth-mobile.md)               |
| 2026-12-03 | [Request limits, the CSP and the hand-off fix: pitfalls](2026-12-03-authz-hardening.md)                                 |
| 2026-12-03 | [Parallel sessions on one Windows laptop: reserved ports, Docker, a full disk](2026-12-03-windows-ports-docker-disk.md) |
| 2026-12-03 | [Identity web: log in, sign up, recovery and account settings](2026-12-03-identity-auth-web.md)                         |
| 2026-11-28 | [Parallel `#[sqlx::test]` tests waited 30 s for a connection](2026-11-28-sqlx-test-pool-starvation.md)                  |
| 2026-11-26 | [Acceptance tests: the UI automation framework in `tests/acceptance/`](2026-11-26-acceptance-tests.md)                  |
| 2026-11-25 | [Identity: country setting and account deletion steps](2026-11-25-identity-country-and-deletion-steps.md)               |
| 2026-11-25 | [CI ran out of disk space in the Rust job](2026-11-25-ci-disk-space.md)                                                 |
| 2026-11-22 | [Chat backend: a reference cycle through moderation sources](2026-11-22-chat-backend-source-cycle.md)                   |
| 2026-11-19 | [Moderation queue](2026-11-19-moderation-queue.md)                                                                      |
| 2026-11-19 | [Identity auth core](2026-11-19-identity-auth-core.md)                                                                  |
| 2026-11-19 | [The Flutter app shell](2026-11-19-flutter-shell.md)                                                                    |
| 2026-11-19 | [Identity auth recovery](2026-11-19-identity-auth-recovery.md)                                                          |
| 2026-11-15 | [The design hand-off](2026-11-15-design-handoff.md)                                                                     |
| 2026-11-14 | [Recommender scalable engine](2026-11-14-recommender-scalable-engine.md)                                                |
| 2026-11-08 | [Dev container volume clone failed on macOS](2026-11-08-devcontainer-volume-mount.md)                                   |
| 2026-11-07 | [Identity authentication design](2026-11-07-identity-auth-design.md)                                                    |
| 2026-11-06 | [Aligning the repository with the Project Plan](2026-11-06-plan-alignment.md)                                           |
| 2026-10-17 | [Repository bootstrap](2026-10-17-repository-bootstrap.md)                                                              |
