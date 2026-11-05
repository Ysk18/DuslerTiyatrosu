# 0006. One dev container environment

- **Status:** Accepted
- **Date:** 2026-10-17
- **Deciders:** team

## Context

The team uses Windows (some without WSL), macOS and Linux, all with VS Code. Installing Rust,
Node, Yarn and PostgreSQL the same way on every machine is slow and error prone.

## Decision

- VS Code Dev Containers with Docker Compose (`.devcontainer/`): a `workspace` container (Rust,
  Node 22, Yarn 4, watchexec, sqlx-cli, psql, gh, docker CLI), `postgres:17-alpine`, and Caddy.
- Windows/macOS members use _Clone Repository in Container Volume_ (fast file access); WSL/Linux
  members can _Reopen in Container_ on a normal clone.
- Caddy is the single entry point on port 8080: `/` → Vite, `/api` and `/ws` → API.
- The Caddyfile is baked into a small image instead of bind-mounted (bind mounts of host files
  do not exist with volume clones). `workspace` runs with `init: true` so processes from closed
  terminals are reaped.

## Consequences

- Only Docker Desktop, VS Code and Git credentials are needed on a machine.
- Git hooks (commitlint, lint-staged) run inside the container where Node exists.
- Changes to `.devcontainer/` or `infra/caddy/` need _Rebuild Container_.

## Alternatives considered

- **Native installs per OS:** inconsistent versions, Windows path and line-ending problems.
- **Only the database in Docker:** still needs Rust and Node on every host.
