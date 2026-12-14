# 0012. Task branches with part branches

- **Status:** Accepted
- **Date:** 2026-11-07
- **Deciders:** @eemreyazc
- **Amends:** [0009](0009-git-workflow.md) (how work reaches `develop`); [0011](0011-merge-commits.md) still applies

## Context

A plan task (for example the identity auth design, or auth core) is built in several parts,
often by separate focused AI sessions. Opening a PR into `develop` for every part fills
`develop` with half-finished work and asks reviewers to review pieces without the whole.
`develop` should be the stable integration branch before `main`: it receives finished tasks
only, and only after review.

## Decision

- **Task branch.** Every task gets one branch from `develop`, named `<type>/<task>`
  (`feat/identity-auth-core`, `docs/identity-auth-design`). It is pushed to `origin`.
- **Part branches.** Each part of the task is built on a branch from the task branch, named
  `<type>/<task>--<part>` (`feat/identity-auth-core--tokens`). (A `/` after the task name is
  not possible: git cannot hold both `a/b` and `a/b/c`.)
- **Merging a part.** When the part's checks pass locally (the "before saying work is done"
  list in `CLAUDE.md`), merge it into the task branch with a merge commit:
  `git switch <task-branch> && git merge --no-ff <part-branch>`, keep git's default message
  (`Merge branch '<part>' into <task>`), push the task branch, delete the part branch. No PR is
  needed for a part.
- **Finishing a task.** Open one PR from the task branch into `develop`, with a summary of the
  parts. The PR **waits for review**; the author (or their AI session) does not merge it. After
  approval and green CI it is merged with a merge commit (ADR 0011).
- **Keeping up.** If `develop` moves while a task is open, merge `develop` into the task branch
  (`git merge develop`), never rebase a pushed branch.
- `develop` → `main` stays a milestone PR.
- Small repository-rule changes that the repository rules owner asks for may be committed to
  `develop` directly (this ADR was).

## Consequences

- `git log --first-parent develop` shows one merge per task; inside a task,
  `git log --first-parent <task-branch>` shows one merge per part.
- CI runs on the PR into `develop` (and on pushes to `develop`/`main`), not on every part
  merge, so each part must pass the checks locally before it is merged.
- Reviewers see a whole task at once; a task PR can be large, so the PR description lists its
  parts.

## Alternatives considered

- **One PR per part into `develop` (0009/0011 as written):** smaller reviews, but unfinished
  tasks land on `develop`.
- **PRs from part branches into the task branch:** gives CI on every part, but doubles the PR
  overhead for one person working through a task.
