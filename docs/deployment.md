# Deployment (staging and production)

Owner: @akifdundar (WBS-16.2 CI/CD & staging, WBS-16.7 production). Architecture: one VM runs
Caddy, the API and the web app; PostgreSQL and file storage are on Supabase (ADR 0004,
`docs/architecture.md`).

## Status

**Staging is not set up yet.** WBS-16.2 was due on 2026-11-16 and waits for the decision on
where the VM runs. Until staging exists, pull requests are tested only by CI.

## Choosing the host

The VM must:

- accept HTTPS (ports 80 and 443) from outside the campus network, for the web and mobile apps;
- keep WebSocket connections open for minutes (chat, Movie Nights, `/ws`);
- reach Supabase's PostgreSQL pooler, Supabase Storage, TMDB and an SMTP server (ADR 0014);
- run Docker, with an administrator account for us;
- serve the project's domain with TLS (ADR 0013, ADR 0014);
- stay up until the codebase deadline (2026-12-25) and the demo.

The choice gets an ADR once it is made.

## Checklist for staging

Do these while setting staging up; each one has a row in `docs/security.md`.

1. **Supabase project** with PostgreSQL 17. `DATABASE_URL` is the **Session pooler** string with
   `sslmode=require`, so the connection is always encrypted (SEC-OPS-01).
2. **Data API off** (Project Settings → Data API), and `REVOKE ALL` on every area schema from the
   `anon` and `authenticated` roles (SEC-42). Do this in the setup, not in a migration: these
   roles do not exist in the local database.
3. **A database role for the API** that owns the area schemas, instead of Supabase's `postgres`
   role (SEC-OPS-02).
4. **Storage bucket** for profile photos (private; see issue #52).
5. **Secrets** in GitHub Actions secrets and the server environment only, never in the
   repository: `DATABASE_URL`, `TMDB_ACCESS_TOKEN` (TMDB's API Read Access Token, once #62 is
   merged; until then `TMDB_API_KEY`), the storage keys, `JWT_SECRET`, `SMTP_URL`, `MAIL_FROM`,
   `GOOGLE_CLIENT_IDS` (identity auth spec, section 14).
6. **Backups:** a scheduled `pg_dump` of the Supabase database to storage outside Supabase
   (risk R-01, SEC-OPS-03). The free plan has no automatic backups.
7. **Deploy pipeline:** GitHub Actions builds the images and deploys `develop` to staging (and
   `main` to production in WBS-16.7).
8. **First catalogue:** run `yarn catalog:import` against the staging database once.
9. **No demo seed:** never run `yarn db:seed` or `yarn db:reset` against staging or production.
   The seeded accounts, admins included, share a public password; `scripts/db-seed.sh` refuses
   any host but a local one unless `SEED_ANY_DATABASE=yes` is set (SEC-OPS-07). Create the
   first admin with `yarn admin:grant` instead.
10. **Update `docs/security.md`:** move SEC-42, SEC-OPS-01, SEC-OPS-02 and SEC-OPS-03 to `in force` with
    the date they were checked.

## Dependency audit

`.github/workflows/audit.yml` (SEC-50) runs `cargo audit` and `yarn npm audit` on every pull
request, on pushes to `develop` and `main`, and weekly. Rust dependencies and the JS
dependencies that ship to users must be clean; a finding in JS development tools is reported
but does not fail the run. Ignored Rust advisories, each with its reason, are in
`.cargo/audit.toml`.
