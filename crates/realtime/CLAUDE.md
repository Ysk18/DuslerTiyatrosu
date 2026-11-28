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
    `MAX_CONNECTIONS_PER_USER` (5): a sixth closes the oldest with `CloseReason::Replaced`.
  - `subscribe(connection, room)` for the rooms `chat` confirms on connect;
    `join_room(user, room)` / `leave_room(user, room)` for every open connection of the user
    when they join or leave (FR-11.5).
  - `publish(topic, envelope) -> delivered`: never waits. A connection whose buffer
    (`DEFAULT_BUFFER` frames) is full is dropped as too slow; its `recv` then returns `None`.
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
  `chat.subscribe_rooms`. An access token expiring while the socket is open does not close it.
- The pump sends each `Envelope` as a JSON text frame, pings every 30 s and closes a socket
  silent for 75 s. Client messages are ignored (4 KiB at most).
- Close codes, for the web and Flutter clients:

  | Code   | Why                                                    | The client does                 |
  | ------ | ------------------------------------------------------ | ------------------------------- |
  | `4001` | `SessionEnded`: logout, password change, reset         | goes to the login screen        |
  | `4003` | `Suspended`                                            | shows the suspension            |
  | `4008` | `Replaced`: the user opened a sixth connection         | reconnects only when used again |
  | `1013` | the hub let go (too slow, or the server missed events) | reconnects, reloads over REST   |

- `services/api/src/jobs.rs` (`close_ended_connections`) forwards `SessionsRevoked` and
  `UserSuspended` to `hub.handle_event` on its own subscription, and calls `drop_all` when it
  lagged. Tests: `services/api/tests/ws.rs` (a real server and socket).

## Still to build (WBS-16.6)

- Document every `type` value and its `data` shape as `ToSchema` types so they appear in
  `contracts/openapi.json` for the web and Flutter clients, with `chat.message` carrying the
  same names as the REST answers (after the chat routes, #100).

## Rules

- The hub knows nothing about chat, notifications or Movie Nights: areas build envelopes, the
  hub delivers them.
- Delivery is best effort; the sending area stores the data before publishing, so clients can
  reload what they missed over REST.
