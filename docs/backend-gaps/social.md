# Backend gaps: social area (BG-SOC)

Film twins and match requests: crate `recommender`, implementer **@Ysk18**. Verified accounts
(account type, applications): `identity` verification, implementer **@Ysk18**. Notifications: crate
`notification`, implementer **@tahacali**. Base: `main` 160fb382. Source: the gap list (`backend-gaps-source.md`, kept with the frontend rebuild, not in this repository)
section "Social area", plus the notification DTO asks (UI-103, posters).

Each item starts with a **Trace** line: UI review finding ids (UI-nnn, PR #324; no RR-nnn is known
for these rows), frame ids, and the honest commit type, e.g.
`feat(recommender): display name on user cards (UI-093, W-TWINS-02)`.

> **Reconciled 2026-12-16 (coordinator).** The subject lookups of BG-SOC-07 are **not** service methods:
> `NotificationService` must be built before `ChatService` (chat holds it for BG-CHAT-14), and an adapter
> holding `ChatService` or `ScreeningsService` would make a reference cycle (chat → notification →
> adapter → chat; `state_drop.rs`). They are pool-only lookups, like `ChatCounts`:
> `chat::RoomNames::new(PgPool).room_name(RoomId)` (chat.md BG-CHAT-17) and
> `screenings::ScreeningSubjects::new(PgPool).night_subject(..) / .event_subject(..)` (screenings.md
> BG-SCR-08). BG-SOC-07's table gains the `room_owner` kind of chat.md BG-CHAT-13. Decision 1: user
> search is out. Decision 8: the kernel variant `MatchRequestDeclined` is allowed; the PR names the
> kernel owners for review. Migration has a fixed name (plan order 9). Security: new SEC-NOTIF-04
> (subject snapshot); existing rows updated: SEC-REC-03 (BG-SOC-05), SEC-REC-04 (BG-SOC-04), SEC-REC-06
> (BG-SOC-03).

"Contract placeholder" = what the contract stage returns before the logic exists; it compiles and
keeps existing tests green.

## Cross-crate calls this spec relies on

| Call                                                                                                                                                                                                                                                                                                                                            | Kind                                                                          | Owner / writer             | Used by                                                           |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- | -------------------------- | ----------------------------------------------------------------- |
| `ProfileService::display_names(&self, viewer: Option<&Actor>, users: &[UserId]) -> Result<HashMap<UserId, String>, AppError>` (at most 200 distinct users)                                                                                                                                                                                      | new, **profile spec BG-PROF-19**                                              | profile                    | BG-SOC-02                                                         |
| `ProfileService::review_film(Uuid) -> Result<Option<FilmId>, AppError>`, `ProfileService::list_title(Uuid) -> Result<Option<String>, AppError>`                                                                                                                                                                                                 | new, **profile spec BG-PROF-19**                                              | profile                    | BG-SOC-07 adapter                                                 |
| `VerificationService::account_types(&[UserId]) -> Result<HashMap<UserId, AccountType>, AppError>`                                                                                                                                                                                                                                               | new, BG-SOC-01 (this spec)                                                    | identity verified accounts | BG-SOC-02, BG-SOC-09, available to chat/screenings writers        |
| `VerificationService::verified_as(UserId)`                                                                                                                                                                                                                                                                                                      | existing                                                                      | identity                   | profile BG-PROF-02                                                |
| `AccessPolicy::{twin_opt_outs, visible_owners, blocked_with, suspended_now, is_blocked, is_suspended}`                                                                                                                                                                                                                                          | existing                                                                      | identity                   | BG-SOC-02, 04, notification reads                                 |
| `IdentityService::usernames`                                                                                                                                                                                                                                                                                                                    | existing                                                                      | identity                   | as today                                                          |
| **`chat::RoomNames::room_name(&self, room: RoomId) -> Result<Option<String>, AppError>`** (`RoomNames::new(PgPool)`, pool only): the room's current name, any state, no actor check (server-side lookup for a notice to someone who is or just was a member); `None` for a private conversation (`kind = 'direct'`, no name) or an unknown room | new, **chat.md BG-CHAT-17** (contract stage, real)                            | chat                       | BG-SOC-07 adapter                                                 |
| **`screenings::ScreeningSubjects::night_subject(&self, night: MovieNightId) -> Result<Option<NightSubject>, AppError>`** (`ScreeningSubjects::new(PgPool)`, pool only) with `pub struct NightSubject { pub room: RoomId, pub title: Option<String>, pub winner: Option<FilmId> }`, removed and cancelled nights included                        | new, **screenings.md BG-SCR-08** (contract stage, real)                       | screenings                 | BG-SOC-07 adapter                                                 |
| **`screenings::ScreeningSubjects::event_subject(&self, event: FilmEventId) -> Result<Option<EventSubject>, AppError>`** with `pub struct EventSubject { pub room: RoomId, pub film: FilmId, pub venue_name: String }`, removed and cancelled events included                                                                                    | new, **screenings.md BG-SCR-08** (contract stage, real)                       | screenings                 | BG-SOC-07 adapter                                                 |
| `CatalogService::summaries(&[FilmId])` (title, poster)                                                                                                                                                                                                                                                                                          | existing                                                                      | catalog                    | BG-SOC-07 adapter, release reminders                              |
| `kernel::DomainEvent::MatchRequestDeclined { requester: UserId, target: UserId }`                                                                                                                                                                                                                                                               | **new kernel variant** (allowed by ADR 0016; needs the kernel owner's review) | kernel                     | BG-SOC-05                                                         |
| `POST /api/conversations` answers `200` with `created: bool` (UI-028)                                                                                                                                                                                                                                                                           | decided in the brief                                                          | **chat writer**            | the Message button on twins/matches; this spec only references it |

---

## BG-SOC-01 · Another user's account type (identity verified accounts)

Trace: UI-158, UI-100 · frames M-VERIFIED-05 `.tick-explainer-sheet`, W-VERIFIED-04
`.placements-and-tooltip`, W-PROFILE-01, M-PROFILE-01 · commit type `feat`.

1. **Owner:** @Ysk18.
2. **Contract:** no route. New public method in `crates/identity/src/verification/service.rs`:
   `pub async fn account_types(&self, users: &[UserId]) -> Result<HashMap<UserId, AccountType>, AppError>`.
   `identity::AccountType` is already exported and `ToSchema` (`film_club | independent_cinema |
festival | critic`).
3. **Behaviour:** the account type of each verified user among `users` (approved, not revoked);
   others are absent. Empty input reads nothing. Same rule as `is_verified`, so
   `account_types(u).contains_key(x) == is_verified(u).contains(x)` always.
4. **Access:** public like the tick (FR-03.4); no actor.
5. **Data:** `store::verified_types(db, users)`: `SELECT user_id, account_type FROM
identity.verification_requests WHERE user_id = ANY($1) AND status = 'approved' AND revoked_at IS
NULL`; `AccountType::from_db` (an unknown value is `Internal`, like `verified_as`). No migration.
6. **Cross-crate:** none (it is the provider).
7. **Tests:** `crates/identity/tests/verification.rs`
   `account_types_name_only_verified_users` (pending, rejected, revoked → absent; approved film club
   → `FilmClub`), `account_types_agree_with_is_verified`.
8. **Contract placeholder:** `Ok(HashMap::new())`.
9. **Frontend use:** none directly; it fills the DTO fields below and profile's lobby.

Decision for the tooltip everywhere else: a DTO that carries `verified` but no `account_type`
(chat, screenings, reviews) keeps the generic tooltip "Verified account. This account was verified
by the Solaris team." The type is added in this round only where listed here and in profile's
BG-PROF-02 (lobby). Other writers may use `account_types` if they choose to add it.

## BG-SOC-02 · Display name and account type on twin, request and match cards

Trace: UI-093, UI-158, UI-100 · frames W-TWINS-01, W-TWINS-02, M-TWINS-01, M-TWINS-02 ·
commit type `feat`.

1. **Owner:** @Ysk18. The design's "Deniz Aydın · Ankara": the name is in scope, **the city is
   not** (see "Not in this round").
2. **Contract:** `recommender::UserCard` (in `src/service/match_views.rs`) gains:

   ```rust
   /// The user's display name; `null` when unset or when their profile is hidden from the
   /// caller (then show the username).
   pub display_name: Option<String>,
   /// The blue tick's account type; `null` unless `verified`.
   pub account_type: Option<identity::AccountType>,
   ```

   Every route that returns `UserCard` carries them: `GET /api/matches/twins`,
   `/twins/{user_id}`, `/requests`, `GET /api/matches`. New builder
   `RecommenderService::with_display_names(self, profile: profile::ProfileService) -> Self`
   (stored as `Option<ProfileService>` in `People`); without it `display_name` is `None`.

3. **Behaviour:** the private `user_cards(people, ids)` (`match_views.rs`) gains an
   `actor: &Actor` parameter (`user_cards(people, actor, ids)`; update its three callers:
   `twin_list`, `twin_detail`, `entries`). It adds one `profile.display_names(Some(actor), ids)`
   call and replaces the `verification.is_verified(ids)` call with one
   `verification.account_types(ids)` call (both batch, bounded by the list sizes 20 / 100 / 200).
   `verified` stays and is derived from that one answer (`verified = account_type.is_some()`), so
   the tick and the type can never disagree.
4. **Access:** the display name follows the owner's `Scope::Profile` level for the actor (inside
   `display_names`); blocked/suspended users are already left out of these lists.
5. **Data:** none.
6. **Cross-crate:** `ProfileService::display_names` (BG-PROF-19), `VerificationService::account_types`
   (BG-SOC-01). Wiring in `services/api/src/state.rs`: `.with_display_names(profile.clone())` after
   `.with_people(...)` (profile is built before recommender; profile holds no recommender, so no
   cycle; `services/api/tests/state_drop.rs` must stay green).
7. **Tests:** all in `services/api/tests/matches_http.rs` (the match views need `with_people`, a
   fitted engine and a real `ProfileService`, which only its `TestApp` over `AppState` has; no new
   dev-dependency for the recommender crate): `cards_carry_the_display_name_and_account_type`,
   `a_private_profile_shows_no_display_name_on_cards` (hiding test: profile level `private` →
   `None` for the actor, username still shown), `a_matches_only_profile_shows_its_name_to_a_match`
   (`matches_only` works there because `AppState` binds identity's `RelationshipLookup` to
   recommender), `twin_list_cards_have_display_names`. Extend `TestApp::new` with
   `.with_display_names(state.profile.clone())` after `.with_people(..)`: it builds its own
   `RecommenderService` and without that every `display_name` stays `None`. There is no fake:
   `with_display_names` takes the concrete `profile::ProfileService`, so the display-name tests
   stay red, and the PR a draft, until profile's BG-PROF-19 `display_names` lands. Add the hiding
   tests' names to SEC-PROF-13's Test column (append only).
8. **Contract placeholder:** `display_name: None, account_type: None`.
9. **Frontend use:** twin, request and match rows show the display name with "@username" under it,
   and the tick tooltip names the type.

## BG-SOC-03 · "You both rated 23 films; you agree on most of them"

Trace: UI-093 · frames W-TWINS-01, M-TWINS-01, W-TWINS-02 `.detail-phone-web` · commit type `feat`.

1. **Owner:** @Ysk18.
2. **Contract:** `TwinDetail` gains

   ```rust
   /// Films both users rated; `null` when `films_hidden`.
   pub both_rated: Option<u32>,
   /// Of those, films whose two ratings are at most 1 star apart; `null` when `films_hidden`.
   pub agreed: Option<u32>,
   ```

3. **Behaviour:** pure `domain::favorites::agreement(mine: &Ratings, theirs: &Ratings) -> (u32, u32)`
   on the two rating maps `twin_detail` already reads: both = films in both maps; agreed = those
   with `|a − b| <= 1.0` star. Client wording (decided): "You both rated {both_rated} films" and,
   only when `agreed * 2 > both_rated`, "; you agree on most of them". Nothing new is stored.
4. **Access:** individual ratings are diary data (decision 18): only when the twin's diary is
   visible to the actor (the existing `films_hidden` rule); otherwise both `None`. A twin detail
   exists only for a user on the actor's twin list (existing `NotFound`).
5. **Data:** none.
6. **Cross-crate:** `RatingsSource::ratings_of` (existing).
7. **Tests:** domain unit `agreement_counts_films_within_one_star`;
   `services/api/tests/matches_http.rs` (it has the fitted engine and `with_people`)
   `twin_detail_counts_films_rated_by_both`, hiding test
   `twin_detail_hides_the_counts_when_the_diary_is_hidden` (add it to SEC-REC-06).
8. **Contract placeholder:** both `None`.
9. **Frontend use:** the sentence under the twin's name.

## BG-SOC-04 · Match percent on requests and matches

Trace: UI-093 · frames W-TWINS-02, M-TWINS-02 (`.requests`, `.matches`) · commit type `feat`.

1. **Owner:** @Ysk18.
2. **Contract:** `RequestEntry` and `MatchEntry` gain
   `/// `round(score × 100)`, 1–100, as on twin cards; `null` when there is no score (either user
has too few ratings, no shared taste, or the other user turned off "Use my ratings for film
twins"). pub match_percent: Option<u8>`.
3. **Behaviour:** new pure `TwinIndex::pair_score(&self, a: UserId, b: UserId) -> Option<f32>`:
   both listed, `dot(row a, row b).clamp(-1, 1) × confidence(count a, count b)`, `None` below
   `MIN_TWIN_SCORE` (the same formula and rule as `scan`, so a twin's percent is identical on the
   twin list and on the request). Service `pair_scores(actor, others) -> HashMap<UserId, f32>`
   first calls `self.ensure_engine().await?` (as `twins()` does; `match_requests` and
   `match_list` do not load the model today, so after a restart the percent would stay `null`
   until someone opens a twin list), then reads the engine once under the read lock (never across
   an `.await`); no model → all `None`.
   Users in `policy.twin_opt_outs()` get `None` (their ratings are not used for others, FR-02.12;
   one-way: the actor's own opt-out does not hide the percent from them). Then `match_percent(score)`.
4. **Access:** the entries are already filtered by `visible_users(.., Listing::Existing)`; the
   percent is computed only for listed entries.
5. **Data:** none (in memory).
6. **Cross-crate:** `AccessPolicy::twin_opt_outs` (existing).
7. **Tests:** `twin_index.rs` unit `pair_score_is_symmetric_and_equals_the_list_score`,
   `pair_score_is_none_for_unlisted_users`; security: add the opt-out hiding test to SEC-REC-04;
   `services/api/tests/matches_http.rs` (it has the fitted engine and `with_people`)
   `requests_and_matches_carry_the_pair_percent`, hiding test
   `an_opted_out_user_has_no_percent_on_requests` (FR-02.12).
8. **Contract placeholder:** `match_percent: None`.
9. **Frontend use:** the `C-MATCH-BADGE` on request and match rows, also beyond the top 20.

## BG-SOC-05 · Answering a match request clears its notice

Trace: UI-157 · frames M-TWINS-02, W-TWINS-02, W-NOTIF-01, W-NOTIF-02, M-NOTIF-01 · commit type
`fix` (a real defect: the bell keeps counting answered requests).

1. **Owners:** @Ysk18 (publish in `recommender`), @tahacali (handler in `notification`). The kernel
   variant goes in at the contract stage.
2. **Choice: an event, not a port.** Both crates are layer 3. A port in recommender with an adapter
   (ADR 0017) would make the decline use case call notification synchronously and fail or slow
   down with it. The notice is a side effect, exactly what `EventBus` is for; the pattern already
   exists (`MatchRequestWithdrawn`, #136); the handler is idempotent (marking read twice changes
   nothing). The event is in-process: it never reaches the requester, so the decline stays hidden
   (SEC-REC-03).
3. **Contract:**
   - `kernel::DomainEvent` gains
     ```rust
     /// `target` declined `requester`'s pending request (FR-09.4). Only for `target`'s own
     /// notification (its "Match request" notice is marked read); the requester is never told.
     MatchRequestDeclined { requester: UserId, target: UserId },
     ```
   - No route or DTO change. Clients get the existing `notification.read` frame
     (`NotificationReadFrame { id: Some(notice), unread }`).
4. **Behaviour:**
   - `RecommenderService::decline`: after `store::decline_request` returns `true`, publish
     `MatchRequestDeclined { requester, target: actor.id }`. Nothing when there was no pending
     request.
   - `NotificationService::handle_event`:
     - `MatchApproved { a, b }`: as today notify `a`, **and** mark `b`'s unread `match_requested`
       notice whose actor is `a` read (covers "accept" and "asked back").
     - `MatchRequestDeclined { requester, target }`: mark `target`'s unread `match_requested`
       notice whose actor is `requester` read.
     - Each marked notice: push `notification.read` with its id and the recipient's new unread
       count (hidden users filtered, as `mark_read` does).
   - Read, not deleted: the target is the user (still exists), and the row stays in the history.
     There is at most one unread notice per pair (unique `event_key` `match_requested:{requester}`).
   - Other `match event` sites have a `_` arm (notification, screenings `room_events`, realtime
     hub): nothing else changes.
5. **Access:** only the target's own notice is touched.
6. **Data:** `notification::store::mark_read_match_request(db, recipient: Uuid, requester: Uuid)
-> sqlx::Result<Vec<Uuid>>`: `UPDATE notification.notifications SET read_at = now() WHERE
recipient_id = $1 AND kind = 'match_requested' AND actor_id = $2 AND read_at IS NULL RETURNING
id`. No migration.
   Kernel: update the doc of `MatchRequestWithdrawn` ("A declined request publishes nothing" becomes "A
   declined request publishes `MatchRequestDeclined`, which only the target's notification handles").
   Security: update SEC-REC-03 (the decline event is in-process and touches only the target's own notice);
   the row is @Ysk18's (recommender PR).
   Docs: the doc of `RecommenderService::withdraw_request` (`recommender/src/service/matches.rs`,
   "a declined one publishes nothing, as the decline itself did not") and `crates/recommender/CLAUDE.md`
   ("nothing for a declined one") now say that a decline publishes `MatchRequestDeclined`.
7. **Tests:** `crates/recommender/tests/matches.rs` (they need no `with_people`, so they stay in
   the crate) `declining_publishes_match_request_declined`,
   `declining_nothing_publishes_nothing`; `crates/notification/tests/notifications.rs`
   `approving_marks_the_request_notice_read`, `declining_marks_the_request_notice_read`,
   `the_requester_gets_nothing_on_a_decline` (no notice, no frame for the requester),
   `handling_the_decline_twice_is_harmless`; `services/api/tests/notification_http.rs`
   `answering_a_request_drops_the_bell_count`: if notification's BG-SOC-05 handler is already on
   `feat/backend-gaps` when the recommender PR is opened, that PR adds it; otherwise the recommender
   PR body says that @tahacali adds it in the notification PR.
8. **Contract placeholder:** add the variant only (nobody publishes it yet).
9. **Frontend use:** the clients stop marking the notice read themselves after answering.

## BG-SOC-06 · One description limit for verification applications

Trace: UI-151 · frames W-VERIFIED-02, M-VERIFIED-03 · commit type `fix` (the server, the web frame
and the app frame disagree: 1000 / 500 / 600).

1. **Owner:** @Ysk18.
2. **Decision:** **20–500 characters** after trimming, on both platforms and the server. 500 is the
   strictest of the three (data minimisation) and matches the web frame. Redraw M-VERIFIED-03's
   counter (600 → 500) in `design/mobile/verified.dc.html` in the same PR (ADR 0029).
3. **Contract:** no shape change; `ApplicationForm.description` doc "20–500 characters".
   `DESCRIPTION_CHARS = 20..=500` in `verification/domain.rs`; the 422 text stays
   "description must be 20–500 characters" (from the constant).
4. **Behaviour:** applies to every application sent from now on (`apply` always takes a new form).
   Stored older applications longer than 500 stay as they are (the database
   `CHECK (… BETWEEN 20 AND 1000)` is not changed, no migration); an applicant who sends an old
   text over 500 characters again gets `422`.
5. **Access / data:** unchanged; no migration.
6. **Cross-crate:** none.
7. **Tests:** `verification/domain.rs` unit
   `the_description_length_is_counted_in_characters_after_trimming`: change its existing assertion
   that `"ç".repeat(1000)` is valid to 500 and add a refusal of 501;
   `crates/identity/tests/verification.rs` `a_501_character_description_is_refused`.
8. **Contract placeholder:** none (doc text only). `DESCRIPTION_CHARS` is still `20..=1000` on the
   contract branch and carries no "contract placeholder" marker.
   Docs: rule V8 in `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md` (line
   40, "description 20–1000 characters") becomes 20–500. The design note on line 24 of
   `design/mobile/verified.dc.html` ("limited to 600 characters") and the counter on line 218
   (`/ 600`) become 500.
9. **Frontend use:** both counters show `/500`.

## BG-SOC-07 · Notification texts that name their subject, with the key part marked

Trace: UI-103, UI-099 · frames W-NOTIF-02, M-NOTIF-01 (`.every-row-type`), M-NOTIF-02 ·
commit type `feat`.

1. **Owner:** @tahacali (notification and the adapter); the lookups it calls come from the chat,
   screenings and profile owners (table above).
2. **Contract** (`crates/notification/src/domain.rs`):

   ```rust
   /// A run of the notification text; `strong` runs are the key part (bold in the apps).
   #[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
   pub struct NotificationTextPart {
       pub text: String,
       pub strong: bool,
   }
   // NotificationView gains:
   /// `text` in runs: their texts joined are exactly `text`.
   pub parts: Vec<NotificationTextPart>,
   ```

   `text` stays (same words, the joined parts). Add `NotificationTextPart` to `ApiDoc`. The frames
   `notification.created/updated` carry it through `NotificationView`.

3. **Behaviour.**
   - **Snapshot at creation.** When `handle_event` builds a notice, it asks a new port once per
     event (not per recipient) for the subject and stores the composed phrase in a new column
     `subject`. Reasons: (a) the list read stays one query plus identity, with no calls up to
     chat or screenings per page; (b) a removed room, cancelled night or removed review still has
     a name later; (c) at that moment the recipient is or just was a member, so the name is one they
     could see. Cost, accepted: a later rename is not reflected in an older notice.
   - **Port** `crates/notification/src/subjects.rs`:

     ```rust
     pub enum SubjectOf {
         Room(RoomId),
         MovieNight(MovieNightId),
         FilmEvent(FilmEventId),
         Review(Uuid),
         List(Uuid),
     }
     #[derive(Debug, Clone, Default, PartialEq, Eq)]
     pub struct Subject {
         /// The room's name; `None` for a private conversation.
         pub room: Option<String>,
         /// A Movie Night's own title, if it has one.
         pub night_title: Option<String>,
         /// The film it is about (a night's winner, an event's film, a review's film).
         pub film: Option<SubjectFilm>,
         /// A Film Event's venue.
         pub venue: Option<String>,
         /// A list's title.
         pub list_title: Option<String>,
     }
     #[derive(Debug, Clone, PartialEq, Eq)]
     pub struct SubjectFilm { pub id: FilmId, pub title: String, pub poster_path: Option<String> }
     #[async_trait]
     pub trait NoticeSubjects: Send + Sync {
         /// What `of` is called now; `Subject::default()` when it is unknown.
         async fn subject(&self, of: SubjectOf) -> Result<Subject, AppError>;
     }
     ```

     `NotificationService::with_subjects(self, Arc<dyn NoticeSubjects>) -> Self`. Without it, or when
     the call fails (logged with `tracing::warn!`, the notice is still delivered), the subject is
     `None` and the generic text below is used.

   - **Adapter** `services/api/src/adapters.rs` `NoticeSubjectsAdapter { rooms: chat::RoomNames,
screenings: screenings::ScreeningSubjects, profile: ProfileService, catalog: CatalogService }`:
     `Room(id)` → `rooms.room_name(id)`; `MovieNight(id)` → `screenings.night_subject(id)`, then
     `rooms.room_name(night.room)`, and the winner's title and poster from `catalog.summaries`;
     `FilmEvent(id)` → `screenings.event_subject(id)`, `rooms.room_name`, `catalog.summaries(film)`;
     `Review(id)` → `profile.review_film(id)` then `catalog.summaries`; `List(id)` →
     `profile.list_title(id)`. Only maps and forwards. Wired in `state.rs` (the contract stage writes it):
     build `notification` after `profile` and **before** `chat`:
     `NotificationService::new(..).with_release_watchers(..).with_subjects(Arc::new(
NoticeSubjectsAdapter::new(chat::RoomNames::new(db.clone()), screenings::ScreeningSubjects::new(
db.clone()), profile.clone(), catalog.clone())))`; then `chat.with_notifications(notification.clone())`
     (BG-CHAT-14). The adapter holds no `ChatService` and no `ScreeningsService` (both lookups hold only
     the pool), and profile and catalog hold no notification, so there is no cycle (`state_drop.rs`).
   - **Which kind asks what, and its text** (the strong run in `**…**`; `{x}` is the stored subject
     phrase; the fallback is used when the phrase is `None`, i.e. old rows and failed lookups;
     texts follow `design/copy.md` NOTIFICATIONS):

     | Kind                                   | Asks                                       | Stored phrase                                   | Parts                                                                                         | Fallback (key part strong)                             |
     | -------------------------------------- | ------------------------------------------ | ----------------------------------------------- | --------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
     | `match_requested`                      | –                                          | –                                               | `Match request from ` **`{actor}`**                                                           | same                                                   |
     | `match_approved`                       | –                                          | –                                               | **`{actor}`** ` accepted your match request`                                                  | same                                                   |
     | `direct_message`                       | –                                          | –                                               | **`{n} new messages`** / **`New message`** ` from {actor}`                                    | same                                                   |
     | `room_moderator`                       | `Room(room)`                               | room name                                       | **`You're now a room moderator`** ` in {room}`                                                | **`You're now a room moderator`** ` in a room`         |
     | `room_owner` (new, chat.md BG-CHAT-13) | `Room(room)`                               | room name                                       | **`You're now the owner`** ` of {room}`                                                       | **`You're now the owner`** ` of a room`                |
     | `removed_from_room`                    | `Room(room)`                               | room name                                       | **`You were removed`** ` from {room}`                                                         | **`You were removed`** ` from a room`                  |
     | `spoiler_marked`                       | `Room(room)`                               | room name                                       | **`A room moderator marked your message as a spoiler`** ` in {room}`                          | without ` in {room}`                                   |
     | `night_created`                        | `MovieNight`                               | room name                                       | **`New Movie Night`** ` in {room}`                                                            | **`New Movie Night`** ` in your room`                  |
     | `vote_reminder`                        | `MovieNight`                               | night label¹                                    | **`Voting closes in 1 hour`** `: {night}`                                                     | **`Voting closes in 1 hour`**                          |
     | `night_decided`                        | `MovieNight`                               | winner title                                    | **`{film}`** ` won the vote`                                                                  | **`The film for the Movie Night was chosen`**          |
     | `night_pick_needed`                    | `MovieNight`                               | night label¹                                    | **`Pick the film`** ` for {night}`                                                            | **`Pick the film`** ` for your Movie Night`            |
     | `night_live`                           | `MovieNight`                               | winner title                                    | **`Starting now:`** ` {film}`                                                                 | **`The Movie Night is starting`**                      |
     | `night_changed`                        | `MovieNight`                               | night label¹                                    | **`Time changed:`** ` {night}`                                                                | **`A Movie Night you joined was changed`**             |
     | `night_cancelled`                      | `MovieNight`                               | night label¹                                    | **`Cancelled:`** ` {night}`                                                                   | **`A Movie Night you joined was cancelled`**           |
     | `event_reminder`                       | `FilmEvent`                                | `{film} at {venue}`                             | **`Tomorrow:`** ` {film} at {venue}`                                                          | **`A Film Event you are going to starts in 24 hours`** |
     | `event_changed`                        | `FilmEvent`                                | `{film} at {venue}`                             | **`Changed:`** ` {event}`                                                                     | **`A Film Event you are going to was changed`**        |
     | `event_cancelled`                      | `FilmEvent`                                | `{film} at {venue}`                             | **`Cancelled:`** ` {event}`                                                                   | **`A Film Event you are going to was cancelled`**      |
     | `release_reminder`                     | – (title from `ReleaseWatchers`, as today) | – (title in `detail`, as today; `subject` NULL) | **`Today in cinemas:`** ` {film}`                                                             | **`A film on your watchlist is in cinemas today`**     |
     | `content_removed`                      | by content kind²                           | see ²                                           | **`Your {what} was removed`** ` because it broke the community rules.` + ` {reason}`          | same with `{what}` as today                            |
     | `verification_approved`                | –                                          | –                                               | **`Your application was approved`**                                                           | same                                                   |
     | `verification_rejected` / `_revoked`   | –                                          | –                                               | **`Your application was not approved`** / **`Your blue tick was removed`**, then `. {reason}` | same                                                   |
     | `report_reviewed`                      | –                                          | –                                               | **`Your report was reviewed.`** ` Thanks for helping keep Solaris kind.`                      | same                                                   |

     ¹ Night label: the night's title when it has one, else `Movie Night in {room}`, else
     `your Movie Night` (a private conversation without a room name).
     ² `subject` stores the name only, and `{what}` is composed when the text is rendered:
     `review` → `Review(id)`, stores the film title, `{what}` = `review of {film}`; `list` →
     `List(id)`, stores the list title, `{what}` = `list {title}`; `room` → `Room(id)`, stores the
     room name, `{what}` = `room {name}`; `movie_night` → `MovieNight(id)` and `film_event` →
     `FilmEvent(id)`, store the room name, `{what}` = `Movie Night in {room}` / `Film Event in
{room}`; `message`, `user` → no lookup (`message`, `profile`, as today: `SubjectOf` has no
     message variant, and adding one would change the contract). Without a stored name, `{what}` is
     today's word (`review`, `list`, `room`, `movie night`, `film event`).

     The table's texts win where they differ from today's code (they follow `design/copy.md`
     NOTIFICATIONS, lines 215-217): `room_moderator` ("You are now a moderator of a room"),
     `night_created` ("A new Movie Night was planned in your room") and `vote_reminder` ("Voting for
     the Movie Night closes in an hour") change even in their fallbacks. Update the assertions of the
     old texts (`crates/notification/tests/notifications.rs`, today lines 112 and 169) in the
     `test(notification)` commit, and the old wording in `db/seed/README.md` and in the comments of
     the acceptance page classes (`NotificationDropdown.java`, `NotificationsPage.java`,
     `notifications.feature`'s description) in the same PR.

   - The actor name stays the **username** (copy.md `{name}`; the text is still written when read
     from the current username). Display names are not used in notifications this round.
   - Phrases are cut to 300 characters (`domain::subject` helper, like `detail`).
   - Pure `domain::parts(kind, actor, count, target_kind, detail, subject) -> Vec<NotificationTextPart>`;
     `domain::text` becomes the join of `parts` (keep its signature plus `subject` so existing
     callers change in one place).
4. **Access:** the recipient of a room, night or event notice is a member or participant when the
   event is handled (the publishing area chose the recipients); `removed_from_room` names a room
   they were just in. Moderation that removes a room, night or event already deletes the notices
   that target it (`delete_of_target`, `delete_of_room`), so an offending name leaves the
   notifications with the content. Blocks and suspensions are filtered on read as today.
5. **Data:** migration `20261216130800_notification_add_subjects.sql` (fixed name, plan order 9; it
   changes no constraint of the kinds migration `20261216130700_notification_add_room_owner.sql`):

   ```sql
   ALTER TABLE notification.notifications
       ADD COLUMN subject     text   CHECK (char_length(subject) <= 300),
       -- The film a notice names (poster). RESTRICT like every film key (db/CLAUDE.md); notices
       -- live at most 90 days, so catalog's clean-up of unused films waits that long at most.
       ADD COLUMN film_id     bigint REFERENCES catalog.films (id) ON DELETE RESTRICT,
       ADD COLUMN poster_path text   CHECK (char_length(poster_path) <= 200);
   CREATE INDEX notifications_film_id ON notification.notifications (film_id) WHERE film_id IS NOT NULL;
   ```

   No backfill: older rows keep `NULL` and read with the fallback texts (and `film` from the
   `target_id` of `release_reminder`, as today). `NewRow` and `Row` gain the three fields.
   The film key: `notify` today treats every foreign-key violation as "the recipient or the actor is
   gone" and drops the notice silently. It must tell the film key apart by its constraint name
   (`notifications_film_id_fkey`) from the user keys: a missing film is an
   `AppError::Internal` (logged), not a silent drop. Tests that store a notice with a film insert
   the film first through a new helper in `crates/notification/tests/common` (for example
   `film(db, id, title)`, like `crates/chat/tests/common::film`). Update
   `crates/notification/CLAUDE.md` ("nothing but ids and the removal reason is stored" becomes
   "ids, the removal reason and a snapshot of the subject's name and poster") and the design doc
   `docs/superpowers/specs/2026-11-28-notification-backend-design.md` (B3).

6. **Cross-crate:** the port and adapter above: `chat::RoomNames::room_name` (BG-CHAT-17),
   `screenings::ScreeningSubjects::night_subject` / `event_subject` (BG-SCR-08),
   `ProfileService::review_film` / `list_title` (BG-PROF-19), `CatalogService::summaries`.
7. **Tests:** domain units `every_kind_has_parts_that_join_to_its_text`,
   `a_missing_subject_falls_back_to_the_generic_text`, `a_night_without_a_title_is_named_by_its_room`;
   `crates/notification/tests/notifications.rs` with a fake `NoticeSubjects`:
   `room_notices_name_the_room`, `night_decided_names_the_winner`,
   `event_reminder_names_film_and_venue`, `review_removal_names_the_film`,
   `the_subject_is_read_once_per_event` (fake counts calls), `a_failed_lookup_still_notifies`;
   `crates/notification/tests/blocks.rs` `removing_a_room_deletes_notices_with_its_name`;
   `services/api/tests/adapters.rs` `notice_subjects_adapter_reads_each_area` (real lookups and services).
   Security: new row SEC-NOTIF-04 "Notice subjects: a snapshot of the name a recipient could see when the
   notice was made; the lookups (`RoomNames`, `ScreeningSubjects`, `review_film`, `list_title`) take no
   actor and back no HTTP answer; moderation's removal deletes the notices with the name". Add the new
   texts of every kind to `design/copy.md` (NOTIFICATIONS) in the same PR.
8. **Contract placeholder:** `parts: vec![NotificationTextPart { text: text.clone(), strong: false }]`.
9. **Frontend use:** both clients render `parts` (strong runs bold) instead of bolding guesses.

## BG-SOC-08 · Posters on film notifications

Trace: UI-103, UI-099 · frames W-NOTIF-02, M-NOTIF-01 `.every-row-type` · commit type `feat`.

1. **Owner:** @tahacali.
2. **Contract:** `NotificationView`:
   - `film: Option<i64>` (kept, still omitted when absent): now the film the notice names: the
     new `film_id` column whenever it is set (release reminders, nights with a winner, events, a
     removed review; see Behaviour), and for old `release_reminder` rows `target_id` as today.
     The link stays `target_kind`/`target_id`; `film` is for the poster (and the film link of a
     release reminder, as today).
   - new `/// TMDB image path of `film`'s poster; `null` without a film or a poster.
pub poster_path: Option<String>`.
3. **Behaviour:** filled from the subject snapshot (BG-SOC-07): `SubjectFilm { id, poster_path }`.
   `night_created`, `vote_reminder`, `night_pick_needed`, `night_changed`, `night_cancelled` carry
   the winner when one is already chosen, else no film. Release reminders: `ReleasedFilm` gains
   `pub poster_path: Option<String>` (filled by `WatchlistReleaseWatchers` from the summary it
   already reads); `film_id` and `poster_path` are stored with the reminder. The reminder's title
   stays in `detail` as today (`subject` stays `NULL` for `release_reminder`).
4. **Access:** public catalogue data.
5. **Data:** the columns of BG-SOC-07's migration.
6. **Cross-crate:** `CatalogService::summaries` through the adapters.
7. **Tests:** `release_reminders.rs` `a_reminder_carries_the_poster`; `notifications.rs`
   `night_live_carries_the_winners_poster`, `an_old_release_reminder_still_names_its_film`.
8. **Contract placeholder:** `poster_path: None`; `film` as today.
9. **Frontend use:** the row's leading image is the poster when `poster_path` is set, else the
   kind's icon.

## BG-SOC-09 · Account type on the notification actor

Trace: UI-100, UI-158 · frames W-NOTIF-02, M-NOTIF-01, W-VERIFIED-04 ("notification row") ·
commit type `feat`.

1. **Owner:** @tahacali.
2. **Contract:** `NotificationUser` gains `/// `null`unless`verified`. pub account_type:
Option<identity::AccountType>`.
3. **Behaviour:** `views` replaces `verification.is_verified(&actors)` with
   `verification.account_types(&actors)`; `verified = account_type.is_some()`. Only after
   BG-SOC-01 is on `feat/backend-gaps`: until then `account_types` answers an empty map, so the
   swap would turn every tick off. Never commit it before; it is @tahacali's last item.
4. **Access:** public like the tick.
5. **Data:** none.
6. **Cross-crate:** `VerificationService::account_types` (BG-SOC-01).
7. **Tests:** `notifications.rs` `a_verified_actor_carries_the_account_type`.
8. **Contract placeholder:** `account_type: None`.
9. **Frontend use:** the tick tooltip on notification rows names the type.

---

## BG-SOC-10 · A sent request leaves "Sent" once the pair has matched or the other person asked back

Trace: UI-156 · frames W-TWINS-04, M-TWINS-04 · commit type `fix` (the Requests tab shows one person
under both Received and Sent, and "Request sent" stays after the pair has matched).

1. **Owner:** @Ysk18.
2. **Decision:** `store::sent_requests` leaves out a request from `requester` to `target` when
   (a) the pair is in `recommender.matches`, or (b) `target` has a pending request to `requester`
   (`declined_at IS NULL AND withdrawn_at IS NULL`). Nothing else changes: a declined request with
   neither condition still shows as sent for `DECLINED_REQUEST_RETRY_DAYS` (SEC-REC-03, the sender
   never learns it was declined).
3. **Why it leaks nothing:** in case (a) the requester already sees the match; in case (b) the
   requester already sees the other person's request under Received. Neither tells the requester
   whether their own request was declined.
4. **Contract:** no shape change.
5. **SQL:** two `NOT EXISTS` clauses in the existing query, bound parameters only; the pair lookup
   in `matches` uses `LEAST`/`GREATEST` because the table stores the smaller id first.
6. **Access / data:** unchanged; no migration.
7. **Tests** (`services/api/tests/matches_http.rs`: `match_requests` needs `with_people`, which
   only its `TestApp` has; the requests tab is `GET /api/matches/requests`):
   - `a_sent_request_leaves_sent_once_the_pair_matches`: ada → deniz, deniz declines, deniz → ada,
     ada accepts; ada's `sent` is empty.
   - `a_sent_request_leaves_sent_while_the_other_person_asks_back`: ada → deniz, deniz declines,
     deniz → ada; ada's `sent` is empty and `received` holds deniz.
   - **Deviation (product owner, 2026-12-17):** #341 (UI-156, open into `develop`) matches the pair
     at once when the one who declined asks back, so after it lands deniz's request back is no
     longer pending. Both tests accept either outcome of "deniz asks back": a pending request
     (then ada accepts, or `received` holds deniz) or an instant match; `sent` is empty in both.
   - The existing `a_declined_request_gives_no_match_and_cannot_be_sent_again`
     (`crates/recommender/tests/matches.rs`) and `a_declined_request_still_shows_as_sent`
     (`matches_http.rs`) still pass (a declined request with no reverse request stays under Sent).
   - Security: add the two new test names to SEC-REC-03's Test column.
8. **Contract placeholder:** none.
9. **Frontend use:** none; both clients already filter, this makes the API agree with them.

## Needs the coordinator

- Resolved. User search (M-VERIFIED-05 `.search-results`): **out this round** (decision 1; design
  question 27). The coordinator marks the frame "not built" in `design/screen-map.md` with the frontend.

## Not in this round

- **User search with ticks (M-VERIFIED-05 `.search-results`)**: decision 1 (search is films and people
  only; a user directory makes listing accounts easy).

- **A twin's city ("Deniz Aydın · Ankara")**: no area stores a city (identity has `country` only,
  profile has none). It would be new personal data, so it is out (same reason as the Home
  greeting's city in the brief). Cards show the display name and "@username".
- **"Read the community rules" link on `content_removed` (M-NOTIF-01)**: the rules page is out of
  scope per the brief; the row ends after the reason.
- **`POST /api/conversations` 200/`created` (UI-028)**: decided in the brief; the chat writer specs
  it. Nothing here.
- **Display names in notification texts**: copy.md uses `{name}` and the text is written from the
  current username; kept.

## Order of work and estimate (coding agent)

1. Contract stage adds `DomainEvent::MatchRequestDeclined` (kernel owners @cigdemahmet27 and
   @eemreyazc review, decision 8).
2. @Ysk18: BG-SOC-01 (1 h) → BG-SOC-02 (2 h; needs profile's BG-PROF-19 `display_names`) →
   BG-SOC-03 (1.5 h) → BG-SOC-04 (2 h) → BG-SOC-05 recommender side (0.5 h) → BG-SOC-06 (0.5 h,
   with the design redraw) → BG-SOC-10 (0.5 h). About **8 h**.
3. @tahacali (on `feat/backend-gaps--notification`, after the small `--notification-read` PR of
   chat.md BG-CHAT-14): BG-SOC-05 handler (1.5 h) → BG-SOC-07 parts and fallback texts first (2.5 h,
   no port needed), then the port, migration and snapshot (2.5 h) and the adapter once profile's
   `review_film`/`list_title` are real (chat's `RoomNames` and screenings' `ScreeningSubjects` are
   real from the contract stage) (1.5 h) → BG-SOC-08 (1 h) → BG-SOC-09 last (0.5 h, only after
   BG-SOC-01 is on `feat/backend-gaps`). About **9.5 h**. Notification's docs, its
   `docs/security.md` rows, its `design/copy.md` texts and the notification design doc go in the
   `--notification` PR.

Update `crates/recommender/CLAUDE.md` (UserCard fields, `with_display_names`, `pair_score`, the
decline event), `crates/notification/CLAUDE.md` (events, subjects port, snapshot rule),
`docs/recommender-design-choices.md` (rows: agreement = within 1 star; percent on requests;
opt-out hides it) and `docs/security.md` (notification subject snapshot; answered requests) in the
same PRs. Also in @Ysk18's PRs: the doc of `RecommenderService::withdraw_request` (BG-SOC-05), rule V8
of `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md` (BG-SOC-06) and the
`VerificationService` method list in `crates/identity/CLAUDE.md` (add `account_types` and
`pending_count`).
