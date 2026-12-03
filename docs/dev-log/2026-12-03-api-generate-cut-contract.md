# `yarn api:generate` left a cut-off contract

## What happened

Merging `develop` into the chat branches, `yarn api:generate` sometimes failed with
`YamlParseError: unexpected end of the stream` from `openapi-typescript`, and left
`contracts/openapi.json` cut off at byte 131041 (about 128 KiB). On one branch it failed every
time; run by hand, each step worked.

## Why

The script was one line in `package.json`, so Yarn's own shell ran it. Yarn's shell writes a `>`
redirect through a Node stream and starts the next `&&` step when the command exits, not when the
file is written. `openapi-typescript` then read the contract while its last part was still being
written, crashed, and the rest was never written. Below about 128 KiB (one buffer) the write was
done in time; `develop`'s contract is 122 KB, and the chat routes (#100) take it to 158 KB.

## Fix

The steps moved to `scripts/api-generate.sh` (bash), and `api:generate` runs it. Bash finishes
the redirect before the next step starts. CI calls `yarn api:generate` and needs no change.

Rule: keep `>` redirects of large outputs out of `package.json` scripts; put them in a bash
script.
