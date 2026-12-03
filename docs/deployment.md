# Deployment (staging and production)

Owner: @akifdundar (WBS-16.2 CI/CD & staging, WBS-16.7 production). Architecture: one VM runs
Caddy, the API and the web app; PostgreSQL and file storage are on Supabase (ADR 0004,
`docs/architecture.md`).

## Status

**Staging is ready to deploy but has no server yet.** WBS-16.2 was due on 2026-11-16; the images,
the server stack and the deploy workflow are in the repository, and only the VM is missing
(issue #65). Until it exists, pull requests are tested only by CI, and every push to `develop`
still builds and pushes the images.

## How it works

```
push to develop ──► .github/workflows/deploy.yml
                      ├─ image api  (infra/docker/api.Dockerfile)  ─┐
                      ├─ image web  (infra/docker/web.Dockerfile)  ─┴─► ghcr.io/ysk18/duslertiyatrosu/{api,web}
                      └─ staging (only when STAGING_HOST is set): copy infra/deploy/compose.yaml,
                         docker compose pull + up -d, then GET https://<host>/api/health

VM /opt/solaris:  web (Caddy: TLS, the React app, /api and /ws ──► api:3000)  +  api (Rust)
                  .env holds the settings and secrets; the database is on Supabase
```

- **`api` image:** the server plus `catalog_import` and `grant_admin`; migrations run at
  startup. Built on distroless (no shell, package manager or system tools), runs as uid 65532,
  port 3000, not published on the host.
- **`web` image:** Caddy with the built web app and `infra/caddy/Caddyfile`. Caddy gets the
  Let's Encrypt certificate for `SITE_ADDRESS`, redirects HTTP to HTTPS, sets security headers,
  overwrites `X-Real-IP` (ADR 0015) and drops `ticket` from logged URLs (SEC-80).
- **Images are tagged** `develop` and `sha-<commit>`; a deploy uses the commit tag, so a
  rollback is `IMAGE_TAG=sha-<older commit> docker compose up -d` on the server.
- **Pull requests** that change the images or the workflow build them without pushing.

## Setting up the server (once)

1. **VM:** Ubuntu 24.04 LTS (or Debian 12), about 1 GB of memory, ports 22, 80 and 443 open.
   Point a DNS name at it (or use the provider's own name, for example
   `<label>.westeurope.cloudapp.azure.com`).
2. **Docker:** install Docker Engine with the Compose plugin
   (<https://docs.docker.com/engine/install/>). Create a `deploy` user in the `docker` group,
   and `sudo install -d -o deploy /opt/solaris`.
3. **Settings:** copy `infra/deploy/.env.example` to `/opt/solaris/.env`, fill it in and
   `chmod 600` it. It never goes into the repository.
4. **Deploy key:** make a new SSH key pair only for GitHub Actions
   (`ssh-keygen -t ed25519 -f solaris-deploy -N ''`) and add the public key to
   `~deploy/.ssh/authorized_keys`.
5. **GitHub** (repository settings; the `staging` environment, with "Deployment branches"
   limited to `develop`, so no other branch can deploy):
   - variables `STAGING_HOST` (the DNS name) and `STAGING_USER` (`deploy`);
   - secrets `STAGING_SSH_KEY` (the private key) and `STAGING_KNOWN_HOSTS` (the output of
     `ssh-keyscan -t ed25519 <host>`, so the workflow refuses a different server).
6. **First deploy:** run the Deploy workflow (Actions → Deploy → Run workflow) and check
   `https://<host>/api/health`.
7. **First catalogue:** on the server,
   `docker compose run --rm api catalog_import` (needs `TMDB_ACCESS_TOKEN` in `.env`), and
   `docker compose run --rm api grant_admin <email>` for the first Admin (ADR 0021).
8. **Check the client address:** after logging in once, the API log must show your own IP,
   not `172.30.0.1`. If it shows the Docker gateway, Docker's userland proxy is in the way (for
   example on IPv6): set `"userland-proxy": false` in `/etc/docker/daemon.json`, restart Docker,
   and check again. Otherwise every visitor shares one rate limit (ADR 0015).
9. **Before the address is shared:** a per-IP rate limit on the public catalogue routes
   (SEC-CAT-03, added with the film API in #76).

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
4. **Photo storage:** a private Storage bucket for profile photos (issue #52), **and** the API
   wired to it (`ProfileService::with_photo_store` in `services/api`). Without that, `profile`
   keeps photos in the API's memory (`MemoryPhotoStore`): they are lost at every restart or
   deploy, and each active user can hold up to about 50 MB of memory until the hourly sweep
   (SEC-PROF-06, #99). Do not open staging with the memory store.
5. **Secrets** in GitHub Actions secrets and the server environment only, never in the
   repository: `DATABASE_URL`, `TMDB_ACCESS_TOKEN` (TMDB's API Read Access Token), the storage
   keys, `JWT_SECRET`, `SMTP_URL`, `MAIL_FROM` (identity auth spec, section 14).
   `GOOGLE_CLIENT_IDS` is not a secret (see "Google sign-in" below); it sits in the same `.env`.
6. **Backups:** a scheduled `pg_dump` of the Supabase database to storage outside Supabase
   (risk R-01, SEC-OPS-03). The free plan has no automatic backups.
7. **Deploy pipeline:** done in the repository (`.github/workflows/deploy.yml`, "How it works"
   above); it starts deploying once `STAGING_HOST` and the secrets are set. Production (`main`,
   WBS-16.7) reuses it with its own environment.
8. **First catalogue:** run `yarn catalog:import` against the staging database once.
9. **No demo seed:** never run `yarn db:seed` or `yarn db:reset` against staging or production.
   The seeded accounts, admins included, share a public password; `scripts/db-seed.sh` refuses
   any host but a local one unless `SEED_ANY_DATABASE=yes` is set (SEC-OPS-07). Create the
   first admin with `yarn admin:grant` instead.
10. **Update `docs/security.md`:** move SEC-42, SEC-OPS-01, SEC-OPS-02 and SEC-OPS-03 to `in force` with
    the date they were checked.

## Google sign-in

Google sign-in needs no secret: the clients get an ID token from Google and the API checks it
against Google's public keys (identity auth spec, sections 8.3 and 27). The OAuth **client
secret is never used**: do not put it in a variable, a file or a prompt.

- **API:** `GOOGLE_CLIENT_IDS` = the web id and the iOS id, comma-separated (the values are in
  `infra/deploy/.env.example` and `.devcontainer/compose.yaml`). Unset or empty: the Google
  routes answer `404` and the API logs a warning at startup.
- **Web:** the web client id is built into the bundle from `apps/web/env.public.json`
  (`VITE_GOOGLE_CLIENT_ID`). A `VITE_GOOGLE_CLIENT_ID` set in the build environment wins; an
  empty one hides the Google buttons.
- **Google Cloud console** (OAuth client "Web"): add the staging and production origins
  (`https://<SITE_ADDRESS>`) to **Authorized JavaScript origins** before opening the site; today
  only `http://localhost:8080` and `http://localhost` are there. The consent screen asks only for
  `openid`, `email` and `profile`.
- **Android:** the app sends the web id as `serverClientId` (Credential Manager), so tokens from
  Android carry the web id. Google still needs an **Android OAuth client** with the package name
  and the SHA-1 of the signing key in the same project, or the picker fails; it is not created
  yet (PR of auth-google). Its id goes nowhere in the code.
- **iOS:** the iOS id and its reversed URL scheme are in `apps/mobile/ios/Runner/Info.plist`.
- **Content-Security-Policy:** when the web gets a CSP (authz-hardening), it must allow
  `https://accounts.google.com/gsi/client` (script), `https://accounts.google.com/gsi/` (frame,
  connect) and `https://accounts.google.com/gsi/style` (style), and the
  `Cross-Origin-Opener-Policy` must be `same-origin-allow-popups` or absent, or the Google
  button stops working.

## Image scan

The image job scans both images with Trivy before it pushes them (SEC-OPS-05): a HIGH or
CRITICAL vulnerability that has a fix stops the deploy. Ignored findings, each with its reason
and the date it was checked, are in `.trivyignore`. Findings without a fix are reported in the
job log only; on 2026-11-22 that was a denial of service in the JWK parsing of Caddy's ACME
client (go-jose), which only the certificate authority could trigger. The base images
(`caddy:2-alpine`, `distroless/cc-debian12`) are pulled fresh on every build, so their fixes
arrive with the next push to `develop`.

## Dependency audit

`.github/workflows/audit.yml` (SEC-50) runs `cargo audit` and `yarn npm audit` on every pull
request, on pushes to `develop` and `main`, and weekly. Rust dependencies and the JS
dependencies that ship to users must be clean; a finding in JS development tools is reported
but does not fail the run. Ignored Rust advisories, each with its reason, are in
`.cargo/audit.toml`.
