# 2026-10-17: Repository bootstrap

Session with Claude Code that set up the monorepo from an empty repository. PRs #2–#13.

## What was built

- Repository tooling: Yarn 4 workspace (`nodeLinker: node-modules`), EditorConfig, LF line
  endings, Prettier, commitlint + husky + lint-staged, CI for PR titles and formatting (#2).
- Dev container: `workspace` (Rust, Node, Yarn, tools), PostgreSQL, Caddy on port 8080 (#3).
- Rust API scaffold with `/api/health`, sqlx migrations, `db:reset`, generated TS types (#5).
- Recommender and moderation crates (#6), React web app (#7), Expo mobile app (#8, later
  removed).
- Log shortcuts and the docker CLI inside the container (#10), onboarding README (#13).

## Problems and fixes

- **Caddy did not start after a WSL restart / with a volume clone.** Single-file bind mounts go
  stale and host bind mounts do not exist when the repo is cloned into a volume. Fix: bake the
  Caddyfile into an image (#4).
- **Ports stayed busy and `<defunct>` processes piled up.** `sleep infinity` as PID 1 does not
  reap children. Fix: `init: true` on `workspace` (#12).
- **Clone asked for a password and then showed "Add Dev Container Configuration Files".** The
  volume clone uses the Git credentials of the machine VS Code runs on; Windows had none. The
  failed clone left an empty volume that VS Code kept reusing. Fix: Git for Windows /
  `gh auth setup-git`, delete the `DuslerTiyatrosu-develop-*` volume, clone again (README
  troubleshooting).
- **Expo Go could not open the app:** the store version supported SDK 57, the scaffold used 58
  (#9); SDK 57's CLI has a boolean `--tunnel` (#11).
- **Phone could not reach the API:** Windows firewall on a _Public_ network. Documented, not
  changed.

## Lessons

- Verify dev container changes with `@devcontainers/cli up` and by actually running the services,
  not only by building the image.
- Pin tool versions to what the target platform supports (Expo Go, Supabase's Postgres major).
