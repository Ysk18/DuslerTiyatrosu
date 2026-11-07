# `realtime` crate

WebSocket hub: one connection per client carries chat messages, notifications and Movie Night
updates. Layer 1, depends only on `kernel`.

- **Plan:** WBS-16.6 WebSocket base & room contract (critical path, R-07)
- **Owner:** @tahacali
- **Used by:** `chat`, `notification` (and `screenings` through `chat`)

## Today

`Topic` (`User(id)` / `Room(id)`) and `Envelope`, the frame sent to clients:
`{"type": "chat.message", "data": {...}}`.

## To build (WBS-16.6)

- `Hub`: registry of live connections, `publish(Topic, Envelope)`, subscribe/unsubscribe, and
  `disconnect(user)` / `disconnect_sessions(&[SessionId])` for `UserSuspended` and
  `SessionsRevoked`.
- `/ws` endpoint in `services/api`: the client first calls `POST /api/auth/ws-ticket` (Bearer)
  and connects with `/ws?ticket=…`; redeem it with `identity.redeem_ws_ticket(&ticket)` **before**
  the upgrade (`401`/`403` on failure), then hand the socket and the `Actor` to the hub. Subscribe
  the user to `Topic::User` automatically and to `Topic::Room` only after `chat` confirms
  membership. Design: identity auth spec, sections 8.4 and 11.3 (ADR 0013).
- Remember `actor.session` per socket. Close sockets on `UserSuspended { user }` (all of the
  user's sockets) and `SessionsRevoked { user, sessions }` (sockets of those sessions). An
  access token expiring while the socket is open does not close it.
- Document every `type` value and its `data` shape as `ToSchema` types so they appear in
  `contracts/openapi.json` for the web and Flutter clients.

## Rules

- The hub knows nothing about chat, notifications or Movie Nights: areas build envelopes, the
  hub delivers them.
- Delivery is best effort; the sending area stores the data before publishing, so clients can
  reload what they missed over REST.
