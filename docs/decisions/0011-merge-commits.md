# 0011. Merge PRs with a merge commit

- **Status:** Accepted
- **Date:** 2026-11-07
- **Deciders:** @eemreyazc
- **Supersedes:** the merge-method part of [0009](0009-git-workflow.md); the rest of 0009 stays

## Context

0009 squash merged every PR. PR #22 was rebase merged instead, which put 18 separate commits
directly on `develop`, and nothing on `develop` showed which branch or PR a commit came from.
The team wants `develop` to show each branch as one entry ("Merge pull request #N from
owner/branch") while keeping the branch's commits available for review and `git bisect`.

## Decision

- PRs into `develop` (and `develop` into `main` at milestones) are merged with a **merge
  commit**: `gh pr merge <n> --merge`, or "Create a merge commit" in GitHub. Do not squash or
  rebase merge.
- The repository's merge commit format stays GitHub's default: title
  `Merge pull request #N from owner/branch`, body = the PR title.
- Because the branch's commits now land on `develop` too, **every commit** must follow
  Conventional Commits (husky `commit-msg` checks it locally). The PR title must still follow
  Conventional Commits (CI checks it), since it becomes the merge commit's body.
- Clean up a branch's commits before merging when they are noisy (`wip`, `fix typo`): combine
  them with a local rebase on the branch, never on `develop`.
- Read the per-PR history with `git log --first-parent develop`.

## Consequences

- `develop` shows one merge commit per PR; the individual commits stay reachable under it.
- Commit hygiene on branches matters more than with squash merge.
- The repository settings still allow squash and rebase merges; the repository owner (@Ysk18)
  can disable them so only merge commits remain.

## Alternatives considered

- **Squash merge (0009):** one commit per PR, but it drops the branch's commits and the
  merge does not show as a branch merge.
- **Rebase merge:** copies every commit onto `develop` with no marker of the branch (what
  happened in #22).
