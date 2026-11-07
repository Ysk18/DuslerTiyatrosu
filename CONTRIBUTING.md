# Contributing

## Branches

- `main`: release branch. Updated from `develop` when a milestone is ready.
- `develop`: integration branch. Every work branch starts from it and is merged back with a PR.
- Work branches are named `<type>/<short-description>`, e.g. `feat/watch-diary`, `fix/login-redirect`.

## Commits

We use [Conventional Commits](https://www.conventionalcommits.org/). A git hook checks every commit message:

```
<type>(<optional scope>): <description>

feat(identity): add refresh token rotation
fix(web): keep search filters after navigation
chore: bump dependencies
```

Use the crate or app you changed as the scope (`identity`, `chat`, `web`, `mobile`, `db`, ...).

Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.

## Pull requests

- Open PRs against `develop`.
- PRs are merged with a **merge commit** (`gh pr merge <n> --merge`), not squash or rebase ([ADR 0011](docs/decisions/0011-merge-commits.md)). `develop` then shows `Merge pull request #N from owner/branch` with the PR title as its body, so the PR title must follow Conventional Commits (CI checks it), and so must every commit on the branch. Tidy up noisy commits on your branch before merging.
- CI must be green before merging.
- `.github/CODEOWNERS` requests a review from the owner of every area the PR touches.
- A feature is done only with its tests (Project Plan): unit tests for pure rules, `#[sqlx::test]`
  integration tests for use cases, and a test for every rule that hides data from a user.
- If you changed a route or a DTO, run `yarn api:generate` and commit `contracts/` and
  `packages/api-types/`.

## Formatting

Staged files are formatted automatically on commit. To format everything manually:

```sh
yarn format
```

## Documentation

- Every folder with code has a `CLAUDE.md` with its rules (root, `apps/*`, `services/api`, each
  crate, `db/`). Update it in the same PR when your change makes it wrong.
- Project-wide decisions go to `docs/decisions/` as an ADR (template inside).
- Feature designs and implementation plans go to `docs/superpowers/specs/` and
  `docs/superpowers/plans/`.
- Setup changes and pitfalls you ran into go to `docs/dev-log/`.

## Working with Claude Code

Claude Code reads the `CLAUDE.md` files automatically. Keep personal instructions in
`CLAUDE.local.md` (git-ignored). Never paste secrets (`.env` values, database URLs, API keys)
into a prompt.
