# Screenings design: Movie Nights and Film Events

- **Date:** 2026-11-19
- **Author:** @itu-itis23-ciftcia22 (screenings owner)
- **Plan:** T-13 (WBS-13.1), T-14 (WBS-14.1); FR-13.1–FR-13.13, FR-14.1–FR-14.8, NFR-32–NFR-35
- **Screens:** `M-NIGHT-*`, `W-NIGHT-*`, `M-EVENT-*`, `W-EVENT-*` (`design/`, #56)
- **Reviewers:** @tahacali (chat, notification, realtime), @Ysk18 (group suggestions),
  @akifdundar (`db/`, catalog), @eemreyazc (identity, architecture)

## 1. Scope

This document describes the backend of the `screenings` crate: its tables, the pure rules, the
use cases, the jobs and the routes. The web and Flutter screens (WBS-13.2, 13.3, 14.2, 14.3)
build on the routes of section 12.

The crate is built in parts, each one test-first:

| Part        | Contents                                                       | Needs on `develop`             |
| ----------- | -------------------------------------------------------------- | ------------------------------ |
| `--design`  | this document                                                  | nothing                        |
| `--domain`  | the pure rules of sections 4–8 in `domain.rs`, with unit tests | nothing                        |
| `--store`   | migration, with tests of what the schema guarantees            | #57 (room ids), #69 (user FKs) |
| `--nights`  | Movie Night use cases up to the result, with their queries     | #57                            |
| `--events`  | Film Event use cases with their `store.rs` queries             | #57                            |
| `--service` | `ContentSource`, room event handlers, notices, live updates    | #60 (events, `broadcast`), #61 |
| `--jobs`    | the minute job (section 11), closing the vote, the pick (V5)   | #61 (runtime), `--service`     |
| `--http`    | routes and `ApiDoc`                                            | #69 (`Actor` extractors)       |

The first PR (`feat/screenings-core`) holds the design and the domain rules, so the team can
review the rules before any table exists.

## 2. Dependencies

`screenings` is in layer 5 and calls the services below it directly.

| Needed                                               | From                                               | State         |
| ---------------------------------------------------- | -------------------------------------------------- | ------------- |
| `ensure_member`, `members`, `post_card`              | `chat` room contract                               | #57, approved |
| `RoomMemberLeft`, `RoomClosed` events                | `chat` (asked on #57 and #60)                      | to be added   |
| `broadcast(room, kind, data)` for live counts        | `chat` (room contract spec §8 question 2)          | to be added   |
| `group_suggestions`, `group_scores`                  | `recommender` (spec 2026-11-16, §3.3)              | #81, merged   |
| `summaries(&[FilmId])`: title, poster, year, runtime | `catalog`                                          | #61, merged   |
| short summary (overview) of a film                   | `catalog`: not in `FilmSummary` yet (FR-13.5 card) | to be asked   |
| `blocked_with`, `is_suspended`, `Actor`              | `identity` auth-core                               | #69           |
| `screen`, `check_link`, `ContentSource`              | `moderation`                                       | on `develop`  |

Until a dependency lands, the part that needs it waits; the domain rules need none of them.

## 3. Data model

Schema `screenings`. Rooms belong to `chat`, so `room_id` has no foreign key (only
`identity.users` and `catalog.films` may be referenced). User columns follow ADR 0020 (#69): a
user's own rows cascade; a column about a shared row is `SET NULL` with a name snapshot.

```text
movie_nights
  id               uuid PK                 -- MovieNightId, created before screening the title
  room_id          uuid NOT NULL           -- chat room (kind public, private or direct)
  created_by       uuid NULL  → identity.users ON DELETE SET NULL
  created_by_name  text NOT NULL           -- shown as "<name> (deleted)" after deletion
  title            text NULL               -- 1–80 characters, screened
  starts_at        timestamptz NOT NULL    -- UTC; clients send an offset (NFR-34)
  voting_deadline  timestamptz NOT NULL
  state            text NOT NULL CHECK (state IN
                     ('voting','awaiting_pick','scheduled','live','ended','cancelled'))
  winner_film_id   bigint NULL → catalog.films
  ends_at          timestamptz NULL        -- starts_at + runtime, set when the winner is known
  time_changed_at  timestamptz NULL        -- "time changed" flag on the card (FR-13.10)
  cancel_reason    text NULL CHECK (cancel_reason IN
                     ('creator','room_moderator','no_participants','no_film','room_closed','moderation'))
  vote_reminder_at timestamptz NULL        -- job step done (NFR-33)
  removed_at       timestamptz NULL        -- hidden by moderation (M2, FR-15.6)
  created_at       timestamptz NOT NULL

night_participants (night_id, user_id) PK
  user_id → identity.users ON DELETE CASCADE, joined_at

night_candidates (night_id, film_id) PK
  film_id → catalog.films, source text CHECK (source IN ('suggested','added')),
  added_by uuid NULL → identity.users ON DELETE SET NULL, added_by_name text NULL,
  added_at timestamptz   -- "added first" order of FR-13.7

night_votes (night_id, film_id, user_id) PK
  yes boolean, voted_at
  (night_id, film_id) → night_candidates ON DELETE CASCADE
  (night_id, user_id) → night_participants ON DELETE CASCADE  -- leaving or deleting the
                                                               -- account takes the votes

film_events
  id, room_id, created_by (SET NULL), created_by_name, film_id → catalog.films,
  starts_at, venue_name (1–100), venue_address (1–200), festival_url NULL, ticket_url NULL,
  note NULL (≤ 500), changed_at NULL, cancelled_at NULL, cancel_reason NULL,
  reminder_at NULL, removed_at NULL, created_at

event_participants (event_id, user_id) PK
  user_id → identity.users ON DELETE CASCADE, has_ticket boolean, joined_at
```

Migration: `*_screenings_create_tables.sql`. Both tables were on `develop`, so the
`catalog.films` (`ON DELETE RESTRICT`, db rules on #63) and `identity.users` keys are in it, with
an index on every user column. CHECKs back up the rules the service applies first: N1's
`voting_deadline < starts_at`, the states of section 4, `cancel_reason` only on a cancelled
night or event, a winner and `ends_at` together (V6), text lengths and `https://` links.
`crates/screenings/tests/schema.rs` tests them.

## 4. Movie Night states (FR-13.6–FR-13.10)

```text
            deadline, a "yes" exists             starts_at              ends_at
 voting ───────────────────────────────▶ scheduled ─────────▶ live ─────────▶ ended
   │  deadline, no "yes"                    ▲
   └──────────────▶ awaiting_pick ──────────┘  creator picks a candidate
                         │ starts_at passes without a pick
                         ▼
 voting, awaiting_pick, scheduled ─────────▶ cancelled   (creator, room moderator, last
                                                          participant leaves, room closed,
                                                          moderation)
```

- **D1.** The design's "voting", "result", "live", "ended", "cancelled" are these states;
  "time changed" is `time_changed_at`; "6 of 7 voted" and "too late to join" are computed (#56,
  question 35).
- **D2.** `live` and `ended` are never cancelled; a live night can only be removed by
  moderation, which hides it (FR-15.6). A removed night is skipped by the minute job (J1), so a
  removed live night stays `live` and never reaches `ended`. Nobody but staff sees it, so this
  is harmless (#92 review).
- **D3.** Every transition is one conditional `UPDATE … WHERE state = <from>`, so two callers
  (a job and a user) can never apply the same step twice (NFR-33).

## 5. Creating, joining and changing (FR-13.1–FR-13.3, FR-13.10)

- **N1. Times.** `now < voting_deadline < starts_at ≤ now + 180 days`. The limit catches a
  mistyped year and keeps nights with a stale vote out of the rooms; 180 days leaves room for a
  night planned around a season or a holiday (open question 1, answered on #70). Clients send times with their UTC offset;
  the server stores UTC (NFR-34).
- **N2. Create.** The creator must be a member of the room (`ensure_member`). The title is
  screened with `ContentRef { MovieNight, id }` before the insert. The creator is the first
  participant. In a private conversation (room kind `Direct`) both users become participants
  (UC-13.1 A1). Then the suggestions of section 6 are added, the card is posted with
  `post_card`, and the creation notice is published after commit.
- **N3. Join and leave.** Room members join and leave while the state is `voting` and
  `now < voting_deadline`. Joining twice or leaving twice changes nothing. Leaving removes the
  participant's votes. After a join or a leave, the suggestions are refreshed (section 6).
  Adding a film and voting need a participant (`Forbidden` for a member who is not one); a
  closed vote or a cancelled night is `Conflict`.
- **N4. Last participant.** When the last participant leaves, the night is cancelled
  (`no_participants`); the design shows this as `M-NIGHT-03.leaving-as-the-last-participant`.
- **N5. Creator.** The creator may leave like anyone else and keeps the creator's rights while
  they are a member of the room.
- **N6. Change the time (FR-13.10).** The creator or a room moderator (`RoomRole::can_moderate`)
  may change `starts_at` (and `voting_deadline` while voting is open) in states `voting`,
  `awaiting_pick` and `scheduled`. The new times follow N1, with one difference: once voting has
  closed, only `starts_at` changes and it must be in the future. `time_changed_at` is set and the
  participants are notified. `ends_at` moves with `starts_at`.
- **N7. Cancel (FR-13.10).** Same people, same states. The participants are notified.

## 6. Candidates and suggestions (FR-13.4, UC-10.2)

- **C1. Limits.** At most 10 candidates; a film appears at most once; at most 5 candidates with
  `source = suggested` (voted ones included).
- **C2. Adding.** A participant adds a film from the catalogue while voting is open. A full list
  (10) or a duplicate is refused with `Validation` (UC-13.1 E2,
  `W-NIGHT-04.add-a-film-full-or-duplicate`). Added films stay until the night ends.
- **C3. Refresh.** At creation, and after every join or leave:
  1. remove the suggested candidates that have no vote;
  2. ask `group_suggestions(participants, exclude = films still on the night, limit)` with
     `limit = min(5 − remaining suggested, 10 − remaining candidates)`;
  3. add the answers in order as `suggested`.
     Steps 1–3 are skipped while only one participant is left and that participant did not
     create the night (`domain::may_refresh`): the list stays, so a match who leaves never shows
     the room the other user's personal list (amended 2026-12-16 for SR-15, #268).

  The participants passed are the current ones without suspended users and are already checked
  for membership (the recommender does no access check). With no model or no counted
  participant, the recommender answers popular films (NFR-22), so the list is never empty
  because of the engine.

  `screenings` asks through its own small trait, `GroupFilms::suggestions(group, exclude,
limit)`, passed to `ScreeningsService::new`. `services/api` passes `RecommendedFilms`, which
  forwards `RecommenderService::group_suggestions` and returns its `films` (#81); the tests use
  a fake. The refresh
  holds the night's row lock, so two joins cannot add the same suggestions twice.

- **C4.** If the recommender call fails, the night is still created or the join still happens;
  the refresh is skipped and logged. A later join or leave tries again.

## 7. Voting and the winner (FR-13.5–FR-13.7)

- **V1. Vote.** A participant sets `yes` or `no` for a candidate while voting is open
  (`PUT`, so a repeated request is the same vote, NFR-32). Changing a vote overwrites it.
- **V2. What others see.** While voting is open, everyone sees how many participants have voted
  on every candidate (`6 of 7 voted`), never the votes; each participant sees their own votes.
- **V3. Closing.** Voting closes at `voting_deadline` and not earlier (FR-13.6), by the job.
- **V4. Winner.** The candidate with the most "yes" votes wins. A tie is broken by
  `group_scores(final participants, tied films)`:
  - the tied candidates are ranked by `GroupScore` (`passes_floor`, then `mean`);
  - the score decides only if every tied candidate has a score and the best score is unique;
  - otherwise (no engine, a film without a score, or equal best scores) the candidate added
    first among the best wins.

  The rule is a pure function of the tally, the scores and `added_at` (unit tests in `domain`).

- **V5. No "yes".** The state becomes `awaiting_pick`; the creator picks one of the candidates
  (`M-NIGHT-05.no-yes-creator-picks`). If the creator is no longer a room member, a room
  moderator may pick. If nobody picks before `starts_at`, the night is cancelled (`no_film`,
  open question 2).
- **V6. Result.** `winner_film_id` and `ends_at = starts_at + runtime` are stored together with
  the state `scheduled`; an unknown runtime counts as 120 minutes. The result screen shows the
  winner, the start, the countdown and "Where to watch" (FR-13.8), read from `catalog`.

## 8. Film Events (FR-14.1–FR-14.8)

- **E1. Create.** A room member creates an event in a room of kind public or private (not in a
  private conversation, #56 question 3) with a catalogue film, `starts_at` (future, ≤ 365 days),
  venue name and address, and optional festival link, ticket link and note. The venue and the
  note are screened together as one text with `ContentRef { FilmEvent, id }`; each link goes
  through `check_link` (HTTPS only, no blocked domain, FR-15.3). A film outside the catalogue is
  `Validation`. The creator is the first one going. The card is posted with `post_card` after
  the commit; a failed card is logged and does not undo the event.
- **E2. Going.** Room members join ("Going") and leave until `starts_at`. Leaving also removes
  the ticket mark. After `starts_at` the event shows "already started" and refuses joins
  (UC-14.2 E1).
- **E3. Ticket.** A participant marks and unmarks "I have a ticket". `GET
/api/film-events/tickets` returns the caller's ticket cards for events that are not cancelled
  and started at most 36 hours ago, the 20 soonest by `starts_at` (SEC-SCR-05); the client hides a card after the
  end of the event's day in the user's own time zone (FR-14.4).
- **E4. Change and cancel (FR-14.6).** The creator or a room moderator (the owner included)
  changes the time, or cancels, before `starts_at`; only the creator changes the venue, links or
  note, since moderation attributes them to the creator (a room moderator's change of them is
  `Validation`, SR-24, added 2026-12-21). The edit form sends
  every editable field (`FilmEventChange`), so a link is removed by sending none. A started or
  cancelled event is `Conflict` before the fields are checked; otherwise texts and links are
  checked as in E1. The cancel reason is `creator` or `room_moderator`, by who acted.
  `changed_at` is set; the participants are notified; ticket cards follow automatically, since
  they are read from the event.
- **E5. Reminder (FR-14.5).** The job notifies every participant 24 hours before `starts_at`,
  once (`reminder_at`; an event moved later is reminded again, J1).
- **E6. States** are not stored apart from `cancelled_at`: upcoming, today, started and past
  come from `starts_at` (#56, question 35).

## 9. Access, blocks and deletion

- **A1. Visibility (FR-13.11, FR-14.7).** Every read and write starts with
  `chat.ensure_member(actor, room)`. A non-member, a removed member and a closed room all get
  `NotFound`, never `Forbidden` (FR-02.5). Membership is never cached.
- **A2. Blocks and suspension.** Participant lists, "added by" names and the "going" list leave
  out users in `policy.blocked_with(viewer)` and suspended users. The counts (`7 participants`,
  `6 of 7 voted`) count everyone, so they stay the same for every viewer. Suspended users are
  also left out of the group passed to the recommender. The creator is the exception: the
  card always names them (`created_by`, `created_by_name`), also to a viewer they are blocked
  with, because the creator is who can change, cancel or pick for the night or event (N6, N7,
  V5, E4), and a member needs to know whose plan it is (#89 review).
- **A3. Room events.** On `RoomMemberLeft` and `RoomMemberRemoved` the user leaves the room's
  nights that are not live or over, and its upcoming events (with their ticket marks). Before
  the voting deadline this is a normal leave (N3, N4); after it, only the participant list
  changes and the result stays. On `RoomClosed` the room's open nights and upcoming events are cancelled
  (`room_closed`) and their participants notified. Handlers are idempotent.
  Account deletion removes the participant row before chat's `RoomMemberLeft` arrives (#86), so
  the handler cancels a voting night that has no participants left whether or not it removed
  one itself. `services/api/src/jobs.rs` forwards the events; a lagging bus drops events and
  there is no catch-up yet (`SEC-SCR-04`).
- **A4. Account deletion (ADR 0020, FR-01.19).** Participants, votes and ticket marks cascade.
  Nights and events created by the user stay (`created_by` becomes `NULL`, the name snapshot
  remains); room moderators can still change or cancel them, and V5 lets them pick. They stay
  moderated (SR-22, added 2026-12-21): `snapshot` answers with no author and the name snapshot,
  so members report them, the blocked-domain scan finds their links and staff remove them; only
  a suspension and the author's notice have nobody to go to.

## 10. Moderation

- **M1. Screening.** Titles, venue texts and notes go through `moderation.screen` before they
  are stored; links through `check_link`. A blocked text is `Validation` with the reason; the
  form keeps the input (`M-EVENT-01.link-refused`).
- **M2. `ContentSource`.** `screenings` implements it for `MovieNight` and `FilmEvent`:
  `snapshot` returns the creator and the texts (title; venue, note and links) for room members
  and staff; `remove` cancels the night or event (`moderation`), notifies its participants as a
  cancellation does and hides it from everyone except staff (FR-15.6). Both are idempotent.
  `services/api` registers them with `set_source`. A live night is hidden and stays live (D2).
  A removal sends no `screenings.night_updated` / `event_updated` frame yet: the sources hold
  `RoomAccess`, which cannot broadcast, so an open room shows the card until it reloads. Planned:
  a `broadcast` on chat's `RoomAccess` (chat owner, #92 review).
  The sources hold the pool and `chat::RoomAccess` (membership without a `ChatService`), never a
  service: both services hold moderation, which holds the sources (dev log 2026-11-22). A night
  or event whose creator deleted their account has no author to report, so its snapshot is
  `NotFound`; the participants' notice on removal comes with J2.

## 11. Jobs, notifications and live updates

- **J1. The minute job** (`ScreeningsService::run_due(now)`), started by `services/api`:
  1. send the voting reminder one hour before the deadline to participants who have not voted
     on every candidate (FR-13.12), once (`vote_reminder_at`);
  2. close voting that has reached its deadline (V3–V5);
  3. cancel `awaiting_pick` nights whose start has passed (V5);
  4. make `scheduled` nights live at `starts_at` and end live nights at `ends_at` (FR-13.9);
  5. send Film Event reminders (E5).

  Every step is a conditional update, so running the job twice, or after a restart, does each
  step once (NFR-33). The job takes `now` as a parameter, so tests use a fixed clock. A night
  that is behind takes every due step in one run; a night whose step fails is logged and tried
  again the next minute without holding up the others, and so is a reminder claim that fails
  (steps 1 and 5). One run looks at 500 nights at most.
  Known limit (#90 review): a night whose step keeps failing stays at the front of the due list
  (`ORDER BY least(voting_deadline, starts_at)`), so 500 or more such nights would keep the
  rest waiting. Each failure is logged; at our scale this is accepted, and the fix, if it is
  ever needed, is to skip a night for a while after it failed.
  All five steps are built (`run_due`, `jobs::every_minute`); steps 1 and 5 claim the reminder
  with a conditional update and send their notice (J2). A reminder is sent at most once: the
  claim commits before the recipients are read and the notice is published, so a failure or a
  restart in between loses that reminder (accepted for a reminder; #208 review). Moving the
  deadline or the event later clears the claim (`vote_reminder_at`, `reminder_at`), so the
  reminder comes again before the new time; moving it earlier does not, since the change itself
  is announced.

- **J2. Notifications (FR-13.12, FR-14.5, FR-14.6).** `notification` cannot ask `chat` who is in
  a room (layer 3 below layer 4), so `screenings` puts the recipients into the event (agreed on
  #57). A recipient who no longer sees the room is left out, a job's notice included: a block
  hides a private conversation from both users (SR-23, added 2026-12-21). One new kernel variant (free under ADR 0016) carries all screening notices:

  ```rust
  /// A Movie Night or Film Event notice for `recipients` (FR-13.9, FR-13.10, FR-13.12,
  /// FR-14.5, FR-14.6). `kind`: "night_created", "vote_reminder", "night_decided",
  /// "night_pick_needed", "night_live", "night_changed", "night_cancelled",
  /// "event_changed", "event_cancelled", "event_reminder".
  ScreeningNotice { kind: &'static str, room: RoomId, target: Uuid, recipients: Vec<UserId> },
  ```

  `MovieNightCreated` stays in the kernel unused (removing it would need an ADR); the
  architecture table is updated. Recipients: on creation, the other room members (or the other
  user of the conversation); otherwise the participants. Events are published after commit.
  Built (`service/notices.rs`): a user's change leaves out that user and everyone blocked with
  them (FR-12.5), since the notice carries no actor for notification to filter; a pick-needed
  notice goes to whoever may pick (V5); a removal by moderation and a closed room send none.

- **J3. Live updates.** After a change, `screenings` calls
  `chat.broadcast(room, "screenings.night_updated" | "screenings.event_updated", { id })`. The
  frame carries only the id; clients reload the night, so no per-user data (own votes,
  block-filtered lists) is sent to the whole room. Built: sent after a create, join, leave,
  candidate, vote, time change, cancel, pick, a minute-job step and a room member leaving; not
  for a ticket mark, which only its owner sees, nor for a closed room or a moderation removal,
  which the members can no longer open. The web Movie Night and Film Event pages reload on the frame
  with their id and whenever the live connection opens again (frames may have been missed).

## 12. Routes

All routes take `actor: Actor` (login required). Bodies use `kernel::JsonBody` (ADR 0022).

| Method and path                                     | Use case                                        | Errors                          |
| --------------------------------------------------- | ----------------------------------------------- | ------------------------------- |
| `POST /api/movie-nights`                            | create (N2)                                     | 404 room, 422 times or text     |
| `GET /api/movie-nights/{id}`                        | detail with candidates                          | 404                             |
| `GET /api/rooms/{room}/movie-nights?page=`          | the room's nights, newest first, 20 a page      | 404, 422 page                   |
| `PATCH /api/movie-nights/{id}`                      | change the time (N6)                            | 404, 403 not allowed, 409 state |
| `POST /api/movie-nights/{id}/cancel`                | cancel (N7)                                     | 404, 403, 409                   |
| `PUT`/`DELETE /api/movie-nights/{id}/participation` | join / leave (N3)                               | 404, 409 voting closed          |
| `POST /api/movie-nights/{id}/candidates`            | add a film (C2)                                 | 404, 409 closed, 422 full/dup   |
| `PUT /api/movie-nights/{id}/votes/{film}`           | vote (V1)                                       | 404, 403 not a participant, 409 |
| `POST /api/movie-nights/{id}/pick`                  | the pick (V5)                                   | 404, 403, 409, 422              |
| `POST /api/film-events`                             | create (E1)                                     | 404, 422                        |
| `GET /api/film-events/{id}`                         | detail                                          | 404                             |
| `GET /api/rooms/{room}/film-events?page=`           | the room's events, latest date first, 20 a page | 404, 422 page                   |
| `PATCH /api/film-events/{id}`                       | change (E4)                                     | 404, 403, 409, 422              |
| `POST /api/film-events/{id}/cancel`                 | cancel (E4)                                     | 404, 403, 409                   |
| `PUT`/`DELETE /api/film-events/{id}/participation`  | going / not going (E2)                          | 404, 409 started                |
| `PUT`/`DELETE /api/film-events/{id}/ticket`         | ticket mark (E3)                                | 404, 403 not going              |
| `GET /api/film-events/tickets`                      | my ticket cards (E3)                            |                                 |

Bodies: `NewMovieNight`, `NightTimeChange` (`voting_deadline` optional), `CandidateInput`
(`{ film }`), `VoteInput` (`{ yes }`), `NewFilmEvent`, `FilmEventChange` (the whole edit form).
Creating answers `201` with the night or event; join, leave, candidate, vote, pick and ticket
answer `204`. An id in the path that does not parse is `404` like an unknown one. The two room
lists are paged (`SEC-SCR-05`): `?page=` from 1 to 1000 (1 when left out), 20 a page, answered
as `{ items, page, has_more }` like identity's blocked list; a page out of range is `422`,
checked before the membership. `POST …/pick` takes `CandidateInput`; `403` is a member who is
neither the creator nor, once the creator has left the room, a room moderator; `409` is a
night not waiting for a pick or a start that has passed; `422` is a film that is not a
candidate.

Every film in an answer (a candidate, the winner, an event's film) is a `ScreeningFilm`: id,
title, original title, year, poster path and runtime, from `catalog`'s `summaries` in one lookup
per answer. The overview is not in `FilmSummary`; the swipe card reads it from the film page
(`GET /api/films/{id}`, #76) until catalog offers it in bulk.

Every person in an answer (the creator, a participant, someone going, who added a candidate) is
a `ScreeningUser`: id, current username and `verified`, the blue tick shown wherever a name is
(FR-03.4, #82). One `usernames` and one `is_verified` lookup per answer. `created_by_name` and
`added_by_name` stay as the snapshot for a deleted account (ADR 0020).

`403` is used only where the caller can already see the night or event (a member who is not
the creator or a room moderator, or not a participant); everything hidden is `404`. Every write use case counts against one limit, 60 writes a minute per user (`identity::KeyedLimit`, ADR 0015/0021), as `SEC-SCR-01`; `jobs::hourly` forgets idle keys. Creating a night or an event also counts against 10 an hour per user (nights and events together; a failed create is given back), and a room holds at most 5 open nights and 10 upcoming events (`409`), counted under a per-room advisory lock in the create's transaction (SR-25, added 2026-12-21).

## 13. Tests

- `domain` unit tests: N1, N4, N6, C1, C3 (which candidates are removed and how many are
  asked for), V2 counts, V4 with every tie case of FR-13.7 (score decides, equal scores,
  unscored film, no engine), V5, the transitions of section 4 and E2/E3 time rules.
- `crates/screenings/tests/` with `#[sqlx::test]` and `chat::testing` rooms: every use case,
  `NotFound` for non-members and closed rooms, block filtering, the job run twice with a fixed
  clock (NFR-33), a repeated vote (NFR-32), room events and account deletion.
- `services/api/tests/`: every route without a token is `401`.

## 14. Open questions

1. **Answered (PM, #70):** a Movie Night starts at most 180 days ahead (N1, raised from 90), a
   Film Event at most 365 days ahead (E1). Both go into FR-13.1 and FR-14.1 with an acceptance
   test each. Open for @eemreyazc: the date pickers (N1, E1) should stop at the same dates.
2. **@Ysk18 (Product Owner):** FR-13.7 says the creator picks when nobody said yes, but not what
   happens if nobody picks. Proposal: a room moderator may pick when the creator has left the
   room, and the night is cancelled if nobody picks before the start (V5).
3. **@Ysk18:** the tie-break uses the score only when every tied film has one (V4). The
   recommender spec says unscored and equal scores both fall back to "added first"; this reads
   it strictly, so a film nobody rated never loses to a scored one by score alone.
4. **@akifdundar:** the candidate card needs a short summary (FR-13.5). Can `FilmSummary` (#61)
   carry the overview, or should `screenings` call the film details?
5. **@tahacali:** `RoomMemberLeft`, `RoomClosed` and `ChatService::broadcast` (section 2), and
   whether one `ScreeningNotice` variant (J2) suits the notification backend better than one
   variant per notice.
