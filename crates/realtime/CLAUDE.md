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
    `Topic::User(user)`. Dropping the `Connection` unregisters it. A user has at most
    `MAX_CONNECTIONS_PER_USER` (5): `Connection::activate()`, called once the socket is open,
    closes the oldest others with `CloseReason::Replaced`. A connection that is never
    activated (a refused or unfinished handshake) replaces nobody.
  - `subscribe(connection, room)` for the rooms `chat` confirms on connect;
    `join_room(user, room)` / `leave_room(user, room)` for every open connection of the user
    when they join or leave (FR-11.5).
  - `publish(topic, envelope) -> delivered`: never waits. A connection whose buffer
    (`DEFAULT_BUFFER` frames) is full is dropped as too slow; its `recv` then returns `None`.
  - `publish_except(topic, envelope, &skip)`: the same, but no connection of the users in
    `skip` gets it (chat leaves out the members blocked with a message's author, FR-11.13).
  - `disconnect_user(user)` (`UserSuspended`) and `disconnect_sessions(&[SessionId])`
    (`SessionsRevoked`) send `Outgoing::Close(reason)` and let go of the connections.
    `handle_event(&DomainEvent)` does both and ignores every other event.
  - `drop_all()` lets go of every connection without a reason (their `recv` returns `None`),
    for an event handler that missed events.
- Tests: `tests/hub.rs`, no sockets and no database.

## `/ws` (in `services/api/src/ws.rs`)

- The client calls `POST /api/auth/ws-ticket` (Bearer) and connects with `/ws?ticket=…` within
  30 s. Before the upgrade the handler redeems the ticket (`401`, `403`), calls
  `hub.connect`, then `identity.ensure_session_active` (spec §8.4) and
  `chat.subscribe_rooms`; the pump activates the connection once the socket is open. An access
  token expiring while the socket is open does not close it.
- The pump sends each `Envelope` as a JSON text frame, pings every 30 s and closes a socket
  silent for 75 s (checked when a ping is due, so after 75–105 s). Client messages are ignored
  (4 KiB at most). Every send has 10 s (`SEND_TIMEOUT`) and at most 1 MiB may wait in the write
  buffer: a client that stops reading is let go, also when its close frame cannot be sent.
  `pump_with` takes any sink and stream, so its unit tests use a socket that never reads.
- Close codes, for the web and Flutter clients:

  | Code   | Why                                                    | The client does                 |
  | ------ | ------------------------------------------------------ | ------------------------------- |
  | `4001` | `SessionEnded`: logout, password change, reset         | goes to the login screen        |
  | `4003` | `Suspended`                                            | shows the suspension            |
  | `4008` | `Replaced`: the user opened a sixth connection         | reconnects only when used again |
  | `1013` | the hub let go (too slow, or the server missed events) | reconnects, reloads over REST   |
  - A `1013` can also come before a logout or a suspension: a full buffer cannot take the
    reason. The reconnect then gets `401` or `403`, so the client still ends up right.
  - After `1006` (no close frame: a deploy restarts the API) and `1013`, the client waits a
    random 1–5 s before it reconnects, doubling up to 60 s, so every client does not ask for a
    ticket at the same moment.

- Clients: the Flutter app's `LiveConnection` (`apps/mobile/lib/core/live/live_connection.dart`)
  and the web's `live.ts` (#139) follow this table. Both close 1 s after the last screen stops
  listening and reload over REST on every open; the app also closes in the background.
- `services/api/src/jobs.rs` (`close_ended_connections`) forwards `SessionsRevoked` and
  `UserSuspended` to `hub.handle_event` on its own subscription, and calls `drop_all` when it
  lagged. Tests: `services/api/tests/ws.rs` (a real server and socket) and the unit tests in
  `ws.rs` (a socket that never reads).

## Still to build (WBS-16.6)

- Document every `type` value and its `data` shape as `ToSchema` types so they appear in
  `contracts/openapi.json` for the web and Flutter clients, with `chat.message` carrying the
  same names as the REST answers (after the chat routes, #100).

## Rules

- The hub knows nothing about chat, notifications or Movie Nights: areas build envelopes, the
  hub delivers them.
- Delivery is best effort; the sending area stores the data before publishing, so clients can
  reload what they missed over REST.
