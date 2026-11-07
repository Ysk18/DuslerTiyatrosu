# 0009. Git workflow

- **Status:** Superseded by [0011](0011-merge-commits.md) (merge method) and amended by
  [0012](0012-task-branches.md) (task and part branches); the rest still applies
- **Date:** 2026-10-17
- **Deciders:** team

## Decision

- `develop` is the integration branch; every work branch starts from it and returns through a
  PR. `main` receives `develop` at milestones.
- Branch names `<type>/<short-description>`; Conventional Commits enforced by commitlint
  (husky `commit-msg`) and by CI on PR titles.
- PRs are squash merged, so the PR title becomes the commit on `develop`. _(Replaced by
  0011: PRs are merged with a merge commit.)_
- CI must pass: formatting, commitlint, Rust fmt/clippy/tests on PostgreSQL 17, schema
  boundaries, API contract freshness, web lint/typecheck/build, dev container build.
- `.github/CODEOWNERS` requests the area owner's review. Branch protection (required reviews
  and checks on `main` and `develop`) is set by the repository owner.

## Consequences

- A readable history on `develop` (one commit per PR) and changelog-ready messages.
- Every change is reviewed by the person who owns the area it touches.
