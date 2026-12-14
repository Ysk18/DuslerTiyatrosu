# Chat backend: a reference cycle through moderation sources (2026-11-22)

Found while finishing the chat backend (#60) on `feat/chat-backend`.

## Pitfall found

- **A `ContentSource` that holds its area's service leaks the whole `AppState`.** `chat`'s
  `ChatService` holds the `ModerationService` (for `screen`), and `services/api` registered
  `MessageSource(chat.clone())` with `moderation.set_source`. Moderation keeps its sources in an
  `Arc`, so moderation → source → chat → moderation never reaches zero: after a test dropped its
  `AppState`, the services and the test's connection pool stayed alive. `api`'s `auth_http`
  tests went from 2 s to over 30 s locally, and in CI they failed with
  `failed to connect to setup test database: PoolTimedOut`.
- **Fix:** a source holds only what it uses (`PgPool`, `EventBus`, `Hub`), never a service that
  holds moderation. `MessageSource::new(&chat)` and `RoomSource::new(&chat)` copy those parts.
  The same applies to every other area that registers a source and to any
  port registered after construction.
- **Test:** `services/api/tests/state_drop.rs` subscribes to `state.events`, drops the state and
  expects the channel to close within a second. It fails while any service outlives the state.
