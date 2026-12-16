# Backend gaps: screenings (BG-SCR)

Implementer: **@itu-itis23-ciftcia22** (owner of `screenings`). Base: `main` 160fb382, branch
`feat/backend-gaps`. Source: "Screenings (Movie Nights, Film Events)" in
the gap list (`backend-gaps-source.md`, kept with the frontend rebuild, not in this repository). Each item lists the UI review findings it serves (UI-nnn from PR #324;
no RR-nnn re-review id applies to these rows) and the honest commit type, e.g.
`feat(screenings): my Movie Nights across rooms (UI-010, W-HOME-01)`.

Read first: `crates/screenings/CLAUDE.md`, the screenings design
(`docs/superpowers/specs/2026-11-19-screenings-design.md`, rule ids A1, A2, V2, V4, V5, N6, N7,
E4 used below), `db/CLAUDE.md`. Every rule there holds; this spec only adds. In particular:
never ask another area while holding a transaction or a connection (#174, `tests/pool.rs`), and
every list is filtered for the viewer with `ScreeningsService::visible` (A2).

> **Reconciled 2026-12-16 (coordinator).** BG-SCR-08 becomes a pool-only lookup
> `screenings::ScreeningSubjects::new(PgPool)` instead of `ScreeningsService` methods (the notification
> adapter is built before chat and screenings and must not hold a service that holds chat: reference
> cycle); done for real, with its tests, in the contract stage. BG-SCR-07 uses the viewer's "Where to
> watch" country (plan decision R4), carries `directors` as `{id, name}` like catalog's and profile's
> cards, and `ScreeningPlatform` has all of `PlatformDto`'s fields (`kinds`, `logo_path` of BG-CAT-08;
> MUBI is in catalog's list). Decision 10 accepts the required cancel body; decision 11 keeps no previous
> venue. The migration has a fixed name (plan order 10). BG-CAT-11 (`ends_at` doc and one test) is also
> this owner's (catalog.md).

The row "the other person of a private conversation in `RoomDetails`" is chat's data: it is
**BG-CHAT-06** in `chat.md` (implementer @tahacali). The IANA time-zone row is frontend only (brief).

## Items

### BG-SCR-01 My Movie Nights across my rooms

1. **Frames:** W-HOME-01, M-HOME-01 (Movie Nights row), W-NIGHT-01 (plans), source row "one 'my
   nights and events' read across rooms". Findings: UI-010 (Home without Movie Nights), UI-083
   (plans order). Commit type: `feat`.
2. **Contract:** new route `GET /api/movie-nights/mine?page=` (page 1 to 1000, default 1, 20 a
   page, the existing `PageQuery`/`PAGE_HINT`), `security(("bearer" = []))`, `200` →
   `MovieNightPage` (existing type), `401`, `422` (page). Route next to `/movie-nights/{id}`, as
   `/film-events/tickets` sits next to `/film-events/{id}` today.
   Service: `ScreeningsService::my_nights(&self, actor: &Actor, page: u32) -> Result<MovieNightPage, AppError>`.
3. **Behaviour:** the nights the actor **takes part in** (a `night_participants` row) that are
   open: state `live`, `voting`, `awaiting_pick` or `scheduled`; not removed by moderation; in a
   room the actor can open now. Order: live first, then by the next moment that matters — the
   voting deadline for `voting`, the start otherwise — soonest first, then id. Each item is the
   same `MovieNight` view as everywhere (`night_views`), so lists are A2-filtered and `me` is
   computed per room. Page check before anything else (`domain::page_offset`), as `room_nights`.
   Ended and cancelled nights are not "mine" here (the room's plans page lists them).
4. **Access:** the rooms come from chat (`rooms_of`): only open rooms the actor is a member of, and
   no private conversation hidden by a block (A1). A night in a room the actor left stays out even
   if a participation row is left (A3 removes it on leave anyway).
5. **Data:** `store::nights::mine(db, user, rooms: &[Uuid], offset, limit) -> Vec<NightRow>`:
   `SELECT <COLUMNS> FROM screenings.movie_nights n JOIN screenings.night_participants p ON
p.night_id = n.id AND p.user_id = $1 WHERE n.room_id = ANY($2) AND n.removed_at IS NULL AND
n.state IN ('voting','awaiting_pick','scheduled','live') ORDER BY (n.state = 'live') DESC,
CASE WHEN n.state = 'voting' THEN n.voting_deadline ELSE n.starts_at END, n.id LIMIT $3
OFFSET $4` (uses `night_participants_user_idx`). Read one more row than a page for `has_more`.
   No migration.
6. **Cross-crate:** **`ChatService::rooms_of(user: UserId) -> Result<Vec<RoomId>, AppError>`**
   (new, BG-CHAT-15), called before any connection is taken.
7. **Tests:** `crates/screenings/tests/mine.rs` (new): `my_nights_are_the_open_ones_i_take_part_in`,
   `my_nights_put_live_first_then_the_next_deadline_or_start`, `nights_i_did_not_join_are_not_mine`,
   `ended_cancelled_and_removed_nights_are_not_mine`, `a_night_in_a_room_i_left_is_not_mine`,
   `a_night_in_a_blocked_conversation_is_not_mine` (hiding test), `my_nights_page_by_20`,
   `a_blocked_participant_is_left_out_of_the_list_but_counted` (A2 hiding test on this route).
   `services/api/tests/screenings_http.rs::my_nights_route_answers_a_page` and
   `my_nights_refuses_page_0` (`422`).
8. **Placeholder:** `Ok(MovieNightPage { items: vec![], page, has_more: false })` after the page check.
9. **Frontend:** Home's Movie Nights row reads this route once (no per-room reads); room names come
   from `GET /api/rooms/mine`, which Home already loads.

### BG-SCR-02 My Film Events across my rooms

1. **Frames:** W-HOME-01, M-HOME-01, W-EVENT-03 (states), same source row. Findings: UI-010.
   Commit type: `feat`.
2. **Contract:** `GET /api/film-events/mine?page=` → `FilmEventPage` (existing), `401`, `422`.
   Service: `ScreeningsService::my_events(&self, actor: &Actor, page: u32) -> Result<FilmEventPage, AppError>`.
3. **Behaviour:** events the actor is going to (`event_participants` row), not cancelled, not
   removed, that start in the future or started at most 36 hours ago
   (`domain::TICKET_CARD_AFTER_START`, the ticket card window), in a room from `rooms_of`. Order:
   start soonest first, then id. Same `FilmEvent` view (`views`). Tickets keep their own route
   (`/film-events/tickets`, has_ticket only).
4. **Access:** as BG-SCR-01.
5. **Data:** `store::events::mine(db, user, rooms, since, offset, limit)` with
   `event_participants_user_idx`. No migration.
6. **Cross-crate:** `ChatService::rooms_of` (BG-CHAT-15).
7. **Tests:** in `tests/mine.rs`: `my_events_are_the_ones_i_go_to_soonest_first`,
   `cancelled_removed_and_long_past_events_are_not_mine`, `an_event_in_a_room_i_left_is_not_mine`;
   HTTP `my_events_route_answers_a_page`.
8. **Placeholder:** empty page after the page check.
9. **Frontend:** Home and a "my plans" list read it instead of reading each room.

### BG-SCR-03 Per-participant "finished voting" marks

1. **Frames:** W-NIGHT-04, M-NIGHT-03 (people, "who voted"). Findings: UI-024 ("no per-person
   marks"), UI-077 (counter). Commit type: `feat`.
2. **Contract:** `MovieNight` gains
   ```rust
   /// The shown participants (`participants`) who voted on every current candidate (V2): a mark
   /// next to each. Never says what anyone voted. Users hidden from the caller are left out,
   /// like in `participants`; `finished_voters` still counts everyone.
   #[schema(value_type = Vec<Uuid>)]
   pub finished_voter_ids: Vec<UserId>,
   ```
3. **Behaviour:** `domain::finished_voters(..)` already returns the set; `night_views` keeps it
   (filtered by `visible`) instead of only its length. Same meaning in every state (after the vote
   closes it shows who had finished).
4. **Access:** A2: a user blocked with the caller or suspended is not in the list.
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `crates/screenings/tests/nights.rs`: `the_night_marks_who_finished_voting`,
   `a_blocked_participants_mark_is_hidden_but_counted` (hiding test). Domain tests exist for
   `finished_voters`.
8. **Placeholder:** `finished_voter_ids: vec![]`.
9. **Frontend:** a check mark beside each person who voted on every film.

### BG-SCR-04 The winner's yes count and how it won

1. **Frames:** W-NIGHT-05, M-NIGHT-05 ("THE VOTES ARE IN · 6 YES", "5 of 7 said yes",
   "Nobody said yes. {creator} picks the film."). Findings: UI-145 ("THE VOTES ARE IN" after a
   creator pick), UI-026. Commit type: `feat`.
2. **Contract:** `MovieNight` gains
   ```rust
   /// "Yes" votes of the winner when it was decided; `None` while there is no winner.
   pub winner_yes: Option<i64>,
   /// How the winner was decided; `None` while there is no winner.
   pub decision: Option<NightDecision>,
   ```
   ```rust
   /// How a Movie Night's film was chosen (V3–V5).
   #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
   #[serde(rename_all = "snake_case")]
   pub enum NightDecision {
       /// The most "yes" votes (V3).
       Votes,
       /// Tied on "yes" votes; the group score or the candidate added first decided (V4).
       TieBreak,
       /// Nobody said yes; the creator or a room moderator picked it (V5).
       Pick,
   }
   ```
   Exported from `lib.rs`, listed in `ApiDoc`.
3. **Behaviour:** stored when the winner is stored, never recomputed (votes of a deleted account
   vanish later; the result must not change). `prepare_close`: `Leaders::Winner` → `Votes`,
   `Leaders::Tie` → `TieBreak`, `winner_yes` = the winner's `yes` from the prepared tally;
   `Outcome::Winner { film, runtime, yes, decision }`. `pick_film`: `Pick`, `winner_yes` = the
   picked film's yes count from `store::nights::tally` under the lock (0 by V5). `store::nights::decide`
   gains `yes: i32, decision: &str`. Both are `Some` exactly when `winner` is.
4. **Access:** same view as the night (A1).
5. **Data:** in the screenings migration (below): `winner_yes integer CHECK (winner_yes >= 0)`,
   `decision text CHECK (decision IN ('votes','tie_break','pick'))`, backfilled for decided
   nights from the current votes (best effort: votes of deleted accounts are gone; a winner with 0
   yes is `pick`, a winner sharing the top count with another candidate is `tie_break`, otherwise
   `votes`), then `CHECK ((winner_film_id IS NULL) = (decision IS NULL))` and
   `CHECK ((decision IS NULL) = (winner_yes IS NULL))`.
6. **Cross-crate:** none.
7. **Tests:** `crates/screenings/tests/jobs.rs`: `a_clear_winner_is_decided_by_votes_with_its_yes_count`,
   `a_tie_is_decided_by_tie_break`; `tests/pick.rs::a_pick_is_decided_by_pick_with_zero_yes`;
   `tests/schema.rs::a_winner_needs_a_decision_and_a_yes_count` (the CHECKs);
   `tests/jobs.rs::a_deleted_voter_does_not_change_the_stored_yes_count`. The first commit (order of
   work step 1) already extends `decide` with `yes`/`decision` so the migration's CHECKs hold; this
   item makes the stored values the real ones.
8. **Placeholder:** `winner_yes: None, decision: None`.
9. **Frontend:** "The votes are in · {n} yes" / "{n} of {participant_count} said yes" for
   `votes` and `tie_break`; "Picked by …"-style wording, never "The votes are in", for `pick`.

### BG-SCR-05 The previous start of a changed night or event

1. **Frames:** W-NIGHT-01, M-NIGHT-08, W-EVENT-02, M-EVENT-02 ("Was 19:30", "Time changed to
   {time}"). Findings: UI-082 ("'Changed' without what"). Commit type: `feat`.
2. **Contract:** `MovieNight` and `FilmEvent` gain
   ```rust
   /// The start before the latest change that moved it ("Was 19:30"); `None` if the start
   /// never moved.
   #[serde(with = "time::serde::rfc3339::option")]
   pub previous_starts_at: Option<OffsetDateTime>,
   ```
3. **Behaviour:** set in the same UPDATE that changes the start, only when the start really moves:
   `previous_starts_at = CASE WHEN starts_at <> $new THEN starts_at ELSE previous_starts_at END`
   (`store::nights::set_times`, `store::events::update`). A later change that moves only the
   deadline, the venue or the note keeps it. The previous **venue** is not kept: the design shows
   only "Venue changed", and keeping old text would show content that moderation's snapshot no
   longer holds. Nights and events changed before the migration have `time_changed`/`changed`
   but `None` here.
4. **Access:** same view.
5. **Data:** `previous_starts_at timestamptz` on both tables (migration below). No backfill.
6. **Cross-crate:** none.
7. **Tests:** `tests/nights.rs::moving_a_night_keeps_its_previous_start`,
   `moving_only_the_deadline_keeps_the_previous_start_unchanged`; `tests/events.rs::moving_an_event_keeps_its_previous_start`,
   `changing_only_the_venue_keeps_no_previous_start`.
8. **Placeholder:** `previous_starts_at: None`.
9. **Frontend:** "Was {time}" next to "Time changed".

### BG-SCR-06 Who cancelled, and an optional note

1. **Frames:** W-NIGHT-01, M-NIGHT-08 ("cancelled by Deniz", quote "Half of us are sick, next
   week!" · Deniz), M-EVENT-03, W-EVENT-02 ("{name} cancelled it", quote). Findings: none in the
   review (design frames). Commit type: `feat`.
2. **Contract:**
   - Request body for `POST /api/movie-nights/{id}/cancel` and `POST /api/film-events/{id}/cancel`
     (now **required**; clients send `{}` for no note; accepted by decision 10 — the coordinator updates
     every client and acceptance step):
     ```rust
     /// The optional note shown with a cancelled night or event (M-NIGHT-08, M-EVENT-03).
     #[derive(Debug, Deserialize, ToSchema)]
     pub struct CancelInput {
         /// At most 200 characters; trimmed; empty means none. Passes the content filter.
         pub note: Option<String>,
     }
     ```
     taken with `kernel::JsonBody`; `422` gains "the note is too long or blocked by the content
     filter". A note from a canceller who is not the creator is also `422` (behaviour below); the
     route descriptions in the contract stay as they are, so `yarn api:generate` gives no diff.
   - `MovieNight` and `FilmEvent` gain
     ```rust
     /// Who cancelled it, for `creator` and `room_moderator`; `None` for the other reasons, a
     /// deleted account (then `cancelled_by_name` stays) or a user hidden from the caller (A2,
     /// then the name and the note are `None` too).
     pub cancelled_by: Option<ScreeningUser>,
     pub cancelled_by_name: Option<String>,
     /// The canceller's note; `None` without one or when the canceller is hidden from the caller.
     pub cancel_note: Option<String>,
     ```
   - Service signatures: `cancel_night(&self, actor: &Actor, id: MovieNightId, note: Option<&str>)`
     and `cancel_event(&self, actor: &Actor, id: FilmEventId, note: Option<&str>)`.
3. **Behaviour:** `domain::clean_cancel_note(note) -> Result<Option<String>, AppError>` (the
   existing `clean_optional`, max `CANCEL_NOTE_MAX = 200`, message "The note can be at most 200
   characters."). **Only the creator may add a note** (coordinator, 2026-12-16): after the access
   checks (`visible_night`/`visible_event`, `may_manage`), a cleaned note that is `Some` while the
   actor is not the creator (`acts_as_creator` false, reason `room_moderator`) is
   `Validation("Only the creator can add a note.")` (`422`), before anything is stored or screened.
   Before the transaction: the creator's note passes `moderation.screen(actor.id, ContentRef
{ kind: MovieNight | FilmEvent, id }, note)` — the actor is the creator, the snapshot's author,
   so a flag on the note is attributed correctly — and the actor's username is read
   (`self.username(actor)`). Stored with the cancel: `cancelled_by = actor`, `cancelled_by_name`,
   `cancel_note`. The other cancel paths (no participants, no film, room closed, moderation) leave
   the three `NULL`. The notices (`night_cancelled`, `event_cancelled`) are unchanged. Moderation's
   snapshot (`MovieNightSource`, `FilmEventSource`) appends `\n{cancel_note}` to its text when the
   night or event has a note (only the creator can have written it). Moderation itself is not
   changed.
4. **Access:** unchanged (N7, E4: creator or room moderator cancel). Viewing (A2 with its creator
   exception):
   - The canceller is the creator: always named in `cancelled_by`/`cancelled_by_name`, also to a
     viewer they are blocked with (A2 names the creator on every card); the **note** is `None` for a
     viewer the creator is hidden from under A2 (blocked with the viewer, or suspended).
   - The canceller is a room moderator (not the creator): hidden entirely from such a viewer —
     `cancelled_by`, `cancelled_by_name` and `cancel_note` are `None` (the note is always `None` for
     them anyway).
5. **Data:** both tables get `cancelled_by uuid REFERENCES identity.users (id) ON DELETE SET NULL`,
   `cancelled_by_name text`, `cancel_note text CHECK (char_length(cancel_note) BETWEEN 1 AND 200)`,
   `CHECK (cancel_note IS NULL OR cancelled_by_name IS NOT NULL)` (follows the name, not the key, so
   account deletion works), and an index on `cancelled_by WHERE cancelled_by IS NOT NULL`.
   Backfill: `cancel_reason = 'creator'` → `cancelled_by = created_by, cancelled_by_name =
created_by_name`; `room_moderator` rows stay unnamed ("Cancelled by a room moderator").
6. **Cross-crate:** `ModerationService::screen` (exists), `IdentityService::me` through
   `self.username` (exists).
7. **Tests:** `tests/nights.rs`: `a_cancelled_night_names_its_canceller_and_note`,
   `a_room_moderator_cancelling_is_named`, `a_room_moderators_note_is_refused` (`422`, nothing
   stored), `a_long_note_is_refused`, `a_blocked_note_is_refused` (content filter),
   `a_blocked_room_moderator_canceller_is_hidden` and
   `a_blocked_creators_cancel_note_is_hidden_but_named` (hiding tests, each with a non-blocked
   viewer as positive control), `a_deleted_cancellers_name_stays`; `tests/events.rs`:
   `a_cancelled_event_names_its_canceller_and_note`, `a_room_moderators_event_note_is_refused`,
   `a_blocked_room_moderator_event_canceller_is_hidden`,
   `a_blocked_creators_event_cancel_note_is_hidden_but_named`;
   `tests/sources.rs::the_snapshot_holds_the_creators_cancel_note`;
   `tests/schema.rs::a_note_needs_a_cancellers_name`. Update every existing call
   (`cancel_night(&actor, id)` → `(&actor, id, None)`, 21 calls in `crates/screenings/tests` and
   `services/api/tests`) and the three HTTP calls that post no body
   (`services/api/tests/screenings_http.rs`, around lines 231, 338, 451) to send `{}`. New HTTP
   tests `cancel_with_a_note` and `a_room_moderators_cancel_note_is_422`.
8. **Placeholder:** the body is required (`JsonBody<CancelInput>`), accepted and ignored; the service
   signatures already take `note: Option<&str>`; the three fields are `None`. The contract stage
   updates the 21 `cancel_night`/`cancel_event` calls in the tests to pass `None` and the three
   body-less HTTP calls to send `{}`, so every existing test stays green.
9. **Frontend:** the cancel confirmation gets an optional note field, shown only when the
   canceller is the creator (README, "Contract-stage notes"); cards show "Cancelled by {name}" and
   the quoted note.

### BG-SCR-07 Directors and platforms on `ScreeningFilm`

1. **Frames:** M-NIGHT-04 card meta ("· NURI BILGE CEYLAN", "on MUBI in Turkey"), W-NIGHT-04,
   W-NIGHT-05 ("Wim Wenders", "Where to watch · Turkey"). Findings: UI-021 (cards without the
   film's details). Commit type: `feat`.
2. **Contract:** `ScreeningFilm` gains
   ```rust
   /// Directors in credit order; empty until catalog stored the film's details.
   pub directors: Vec<ScreeningPerson>,
   /// "Where to watch" in the viewer's country (`Me.country`, set in Settings), in catalog's
   /// platform order; empty when unknown.
   pub platforms: Vec<ScreeningPlatform>,
   ```
   ```rust
   /// A person of a film (catalog's id, `GET /api/people/{id}`).
   #[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
   pub struct ScreeningPerson {
       #[schema(value_type = i64)]
       pub id: PersonId,
       pub name: String,
   }

   #[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
   pub struct ScreeningPlatform {
       /// catalog's platform key (`netflix`, `prime_video`, ..., `mubi`): picks the icon.
       pub key: String,
       pub name: String,
       /// The platform's search for the film.
       pub search_url: String,
       /// Stream, rent, buy (catalog BG-CAT-08), at least one.
       pub kinds: Vec<catalog::WatchKind>,
       /// TMDB logo path; `null`: the client's own icon for `key`.
       pub logo_path: Option<String>,
   }
   ```
   (the same fields as catalog's `PlatformDto`).
3. **Behaviour:** `From<FilmSummary>` maps `directors` (id and name). `FilmCards::of(catalog, films,
country)` also asks catalog for the platform links of the same films in one call and fills
   `platforms`. `country` is the viewer's `Me.country` (`self.identity.me(actor)`, read once per
   answer, before any connection is taken; plan decision R4); identity always has one (default `TR`).
   Screenings never fetches film details itself; a film whose details are not stored yet has empty
   lists (the film page fetches them on first opening, FR-05.14). One page names at most 220 films
   (20 nights × 10 candidates + winners), under catalog's cap of 1000.
4. **Access:** public film data.
5. **Data:** none in screenings.
6. **Cross-crate:** `CatalogService::summaries` (exists, already has `directors`) and **new
   `CatalogService::platform_links(&self, films: &[FilmId], country: Option<&str>) ->
Result<HashMap<FilmId, Vec<PlatformLink>>, AppError>`** (catalog.md BG-CAT-13, @akifdundar: one
   query for many films, `domain::platform_links` per film, `None` = the default country; films without
   providers are left out; at most 1000 films). Layer 5 → 1, direct call. `IdentityService::me`
   (exists) for the country.
7. **Tests:** `tests/nights.rs::candidates_carry_directors_and_platforms` (seed a film with a
   director and a provider row; there is no catalog test helper, so insert with raw SQL into
   `catalog.film_details`, `catalog.credits`, `catalog.providers` and `catalog.film_providers`, as
   `crates/screenings/tests/jobs.rs` (around line 118) inserts into `catalog.film_details`),
   `a_film_without_details_has_empty_lists`, `platforms_follow_the_viewers_country` (providers
   seeded for `TR` and `DE`; the viewer is set to `DE` with `IdentityService::change_country` and
   sees the `DE` ones);
   `tests/pool.rs` stays green (the extra call happens outside every transaction).
8. **Placeholder:** `directors` mapped from the summary (no new call: it is already in
   `FilmSummary`), `platforms: vec![]`.
9. **Frontend:** card meta "{year} · {runtime} · {director}" and "on {platform} in {the viewer's
   country}"; the result page's "Where to watch".

### BG-SCR-08 Night and event subjects for notification texts (notification's `NoticeSubjects` port)

1. **Serves:** BG-SOC-07 (social.md: notification texts that name their night or event, e.g.
   "**Perfect Days** won the vote", "**Tomorrow:** Close-Up at Kadıköy Sineması"). Frames W-NOTIF-02,
   M-NOTIF-01 (`.every-row-type`), M-NOTIF-02. Findings: UI-103, UI-099. Commit type: `feat`.
2. **Contract:** no route. New public types and a pool-only lookup (`subjects.rs`, exported from
   `lib.rs`; not `ToSchema`, they never leave the server). Like `ScreeningsCounts`, it holds only the
   pool, so the notification adapter can hold it without a reference cycle and before screenings exists:
   ```rust
   /// What a notice about a Movie Night names (notification subjects, BG-SOC-07).
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct NightSubject {
       pub room: RoomId,
       /// The night's own title, if it has one.
       pub title: Option<String>,
       /// The winner once decided.
       pub winner: Option<FilmId>,
   }
   /// What a notice about a Film Event names.
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct EventSubject {
       pub room: RoomId,
       pub film: FilmId,
       pub venue_name: String,
   }
   /// Night and event subjects for notification (BG-SOC-07). Holds only the pool.
   #[derive(Clone)]
   pub struct ScreeningSubjects { db: PgPool }
   impl ScreeningSubjects {
       pub fn new(db: PgPool) -> Self;
       /// The subject of `night` in any state, removed and cancelled included; `None` for an
       /// unknown id. No actor check: a server-side lookup for notification's subjects only.
       pub async fn night_subject(&self, night: MovieNightId) -> Result<Option<NightSubject>, AppError>;
       /// The same for a Film Event.
       pub async fn event_subject(&self, event: FilmEventId) -> Result<Option<EventSubject>, AppError>;
   }
   ```
   social.md's adapter calls exactly these.
3. **Behaviour:** one primary-key read each: `store::nights::subject(db, id) -> Option<(Uuid,
Option<String>, Option<i64>)>` (`SELECT room_id, title, winner_film_id FROM
screenings.movie_nights WHERE id = $1`, no `removed_at` filter) and `store::events::subject(db,
id) -> Option<(Uuid, i64, String)>` (`room_id, film_id, venue_name`). Both are read after the
   change that caused the notice committed (notices are published after the commit), so a changed
   venue or a just-decided winner is the new one. No membership, block or suspension check: the
   recipients of a notice are chosen by screenings (`notices.rs`, J2) and must never be widened
   through these methods; the doc comments and `crates/screenings/CLAUDE.md` ("Public API") say
   they back no HTTP answer.
4. **Access:** none here by design (see 3). Moderation's removal of a night or event already
   deletes the notices that target it (`delete_of_target`), so a removed title or venue leaves the
   bells with the content. The venue is the current text, which passed the content filter.
5. **Data:** none (primary key lookups).
6. **Cross-crate:** held and called by `NoticeSubjectsAdapter` in `services/api/src/adapters.rs`
   (social.md BG-SOC-07), which then asks `chat::RoomNames::room_name` (chat.md BG-CHAT-17) and
   `CatalogService::summaries` itself. Screenings calls nothing new.
7. **Tests:** `crates/screenings/tests/subjects.rs` (new): `a_night_subject_has_its_room_title_and_winner`,
   `a_cancelled_or_removed_night_still_has_a_subject`, `an_event_subject_has_its_film_and_venue`,
   `a_cancelled_or_removed_event_still_has_a_subject`, `an_unknown_id_has_no_subject`.
8. **Placeholder:** real (two one-line queries) with its five tests, in the contract stage.
9. **Frontend:** none directly; notification rows name the night or event.

## Migration

`db/migrations/20261216130900_screenings_add_backend_gaps.sql` (plan order 10), one file:

```sql
-- BG-SCR-04: how the winner was decided, stored with it (backfill from the votes left).
ALTER TABLE screenings.movie_nights
    ADD COLUMN winner_yes integer CHECK (winner_yes >= 0),
    ADD COLUMN decision   text    CHECK (decision IN ('votes', 'tie_break', 'pick'));
UPDATE screenings.movie_nights n
   SET winner_yes = (SELECT count(*) FROM screenings.night_votes v
                      WHERE v.night_id = n.id AND v.film_id = n.winner_film_id AND v.yes)
 WHERE winner_film_id IS NOT NULL;
UPDATE screenings.movie_nights n
   SET decision = CASE
         WHEN n.winner_yes = 0 THEN 'pick'
         WHEN EXISTS (SELECT 1 FROM screenings.night_candidates c
                       WHERE c.night_id = n.id AND c.film_id <> n.winner_film_id
                         AND (SELECT count(*) FROM screenings.night_votes v
                               WHERE v.night_id = c.night_id AND v.film_id = c.film_id AND v.yes)
                             = n.winner_yes) THEN 'tie_break'
         ELSE 'votes' END
 WHERE winner_film_id IS NOT NULL;
ALTER TABLE screenings.movie_nights
    ADD CONSTRAINT movie_nights_decision_winner_check
        CHECK ((winner_film_id IS NULL) = (decision IS NULL)),
    ADD CONSTRAINT movie_nights_decision_yes_check
        CHECK ((decision IS NULL) = (winner_yes IS NULL));

-- BG-SCR-05: the start before the latest move.
ALTER TABLE screenings.movie_nights ADD COLUMN previous_starts_at timestamptz;
ALTER TABLE screenings.film_events  ADD COLUMN previous_starts_at timestamptz;

-- BG-SCR-06: who cancelled (ADR 0020: SET NULL plus the name shown on the card) and the note.
ALTER TABLE screenings.movie_nights
    ADD COLUMN cancelled_by      uuid REFERENCES identity.users (id) ON DELETE SET NULL,
    ADD COLUMN cancelled_by_name text,
    ADD COLUMN cancel_note       text CHECK (char_length(cancel_note) BETWEEN 1 AND 200),
    ADD CONSTRAINT movie_nights_cancel_note_name_check
        CHECK (cancel_note IS NULL OR cancelled_by_name IS NOT NULL);
ALTER TABLE screenings.film_events
    ADD COLUMN cancelled_by      uuid REFERENCES identity.users (id) ON DELETE SET NULL,
    ADD COLUMN cancelled_by_name text,
    ADD COLUMN cancel_note       text CHECK (char_length(cancel_note) BETWEEN 1 AND 200),
    ADD CONSTRAINT film_events_cancel_note_name_check
        CHECK (cancel_note IS NULL OR cancelled_by_name IS NOT NULL);
UPDATE screenings.movie_nights SET cancelled_by = created_by, cancelled_by_name = created_by_name
 WHERE cancel_reason = 'creator';
UPDATE screenings.film_events SET cancelled_by = created_by, cancelled_by_name = created_by_name
 WHERE cancel_reason = 'creator';
CREATE INDEX movie_nights_cancelled_by_idx ON screenings.movie_nights (cancelled_by)
    WHERE cancelled_by IS NOT NULL;
CREATE INDEX film_events_cancelled_by_idx ON screenings.film_events (cancelled_by)
    WHERE cancelled_by IS NOT NULL;
```

Constraint names: Postgres names a column `CHECK` `<table>_<column>_check` itself
(`movie_nights_decision_check`, `movie_nights_winner_yes_check`, `movie_nights_cancel_note_check`,
`film_events_cancel_note_check`), so the table-level pair rules above use other names; reusing those
names fails with "constraint … already exists".

`NightRow`, `EventRow` and their `COLUMNS` gain the new columns. The contract stage writes no
migration; every placeholder above needs none.

**What the migration breaks, fixed in the same commit:** the new
`movie_nights_decision_winner_check` refuses a winner without a decision, so

- `store::nights::decide` gains `yes: i32, decision: &str` and both call sites
  (`service/due.rs` close, `service/nights.rs` pick) pass them (the values from BG-SCR-04's rules;
  BG-SCR-04's tests then prove them);
- `db/seed/095_screenings_demo_nights.sql`: the decided night (two "yes" votes for Inception)
  gets `winner_yes = 2, decision = 'votes'` in its `INSERT`; without it `yarn db:reset` and
  `services/api/tests/demo_seed.rs` fail. `db/` is @akifdundar's: name him for review in the PR;
- `crates/screenings/tests/subjects.rs` (raw `UPDATE … SET state = 'scheduled', winner_film_id = …`,
  around line 96) also sets `winner_yes = 0, decision = 'pick'`.

## Order of work and estimates (coding agent hours)

1. Migration + rows (`NightRow`, `EventRow`) + `decide` with `yes`/`decision` + seed 095 and
   `tests/subjects.rs`, **one commit** (see above) — 1.5 h.
2. BG-SCR-03 marks — 0.5 h.
3. BG-SCR-04 decision — 2.5 h (job, pick, backfill test).
4. BG-SCR-05 previous start — 1 h.
5. BG-SCR-06 canceller and note — 3.5 h (body, filter, creator-only note, snapshot, 21 call sites).
6. BG-SCR-07 directors and platforms — 2 h (after catalog's `platform_links`; viewer country).
7. BG-SCR-08 subjects — done in the contract stage (0.5 h there).
8. BG-SCR-01, BG-SCR-02 my nights and events — 3 h (after chat's `rooms_of`, BG-CHAT-15, which the
   contract stage adds for real).

Total about 14 h for @itu-itis23-ciftcia22's screenings part (plus BG-CAT-11, 0.5 h, in catalog.md). Docs in the same PR: `crates/screenings/CLAUDE.md` (routes `/mine`,
`CancelInput`, `NightDecision`, `ScreeningPlatform`, the new `MovieNight`/`FilmEvent` fields,
`rooms_of` and `platform_links` as dependencies), `docs/security.md`:

- SEC-SCR-08 (new): "my nights/events" list only rooms the viewer can open now (chat's `rooms_of`,
  blocked conversations left out) and A2-filtered lists (BG-SCR-01/02).
- SEC-SCR-09 (new): cancel notes pass the content filter; a blocked or suspended room moderator
  canceller is hidden entirely; a creator canceller stays named (A2) but their note is hidden from
  a viewer they are blocked with (BG-SCR-06).
- SEC-SCR-10 (new): only the creator may add a cancel note (a room moderator's note is `422`), so
  the note is screened as, and in moderation's snapshot attributed to, its real author, the
  creator (BG-SCR-06). Tests: `a_room_moderators_note_is_refused`,
  `a_room_moderators_event_note_is_refused`, `the_snapshot_holds_the_creators_cancel_note`.

## Cross-crate calls this spec relies on

| Caller                                                                         | Callee                                                                                                             | New?                                                         | Signature                                                                                                                                         |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| screenings                                                                     | `ChatService::rooms_of`                                                                                            | new (chat spec BG-CHAT-15)                                   | `(&self, user: UserId) -> Result<Vec<RoomId>, AppError>`                                                                                          |
| screenings                                                                     | `CatalogService::platform_links`                                                                                   | new, catalog.md BG-CAT-13                                    | `(&self, films: &[FilmId], country: Option<&str>) -> Result<HashMap<FilmId, Vec<catalog::PlatformLink>>, AppError>`                               |
| screenings                                                                     | `CatalogService::summaries` (`directors`)                                                                          | exists                                                       | —                                                                                                                                                 |
| screenings                                                                     | `ModerationService::screen`, `IdentityService::me` (username; `country` for BG-SCR-07), `AccessPolicy` (`visible`) | exist                                                        | —                                                                                                                                                 |
| notification (through `NoticeSubjectsAdapter`, `services/api/src/adapters.rs`) | `screenings::ScreeningSubjects::night_subject`, `event_subject` (`ScreeningSubjects::new(PgPool)`)                 | new (this spec, BG-SCR-08; asked for by social.md BG-SOC-07) | `(&self, night: MovieNightId) -> Result<Option<NightSubject>, AppError>`, `(&self, event: FilmEventId) -> Result<Option<EventSubject>, AppError>` |
| clients                                                                        | `GET /api/rooms/{room}` `other` (BG-CHAT-06)                                                                       | new (chat)                                                   | for M-NIGHT-02, W-NIGHT-03                                                                                                                        |

## Needs the coordinator

- Resolved. MUBI: catalog.md BG-CAT-08 adds it (decision 4). Viewer country: screenings passes the
  viewer's `Me.country` (plan decision R4).

## Not in this round

- The IANA time-zone name (M-NIGHT-02, W-NIGHT-03, M-EVENT-01): frontend only (brief).
- The previous venue of a changed night or event (decision 11): only "Venue changed".
- Room names inside the "mine" answers: the clients already load `GET /api/rooms/mine` (names and
  the other person of a conversation); screenings does not repeat chat's data.
