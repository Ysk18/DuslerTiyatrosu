#!/usr/bin/env bash
# The GitHub Actions workflows keep to the rules of SEC-OPS-12 (docs/security.md):
#   - every action is pinned to a full commit SHA: a tag can be moved to other code;
#   - every workflow sets the rights of its token at the top level;
#   - deploy.yml logs in, pushes and deploys only on develop, also when it is started by hand;
#   - the server's stack names no default image tag.
set -euo pipefail
cd "$(dirname "$0")/.."

failed=0

if grep -HnE '^[[:space:]]*(- )?uses:' .github/workflows/*.yml |
  grep -vE 'uses: ([^@ ]+@[0-9a-f]{40} # [^ ]+|\./[^ ]+)$'; then
  echo "error: pin these actions to a commit: uses: owner/name@<40-character SHA> # <version>" >&2
  failed=1
fi

for workflow in .github/workflows/*.yml; do
  if ! grep -q '^permissions:' "$workflow"; then
    echo "error: $workflow has no top-level permissions: block" >&2
    failed=1
  fi
done

deploy=.github/workflows/deploy.yml
# The steps that log in and push, and the staging job: each needs the guard.
guards=$(grep -cE "^[[:space:]]+if: .*github\.ref == 'refs/heads/develop'" "$deploy" || true)
if [ "$guards" -ne 3 ]; then
  echo "error: $deploy: expected 3 steps or jobs limited to develop, found $guards" >&2
  failed=1
fi

if grep -nE 'IMAGE_TAG:?-' infra/deploy/compose.yaml; then
  echo "error: infra/deploy/compose.yaml: IMAGE_TAG must have no default" >&2
  failed=1
fi

[ "$failed" -eq 0 ] && echo "workflows: ok"
exit "$failed"
