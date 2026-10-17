# Contributing

## Branches

- `main`: release branch. Updated from `develop` when a milestone is ready.
- `develop`: integration branch. Every work branch starts from it and is merged back with a PR.
- Work branches are named `<type>/<short-description>`, e.g. `feat/watch-diary`, `fix/login-redirect`.

## Commits

We use [Conventional Commits](https://www.conventionalcommits.org/). A git hook checks every commit message:

```
<type>(<optional scope>): <description>

feat(api): add refresh token rotation
fix(web): keep search filters after navigation
chore: bump dependencies
```

Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.

## Pull requests

- Open PRs against `develop`.
- PRs are **squash merged**, so the PR title becomes the commit on `develop` and must also follow Conventional Commits (CI checks it).
- CI must be green before merging.

## Formatting

Staged files are formatted automatically on commit. To format everything manually:

```sh
yarn format
```
