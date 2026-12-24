# Solaris (DuslerTiyatrosu)

Social film platform for the BLG 411E Software Engineering course: every profile is a small
cinema; users log and review films, get matched by taste, chat, and plan Movie Nights and Film
Events. Web (React) and mobile (Flutter) clients share one Rust backend.

The source of truth for scope, tasks (T-xx), work items (WBS-xx) and risks (R-xx) is the
Project Plan (`docs/ProjectPlan.md` on the `docs/project-plan` branch until it is merged).
Decisions and their reasons are in `docs/decisions/`. Read the `CLAUDE.md` of the folder you
work in: every app and crate has one.

## Repository map

```
apps/web/            React + Vite + TypeScript + Tailwind + Motion
apps/mobile/         Flutter app (go_router, dio + generated client, tokens theme; see its CLAUDE.md)
services/api/        the backend program: wires the crates, /api routes, migrations, jobs
crates/kernel/       shared types: ids, AppError, Actor/Role, DomainEvent, EventBus
crates/realtime/     WebSocket hub: one connection per client (WBS-16.6)
crates/<area>/       one crate per plan area (identity, catalog, profile, moderation,
                     recommender, notification, chat, screenings)
contracts/           openapi.json: the API contract, generated from Rust
packages/api-types/  TypeScript types generated from the contract
db/migrations/       sqlx migrations, the only place the schema changes
db/seed/             sample data loaded by `yarn db:reset`
design/              the UI design: screens, e-mails, tokens, screen IDs (ADR 0019)
infra/caddy/         reverse proxy (single entry point http://localhost:8080)
infra/docker/        images for staging/production (api, web); infra/deploy/: the server stack
infra/azure/         the Azure VM: create-vm.sh (Azure CLI) and cloud-init.yaml (ADR 0025)
tests/acceptance/    acceptance tests: Cucumber + Selenium + Appium, run on the host (ADR 0024)
.devcontainer/       the development environment every member uses
docs/                architecture, decisions, specs/plans, dev log, security register
```

## Architecture in one page

Full description: `docs/architecture.md`. Decision: `docs/decisions/0003-modular-monolith.md`.

- **One deployable backend** (`services/api`), **one crate per area**. Areas talk through Rust
  function calls, not a network. No microservices.
- **Layers** (a crate may depend only on crates below it; the allowed dependencies are already
  in each `Cargo.toml`, so a reverse dependency is a cycle and does not compile):

  ```
  5  screenings
  4  chat
  3  recommender   notification
  2  profile       moderation
  1  identity      catalog        realtime
  0  kernel
  ```

  When a lower crate needs an answer from a higher one, define a trait in the lower crate,
  implement it in the higher one and wire it in `services/api/src/state.rs` (example:
  `identity::RelationshipLookup`, implemented by `recommender`).

  When two crates in the **same layer** need each other (ADR 0017), the crate that needs the
  answer declares the trait (a port), and an adapter in `services/api/src/adapters.rs`
  implements it with the other crate's service (example: `profile::TextScreen`, implemented by
  `ModerationTextScreen` over `ModerationService`). Adapters only map types and forward the
  call.

- **Every area crate has the same layout**: `domain.rs` (pure rules, no IO) · `store.rs` (SQL,
  own schema only) · `service.rs` (use cases, the only public door) · `http.rs` (axum routes +
  `ApiDoc`). Only the service, DTOs, `router` and `ApiDoc` are public.
- **Data ownership**: one PostgreSQL database (Supabase in production), one schema per area
  crate (`chat.messages`, `profile.ratings`). A crate queries only its own schema; other data
  comes from the owning crate's service. Foreign keys are allowed only to `identity.users` and
  `catalog.films`. CI enforces this (`scripts/check-schema-boundaries.sh`).
- **Cross-area communication**: direct call when the answer is needed now; trait inversion for
  upward questions; `kernel::EventBus` events (published after commit, handlers idempotent)
  only for side effects such as notifications and recomputation.
- **Security rules live in one place**: blocking, privacy levels, suspension and roles are
  checked synchronously through `identity` (`AccessPolicy`) on every request, never through
  events. Hidden resources return `AppError::NotFound`, not `Forbidden`.
- **Authentication** (ADR 0013, spec `docs/superpowers/specs/2026-11-07-identity-auth-design.md`):
  a handler takes `actor: kernel::Actor` (logged in) or `Option<Actor>` (anonymous allowed) and
  never parses tokens. A handler taking `Actor` declares `security(("bearer" = []))` in its
  `#[utoipa::path]`; a test calls every such route without a token and expects `401`.
- **Errors**: handlers return `Result<_, kernel::AppError>`; clients always get
  `{"error": {"code": "...", "message": "..."}}`. Internal details are logged, never returned.
  Take JSON request bodies with `kernel::JsonBody`, not `axum::Json` (ADR 0022).
- **Realtime**: one WebSocket per client (`/ws`), frames are `{"type": "...", "data": {...}}`.
  Messages are stored before they are delivered.
- **API contract**: handlers carry `#[utoipa::path]`, DTOs derive `ToSchema`, each crate lists
  them in its `ApiDoc`. `yarn api:generate` writes `contracts/openapi.json`, the TypeScript
  types and the Dart client (`apps/mobile/lib/api/generated`); CI fails if they are outdated. Never hand-write client DTO types.

## Working in this repo

Everything runs inside the dev container (VS Code Dev Containers). Commands:

| Command                                        | Does                                                                          |
| ---------------------------------------------- | ----------------------------------------------------------------------------- |
| `yarn dev`                                     | API (watchexec hot reload) + web (Vite) behind Caddy on http://localhost:8080 |
| `yarn db:reset`                                | recreate the local database: migrations + `db/seed/*.sql`                     |
| `yarn api:generate`                            | regenerate `contracts/openapi.json`, `packages/api-types` and the Dart client |
| `yarn tokens:generate`                         | write `apps/web/src/design/tokens.css` from `design/tokens` (web theme)       |
| `yarn admin:grant <email>`                     | first Admin on a server database (FR-04.9); no route grants Admin             |
| `flutter test` / `flutter analyze`             | mobile tests and lints, run in `apps/mobile` (`apps/mobile/CLAUDE.md`)        |
| `scripts/mobile-release.sh android\|ios <url>` | signed release builds on the host (`apps/mobile/CLAUDE.md`, WBS-16.8)         |
| `yarn lint` / `yarn typecheck` / `yarn format` | JS/TS checks, Prettier                                                        |
| `yarn workspace @solaris/web test`             | web unit tests (Vitest, fake API answers; ADR 0018)                           |
| `cargo clippy --all-targets -- -D warnings`    | Rust lints (CI uses exactly this)                                             |
| `cargo test`                                   | Rust tests; `#[sqlx::test]` gives each test a fresh database                  |
| `scripts/check-schema-boundaries.sh`           | data ownership check                                                          |
| `scripts/check-workflows.sh`                   | actions pinned to a commit SHA, read-only token, deploy only from `main`      |
| `scripts/check-caddy-headers.sh apps/web/dist` | production security headers (CSP, COOP, ...) with Caddy's image, no browser   |
| `yarn logs:db` / `yarn logs:proxy`             | follow PostgreSQL / Caddy logs                                                |
| `./mvnw test -pl projects/solaris -am …`       | acceptance tests, on the host in `tests/acceptance` (its `README.md`)         |

Swagger UI: http://localhost:8080/api/docs. The local database is `postgres:5432` inside the
container (Postgres 17, same major as Supabase); `DATABASE_URL` is preset.

## Workflow rules

- **Task and part branches (ADR 0012).** `develop` is the reviewed integration branch before
  `main`; `main` only receives `develop` at milestones, and every push to it deploys the site
  (ADR 0039). Every task gets a branch from `develop`:
  `<type>/<task>` (`feat/identity-auth-core`). Each part of the task gets a branch from the task
  branch: `<type>/<task>--<part>` (`feat/identity-auth-core--tokens`). When a part passes the
  checks below, merge it into the task branch with `git merge --no-ff` (default message, no PR),
  push the task branch and delete the part branch. If `develop` moves, merge it into the task
  branch; never rebase a pushed branch.
- Conventional Commits, enforced by commitlint (`feat(chat): add invite codes`). Use the crate
  or app name as the scope.
- A finished task is one PR from the task branch into `develop` that **waits for review**: do
  not merge it yourself. After approval and green CI it is merged with a **merge commit**
  (`gh pr merge <n> --merge`), never squash or rebase (ADR 0011). Every commit and the PR title
  follow Conventional Commits; tidy noisy commits on a part branch before merging it.
  `.github/CODEOWNERS` requests the area owner's review. History: `git log --first-parent develop`
  (one merge per task), `git log --first-parent <task-branch>` (one merge per part).
- Before saying work is done: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `yarn lint`, `yarn typecheck`, `yarn workspace @solaris/web test`, `flutter analyze`
  and `flutter test` (in `apps/mobile`) if the app changed, `yarn api:generate` if any DTO or
  route changed, and in `tests/acceptance` the dry run
  (`./mvnw test -pl projects/solaris -am -Dcucumber.execution.dry-run=true`) plus a live run of the
  touched platforms if a screen, test id or scenario changed. Report failures as they are; do not
  claim success without running them.
- Tests are part of every feature (plan: a feature is done only with its tests): pure rules in
  `domain.rs` unit tests, use cases in `crates/<area>/tests/` with `#[sqlx::test]`, HTTP in
  `services/api/tests/`. Every rule that hides data (block, privacy) needs a test proving it.
- Schema changes only through a new file in `db/migrations/` (see `db/CLAUDE.md`). Never edit a
  migration that is already on `develop`.
- Keep changes inside the area you were asked to work on. A change to `kernel`, the layer
  graph, another area's public service, or the API contract needs the owner's review: say so in
  the PR.
- **UI work copies `design/`** (ADR 0019, rules in `design/CLAUDE.md`). The design is the target, not
  an inspiration; do not invent a layout, and do not copy an existing screen that differs from it:
  1. Find the screen in `design/screen-map.md`, open its frame in a browser and look at it **before**
     writing code. Read sizes, spacing and colours from the frame, texts from `design/copy.md`.
  2. Build the same screen from the tokens and the shared components (web: `apps/web/src/design/`,
     app: `apps/mobile/lib/theme/`), for every width and state the frames show.
  3. Run the app, put its screenshot next to the frame at the same size, and fix what differs.
  4. Put that side-by-side picture in the PR with the frozen ID (`W-CHAT-03`). A reviewer does not
     approve a screen that does not match its frame.
- **Never change the design to match the code.** The frames change only when the team decided
  something new (ADR 0029): say who decided it in the PR. If a frame is missing, contradicts another
  one or needs data the API does not have, build the rest, and list the gap in the PR and in
  `design/open-questions.md`.
- The kernel is closed (ADR 0016): apart from a new `DomainEvent` variant or id type, a kernel
  change needs an ADR first.

## Documentation rules

- A decision that changes how the project is built (stack, architecture, conventions, a new
  external service) gets an ADR in `docs/decisions/` (template there). Do not change an
  accepted ADR's decision silently: add a new ADR that supersedes it.
- Larger features: write the design to `docs/superpowers/specs/` and the implementation plan to
  `docs/superpowers/plans/` (the superpowers plugin's brainstorming and writing-plans skills
  use these paths).
- After a working session that changed the repo's setup or uncovered a pitfall, add a short
  entry to `docs/dev-log/`.
- A change that adds, changes or removes a security measure updates its row in
  `docs/security.md` (the OWASP-mapped security register) in the same PR.
- When a change makes a `CLAUDE.md` wrong (new command, moved folder, new rule), update that
  `CLAUDE.md` in the same PR.

## Security and secrets

- No secrets in the repository or in prompts to AI tools (plan NFR "No secrets are shared with
  AI tools"). `.env` files are git-ignored and blocked for Claude in `.claude/settings.json`;
  add any new `.env.<name>` there too.
- Production secrets (Supabase `DATABASE_URL`, storage keys, TMDB key, Google OAuth, e-mail
  provider) live in GitHub Actions secrets and the server environment only.
- Never log passwords, tokens or full request bodies of auth routes.
- **Security is its own pass, when writing code and when reviewing a PR.** Besides "does it
  work", check the change against the OWASP Top 10 and `docs/security.md`:
  - **Client input is not trusted.** Every id, text, link, number or file from the client is
    validated on the server. A referenced user, film, room or night must exist and be visible to
    the actor (`AccessPolicy`); otherwise answer `NotFound`. Example: a match request to a
    random user id must not be stored or announced.
  - **Access** (login, role, block, privacy, suspension) is checked in the use case on every
    call, also in event handlers and jobs that act for a user. A hidden thing is `NotFound`.
  - **Abuse:** anything a user can create repeatedly (requests, messages, reports, uploads,
    notifications to others) has a limit or rate limit; lists and queries are bounded or paged.
  - **Data:** SQL only with bound parameters (`AssertSqlSafe` only on text built from
    constants); no secrets, tokens or personal data in logs, error messages or events; store only
    the personal data the feature needs.
  - **Report what you find**, even when it does not block. A finding that is not fixed in the
    same PR is recorded where it cannot be lost: an ignored test naming the rule, or a
    `planned` row in `docs/security.md`.

## Owners

| Area                                        | Owner                  | Plan                           |
| ------------------------------------------- | ---------------------- | ------------------------------ |
| `identity` (+ admin)                        | @eemreyazc             | T-01, T-02, T-04               |
| `identity` verified accounts, `recommender` | @Ysk18 (Product Owner) | T-03, T-09, T-10               |
| `chat`, `notification`, `realtime`          | @tahacali              | T-11, T-12, WBS-16.6           |
| `catalog`, `db/`, CI/CD, deployment         | @akifdundar            | T-05, T-06, WBS-16.1, WBS-16.2 |
| `profile`, web shell, project management    | @cigdemahmet27         | T-07, T-08, WBS-16.3           |
| `screenings`, `moderation`, Flutter shell   | @itu-itis23-ciftcia22  | T-13, T-14, T-15, WBS-16.4     |

Each owner builds their feature end to end: backend crate, web screens and mobile screens.

## Known pitfalls

- Never run `dart format` on `apps/mobile/lib/api/generated`: CI compares it with the
  generator's own output (use the format command in `apps/mobile/CLAUDE.md`).
- Dev container: files are baked into images where a bind mount would break with _Clone
  Repository in Container Volume_ (see `infra/caddy/Dockerfile.dev`). Do not add host bind
  mounts to `.devcontainer/compose.yaml` services other than `workspace`. The `workspace`
  source mount must target exactly `/workspaces` (`../..:/workspaces`): VS Code's volume
  replaces it only on the same target (dev log 2026-11-08).
- `workspace` runs with `init: true`; without it, dev servers from closed terminals linger and
  hold ports.
- `cargo run -p api` runs the server (`default-run`); the contract printer is
  `--bin openapi` and writes the file named by its argument (`-- contracts/openapi.json`). Never
  generate it with a `>` redirect inside a `package.json` script: Yarn 4's shell cuts redirected
  output at 128 KiB (dev log 2026-12-03).
- Raw strings containing `"#` need `r##"..."##`.
- Crates that embed `db/migrations` (`identity`, `catalog`, `services/api`) have a `build.rs` with
  `rerun-if-changed`; without it a new migration is not picked up until something else changes.
- Bind `citext` comparisons as `$1::citext`; a plain `text` bind compares case-sensitively.
- Postgres major version must match Supabase (17). Changing it needs a new volume name.
- `/ws` is merged outside the `/api` router: a layer or extension added to `/api` does not
  reach it (`services/api/CLAUDE.md`).
- The production CSP is not in development: check a new external host with
  `scripts/check-caddy-headers.sh` (`apps/web/CLAUDE.md`).
- The CI Rust job builds with `line-tables-only` debug info: with full debug info the test build
  (10.8 GB) filled the runner's disk (dev log 2026-11-25). Keep it when changing that job.
