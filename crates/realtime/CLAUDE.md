# `realtime` crate

WebSocket hub: one connection per client carries chat messages, notifications and Movie Night
updates. Layer 1, depends only on `kernel` (plus `tokio` channels and `tracing`).

- **Plan:** WBS-16.6 WebSocket base & room contract (critical path, R-07)
- **Owner:** @tahacali
- **Used by:** `chat`, `notification` (and `screenings` through `chat`)

## Today

- `Topic` (`User(id)` / `Room(id)`) and `Envelope`, the frame sent to clients:
  `{"type": "chat.message", "data": {...}}`.
- `Hub` (`src/hub.rs`), the registry of live connections. It never touches a socket.
  - `connect(user, session) -> Connection`: registers a connection, subscribed to
    `Topic::User(user)`. Dropping the `Connection` unregisters it.
  - `subscribe(connection, room)` for the rooms `chat` confirms on connect;
    `join_room(user, room)` / `leave_room(user, room)` for every open connection of the user
    when they join or leave (FR-11.5).
  - `publish(topic, envelope) -> delivered`: never waits. A connection whose buffer
    (`DEFAULT_BUFFER` frames) is full is dropped as too slow; its `recv` then returns `None`.
  - `disconnect_user(user)` (`UserSuspended`) and `disconnect_sessions(&[SessionId])`
    (`SessionsRevoked`) send `Outgoing::Close(reason)` and let go of the connections.
    `handle_event(&DomainEvent)` does both and ignores every other event.
- Tests: `tests/hub.rs`, no sockets and no database.

## Still to build (WBS-16.6)

- Wiring in `services/api`: one `Hub` in `AppState`, its own `events.subscribe()` loop calling
  `hub.handle_event`, and the hub handed to `chat` and `notification`.
- `/ws` endpoint in `services/api`, once identity's auth-core is on `develop`: the client first
  calls `POST /api/auth/ws-ticket` (Bearer) and connects with `/ws?ticket=…`; redeem it with
  `identity.redeem_ws_ticket(&ticket)` **before** the upgrade (`401`/`403` on failure), then
  `hub.connect(actor.id, actor.session)`, subscribe the rooms `chat` lists for the user, and
  pump the `Connection` into the socket (close codes for `CloseReason`). Design: identity auth
  spec, sections 8.4 and 11.3 (ADR 0013). An access token expiring while the socket is open
  does not close it.
- Document every `type` value and its `data` shape as `ToSchema` types so they appear in
  `contracts/openapi.json` for the web and Flutter clients.

## Rules

- The hub knows nothing about chat, notifications or Movie Nights: areas build envelopes, the
  hub delivers them.
- Delivery is best effort; the sending area stores the data before publishing, so clients can
  reload what they missed over REST.
