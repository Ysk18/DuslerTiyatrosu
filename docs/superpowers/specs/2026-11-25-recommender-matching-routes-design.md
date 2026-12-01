# Film twins and matches over HTTP (WBS-9.2)

Status: accepted by the product owner on 2026-11-25. Owner: @Ysk18 (T-09).

The engine (WBS-9.1, #44) computes twin lists and stores match requests, but nothing serves them.
This spec adds the `/api/matches/*` routes and the use cases behind them, so the web screen
W-TWINS-02 (and later the mobile M-TWINS-02, WBS-9.3) can be built.

Requirements: FR-09.2–FR-09.6, FR-02.12, FR-03.4, UC-09.1. Design: `design/web/twins-verified.dc.html`
(W-TWINS-01, W-TWINS-02), `design/copy.md` (TWINS), `design/components.md` (`C-MATCH-BADGE`,
`C-RELATION-BUTTON`, `C-USER-CHIP`).

## What the screen needs

| Tab / state                                   | Shows                                                                                                | Route                              |
| --------------------------------------------- | ---------------------------------------------------------------------------------------------------- | ---------------------------------- |
| Twins                                         | Cards: avatar letter, name, blue tick, match %, up to 3 posters of shared favorites, relation button | `GET /api/matches/twins`           |
| Twin detail (side panel, `/twins/{username}`) | Match %, shared favorites, films they loved that the viewer has not watched                          | `GET /api/matches/twins/{user_id}` |
| Requests                                      | Received (newest first) and Sent, with Accept / Decline / Withdraw                                   | `GET /api/matches/requests`        |
| Matches                                       | Everyone the viewer is matched with                                                                  | `GET /api/matches`                 |
| Not enough ratings                            | "Rate {n} more films to find your film twins"                                                        | `status` of the twin list          |

## Routes

All take `actor: Actor` (bearer, `401` without a token). Users are referenced by `UserId`; the
answers carry the current username (`IdentityService::usernames`) and the blue tick
(`VerificationService::is_verified`, one call per answer, FR-03.4).

| Route                                          | Answer                                                                                                                                                     |
| ---------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `GET /api/matches/twins`                       | `TwinList { status, ratings_needed, twins: [TwinCard] }`                                                                                                   |
| `GET /api/matches/twins/{user_id}`             | `TwinDetail`; `404` unless the user is on the viewer's twin list now                                                                                       |
| `GET /api/matches/requests`                    | `MatchRequests { received: [RequestEntry], sent: [RequestEntry] }`                                                                                         |
| `POST /api/matches/requests` `{ "user_id" }`   | `{ "outcome": "requested" \| "matched" }`; `404` for an unknown or hidden user; `409` already sent / already matched; `422` yourself; `429` over the limit |
| `DELETE /api/matches/requests/{user_id}`       | `204`; `404` when the viewer never asked                                                                                                                   |
| `POST /api/matches/requests/{user_id}/approve` | `204`; `404` when there is no pending request                                                                                                              |
| `POST /api/matches/requests/{user_id}/decline` | `204`; `404` when there is no pending request                                                                                                              |
| `GET /api/matches`                             | `MatchList { matches: [MatchEntry] }`, newest first                                                                                                        |

DTOs:

- `UserCard { id, username, verified }`.
- `TwinCard { user: UserCard, match_percent, relation, shared_favorites: [FilmCard], shared_favorites_count }`:
  `match_percent` is `round(score × 100)`, 1–100 (choice 66); `shared_favorites` holds the first 3.
- `TwinDetail { user, match_percent, relation, shared_favorites, loved_unseen, films_hidden }`, each list at most 20.
- `FilmCard { id, title, release_year, poster_path }` from `CatalogService::summaries`; a film the
  catalog does not know is left out.
- `TwinList.status`: `ready`, `too_few_ratings` (with `ratings_needed = MIN_RATINGS − own ratings`)
  or `unavailable` (no model yet). `relation`: `none`, `request_sent`, `request_received`, `matched`.
- `RequestEntry { user: UserCard, sent_at }`, `MatchEntry { user: UserCard, matched_at }`.

## Rules (security pass)

- **Hidden users are `404`, never listed.** Every list and every use case leaves out users blocked
  in either direction (`AccessPolicy::blocked_with`, FR-09.6), users who opted out of film twins
  (`twin_opt_outs`, FR-02.12; they still get their own list) and suspended users
  (`visible_owners`). **Changed on 2026-11-29** (product owner, FR-09.6 in #104): the opt-out
  stops discovery only. Opted-out users leave twin lists, twin details and new requests, but
  keep their existing requests and matches (`domain::visibility`). Sending a request to, or opening the detail of, such a user is `404`, as
  for an id without an account. Today the policy is permissive (no block or opt-out tables
  yet); the calls are in place so authz-policy makes them real without a change here, and the
  tests use the policy's real answers.
- **A request names an existing, visible user.** `request_match` checks that the target has an
  account (`usernames`) and is visible before storing anything, so a random id is never stored
  or announced.
- **The detail follows the twin's privacy level (UC-09.1 step 4).** The film lists show the twin's
  ratings, so they are filled only when the viewer may see the twin's diary
  (`ensure_can_view(.., Scope::Diary)`); otherwise both lists are empty and `films_hidden` is
  `true`. The detail is only for users on the viewer's current list, so nobody reads a stranger's
  ratings through it.
- **Limits.** At most 30 new match requests per user per day (`KeyedLimit`
  `match_request_per_user`, provisional); lists are bounded: 20 twins, 20 films per detail list,
  received and sent requests at most 100 each, matches at most 200 (newest first).
- **Data.** Answers carry ids, usernames, the tick and the match %. No e-mail, no ratings other
  than the films the detail shows, no score of a user not on the list. Nothing personal is
  logged.

## Not in this task

- Quick rating in the "not enough ratings" state: needs profile's rating route (#54).
- Real twin lists in the running app: the ratings source is empty until the profile adapter is
  wired (WBS-10.1 part 6, after #54). The routes and screens are tested with test ratings.
- Notifications of requests and matches (T-12) and the "Message" action (T-11): the screen shows
  the button; chat owns the conversation.
- Mobile screens (WBS-9.3) use the same routes.

## Parts

1. `--design`: this spec.
2. `--routes`: use cases, routes, tests (`services/api/tests/matches_http.rs`), contract.
3. `--web-twins`: Twins tab, cards, detail panel.
4. `--web-requests`: Requests and Matches tabs, dialogs.
5. `--web-gate`: not enough ratings and empty states.
