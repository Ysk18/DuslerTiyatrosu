#!/usr/bin/env bash
# Generates the Dart API client (apps/mobile/lib/api/generated) from contracts/openapi.json.
# Part of `yarn api:generate`. Without Flutter it prints a notice and skips, so the command
# still works on machines and CI jobs that have no Flutter; the Mobile CI job runs it and fails
# when the committed client is out of date.
set -euo pipefail

cd "$(dirname "$0")/../apps/mobile"

if ! command -v dart >/dev/null 2>&1; then
  echo "api-generate-dart: Flutter is not installed, so the Dart API client was not regenerated." >&2
  echo "api-generate-dart: see apps/mobile/README.md; CI checks it in the Mobile job." >&2
  exit 0
fi

dart run swagger_parser -f swagger_parser.yaml
