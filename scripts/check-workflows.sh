#!/usr/bin/env bash
# The GitHub Actions workflows keep to the rules of SEC-OPS-12 (docs/security.md):
#   - every action is pinned to a full commit SHA: a tag can be moved to other code;
#   - every workflow sets the rights of its token at the top level.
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

[ "$failed" -eq 0 ] && echo "workflows: ok"
exit "$failed"
