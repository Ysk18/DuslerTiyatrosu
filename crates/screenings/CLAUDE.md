# `screenings` crate

Online Movie Nights (group film suggestions, swipe voting, start countdown, live chat in the room) and in-person Film Events (screening option, festival and ticket links, ticket card).

- **Plan:** T-13 Movie Nights, T-14 Film Events
- **Owner:** @itu-itis23-ciftcia22
- **Layer:** 5 (see the layer graph in `/CLAUDE.md`)
- **May depend on:** `kernel`, `identity`, `catalog`, `moderation`, `recommender`, `chat` (already in `Cargo.toml`; do not add crates from the same or a higher layer)
- **Used by:** nobody (top layer)

## Layout

`domain.rs` pure rules (unit tests next to them) · `store.rs` SQL on the `screenings` schema only ·
`service.rs` use cases, the only door other crates use · `http.rs` routes + `ApiDoc`. Split a
file into a folder (`store/`, `http/`) when it grows; keep the four roles.

## Owns

Design: `docs/superpowers/specs/2026-11-19-screenings-design.md` (tables, rules N/C/V/E/A/M,
jobs, routes).

- Schema `screenings`: `movie_nights`, `night_participants`, `night_candidates`, `night_votes`,
  `film_events`, `event_participants`. Migrations: `db/migrations/*_screenings_*.sql`; what the
  schema guarantees is tested in `tests/schema.rs`. `build.rs` reruns the build when a migration
  is added.
- Routes: `/api/movie-nights/*`, `/api/film-events/*`, `/api/rooms/{room}/movie-nights`,
  `/api/rooms/{room}/film-events`, `/api/movie-nights/mine`, `/api/film-events/mine` (all
  `?page=`, 20 a page: `MovieNightPage`, `FilmEventPage`). The cancel routes take a required
  body `CancelInput { note }` (BG-SCR-06).
- Limits (SEC-SCR-01): 60 writes a minute per user (`count_write`); creating also counts
  against 10 nights and events an hour per user (`counting_create`, `CREATES_PER_HOUR`), and a
  room holds 5 open nights and 10 upcoming events (`OPEN_NIGHTS_PER_ROOM`,
  `UPCOMING_EVENTS_PER_ROOM`, `409`, under `store::lock_room_creates`; SR-25). A test that needs
  more closes or moves the earlier ones with SQL (`tests/nights.rs::close_open_nights`).
- Jobs (run by `services/api`): `jobs::hourly` (forget idle write- and create-limit keys);
  `jobs::every_minute` (`run_due(now)`: the voting reminder, closing the vote and the winner,
  cancelling an unpicked night, live, end, the Film Event reminder; design J1 steps 1–5).
- Events: publishes `ScreeningNotice` with its recipients (spec J2, `service/notices.rs`);
  listens to `RoomMemberLeft`, `RoomMemberRemoved`, `RoomClosed`

## Public API

- `ScreeningsService::new(db, identity, verification, catalog, chat, moderation, films)`,
  `.with_clock(clock)`, `.with_events(bus)` (the notices; `services/api` passes the shared bus,
  tests read them with `World::listen` and `notices`), `.with_photos(photos)` (the
  `ScreeningPhotos` port; `services/api` passes `ProfileScreeningPhotos`, without it every
  `photo_version` is `null`)
  (tests: `identity::testing::FixedClock`). `films: Arc<dyn GroupFilms>` gives the group
  suggestions: `RecommendedFilms` (recommender's `group_suggestions`, which falls back to
  popular films itself); tests use `FakeFilms` from `tests/common`. Every film in an answer
  is a `ScreeningFilm` (title, year, poster, runtime from catalog's `summaries`); every person
  is a `ScreeningUser` (current username, blue tick, FR-03.4, and the `photo_version` the viewer
  may see, #483).
- `ScreeningSubjects::new(db)` (BG-SCR-08): `night_subject` and `event_subject`, a night's or an
  event's room, title, winner, film and venue in any state, for notification's subjects. No actor
  check: it must never back an HTTP answer.
- Movie Nights (`service/nights.rs`): `create_night`, `movie_night`, `room_nights`,
  `my_nights`, `join_night`, `leave_night`, `add_candidate`, `vote`, `change_night_time`,
  `cancel_night`; DTOs `NewMovieNight`, `NightTimeChange`, `MovieNight`, `Candidate`,
  `CandidateSource`, `NightState`, `NightCancelReason`, `NightDecision` (`votes`,
  `tie_break`, `pick`), `CancelInput`, `MyNightPart`. `MovieNight` also carries
  `finished_voter_ids` (shown participants who voted on every candidate, BG-SCR-03),
  `winner_yes` and `decision` (stored when the winner is set, BG-SCR-04),
  `previous_starts_at` (BG-SCR-05) and `cancelled_by`, `cancelled_by_name`, `cancel_note`
  (BG-SCR-06: only the creator may add a note, screened by moderation; a hidden room
  moderator canceller shows nothing, a hidden creator stays named without the note).
- "Mine" (BG-SCR-01, BG-SCR-02, SEC-SCR-08): `my_nights` (open nights the actor takes part
  in: live first, then the voting deadline or the start) and `my_events` (events the actor
  goes to, up to 36 hours after the start, soonest first), only in the rooms chat's
  `rooms_of` gives, asked before a connection is taken; tests in `tests/mine.rs`.
- Film Events (`service/events.rs`): `create_event`, `film_event`, `room_events`,
  `my_events`, `change_event`, `cancel_event`, `join_event`, `leave_event`, `set_ticket`,
  `tickets` (asks each card's room, A1); DTOs `NewFilmEvent`, `FilmEventChange`, `FilmEvent`,
  `EventCancelReason`, `MyAttendance`. `FilmEvent` also carries `previous_starts_at` and the
  canceller fields, as `MovieNight`. `change_event`: a room moderator moves the event but only
  the creator changes its venue, links and note (SR-24, SEC-SCR-11).
- Films (`service/films.rs`): every `ScreeningFilm` carries `directors` (`ScreeningPerson`)
  and `platforms` (`ScreeningPlatform`, the viewer's "Where to watch" country; catalog's
  `platform_links`, BG-SCR-07, asked outside any transaction; `Me.country` read once per answer).
  Empty until catalog's real `platform_links` (BG-CAT-13) lands on `feat/backend-gaps`.
- HTTP (`http.rs`): every route of design section 12; tests in `services/api/tests/screenings_http.rs`. Bodies `CandidateInput`, `VoteInput`.
- Minute job (`service/due.rs`): `run_due(now) -> DueReport` (also `vote_reminders`,
  `event_reminders`: each claimed once with a conditional update, NFR-33, and claimed again
  when the deadline or event moves later). A tie asks
  `GroupFilms::scores` (`TieScore`); a failing engine counts as no engine (V4). Closing the
  vote is prepared before the row lock (the tie, the winner's runtime) and applied only if the
  count is unchanged; `pick_film` asks the runtime first too. Never ask another area while
  holding a transaction or a connection (#174, `tests/pool.rs`).
- The pick (V5, FR-13.7 as amended on #87): `pick_film`; the creator, or a room moderator once
  the creator is no longer in the room.
- Room events (`service/room_events.rs`): `handle_event(&DomainEvent)` for `RoomMemberLeft`,
  `RoomMemberRemoved` and `RoomClosed` (design A3, A4); `services/api/src/jobs.rs` forwards them.
- Moderation (`service/sources.rs`): `MovieNightSource::new(db, chat::RoomAccess)` and
  `FilmEventSource`, moderation's `ContentSource` for the two kinds (design M2); `restore` (an
  Admin's undo, SR-19) clears `removed_at`, and a cancelled night or event stays cancelled. They hold no
  service (reference cycle, dev log 2026-11-22); a removal tells the open room through
  `RoomAccess::broadcast` (J3).
- What the viewer may do: `MyNightPart { participant, can_manage, can_pick, can_report }` and
  `MyAttendance { going, has_ticket, can_manage, can_edit_texts, can_report }`, computed per
  view from the viewer's room role (`memberships`) and, for a night waiting for a pick, whether
  the creator is still in the room. `can_edit_texts` (an event's venue, address, links and note)
  is the creator only (SR-24, #440). `can_report` is anyone but the creator, in every state, and nobody once the
  creator deleted their account (FR-02.11); the apps show Report only with it and without
  `can_manage`. The apps show only these actions; every use case checks again.
- Live updates (design J3): after every change, `chat.broadcast` sends
  `screenings.night_updated` / `screenings.event_updated` with `{ id }` to the room; tests watch
  them on the `World`'s hub (`world.watch`, `frames`).
- Notices (design J2, `service/notices.rs`, SEC-SCR-06): published after the commit; a failure
  is logged and never undoes the change. `night_created` to the other room members;
  `night_changed`, `night_cancelled`, `night_decided` (a pick) to the other participants and
  `event_changed`, `event_cancelled` to the others going, leaving out the user who made the
  change and everyone blocked with them; from the job, without an actor: `night_decided`,
  `night_live`, `night_cancelled` (no film) to the participants, `night_pick_needed` to the
  creator (or the room moderators once the creator is gone), `vote_reminder` to the
  participants who have not voted on every candidate, `event_reminder` to everyone going.
  Every notice leaves out whoever no longer sees the room (`chat.ensure_member`, for lists of
  up to two): a block hides a private conversation from both users (SR-23).
  Not sent: a removal by moderation (the sources hold no bus) and a closed room.
- `ScreeningsCounts::new(db)`: Movie Nights and Film Events not removed by moderation for the admin statistics; implements `identity::StatsSource`, registered in `services/api/src/state.rs` (FR-04.7, ADR 0026; `tests/counts.rs`).

## Rules for this area

- Movie Nights live inside chat rooms: use `chat`'s room contract, never `chat` tables.
- Candidates come from `recommender`'s `group_suggestions`; film data from `catalog`'s `summaries`.
- Creating a night checks membership, blocks and suggestions in one transaction; publish events only after commit.
- This crate is on the critical path (R-07): until the chat backend is ready, build against the room contract.

## Using identity

Contract defined in `docs/superpowers/specs/2026-11-07-identity-auth-design.md` (§10–11, §20);
available once identity's auth-core is on `develop`.

- Handlers take `actor: kernel::Actor` (login required; add `security(("bearer" = []))` to the
  `#[utoipa::path]`) or `actor: Option<Actor>` (anonymous allowed). Never parse tokens.
- Reference users only by `UserId` (`REFERENCES identity.users(id)`); usernames can change.
- Tests: `tests/common/mod.rs` builds a `World` (real users through
  `identity::testing::register_and_verify`, catalogue films, `chat::testing` rooms, a fixed
  clock). Blocks are tested with `#[ignore]` until identity's authz-policy can block.
- Creating or joining: `policy.ensure_not_blocked` against the host and members where it
  applies; room membership comes from `chat`'s room contract.
