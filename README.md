# DuslerTiyatrosu

Monorepo for the Solaris social film platform: web app, mobile app, Rust backend and database.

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
| A port is already in use (e.g. Expo asks for 8082)           | A dev server is still running in another terminal. Stop it with `Ctrl+C` there.                                                                                                                                                   |
| Changes to `.devcontainer/` or `infra/caddy/` have no effect | Run **Dev Containers: Rebuild Container**. Your database is kept.                                                                                                                                                                 |

### Services

| Service    | Where                                                                          |
| ---------- | ------------------------------------------------------------------------------ |
| App entry  | http://localhost:8080 (Caddy reverse proxy: `/` → web, `/api` and `/ws` → API) |
| PostgreSQL | `postgres:5432` from inside the container, user / password / db: `solaris`     |

The database is your own local copy. Nothing you do there affects anyone else.
Connect with `psql "$DATABASE_URL"` or the PostgreSQL extension in VS Code.

## Commands

Run these in the VS Code terminal (inside the container).

| Command               | What it does                                                       |
| --------------------- | ------------------------------------------------------------------ |
| `yarn dev`            | Start API and web with hot reload, open http://localhost:8080      |
| `yarn dev:mobile`     | Start the Expo dev server for the mobile app (see below)           |
| `yarn db:reset`       | Recreate your local database: all migrations, then `db/seed/*.sql` |
| `yarn db:migrate`     | Apply new migrations only                                          |
| `yarn logs:db`        | Follow PostgreSQL logs (`logs:proxy` for Caddy)                    |
| `yarn lint`           | Lint all JS/TS workspaces                                          |
| `yarn typecheck`      | Type-check all JS/TS workspaces                                    |
| `yarn types:generate` | Regenerate `packages/api-types` from the Rust API types            |
| `cargo test`          | Rust tests (each `#[sqlx::test]` gets its own throwaway database)  |

## Logs

- `yarn dev` prints API (`[api]`, every request included) and web (`[web]`) logs in its terminal.
  Change the API log level with `RUST_LOG`, e.g. `RUST_LOG=debug yarn dev`.
- `yarn logs:db` / `yarn logs:proxy` follow the PostgreSQL / Caddy containers. `docker` works
  inside the dev container, so `docker ps` and `docker logs <name>` are available too.
- Frontend runtime errors and API calls: browser DevTools (Console, Network).
- Mobile `console.log` output appears in the `yarn dev:mobile` terminal.

## Mobile app

1. Install **Expo Go** on your phone (App Store / Google Play). The app uses Expo SDK 57, the
   version Expo Go in the stores supports.
2. Copy `apps/mobile/.env.example` to `apps/mobile/.env` and set your computer's LAN IP, so the
   phone can reach the API through Caddy on port 8080. Phone and computer must be on the same
   Wi-Fi.
3. Run `yarn dev` (API) and, in a second terminal, `yarn dev:mobile`.
4. Scan the QR code with the camera (iOS) or Expo Go (Android).

The dev server runs inside the container, so it is exposed through an ngrok tunnel; no account
is needed.

If the app shows **API: unreachable**, the phone cannot reach port 8080 on your computer. On
Windows this is usually the firewall: on networks marked _Public_ incoming connections are
blocked. Either point `EXPO_PUBLIC_API_URL` to a deployed backend, or (only on a trusted home
network) mark the Wi-Fi as _Private_ and allow port 8080 in an administrator PowerShell:

```powershell
Set-NetConnectionProfile -InterfaceAlias "Wi-Fi" -NetworkCategory Private
New-NetFirewallRule -DisplayName "DuslerTiyatrosu dev (8080)" -Direction Inbound -Protocol TCP -LocalPort 8080 -Action Allow -Profile Private
```

## Repository layout

```
apps/web/        React + Vite + Tailwind + Motion
apps/mobile/     Expo (React Native)
services/api/    Rust backend (Axum + sqlx)
crates/          pure Rust libraries used by the API (recommender, moderation)
packages/        shared TypeScript packages (api-types is generated from Rust)
db/migrations/   sqlx migrations, the only place the schema changes
db/seed/         sample data loaded by db:reset
infra/           reverse proxy and deployment config
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the branch, commit and PR workflow.
