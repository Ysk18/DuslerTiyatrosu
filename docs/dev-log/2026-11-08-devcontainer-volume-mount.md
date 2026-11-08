# 2026-11-08: Dev container volume clone failed on macOS

Session with Claude Code.

## Problem

**Dev Containers: Clone Repository in Container Volume** (the README's recommended way on
macOS / Windows) stopped with:

```
Error response from daemon: Mounts denied:
The path /workspaces/DuslerTiyatrosu is not shared from the host and is not known to Docker.
```

`workspace` in `.devcontainer/compose.yaml` had `..:/workspaces/DuslerTiyatrosu:cached`. In a
volume clone, VS Code runs `docker compose` from a helper container where the repo is at
`/workspaces/DuslerTiyatrosu`, so `..` became that path. Docker Desktop looks for bind sources
on the host, where it does not exist.

VS Code adds its own override `<volume>:/workspaces`. Compose merges `volumes` entries **by
target path**, so the override replaces our bind mount only when the targets are equal. With
`/workspaces/DuslerTiyatrosu` both entries stayed and the bind failed.

## Fix

`- ../..:/workspaces:cached`: the same target as VS Code's volume, which is what the official
dev container templates use. Checked with `docker compose config`:

- local folder: the repo's parent folder is bind-mounted at `/workspaces`;
- with VS Code's override: only the volume remains.

Side effect: when opened from a local folder, the repo's sibling folders are visible under
`/workspaces`.

## Lessons

- The `workspace` bind mount target must stay `/workspaces`, or volume clones break.
- Test dev container changes with a volume clone too, not only with a local folder.
