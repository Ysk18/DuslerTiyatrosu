#!/usr/bin/env bash
# `yarn api:generate`: the contract from the Rust code, then the TypeScript types and the Dart
# client from it.
#
# In bash, not in the `package.json` script: Yarn's own shell writes a `>` redirect through a
# buffer and can start the next step before the file is complete. Above about 128 KB the contract
# was then read half-written, and the generator crashed and left it cut off.
set -euo pipefail

cd "$(dirname "$0")/.."

cargo run -q -p api --bin openapi > contracts/openapi.json
yarn openapi-typescript contracts/openapi.json -o packages/api-types/src/schema.ts
yarn prettier --write contracts packages/api-types/src
scripts/api-generate-dart.sh
