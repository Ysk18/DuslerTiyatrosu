# DuslerTiyatrosu

Monorepo for the Solaris social film platform: web app, mobile app, Rust backend and database.

Solaris turns every profile into a small cinema. Users log and review films, keep a diary,
lists and a watchlist, get matched with people of similar taste ("film twins"), chat in rooms
and private messages, and plan Movie Nights and Film Events together. A React web app and a
Flutter app for iOS and Android share one Rust backend (a modular monolith on PostgreSQL); film
data comes from TMDB. BLG 411E Software Engineering course project.

## Development environment

Everyone develops inside the same Linux container, whatever their OS. You only need:

- [Docker Desktop](https://www.docker.com/products/docker-desktop/) (running)
- [VS Code](https://code.visualstudio.com/) with the
  [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers)
  extension

You do **not** need to install Rust, Node, Yarn or PostgreSQL on your machine.

### First setup

**0. Git credentials on your machine (once).** The repo is private and the dev container uses
the Git credentials of the machine VS Code runs on. GitHub does not accept your account
password for Git.

- **Windows:** install [Git for Windows](https://git-scm.com/download/win) (default options; it
  includes Git Credential Manager). Check it in PowerShell:
  `git ls-remote https://github.com/Ysk18/DuslerTiyatrosu.git develop` → a browser login opens
  once, then a commit hash is printed. Restart VS Code afterwards.
- **macOS:** `brew install gh`, then `gh auth login` and `gh auth setup-git`.
- **Linux / WSL:** same as macOS with your package manager, or any credential helper you
  already use.

**1. Open the project.** Start Docker Desktop, then pick one of these:

- **Windows / macOS (recommended):** in VS Code open the command palette (`Ctrl+Shift+P` /
  `Cmd+Shift+P`), run **Dev Containers: Clone Repository in Container Volume...**, paste
  `https://github.com/Ysk18/DuslerTiyatrosu.git` and choose the `develop` branch.
- **WSL / Linux:** clone inside WSL/Linux (not under `C:\` or `/mnt/c`), open the folder with
  `code .` (the status bar shows _WSL_ on Windows) and run **Dev Containers: Reopen in
  Container**.

The first build takes a few minutes. After that VS Code opens with a Linux terminal where Rust,
Node 22, Yarn, `psql`, `sqlx`, `gh` and `docker` are ready, and the recommended extensions are
installed. Run all `git`, `yarn` and `cargo` commands from this terminal.

> **Why a container volume?** The code lives inside Docker instead of on your Windows/macOS
> disk. File access from containers to the host disk is very slow on those systems; inside a
> volume, hot reload and Rust builds run at native Linux speed.

**2. Create your database:** `yarn db:reset`, then `yarn dev` and open http://localhost:8080.

### Troubleshooting

| Problem                                                      | Fix                                                                                                                                                                                                                               |
| ------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Clone asks for username / password                           | Step 0 is missing on the machine running VS Code. Set it up, then clean up as below.                                                                                                                                              |
| VS Code offers **Add Dev Container Configuration Files**     | A failed clone left an empty volume that VS Code keeps reusing. **Do not add files.** Close the window, delete the `DuslerTiyatrosu-develop-...` volume (Docker Desktop → Volumes, or `docker volume rm <name>`) and clone again. |
| A port is already in use                                     | A dev server is still running in another terminal. Stop it with `Ctrl+C` there.                                                                                                                                                   |
| Changes to `.devcontainer/` or `infra/caddy/` have no effect | Run **Dev Containers: Rebuild Container**. Your database is kept.                                                                                                                                                                 |

### Services

| Service    | Where                                                                                                     |
| ---------- | --------------------------------------------------------------------------------------------------------- |
| App entry  | http://localhost:8080 (Caddy reverse proxy: `/` → web, `/api` and `/ws` → API)                            |
| API docs   | http://localhost:8080/api/docs (Swagger UI), contract in `contracts/openapi.json`, guide in `docs/api.md` |
| PostgreSQL | `postgres:5432` from inside the container (Postgres 17, as on Supabase), user / password / db: `solaris`  |
| Mailpit    | http://localhost:8025: every e-mail the API sends in development (verification links, notices)            |

The database is your own local copy. Nothing you do there affects anyone else.

**Demo accounts** (from `yarn db:reset`, development only): `admin@solaris.test`,
`moderator@solaris.test`, `ada@solaris.test`, `baran@solaris.test`, `cem@solaris.test`,
`deniz@solaris.test`, `ece@solaris.test`, `firat@solaris.test`; password `solaris-demo-2026`.
`gizem@solaris.test` is suspended until lifted, so logging in with it shows the suspended screen.
Registering a new account sends a verification link to Mailpit (http://localhost:8025).
Connect with `psql "$DATABASE_URL"` or the PostgreSQL extension in VS Code.

## Commands

Run these in the VS Code terminal (inside the container).

| Command                            | What it does                                                                            |
| ---------------------------------- | --------------------------------------------------------------------------------------- |
| `yarn dev`                         | Start API and web with hot reload, open http://localhost:8080                           |
| `yarn db:reset`                    | Recreate your local database: all migrations, then `db/seed/*.sql`                      |
| `yarn db:migrate`                  | Apply new migrations only                                                               |
| `yarn logs:db`                     | Follow PostgreSQL logs (`logs:proxy` for Caddy)                                         |
| `yarn lint`                        | Lint all JS/TS workspaces                                                               |
| `yarn typecheck`                   | Type-check all JS/TS workspaces                                                         |
| `yarn workspace @solaris/web test` | Web unit tests (Vitest), `test:watch` while coding                                      |
| `yarn api:generate`                | Regenerate `contracts/openapi.json`, the TypeScript types and the Dart client from Rust |
| `yarn admin:grant <email>`         | Make a verified account Admin on a server database (first Admin, FR-04.9)               |
| `cargo test`                       | Rust tests (each `#[sqlx::test]` gets its own throwaway database)                       |

Acceptance tests (Cucumber + Selenium + Appium) run on your own computer, not in the container,
against `yarn dev`: setup and commands in [`tests/acceptance/README.md`](tests/acceptance/README.md).

## Logs

- `yarn dev` prints API (`[api]`, every request included) and web (`[web]`) logs in its terminal.
  Change the API log level with `RUST_LOG`, e.g. `RUST_LOG=debug yarn dev`.
- `yarn logs:db` / `yarn logs:proxy` follow the PostgreSQL / Caddy containers. `docker` works
  inside the dev container, so `docker ps` and `docker logs <name>` are available too.
- Frontend runtime errors and API calls: browser DevTools (Console, Network).

## Mobile app

The Flutter app is in `apps/mobile`. Its tests and lints run in the dev container
(`flutter test`, `flutter analyze` in `apps/mobile`); simulators and phones need Flutter on your
own machine. Setup and how to point the app at your local API: [`apps/mobile/README.md`](apps/mobile/README.md).

## Repository layout

```
apps/web/        React + Vite + Tailwind + Motion
apps/mobile/     Flutter app (go_router, generated Dart client)
services/api/    the backend program: wires all crates, routes under /api, migrations
crates/          one crate per area (identity, catalog, profile, chat, ...) + kernel, realtime
contracts/       openapi.json: the API contract, generated from Rust
packages/        shared TypeScript packages (api-types is generated from the contract)
db/migrations/   sqlx migrations, the only place the schema changes
db/seed/         sample data loaded by db:reset
infra/           reverse proxy and deployment config
tests/acceptance/ acceptance tests (Cucumber + Selenium + Appium), run on the host
```

## Shared database (Supabase)

Production and staging use **Supabase** as a managed PostgreSQL 17 and for photo storage. The
code treats it as a plain PostgreSQL server: there is no `supabase/` folder and no Supabase CLI.
The schema comes from `db/migrations`, which the API applies on startup (on a server the deploy does, ADR 0033). Locally you always
work on your own PostgreSQL in the dev container. Details, including which connection string
to use: [`docs/decisions/0004-supabase.md`](docs/decisions/0004-supabase.md).

## Documentation

- [`CLAUDE.md`](CLAUDE.md): project rules and architecture summary (every app and crate has its own)
- [`docs/api.md`](docs/api.md): using the API: logging in, errors, paging, limits and the live
  connection (the routes are in the Swagger UI)
- [`docs/architecture.md`](docs/architecture.md): how the system is built
- [`docs/security.md`](docs/security.md): the security register (OWASP Top 10)
- [`docs/deployment.md`](docs/deployment.md): staging and production
- [`design/`](design/): the screens, texts and design tokens
- [`docs/decisions/`](docs/decisions/): why it is built that way
- [`docs/dev-log/`](docs/dev-log/): what happened in past working sessions

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the branch, commit and PR workflow.
