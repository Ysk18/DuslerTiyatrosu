# Using the Solaris API

How to call the API from the web app, the Flutter app or a tool such as `curl` (WBS-18.5). The
routes themselves, with every parameter and answer, are in the Swagger UI; this guide explains
what they have in common and what Swagger cannot show: logging in, errors, paging, limits and
the live connection.

## Where it is

| What             | Where                                                                                           |
| ---------------- | ----------------------------------------------------------------------------------------------- |
| API, locally     | `http://localhost:8080/api/…` (`yarn dev`; Caddy sends `/api` and `/ws` to the API)             |
| Swagger UI       | [`http://localhost:8080/api/docs`](http://localhost:8080/api/docs): try routes with "Authorize" |
| The contract     | `GET /api/openapi.json`, committed as `contracts/openapi.json`                                  |
| TypeScript types | `packages/api-types` (`Schemas['…']`), used by the web app's `api()`                            |
| Dart client      | `apps/mobile/lib/api/generated` (`AppScope.of(context).api`)                                    |
| Live connection  | `ws://localhost:8080/ws?ticket=…` (`wss://` on HTTPS), see [below](#live-connection)            |

The contract is generated from the Rust code (`yarn api:generate`), and both clients are
generated from the contract. CI fails when any of them is out of date, so never write a request
or answer type by hand.

## Conventions

- **JSON** in and out, field names in `snake_case`. Send `Content-Type: application/json`.
- **Times** are RFC 3339 in UTC (`2026-12-04T12:00:00Z`); **dates** without a time are
  `YYYY-MM-DD`.
- **Ids:** users, lists, diary entries and other Solaris records have UUIDs; films and people
  use their TMDB number (`/api/films/603`); cinemas are addressed by username
  (`/api/profiles/{username}`), which can change, so store the user's id, not the name.
- **Writes** answer `201` with the new record, `200` with the changed record, or `204` with no
  body; each route lists which in Swagger.

## Logging in

Spec: `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (ADR 0013).

1. `POST /api/auth/register` creates an unverified account and e-mails a link (Mailpit,
   `http://localhost:8025`, shows it locally). `POST /api/auth/verify-email` takes its token.
   - `register`, `verify-email/resend` and `password/forgot` answer `202` whatever the address
     (SEC-30), so a client cannot tell whether an account exists.
   - The links carry their token in the fragment (`/verify-email#token=…`,
     `/reset-password#token=…`), so it never reaches a server log; the page posts it.
   - A forgotten password works the same way: `POST /api/auth/password/forgot` e-mails a link,
     and `POST /api/auth/password/reset` takes its token and the new password.
2. `POST /api/auth/login` answers a `TokenResponse`: an **access token** (`access_token`, valid
   15 minutes, `expires_in: 900`) and the account (`user`).
3. Send the access token on every call: `Authorization: Bearer <access_token>`. In Swagger,
   operations with a lock need it; "Authorize" takes the token.
4. Before it expires, `POST /api/auth/refresh` gives a new access token and a new refresh token.

Where the **refresh token** lives depends on the client:

| Client          | Sends                     | Gets the refresh token                                                               |
| --------------- | ------------------------- | ------------------------------------------------------------------------------------ |
| Web (same site) | nothing extra             | an `HttpOnly` cookie `__Host-solaris_refresh` (`Path=/`); JavaScript never sees it   |
| App or a tool   | header `X-Client: mobile` | `refresh_token` in the JSON body; send it back in the body of `refresh` and `logout` |

- **Refresh tokens rotate:** each one works once. Using an old one again ends the whole session
  (it looks stolen), so callers that refresh at the same time must share one refresh.
- A session ends 30 days after its last use and at the latest 90 days after the login.
- Cookie requests to `refresh`, `logout` and `web-handoff/redeem` must come from the site itself
  (`Origin` check, SEC-100).
- `POST /api/auth/logout` ends this session, `logout-all` every session of the user, and
  `DELETE /api/auth/account` deletes the account. Their open live connections close too.
- A route whose summary says **"Login is optional"** answers guests, and answers more (or
  answers private things) when a token is sent.

On a `401` from any route outside `/api/auth/*`, refresh once and send the request again; if
the refresh fails, the user is logged out. Under `/api/auth/*` a `401` from login or
`password/change` is an answer to what the user typed (a wrong password), so do not refresh
there. The routes under `/api/auth/*` that need a login (`me`, `ws-ticket`, `web-handoff`,
`logout-all`, `DELETE account`) answer `401` when the access token has expired: refresh
_before_ the call when the token is about to expire (the web's `callWithFreshToken`), and do
not retry after a `401`.

## Errors

Every error has the same shape, whatever the route:

```json
{ "error": { "code": "not_found", "message": "Not found." } }
```

The `message` is written for users and can be shown as it is; decide in code by `code`.

| Status | `code`               | Means                                                                                                                    |
| ------ | -------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `401`  | `unauthorized`       | no token, an expired one, or wrong login details                                                                         |
| `403`  | `forbidden`          | logged in, but the role does not allow it (moderator and admin routes)                                                   |
| `403`  | `email_not_verified` | login with the right password before the e-mail address is verified                                                      |
| `403`  | `account_suspended`  | the account is suspended: show the suspension screen. Every call answers this until the suspension ends; keep the tokens |
| `404`  | `not_found`          | it does not exist, **or the caller may not see it** (a block, a private profile)                                         |
| `409`  | `conflict`           | it clashes with what is there (a taken username, a film already on the list)                                             |
| `422`  | `validation`         | the input is wrong: a missing or malformed field, a number out of range, bad JSON                                        |
| `429`  | `rate_limited`       | too many attempts; the `Retry-After` header says how many seconds to wait                                                |
| `500`  | `internal`           | a fault on the server; the details are only in the server log                                                            |

`404` for hidden things is on purpose: an answer must not tell whether a blocked user or a
private record exists.

## Lists and paging

Lists are always bounded, and most come in pages:

- **`?page=`** starts at **1** (also when left out). The answer has `page` and `has_more`; ask
  for the next page while `has_more` is `true`. The page size depends on the list (20 films in
  search, 30 diary entries, 50 blocked users) and is in each route's description, with the
  highest page number allowed.
- **The moderation queue** uses a cursor instead: pass the answer's `next` as `?after=` until
  `next` is `null`, so items reviewed meanwhile do not shift the pages.
- Short lists (genres, people search, "For you") come whole, with their limit in the
  description.

## Limits

Anything a user can do over and over has a limit (`docs/security.md`): logins, sign-ups,
password resets, reports, list changes, uploads and others. A route with a limit lists `429` in
Swagger. Over the limit, the answer is `429 rate_limited` with `Retry-After: <seconds>`; wait
that long. Limits count per user, per client IP or per e-mail address (login failures,
verification resends, password resets), as the route says. Some records also have
a maximum (100 lists per user, for example), which answers `422` or `409` as the route says.

## Live connection

One WebSocket per client carries everything that happens while the user is looking: it is how
the server pushes, never a way to send. Protocol and close codes: `crates/realtime/CLAUDE.md`.

1. **Ticket:** `POST /api/auth/ws-ticket` with the access token answers `{ "ticket": "…" }`,
   single-use and valid for 30 s. The access token never goes into a URL.
2. **Connect:** `GET /ws?ticket=<ticket>` (`wss://` when the API is on HTTPS). A used or expired
   ticket answers `401`, a suspended user `403`, before the upgrade.
3. **Frames** are JSON text: `{ "type": "<area>.<event>", "data": { … } }`. Their `data`
   shapes are schemas in the contract (named `…Frame`), so the clients use generated types.
   Ignore a `type` you do not know.
4. **The client sends nothing;** the server pings every 30 s and closes a connection that has
   not answered for 75 s.

| Close code             | Why                                      | The client does                                                |
| ---------------------- | ---------------------------------------- | -------------------------------------------------------------- |
| `4001`                 | the session ended (logout, new password) | goes to Log in                                                 |
| `4003`                 | the account was suspended                | shows the suspension                                           |
| `4008`                 | the user opened a sixth connection       | connects again only when the user comes back to the app        |
| `1006`, `1013`, others | the server restarted or let go           | waits a random 1–5 s, doubling up to 60 s, then connects again |

Delivery is **best effort**: whatever a frame announces is stored first, so after every
(re)connect a client reloads what it shows over REST. Each client keeps one connection for all
its screens (the web's comes with #139, the app's with #156).

Areas add their frame types to this section when they publish them. Today's frames:

| `type`                     | Goes to                                                                            | `data`                                                  | When                                                                                                                                                        |
| -------------------------- | ---------------------------------------------------------------------------------- | ------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `chat.message`             | the room's members                                                                 | `MessageView`, the same JSON as the history             | a message or a Movie Night / Film Event card arrives                                                                                                        |
| `chat.message_deleted`     | the room's members                                                                 | `MessageGoneFrame { room, id }`                         | its author or a room moderator deleted it: show "Message deleted"                                                                                           |
| `chat.message_removed`     | the room's members                                                                 | `MessageGoneFrame { room, id }`                         | a Moderator removed it: drop it                                                                                                                             |
| `chat.spoiler_mark`        | the room's members                                                                 | `SpoilerMarkFrame { room, id, marked }`                 | a room moderator marked message `id` as a spoiler, or removed the mark: hide or show it                                                                     |
| `chat.member_left`         | the room's members                                                                 | `MemberLeftFrame { room, user }`                        | `user` left or was removed (their own devices hear it too)                                                                                                  |
| `chat.room_closed`         | the room's members                                                                 | `RoomClosedFrame { room }`                              | the last member left, or a Moderator removed the room                                                                                                       |
| `chat.room_changed`        | the room's members; after a new block only its two sides, for the rooms they share | `RoomChangedFrame { room }`                             | somebody joined, a room role changed, the room got a new name or description, or a block hides messages (SEC-CHAT-16): read the room and its messages again |
| `screenings.night_updated` | the room's members                                                                 | `{ id }`                                                | a Movie Night changed: reload it                                                                                                                            |
| `screenings.event_updated` | the room's members                                                                 | `{ id }`                                                | a Film Event changed: reload it                                                                                                                             |
| `notification.created`     | all of the user's devices                                                          | `{ notification, unread }`                              | a new notification                                                                                                                                          |
| `notification.updated`     | all of the user's devices                                                          | `{ notification, unread }`                              | an unread message notice combined another message, or an unread removal notice took the reason of a later removal (#465), and moved to the top              |
| `notification.read`        | all of the user's devices                                                          | `{ id, unread }`, `id` is `null` for "Mark all as read" | read here or on another device                                                                                                                              |
| `notification.deleted`     | all of the user's devices                                                          | `NotificationDeletedFrame { ids, unread }`              | they went with a left or closed room, removed content or a withdrawn match request: drop them                                                               |

`notification.read` also reaches the device that marked the row, often before the answer to its
`POST`: set the counter from `unread` (or `GET /api/notifications/unread`), never lower it by one.

Room frames reach only connections subscribed to the room: a connection is subscribed to the
user's open rooms and conversations when it opens and follows joins and leaves after that.

## The areas

The Swagger UI groups routes by area; each area's owner keeps its routes and their
descriptions.

| Tag               | Covers                                                                         | Owner                     |
| ----------------- | ------------------------------------------------------------------------------ | ------------------------- |
| `auth`            | accounts, sessions, tokens, the live connection ticket, web hand-off           | @eemreyazc                |
| `users`           | username, country, privacy settings, blocks                                    | @eemreyazc                |
| `catalog`         | films, people, genres, "Coming Soon" (from TMDB, cached)                       | @akifdundar               |
| `profile`         | cinemas, diary, ratings, reviews, watchlist, lists, photos, statistics         | @cigdemahmet27            |
| `recommendations` | "For you" and "People who liked this also liked"                               | @Ysk18                    |
| `admin`           | the Admin's users, roles, suspensions and statistics                           | @eemreyazc                |
| `verification`    | blue tick applications and the Admin's decisions                               | @Ysk18                    |
| `matches`         | match requests, matches and taste twins                                        | @Ysk18                    |
| `chat`            | rooms, private conversations, members, room moderators, invite codes, messages | @tahacali                 |
| `notification`    | the notification list, the unread counter, read marks                          | @tahacali                 |
| `screenings`      | Movie Nights (votes, the pick) and Film Events (going, tickets)                | @itu-itis23-ciftcia22     |
| `moderation`      | reports and the moderator queue                                                | @itu-itis23-ciftcia22     |
| `system`          | health                                                                         | everyone (`services/api`) |

## Keeping it right

- A new route carries `#[utoipa::path]` with a doc comment (its first line is the summary in
  Swagger), every answer it can give (`401` for a route that takes `Actor`, `422`, `429` when it
  has a limit) and `security(("bearer" = []))` when it needs a login.
- Request and answer types derive `ToSchema` and have doc comments on their fields; live frames
  get a `…Frame` type in the contract.
- Run `yarn api:generate` and commit the contract and both clients with the change.
- A new convention (an error code, a header, a paging style) goes into this guide in the same
  PR.
