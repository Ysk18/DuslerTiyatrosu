# The web app was a black page after a deploy

**Where:** staging, minutes after the deploy of `7b4199a7`; `infra/caddy/Caddyfile`.

## What went wrong

The page stayed empty and the console said "Failed to load module script: Expected a
JavaScript-or-Wasm module script but the server responded with a MIME type of text/html".

- Caddy sent no `Cache-Control`. A browser then decides by itself how long a page is good, from
  its `Last-Modified`, and showed the page from before the deploy without asking the server.
- That page names a script of the old build, which the deploy had removed. The rule that sends
  unknown paths to `index.html` answered for it as well: `200` with HTML, which cannot run.

Opening the page again some minutes later worked, so it was easy to take for a slow deploy.

## What we do now

- The page is sent with `no-cache`, the files in `/assets` with a year and `immutable`, and a file
  missing from `/assets` is a `404` (`docs/deployment.md`, "Browser cache").
- `scripts/check-caddy-headers.sh` checks it in CI.
- To see it happen, use a real browser with an empty profile: open the page, replace the files, open
  it again. The desktop app's built-in browser did not use its cache for `127.0.0.1`.
