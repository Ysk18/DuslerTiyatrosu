# Request limits, the CSP and the hand-off fix: pitfalls

**Where:** `services/api/src/limits.rs`, `infra/caddy/Caddyfile`,
`scripts/check-caddy-headers.sh`, `identity` (the authz-hardening PR; ADR 0028).

## `/ws` is outside `/api`

`app()` nests the areas under `/api` and merges `/ws` next to it. The `TrustedProxies` extension
was a layer on the `/api` router only. So `ClientIp` inside `/ws` would have seen Caddy's address
for every visitor, and one per-IP budget would have covered everyone's sockets. The extension and
the limits now wrap `/api` and `/ws` together (`tests/request_limits.rs::the_ws_upgrade_counts_per_client_ip`).
**Rule:** a layer meant for every request goes on the merged router, not on `/api`.

## A JSON limit has to stop streamed bodies too

A `Content-Length` check alone lets a chunked body through. A body over the limit was also read
by `JsonBody` and answered `422`, not `413`. `limits.rs` reads JSON bodies through
`http_body_util::Limited` and answers `413` itself (`an_oversized_streamed_json_body_answers_413`).

A JSON-only limit also misses routes that take `Bytes` of any type. Refresh and logout read up to
axum's 2 MB default. `limits::apply` therefore also sets `DefaultBodyLimit` for every route (a
route's own, closer to the handler, wins), and answers the extractor's plain-text `413` in the
error contract (`a_large_body_of_another_type_answers_413`).

## Docker in the dev container is the host's

The dev container uses docker-outside-of-docker. `docker run -v <path>` names a path on the
**host**, and `-p 127.0.0.1:port` publishes on the host's loopback, so neither works from inside
it. The first header check did both. It now copies files in (`docker create` + `docker cp`)
and runs `curl` inside the container (the Caddy image has it). **Rule:** a script that starts a
container copies its inputs and asks from inside, never mounts or publishes.

## `grep -q` at the end of a pipe under `pipefail`

`… | grep -q x` can stop reading at the first match. The writer then dies of SIGPIPE, and
`pipefail` turns the match into a failure, so a check can miss what it found (shellcheck
SC2337). Read a here-string instead: `grep -q x <<<"$(…)"`.

## A shell loop variable named like a global

The header check named its container `$name`, and a later `for name in …` loop replaced it. The
exit trap then removed a container that did not exist and left the real one running, holding
the port for the next run. Use distinct global names (`container`), and keep function variables
`local`.

## Not a pitfall, but worth knowing

- Caddy's `header` directive also sets headers on a `502` that `reverse_proxy` answers when no
  upstream runs. So the check script can test the `/api/docs` policy without an API.
- React's `style` prop and Motion set styles through the CSSOM, which `style-src` does not
  block. The CSP needs no `'unsafe-inline'` for them.
