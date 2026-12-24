# Contributing

## Branches

- `main`: release branch. Updated from `develop` when a milestone is ready. Every push to it deploys the site ([ADR 0039](docs/decisions/0039-the-site-runs-main.md)).
- `develop`: reviewed integration branch before `main`. It receives finished tasks only, through a reviewed PR.
- Task branches start from `develop` and are named `<type>/<task>`, e.g. `feat/identity-auth-core`, `fix/login-redirect`.
- Part branches start from their task branch and are named `<type>/<task>--<part>`, e.g. `feat/identity-auth-core--tokens`. When a part passes the local checks, merge it into the task branch with `git merge --no-ff <part-branch>` (no PR), push the task branch and delete the part branch.
- If `develop` moves while your task is open, merge `develop` into the task branch. Never rebase a pushed branch.
- See [ADR 0012](docs/decisions/0012-task-branches.md).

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

- Open one PR per task, from the task branch against `develop`, and list its parts in the description. The PR waits for review; do not merge your own task PR.
- PRs are merged with a **merge commit** (`gh pr merge <n> --merge`), not squash or rebase ([ADR 0011](docs/decisions/0011-merge-commits.md)). `develop` then shows `Merge pull request #N from owner/branch` with the PR title as its body, so the PR title must follow Conventional Commits (CI checks it), and so must every commit on the branch. Tidy up noisy commits on your branch before merging.
- CI runs on the task PR, not on part merges, so run the checks locally before merging a part. CI must be green before the task PR is merged.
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
