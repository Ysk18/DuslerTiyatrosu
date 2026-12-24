# Deployment (staging and production)

Owner: @akifdundar (WBS-16.2 CI/CD & staging, WBS-16.7 production). Architecture: one VM runs
Caddy, the API and the web app; PostgreSQL and file storage are on Supabase (ADR 0004,
`docs/architecture.md`).

## Status

**One server, and it runs `main` (ADR 0039).** What this document calls staging is also the
production site: a push to `main` deploys it, a push to `develop` does not. There is no second
server to try a change on; the dev container and CI are the places for that. The server, the
GitHub environment and the `STAGING_*` settings keep their names. It was created on 2026-12-07 as
`solaris-staging.swedencentral.cloudapp.azure.com` (ADR 0025, ADR 0031), with the Supabase
project `solaris-staging` in Stockholm.

## How it works

```
push to main ─────► .github/workflows/deploy.yml
                      ├─ image api  (infra/docker/api.Dockerfile)  ─┐
                      ├─ image web  (infra/docker/web.Dockerfile)  ─┴─► ghcr.io/ysk18/duslertiyatrosu/{api,web}
                      └─ staging (only when STAGING_HOST is set): copy infra/deploy/compose.yaml,
                         docker compose pull, run migrate, up -d, then GET https://<host>/api/health

VM /opt/solaris:  web (Caddy: TLS, the React app, /api and /ws ──► api:3000)  +  api (Rust)
                  .env holds the settings and secrets; the database is on Supabase
                  .env.migrate holds the migrations' own database login (ADR 0033)
```

- **`api` image:** the server plus `catalog_import`, `grant_admin`, `staging_demo_seed` and `migrate`,
  which the deploy runs before it starts the new version ("Database roles" below). Built on distroless (no shell, package manager or system tools), runs as uid 65532,
  port 3000, not published on the host.
- **`web` image:** Caddy with the built web app and `infra/caddy/Caddyfile`. Caddy gets the
  Let's Encrypt certificate for `SITE_ADDRESS`, redirects HTTP to HTTPS, sets security headers
  (a Content-Security-Policy and COOP among them, "Content security policy" below), overwrites
  `X-Real-IP` (ADR 0015) and drops `ticket` from logged URLs (SEC-80).
- **Images are tagged** `main` and `sha-<commit>`; a deploy uses the commit tag, so a
  rollback is `IMAGE_TAG=sha-<older commit> docker compose up -d` on the server, without
  `migrate`: an older version starts on a newer schema. For one from before ADR 0033, see
  "Database roles".
- **Only `main` pushes images and deploys.** Pull requests that change the images or the
  workflow, and the workflow started by hand on another branch, build and scan without pushing.
- **Before a `develop` → `main` PR** start the Deploy workflow by hand on `develop` (Actions →
  Deploy → Run workflow). Other pull requests do not build the images, so this is where a broken
  image or a new Trivy finding shows up before the release.

## Setting up the server (once)

1. **Keys:** make a new SSH key pair only for GitHub Actions, outside the repository
   (`ssh-keygen -t ed25519 -f solaris-deploy -N '' -C solaris-deploy`; in Windows PowerShell
   write `-N '""'`, or it asks for a passphrase). Your own key
   (`~/.ssh/id_ed25519.pub`) is for the admin account; the script refuses the same key twice.
2. **VM:** run the script in **Azure Cloud Shell** (portal → the `>_` button → Bash), which
   is already logged in and has the Azure CLI; on Windows, PowerShell cannot run it, and Git
   Bash can change the Linux paths it sends. Upload `solaris-deploy.pub` and your own public
   key there (Manage files → Upload), `git clone` the repository, choose the paying
   subscription (`az account set --subscription <name>`), then from the repository root:

   ```sh
   DNS_LABEL=solaris-staging DEPLOY_KEY=~/solaris-deploy.pub ADMIN_KEY=~/my-key.pub infra/azure/create-vm.sh
   ```

   Paste it as one line: settings on a line of their own do not reach the script.
   It creates the resource group `solaris-staging` with the VM (`Standard_B2ts_v2`, Ubuntu
   24.04), a static IP named `<DNS_LABEL>.<region>.cloudapp.azure.com` and a firewall with
   only 22, 80 and 443 open. On first boot `infra/azure/cloud-init.yaml` installs Docker and
   Compose, creates the `deploy` user (in the `docker` group, no sudo, the deploy key only) and
   `/opt/solaris`, turns SSH passwords and root login off, turns Docker's userland proxy off
   (step 8) and sets nightly security updates. The script waits for that and prints the
   GitHub values of step 5. `LOCATION` (default `swedencentral`) should be the Azure region
   nearest the Supabase project; other settings are at the top of the script. Before creating
   anything it checks that the size can be used in that region on this subscription. A new
   subscription does not get every size everywhere: list what it may use with
   `az vm list-skus --location <region> --resource-type virtualMachines -o table` (a
   `NotAvailableForSubscription` restriction rules the size out). Even an allowed size can fail
   with `AllocationFailed` when Azure has no free capacity; the message names sizes to try. If
   it stops halfway, delete what it made with `az group delete --name solaris-staging` and run
   it again.

3. **Settings:** log in as the admin (`ssh solaris-admin@<host>`), create the file with
   `sudo install -m 600 -o deploy -g deploy /dev/null /opt/solaris/.env`, and fill it in from
   `infra/deploy/.env.example` with `sudoedit /opt/solaris/.env`. It never goes into the
   repository, and `SMTP_URL` must use port 465 or 587: Azure blocks outgoing port 25.
4. **Deploy key:** done in steps 1 and 2; the public half is in
   `~deploy/.ssh/authorized_keys`. Keep the private half only in the `STAGING_SSH_KEY` secret
   and delete the local copy after step 5.
5. **GitHub** (repository settings; the `staging` environment, with "Deployment branches"
   limited to `main`, so no other branch can deploy):
   - variables `STAGING_HOST` (the DNS name) and `STAGING_USER` (`deploy`);
   - secrets `STAGING_SSH_KEY` (the private key) and `STAGING_KNOWN_HOSTS` (the line the
     script prints, so the workflow refuses a different server; the script reads the host key
     through Azure, not with `ssh-keyscan` over the network).
6. **First deploy:** run the Deploy workflow (Actions → Deploy → Run workflow) and check
   `https://<host>/api/health`.
7. **First catalogue:** as the admin. The admin is not in the `docker` group and
   `/opt/solaris` belongs to `deploy` and is closed to others, so every command takes `sudo`,
   and even the `cd` runs inside it. Use the image tag that is running: the deploy pulls only
   `sha-<commit>` and logs out of GHCR, so no other tag is on the server, and every
   `docker compose` command stops when `IMAGE_TAG` is missing.

   ```sh
   tag=$(sudo docker inspect --format '{{.Config.Image}}' solaris-api-1 | cut -d: -f2)
   sudo env IMAGE_TAG="${tag:?solaris-api-1 is not running}" sh -c \
     'cd /opt/solaris && docker compose run -d --name solaris-import api catalog_import'
   sudo docker logs -f solaris-import
   ```

   The import takes an hour or more. It runs in the background, so a dropped SSH session does
   not stop it; `Ctrl+C` only stops following the log. It ends with a line
   `films: …, details: …, details failed: …, people: …`; then remove the container with
   `sudo docker rm solaris-import`. To stop it early: `sudo docker stop solaris-import`, then
   `sudo docker rm solaris-import` too, or the next run's `--name` is already in use.
   It is safe to run again; it updates what is there.

   Then make the first Admin (ADR 0021) with an e-mail that has signed up and been verified:

   ```sh
   sudo env IMAGE_TAG="${tag:?solaris-api-1 is not running}" sh -c \
     'cd /opt/solaris && docker compose run --rm api grant_admin <email>'
   ```

   `catalog_import` needs `TMDB_ACCESS_TOKEN` in `.env`.

   **If a hostile Admin has demoted all the others** (SEC-ID-33), the same command brings an Admin
   back; set `tag` again as at the start of this step. Use the verified e-mail of an account that is
   not suspended: `grant_admin` refuses a suspended one, and the hostile Admin may have suspended
   the former Admins. The restored Admin then, in the admin panel, first changes the hostile
   Admin's role to User (and that of any Admin they made; the history on each user's page shows
   who made it), then lifts the suspensions and gives the other roles back (10 role changes an
   hour).

8. **Check the client address:** after logging in once, the API log
   (`sudo docker logs solaris-api-1`) must show your own IP,
   not `172.30.0.1`. If it shows the Docker gateway, Docker's userland proxy is in the way (for
   example on IPv6):
   check that `/etc/docker/daemon.json` has `"userland-proxy": false` (cloud-init writes it),
   restart Docker, and check again. Otherwise every visitor shares one rate limit (ADR 0015).
9. **Before the address is shared:** check that the request limits fit the audience ("Request
   limits" below). Everyone behind one address, a campus network or the demo room, shares one
   budget. Also open the site once in a browser and look at the console for blocked content
   ("Content security policy" below).

## The host

Azure, paid as you go (ADR 0025). The VM must:

- accept HTTPS (ports 80 and 443) from outside the campus network, for the web and mobile apps;
- keep WebSocket connections open for minutes (chat, Movie Nights, `/ws`);
- reach Supabase's PostgreSQL pooler, Supabase Storage, TMDB and an SMTP server (ADR 0014);
- run Docker, with an administrator account for us;
- serve a host name with TLS (ADR 0013, ADR 0014): Azure's own name for staging (ADR 0025);
- stay up until the codebase deadline (2026-12-25) and the demo.

**Cost:** about USD 14 a month (`Standard_B2ts_v2`, the IP and the disk; prices in ADR
0031). The VM costs money every hour it exists, whether anyone uses it or not.

- **Budget alert:** in the Azure portal, Cost Management → Budgets → Add, on the subscription:
  USD 50 a month, with e-mail alerts at 80 % and 100 % to the subscription owner. A budget only
  warns; it does not stop anything.
- **Changing the size:** `az vm resize -g solaris-staging -n solaris-staging --size <size>`
  (the VM restarts; the IP, the host key and the certificates stay).
- **After the demo:** follow [Taking staging down](#taking-staging-down); do not only delete the
  resource group.

### Taking staging down

Deleting the server frees its host name, and any Azure customer can then take
`solaris-staging.swedencentral.cloudapp.azure.com`, get a valid certificate for it and receive
what still trusts it: logins of old app builds and Google sign-ins (SEC-OPS-13). So the trust
goes first, in this order:

1. **Google Cloud console:** remove `https://<staging host>` from the authorized JavaScript
   origins of the web client.
2. **Test apps:** ask everyone who installed a staging build to uninstall it, and delete the
   shared APK. The host name is built into it and the app cannot be told a new one.
3. **GitHub:** disable the deploy workflow's staging job, or a later push to `main` fails or
   reaches the new owner of the name. Then delete the secrets of the `staging` environment.
4. **Secrets:** make the ones in `/opt/solaris/.env` and `.env.migrate` worthless: both database roles' passwords, the
   `S3_*` keys, the SMTP password and the TMDB token. `DEMO_PASSWORD` and `JWT_SECRET` must not be
   used again anywhere.
5. **Server:** `az group delete --name solaris-staging` deletes the VM, the disk and the IP, and
   the cost stops. Supabase is not affected; delete or pause its project separately.

To stop paying for the VM but keep the name, deallocate it (`az vm deallocate`) and keep the IP
(about USD 3.65 a month) and the disk. Do this while test apps may still be installed.

For the next server, production above all, use a bought domain. Azure can also put a hash in the
name that other tenants cannot take (`az network public-ip create --dns-name-scope TenantReuse`,
a preview feature); `az vm create` has no such option, so `infra/azure/create-vm.sh` would have to
create the IP first.

## Checklist for staging

Do these while setting staging up; each one has a row in `docs/security.md`.

1. **Supabase project** with PostgreSQL 17, in the region nearest the VM (Stockholm,
   eu-north-1, for `swedencentral`). `DATABASE_URL` is the **Session pooler** string with
   `sslmode=require`. The programs of the API image go further for every database that is not
   local: they connect only when the server shows a valid certificate for its host name
   (`verify-full`), whatever the URL says. Supabase's root certificate is in the binary
   (`services/api/certs/`, valid until April 2031), so nothing is set up for it (SEC-OPS-01).
2. **Data API off** (Project Settings → Data API), and `REVOKE ALL` on every area schema from the
   `anon` and `authenticated` roles (SEC-42). Do this in the setup, not in a migration: these
   roles do not exist in the local database. The SQL is in "Database roles" below,
   after the first deploy.
3. **Two database roles** instead of Supabase's `postgres`: one for the migrations, one for the API
   (SEC-OPS-02): "Database roles" below, before the first deploy.
4. **Photo storage:** a private Storage bucket for profile photos (issue #52), and its S3
   connection in `.env`: `S3_ENDPOINT` (`https://<project-ref>.storage.supabase.co/storage/v1/s3`),
   `S3_REGION`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`. Without
   them the API does not start on a server: only a site on localhost keeps photos in memory
   (`MemoryPhotoStore`), where they are lost at every restart and each active user can hold up
   to about 50 MB until the hourly sweep (SEC-PROF-06, #99).
5. **Secrets** in GitHub Actions secrets and the server environment only, never in the
   repository: `DATABASE_URL`, `MIGRATION_DATABASE_URL`, `TMDB_ACCESS_TOKEN` (TMDB's API Read Access Token), the storage
   keys (`S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`), `JWT_SECRET`, `SMTP_URL`, `MAIL_FROM` (identity auth spec, section 14).
   `GOOGLE_CLIENT_IDS` is not a secret (see "Google sign-in" below); it sits in the same `.env`.
6. **Backups:** a scheduled `pg_dump` of the Supabase database to storage outside Supabase
   (risk R-01, SEC-OPS-03). The free plan has no automatic backups.
7. **Deploy pipeline:** done in the repository (`.github/workflows/deploy.yml`, "How it works"
   above); it starts deploying once `STAGING_HOST` and the secrets are set. The same server is
   production and runs `main` (WBS-16.7, ADR 0039).
8. **First catalogue:** run `yarn catalog:import` against the staging database once.
9. **No demo seed:** never run `yarn db:seed` or `yarn db:reset` against staging or production.
   The seeded accounts, admins included, share a public password; `scripts/db-seed.sh` refuses
   any host but a local one unless `SEED_ANY_DATABASE=yes` is set (SEC-OPS-07). Create the
   first admin with `yarn admin:grant` instead. For demo accounts on staging, see the next step.
10. **Demo accounts (staging only, WBS-17.4):** after the first catalogue and the first Admin,
    load the seed's 31 demo users (ada … gizem, demo01–demo24) with their ratings, diary and
    watchlist, and a password the team chooses (SEC-OPS-11). No seeded staff account is made;
    deniz's blue tick and gizem's suspension name the real Admin. Keep `DEMO_PASSWORD` as the
    `staging` environment secret and share it inside the team only, never in the repository, an
    issue, a PR or an AI tool. On the server, type the password without echo, then run:

    ```sh
    tag=$(sudo docker inspect --format '{{.Config.Image}}' solaris-api-1 | cut -d: -f2)
    read -rs DEMO_PASSWORD && export DEMO_PASSWORD
    sudo --preserve-env=DEMO_PASSWORD env IMAGE_TAG="${tag:?solaris-api-1 is not running}" sh -c \
      'cd /opt/solaris && docker compose run --rm -e DEMO_PASSWORD api staging_demo_seed <admin email>'
    unset DEMO_PASSWORD
    ```

    It refuses unless `SITE_ADDRESS` is the staging host (`staging_demo::STAGING_HOST`), so it runs on no other server. A film the
    demo ratings use but the catalogue lacks stops the run and changes nothing. To rotate a
    leaked password, run it again with a new one: it changes only the password and ends the demo
    accounts' sessions. A live connection (`/ws`) already open stays until it reconnects; the
    REST requests stop at once. A demo account given a staff role on staging is rotated too and
    named in a warning: demote it after the demo. If someone on staging already has one of the
    31 usernames (for example `deniz` or `demo05`), the run stops with "demo users (010 ...)" and
    changes nothing: rename or delete that account first.

11. **Update `docs/security.md`:** move SEC-42, SEC-OPS-01, SEC-OPS-02 and SEC-OPS-03 to `in force` with
    the date they were checked.

## Database roles

Two roles, neither of them Supabase's `postgres` (SEC-OPS-02, ADR 0033):

| Role               | Used by                              | May                            | Its URL is in                                          |
| ------------------ | ------------------------------------ | ------------------------------ | ------------------------------------------------------ |
| `solaris_migrator` | the `migrate` step of a deploy, only | own and change schemas, tables | `/opt/solaris/.env.migrate` (`MIGRATION_DATABASE_URL`) |
| `solaris_api`      | the running API, operator commands   | read and write rows            | `/opt/solaris/.env` (`DATABASE_URL`)                   |

Never put the migrator's URL in `.env`: the API gets that whole file. The SQL is in
`infra/deploy/database/`; run it in the Supabase SQL Editor, which runs as `postgres`.

**A password for a role:** make it with `openssl rand -hex 32` (letters and digits only, so it needs
no escaping in the URL), run `ALTER ROLE <role> PASSWORD '<password>';`, then delete the query from
the SQL Editor: it holds the password. The URL is the Session pooler string from Connect, with the
user changed to `<role>.<project ref>`, that password, and `?sslmode=require` at the end.

**The migrations' file**, as the admin on the server:

```sh
sudo install -m 600 -o deploy -g deploy /dev/null /opt/solaris/.env.migrate
sudoedit /opt/solaris/.env.migrate   # one line: MIGRATION_DATABASE_URL=postgres://...
```

**A new server, before the first deploy:** run `new.sql`, set both passwords, and fill in
`DATABASE_URL` and `.env.migrate`.

**A server set up with one role (staging, once).** The site stays up. Do steps 1 to 3 when the pull
request that brings ADR 0033 is approved and ready, and merge nothing else into `develop` before
step 4. If another merge with a migration did get in between, run `split-1-before.sql` again:

1. Run `split-1-before.sql`. The running API keeps working and can still restart.
2. Set a password for `solaris_migrator`. `solaris_api` keeps its own; `.env` does not change.
3. Make `.env.migrate`. Without it the deploy stops before it touches the running version.
4. Merge, and wait until the deploy has succeeded.
5. Run `split-2-after.sql`. Only now does `solaris_api` lose its extra rights.
6. Restart the API once (`sudo docker restart solaris-api-1`) and open `/api/health`: it proves
   that the API starts with the rights it has left.

To go back to an image from before ADR 0033, run `GRANT solaris_migrator TO solaris_api;` first:
those versions migrate when they start.

**After the first deploy** (the migrations have created the schemas), take every right on them away
from Supabase's `anon` and `authenticated` roles, then check:

```sql
REVOKE ALL ON SCHEMA identity, catalog, profile, moderation, recommender, notification, chat,
  screenings, solaris_api FROM anon, authenticated;
REVOKE ALL ON ALL TABLES IN SCHEMA identity, catalog, profile, moderation, recommender,
  notification, chat, screenings, solaris_api FROM anon, authenticated;

-- Every row: owner solaris_migrator, all three columns false.
SELECT n.nspname, n.nspowner::regrole AS owner,
       has_schema_privilege('anon', n.oid, 'USAGE') AS anon,
       has_schema_privilege('authenticated', n.oid, 'USAGE') AS authenticated,
       has_schema_privilege('solaris_api', n.oid, 'CREATE') AS api_may_create
FROM pg_namespace n
WHERE n.nspname IN ('identity', 'catalog', 'profile', 'moderation', 'recommender',
                    'notification', 'chat', 'screenings', 'solaris_api')
ORDER BY 1;

-- No row: solaris_api owns no table either.
SELECT oid::regclass FROM pg_class WHERE relowner = 'solaris_api'::regrole;

-- solaris_api._sqlx_migrations, not public._sqlx_migrations.
SELECT to_regclass('solaris_api._sqlx_migrations'), to_regclass('public._sqlx_migrations');
```

## Request limits

`services/api/src/limits.rs` limits every request to `/api` and `/ws`, on top of each route's
own limit (ADR 0028, SEC-OPS-09, SEC-OPS-10). The defaults need no setting. To change one, add
it to `/opt/solaris/.env`:

| Variable                    | Default | What                                                                                                                    |
| --------------------------- | ------- | ----------------------------------------------------------------------------------------------------------------------- |
| `API_RATE_LIMIT_PER_MINUTE` | 1200    | Requests a minute per client IP (an IPv6 client: per /64), `/api` and `/ws` together. Over it: `429` with `Retry-After` |
| `API_MAX_BODY_BYTES`        | 65536   | Largest request body. Over it: `413 payload_too_large`. The photo upload keeps its own 5 MB                             |
| `API_REQUEST_TIMEOUT_SECS`  | 30      | Longest time a request may take, body included (photo upload: 120 s). Over it: `503 timeout`                            |

An empty value keeps the default; anything but a whole number above 0 stops the API at start.
The budget counts the visitor's address only when Caddy's `X-Real-IP` is trusted
(`TRUSTED_PROXIES`, step 8): if it shows the Docker gateway, every visitor shares one budget.

## Content security policy

The production Caddyfile sends a `Content-Security-Policy` and
`Cross-Origin-Opener-Policy: same-origin-allow-popups` (ADR 0028, SEC-OPS-06):

- **The web app** may load only its own files. The exceptions are Google Identity Services
  (`https://accounts.google.com/gsi/client`, frames and requests under `/gsi/`, the
  `/gsi/style` stylesheet), TMDB images (`https://image.tmdb.org`), `blob:` and `data:` images
  (the photo crop; Google's logo) and its own WebSocket. Inline styles are allowed for Google's
  button (ADR 0028, amended for #432); no inline script, no `eval`, no framing. Profile photos
  come from the API, so they need no storage host.
- **`/api/docs`** (Swagger UI) has its own policy: the pinned `swagger-ui-dist` files on
  unpkg and its one inline script, allowed by its SHA-256.
- **Checking it:** `scripts/check-caddy-headers.sh apps/web/dist` (after
  `yarn workspace @solaris/web build`) runs Caddy's image with the Caddyfile and
  `SITE_ADDRESS=:80` and checks every header. It also fails on inline script or style in the
  built HTML, and on a docs hash that no longer matches `services/api/src/openapi.rs`. CI runs
  it in the web job.
- **Adding an external host** (an image CDN, a script, an API the browser calls): add it to
  the matching directive in `infra/caddy/Caddyfile` and to the expectations in the check
  script, in the same PR. Development has no CSP (`Caddyfile.dev`: Vite's hot reload injects
  inline scripts), so a missing host shows up only on staging, as a console error.
- **Google sign-in:** the staging and production origins must also be added to the web OAuth
  client in Google Cloud ([Google sign-in](#google-sign-in)).

## Browser cache

A deploy replaces the web app's files, and the file names in `/assets` change with their content.
So that no browser starts an old page whose files are gone, the production Caddyfile sends:

- `Cache-Control: no-cache` with the page and the other files outside `/assets`: the browser asks
  every time and gets a `304` when its copy is still current;
- `public, max-age=31536000, immutable` with the files in `/assets`;
- `404` with `no-store` for a file that is no longer in `/assets`, never `index.html`.

`scripts/check-caddy-headers.sh` checks these too.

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
- **Google Cloud console** (OAuth client "Web"): add a server's origin
  (`https://<SITE_ADDRESS>`) to **Authorized JavaScript origins** before opening the site.
  `http://localhost:8080`, `http://localhost` and the staging origin are there. The consent
  screen asks only for `openid`, `email` and `profile`. All environments share this client: a
  Google token from one of them is valid on the others, which is an accepted risk (SR-30,
  SEC-ID-31).
- **Android:** the app sends the web id as `serverClientId` (Credential Manager), so tokens from
  Android carry the web id. Google still needs an **Android OAuth client** with the package name
  and the SHA-1 of the signing key in the same project, or the picker fails; it is not created
  yet (PR of auth-google). Its id goes nowhere in the code.
- **iOS:** the iOS id and its reversed URL scheme are in `apps/mobile/ios/Runner/Info.plist`.
- **Content-Security-Policy:** the production policy already allows Google Identity Services
  and sends `Cross-Origin-Opener-Policy: same-origin-allow-popups` (ADR 0028,
  [Content security policy](#content-security-policy)). Keep both if the policy changes, or the
  Google button stops working.

## Image scan

The image job scans both images with Trivy before it pushes them (SEC-OPS-05): a HIGH or
CRITICAL vulnerability that has a fix stops the deploy. Ignored findings, each with its reason
and the date it was checked, are in `.trivyignore`. Findings without a fix are reported in the
job log only; on 2026-11-22 that was a denial of service in the JWK parsing of Caddy's ACME
client (go-jose), which only the certificate authority could trigger. The base images
(`caddy:<CADDY_VERSION>-alpine`, `distroless/cc-debian12`) are pulled fresh on every build, and
the web image runs `apk upgrade` on every run (the workflow passes a new `APK_UPGRADE_RUN`, so
the layer cache cannot replay an older upgrade), so their fixes arrive with the next push to
`main`. When the released Caddy binary carries a fixed vulnerability in Go or a Go module,
`infra/docker/web.Dockerfile` rebuilds the same release with `xcaddy` and the fixed versions;
bump `CADDY_VERSION` and drop the rebuild once a Caddy release has them.

## Dependency audit

`.github/workflows/audit.yml` (SEC-50) runs `cargo audit`, `yarn npm audit` and Google's
OSV-Scanner on the Flutter app's `apps/mobile/pubspec.lock` on every pull request, on pushes to
`develop` and `main`, and weekly. Rust dependencies, the JS dependencies that ship to users and
every Dart package must be clean. A finding in JS development tools is reported but does not
fail the run. Ignored Rust advisories, each with its reason, are in `.cargo/audit.toml`. Dart
ones would go to `apps/mobile/osv-scanner.toml`.
