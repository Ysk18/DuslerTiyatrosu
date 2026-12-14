# Identity auth core (2026-11-19)

Session `auth-core` built WBS-1.1 on `feat/identity-auth-core` (parts `--design-sync` to
`--finish`, ADR 0012). Design: identity auth spec (synced on this date, section 21).

## Setup changes

- New environment variables: `JWT_SECRET`, `PUBLIC_BASE_URL`, `SMTP_URL`, `MAIL_FROM`,
  `TRUSTED_PROXIES` (dev values in `.devcontainer/compose.yaml`). The API refuses to start
  without them. Rebuild the dev container after pulling.
- Mailpit service in the dev container: every mail lands at http://localhost:8025.
- Caddy sets `X-Real-IP` on `/api/*` and `/ws`.
- Demo accounts in `db/seed/010_identity_users.sql` (password in the README).
- `yarn admin:grant <email>`: first Admin on a server database.

## Pitfalls found

- **New migrations were not picked up.** `sqlx::migrate!` and `#[sqlx::test]` embed
  `db/migrations` at compile time, and Cargo does not watch that folder. Fixed with a `build.rs`
  (`rerun-if-changed=../../db/migrations`) in `identity` and `services/api`. Other crates whose
  tests embed migrations (`catalog`, `moderation`) should add the same.
- **`citext` compared as `text`.** `WHERE email = $1` with a Rust `String` bind resolves to
  `text = text`, which is case-sensitive. Write `$1::citext`.
- **The request log contained query strings.** `TraceLayer`'s default span records the full URI,
  so `/ws?ticket=…` would have logged the ticket. The span now records the path only.
- **`tracing-test` and integration tests.** By default it captures only the test crate's own
  logs; use the `no-env-filter` feature to assert on another crate's log lines.
- **Host sessions without Docker.** On the WSL host, Docker Desktop must be running for the
  throwaway Postgres and Mailpit containers (`docker run … postgres:17-alpine`).
- **SMTP to a closed port hangs on WSL.** Connecting to `127.0.0.1:1` did not fail quickly; the
  outage test uses a fake server that answers `421`, and `SmtpMailer` has a 10-second timeout.
