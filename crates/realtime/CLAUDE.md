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
  `disconnect(user)` for `UserSuspended`.
- `/ws` endpoint in `services/api`: authenticate the token through `identity` during the
  handshake, then hand the socket to the hub. Subscribe the user to `Topic::User` automatically
  and to `Topic::Room` only after `chat` confirms membership.
- Document every `type` value and its `data` shape as `ToSchema` types so they appear in
  `contracts/openapi.json` for the web and Flutter clients.

## Rules

- The hub knows nothing about chat, notifications or Movie Nights: areas build envelopes, the
  hub delivers them.
- Delivery is best effort; the sending area stores the data before publishing, so clients can
  reload what they missed over REST.
