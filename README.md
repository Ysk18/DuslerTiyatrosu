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

1. Start Docker Desktop.
2. In VS Code open the command palette (`Ctrl+Shift+P` / `Cmd+Shift+P`) and run
   **Dev Containers: Clone Repository in Container Volume...**
3. Paste `https://github.com/Ysk18/DuslerTiyatrosu.git` and pick the branch (`develop`).

The first build takes a few minutes. After that VS Code opens with a Linux terminal where Rust,
Node 22, Yarn, `psql`, `sqlx` and `gh` are ready, and the recommended extensions are installed.

> **Why a container volume?** The code lives inside Docker instead of on your Windows/macOS
> disk. File access from containers to the host disk is very slow on those systems; inside a
> volume, hot reload and Rust builds run at native Linux speed.

Linux / WSL users can also clone normally and run **Dev Containers: Reopen in Container**.

Git works inside the container with your normal credentials (VS Code forwards them). Run all
`git`, `yarn` and `cargo` commands from the VS Code terminal.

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
| `yarn dev:mobile`     | Start the Expo dev server for the mobile app (see below)           |
| `yarn dev`            | Start the dev servers with hot reload (API on `/api` for now)      |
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

1. Install **Expo Go** on your phone (App Store / Google Play).
2. Copy `apps/mobile/.env.example` to `apps/mobile/.env` and set your computer's LAN IP, so the
   phone can reach the API through Caddy on port 8080. Phone and computer must be on the same
   Wi-Fi.
3. Run `yarn dev` (API) and, in a second terminal, `yarn dev:mobile`.
4. Scan the QR code with the camera (iOS) or Expo Go (Android).

The dev server runs inside the container, so it is exposed through an ngrok tunnel; no account
is needed.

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
