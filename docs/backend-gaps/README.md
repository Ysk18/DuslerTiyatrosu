# Backend gaps: the plan

This folder holds the plan for one round of backend work on the branch `feat/backend-gaps` (from
`main` 160fb382). Read this page first. The details are in the area specs next to it:
[`identity.md`](identity.md), [`catalog.md`](catalog.md), [`profile.md`](profile.md),
[`social.md`](social.md), [`chat.md`](chat.md), [`screenings.md`](screenings.md),
[`staff.md`](staff.md). The prompts each owner gives their coding agent are in
[`prompts/`](prompts/).
Each spec starts with a "Reconciled 2026-12-16" note that says what this plan changed in it.

## Why this work exists

The UI review (PR #324) compared the screens with the design in `design/`. After it, the frontend was
rebuilt from `design/` (branch `feat/frontend-rebuild`). While rebuilding, the builders listed every
place where the design shows something the API cannot give: 85 rows in 7 areas. Some rows are review
findings (UI-nnn ids from PR #324); others are design frames that had no finding. This round closes
those gaps in the backend. It comes after the feature freeze. Every item, commit and PR names where it
comes from: the finding ids (UI-nnn) when there are any, and always the design frame ids. No
re-review finding (RR-nnn) is known for these rows.

## Scope

**In:** every row of the gap list, unless it is listed as out below. The coordinator also put these in
scope on purpose: message replies, muting a room's counters, more "Where to watch" countries, an English
catalogue (UI-052/053), and revoked and expired invite codes. The feature freeze is not a reason to
leave a row out.

**Out (with the reason):**

| What                                                                        | Why                                                                                  |
| --------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| Passkeys (W-ACCOUNT-01 rows, W-ACCOUNT-03, W-AUTH-02)                       | ADR 0032 decided not to build them; changing that needs a new ADR                    |
| App links and deep links ("Open the Solaris app", the invite link to share) | need a verified domain and app signing, outside this branch                          |
| Store listings (W-AUTH-01 badges, UI-126)                                   | the app is not published                                                             |
| About, community rules and terms pages; the "Read the community rules" link | content with no copy in `design/copy.md`                                             |
| The IANA time-zone name, upload progress, the "back online, 12 new" count   | frontend only; the coordinator does them                                             |
| The city in the Home greeting and on twin cards                             | would be new personal data                                                           |
| User search (M-VERIFIED-05 `.search-results`)                               | decision 1: search is films and people only; a user list makes accounts easy to list |
| The previous venue of a changed night or event                              | decision 11: "Venue changed" only                                                    |
| Turkish titles of foreign films                                             | one more TMDB request per film; the UI is English                                    |
| Other stores in W-FILM-01 (Google Play, ...)                                | no row asks for them                                                                 |
| Film titles in chat list previews of cards and spoilers                     | chat (layer 4) cannot ask screenings (layer 5); clients name them                    |
| Editing one's own chat message                                              | not in the gap list                                                                  |
| Display names in notification texts                                         | `design/copy.md` uses `{name}` = the username                                        |
| Other users' "watched" marks on search and person pages                     | other users' diary data across many films; not asked                                 |

Two rows need no backend change: the W-DIARY-03 "current rating" (already in
`GET /api/profiles/me/films/{id}`) and the W-AUTH-07 verify link (already checked on open).

## Decisions

**Coordinator (binding, 2026-12-16):**

1. User search is out this round; the frame is marked "not built".
2. Moderation context: private conversations show only the room and the reported message; public and
   club rooms show 3 messages before and 3 after; only Moderators and Admins, only on the queue item
   read, only while the item is open.
3. BG-ID-04 `POST /api/auth/suspension` is accepted: login's proof and limits, no tokens, login's answers
   for a wrong password or an unknown account, body never logged.
4. BG-CAT-08 (stream / rent / buy, logos, MUBI) is accepted; §3 of the catalog film-api design spec
   gets a note in the same PR.
5. BG-CAT-09's one-off `yarn catalog:relanguage` run goes into `docs/deployment.md`.
6. BG-STAFF-04 uses identity's `ProfileCards` trait (implemented by profile, wired in `state.rs`).
7. No staff bypass: `ProfileCards` follows the same visibility as `display_names` for the staff viewer;
   a hidden display name shows the username. No SEC-MOD bypass row.
8. Two new kernel variants: `MatchRequestDeclined` and `RoomOwnerChanged`; the PR names the kernel
   owners (@cigdemahmet27, @eemreyazc) for review.
9. Notification kinds: no migration drops another's kinds; this plan gives the final union.
10. The screenings cancel routes take a JSON body (`{}` without a note); the coordinator updates all
    clients and acceptance steps.
11. The previous venue is not kept.
12. The suspended page's support e-mail is solaris.sinema@gmail.com (Emre, 2026-12-16): it replaces
    the design's support@solaris.app in `design/copy.md`, the design pages, web and mobile. Frontend
    and design only; no backend item.

**Made while reconciling the specs (R1–R8):**

- R1. Notification's subject lookups are pool-only structs, `chat::RoomNames` and
  `screenings::ScreeningSubjects`, not `ChatService` / `ScreeningsService` methods. Chat now holds
  `NotificationService` (BG-CHAT-14), so notification is built before chat, and an adapter holding a
  chat or screenings service would be a reference cycle (`services/api/tests/state_drop.rs`).
- R2. The contract stage implements four small items for real, with their tests: BG-CHAT-02,
  BG-CHAT-15, BG-CHAT-17, BG-SCR-08. Other areas compile and test against them.
- R3. Directors have one shape everywhere: a list of `{id, name}` in credit order (catalog
  `FilmCardDto`, profile `ProfileFilmCard`, screenings `ScreeningFilm`). `ScreeningPlatform` has all the
  fields of catalog's `PlatformDto` (`kinds`, `logo_path` too).
- R4. Screenings' "Where to watch" uses the viewer's country (`Me.country`), like the film page.
- R5. Catalog's batch methods take up to 1000 films (`release_dates`, `platform_links`; a Movie Night
  page names up to 220). Profile reads at most the 3000 newest watchlist films for the Unreleased
  filter and the release sort, and asks catalog in chunks of 1000.
- R6. BG-CAT-07 also guards the existing people clean-up, which would otherwise delete a person's
  other filmography rows.
- R7. BG-STAFF-01 needs no migration: the index `verification_requests_pending` exists.
- R8. One security row per measure: the moderation context is one row (SEC-MOD-08) for both
  moderation and chat; reading a conversation updates SEC-NOTIF-01 instead of adding a row.

**The specs' own main calls (details in each spec):**

- BG-ID-04: the suspension reason comes from a route, not the `403` body (the kernel is closed).
- BG-ID-06: the server answers which sections a viewer kind would see, from the same rule as
  `AccessPolicy`; the client renders the owner's cinema without the hidden parts.
- BG-ID-07: the countries are TMDB's watch-provider regions, copied into the source; catalog already
  stores every country.
- BG-CAT-03: the `rating` sort uses TMDB's average (the only rating catalog holds).
- BG-CAT-04: `genre_match` defaults to `all`, so old clients keep their meaning.
- BG-CAT-07: person pages store `movie_credits`, but only for films already in the catalogue.
- BG-CAT-09: the catalogue text is English (`en-US`); rows record their language; a resumable job
  converts the old rows.
- BG-PROF-01: a hidden section's count is `null`, never `0`.
- BG-PROF-09: only the caller's own film states; the client merges them into catalog's lists.
- BG-PROF-14: Undo keeps deleted entries 10 minutes in a trash table, then an hourly job purges them.
- BG-SOC-03: "agree" means at most 1 star apart.
- BG-SOC-05: an event, not a port (a side effect; the decline stays hidden from the requester).
- BG-SOC-06: application descriptions are 20–500 characters everywhere.
- BG-SOC-07: a notice stores a snapshot of its subject's name when it is made.
- BG-CHAT-01: photos come through a chat port; live frames carry only public-profile photos.
- BG-CHAT-11: every refused reply gets the same `422` text, so it reveals nothing.
- BG-CHAT-12: muting changes counters and the `direct_message` notice only.
- BG-SCR-04: how a winner was decided is stored with it, never recomputed.
- BG-SCR-06: only the creator may add a cancel note (a room moderator's note is `422`), so the
  note is screened as and attributed to its real author (coordinator, 2026-12-16).

## Owners and items

@akifdundar takes over Emre's identity items (auth, account, settings, privacy) besides catalog.
Hours are for a coding agent, with test-first commits.

### @akifdundar — identity and catalog (36 h)

| Item                   | Title                                            | Findings | h    |
| ---------------------- | ------------------------------------------------ | -------- | ---- |
| BG-ID-01               | Username availability                            | –        | 1.5  |
| BG-ID-02               | Password strength preview                        | –        | 1.5  |
| BG-ID-03               | Check a reset link before the form               | UI-060   | 1    |
| BG-ID-04               | Suspension notice (reason and end)               | UI-014   | 4    |
| BG-ID-05               | `password_changed_at` on `Me`                    | –        | 1.5  |
| BG-ID-06               | Preview my cinema as visitor / logged in / match | UI-015   | 2    |
| BG-ID-07               | Every "Where to watch" country                   | –        | 1.5  |
| BG-STAFF-02 (identity) | `identity::ProfileCards` port                    | –        | 1    |
| BG-STAFF-04 (identity) | `IdentityService::staff_user_cards`              | –        | 1.5  |
| BG-CAT-01              | Release date and `upcoming` on the film page     | UI-044   | 1    |
| BG-CAT-12              | `CatalogService::release_dates` for profile      | –        | 1    |
| BG-CAT-02              | Directors on film cards                          | –        | 1.5  |
| BG-CAT-03              | Search sort and total count                      | –        | 1.5  |
| BG-CAT-04              | Genre filter "any of"                            | UI-117   | 1    |
| BG-CAT-05              | Role filter on `/api/people`                     | UI-047   | 0.75 |
| BG-CAT-06              | Known-for department on the person page          | UI-112   | 0.75 |
| BG-CAT-07              | Full filmography of a person                     | UI-113   | 4.25 |
| BG-CAT-08              | Stream / rent / buy, logo, MUBI                  | –        | 2    |
| BG-CAT-13              | `CatalogService::platform_links` for screenings  | UI-021   | 1    |
| BG-CAT-09              | Catalogue in English                             | UI-052   | 5.25 |
| BG-CAT-10              | Coming Soon: Turkish dates first within a day    | UI-053   | 0.5  |

Identity 15.5 h, catalog 20.5 h.

### @cigdemahmet27 — profile (23 h)

| Item                  | Title                                                | Findings                       | h    |
| --------------------- | ---------------------------------------------------- | ------------------------------ | ---- |
| BG-PROF-01            | Lobby: visible sections and counts                   | UI-070, UI-019                 | 1.5  |
| BG-PROF-02            | Lobby: account type of a verified cinema             | UI-158, UI-100                 | 0.5  |
| BG-PROF-03            | Totals on paged sections                             | UI-019                         | 1    |
| BG-PROF-04            | Release date and directors on profile film cards     | UI-161, UI-075                 | 1.5  |
| BG-PROF-05            | Watchlist: Unreleased filter and release sort        | UI-161                         | 1.5  |
| BG-PROF-06            | A display name that may be empty                     | UI-173                         | 1.25 |
| BG-PROF-07            | Distinct refusal for an unreadable or animated image | UI-172                         | 0.75 |
| BG-PROF-08            | The caller's state of one film                       | UI-012, UI-020                 | 1    |
| BG-PROF-09            | The caller's state of many films                     | UI-112, UI-049                 | 1    |
| BG-PROF-10            | A list's owner and "updated {date}"                  | UI-075                         | 1    |
| BG-PROF-11            | Replace a list's films in one call                   | UI-075                         | 1    |
| BG-PROF-12            | Move one film                                        | UI-075                         | 1    |
| BG-PROF-13            | Diary month counts without the statistics            | UI-070                         | 0.5  |
| BG-PROF-14            | Undo a deleted diary entry                           | UI-071                         | 3    |
| BG-PROF-15            | One diary entry by id                                | –                              | 0.5  |
| BG-PROF-16            | "Highest rated this year"                            | UI-076                         | 0.75 |
| BG-PROF-17            | Film page rating distribution                        | –                              | 0.5  |
| BG-PROF-18            | A review's author id, display name and tick          | –                              | 0.5  |
| BG-PROF-19            | Service methods for other areas                      | UI-093, UI-103, UI-095, UI-196 | 1.25 |
| BG-STAFF-02 (profile) | `ProfileCardLookup`                                  | –                              | 1.5  |
| BG-STAFF-05 (profile) | `ReviewSource::context`                              | –                              | 1.5  |

### @Ysk18 — recommender and verified accounts (10.5 h)

| Item                       | Title                                                           | Findings               | h   |
| -------------------------- | --------------------------------------------------------------- | ---------------------- | --- |
| BG-SOC-01                  | Another user's account type (`account_types`)                   | UI-158, UI-100         | 1   |
| BG-SOC-02                  | Display name and account type on twin, request and match cards  | UI-093, UI-158, UI-100 | 2   |
| BG-SOC-03                  | "You both rated 23 films; you agree on most"                    | UI-093                 | 1.5 |
| BG-SOC-04                  | Match percent on requests and matches                           | UI-093                 | 2   |
| BG-SOC-05 (recommender)    | Publish `MatchRequestDeclined`                                  | UI-157                 | 0.5 |
| BG-SOC-06                  | One description limit (20–500)                                  | UI-151                 | 0.5 |
| BG-SOC-10                  | A sent request leaves "Sent" after a match or a reverse request | UI-156                 | 0.5 |
| BG-STAFF-01                | Pending-application total                                       | –                      | 1   |
| BG-STAFF-02 (verification) | Applicant's display name and photo                              | –                      | 1.5 |

### @tahacali — chat and notification (37.5 h)

| Item                     | Title                                                  | Findings       | h    |
| ------------------------ | ------------------------------------------------------ | -------------- | ---- |
| BG-CHAT-01               | Profile photos on `ChatUser`                           | UI-095, UI-196 | 3    |
| BG-CHAT-03               | Trailing white space trimmed                           | UI-195         | 0.5  |
| BG-CHAT-04               | Member join date                                       | –              | 0.75 |
| BG-CHAT-05               | The next owner                                         | –              | 0.75 |
| BG-CHAT-06               | The other person of a conversation (+ block check fix) | –              | 1    |
| BG-CHAT-07               | Removed users: date and "removed by"                   | –              | 2    |
| BG-CHAT-08               | Earlier invite codes                                   | –              | 1.5  |
| BG-CHAT-09               | Public room preview for a non-member                   | UI-032         | 1.5  |
| BG-CHAT-10               | Last message in the room list                          | UI-036         | 3    |
| BG-CHAT-11               | Replies                                                | –              | 5    |
| BG-CHAT-12               | Muting a room's counters                               | –              | 2    |
| BG-CHAT-13               | Notice to the new owner                                | UI-163         | 2.5  |
| BG-CHAT-14               | Reading a conversation marks its notices read          | UI-091         | 2    |
| BG-CHAT-16               | Moderation context (chat side)                         | UI-038         | 2.5  |
| BG-SOC-05 (notification) | Answering a request clears its notice                  | UI-157         | 1.5  |
| BG-SOC-07                | Notification texts that name their subject             | UI-103, UI-099 | 6.5  |
| BG-SOC-08                | Posters on film notifications                          | UI-103, UI-099 | 1    |
| BG-SOC-09                | Account type on the notification actor                 | UI-100, UI-158 | 0.5  |

Chat 28 h, notification 9.5 h. This is the largest share; if it slips, the chat items without
dependants (BG-CHAT-08, -09, -12) can go last.

### @itu-itis23-ciftcia22 — screenings and moderation (24.5 h)

| Item                     | Title                                          | Findings       | h    |
| ------------------------ | ---------------------------------------------- | -------------- | ---- |
| BG-SCR-01                | My Movie Nights across my rooms                | UI-010, UI-083 | 1.75 |
| BG-SCR-02                | My Film Events across my rooms                 | UI-010         | 1.25 |
| BG-SCR-03                | Per-participant "finished voting" marks        | UI-024, UI-077 | 0.5  |
| BG-SCR-04                | The winner's yes count and how it won          | UI-145, UI-026 | 3    |
| BG-SCR-05                | The previous start of a changed night or event | UI-082         | 1.5  |
| BG-SCR-06                | Who cancelled, and an optional note            | –              | 4    |
| BG-SCR-07                | Directors and platforms on `ScreeningFilm`     | UI-021         | 2    |
| BG-CAT-11                | `MovieNight.ends_at` guarantee (docs)          | –              | 0.5  |
| BG-STAFF-03              | Queue total and source / reason filters        | –              | 3    |
| BG-STAFF-04 (moderation) | Author card on the queue item                  | –              | 1.5  |
| BG-STAFF-07              | The user on a user's decision history          | –              | 1    |
| BG-STAFF-05 (moderation) | Content context in the item panel              | UI-038         | 2.5  |
| BG-STAFF-06              | Links on queue rows                            | –              | 2    |

Screenings 14.5 h, moderation 10 h.

### The contract stage — the coordinator's agent (12.5 h)

| Item       | Title                                                                | Findings       | h   |
| ---------- | -------------------------------------------------------------------- | -------------- | --- |
| –          | Every DTO, route, trait, port, adapter, wiring and placeholder below | –              | 10  |
| BG-CHAT-02 | `POST /api/conversations` answers `200` with `created`               | UI-028         | 0.5 |
| BG-CHAT-15 | `ChatService::rooms_of` for screenings                               | UI-010         | 1   |
| BG-CHAT-17 | `chat::RoomNames` for notification subjects                          | UI-103, UI-099 | 0.5 |
| BG-SCR-08  | `screenings::ScreeningSubjects` for notification subjects            | UI-103, UI-099 | 0.5 |

**Totals:** @akifdundar 36 h · @cigdemahmet27 23 h · @Ysk18 10.5 h · @tahacali 37.5 h ·
@itu-itis23-ciftcia22 24.5 h · contract stage 12.5 h · about 143.5 h in all.

## The contract stage

One agent writes the contract on `feat/backend-gaps--contract` before anyone else starts. Its goal:
after it, each owner touches only their own crate's bodies, tests and migrations, and never the API
contract. It writes no migration. Every placeholder compiles and keeps every existing test green.

It puts in place, per crate (the exact shapes are in the specs):

- **kernel:** `DomainEvent::MatchRequestDeclined { requester: UserId, target: UserId }` and
  `DomainEvent::RoomOwnerChanged { room: RoomId, owner: UserId }`, with their doc comments; the doc of
  `MatchRequestWithdrawn` no longer says a decline publishes nothing.
- **identity:** the routes and DTOs of BG-ID-01, -02, -03, -04, -06, -07 (the domain `Country` renamed
  `CountryCode`); `Me.password_changed_at`; the trait `ProfileCards` and `ProfileCard`
  (`profile_cards.rs`); `StaffUserCard` and `IdentityService::staff_user_cards` (role check, then an
  empty map). Verification: `PendingApplications.total`, `Application.display_name` and
  `.photo_version`, `VerificationService::with_profile_cards`, `pending_count` (0), `account_types`
  (empty), the "20–500" doc text.
- **catalog:** `FilmInfoDto.release_date / turkish_date / upcoming`; `FilmCardDto.directors`;
  `FilmCardsDto.total`; the `sort`, `genre_match` and `role` parameters (parsed and validated, then
  ignored); `PersonPageDto.known_for_department`; `PlatformDto.kinds / logo_path`; `WatchKind`;
  `Platform::Mubi`; `ReleaseDate`, `release_dates` and `platform_links` (empty maps); the new doc and
  route description texts of BG-CAT-07 and BG-CAT-10.
- **profile:** every new field, route and DTO of BG-PROF-01 … -18 (see each item's "Contract
  placeholder"); `display_names`, `photo_versions`, `review_film`, `list_title` (empty / `None`);
  `ProfileCardLookup` (empty map); `ReviewFacts` and `ReviewSource::context` (`None`), with the
  `catalog` field in `ReviewSource`; `purge_deleted_entries` (does nothing) and its hourly call in
  `services/api/src/main.rs`.
- **recommender:** `UserCard.display_name / account_type`, `with_display_names`,
  `TwinDetail.both_rated / agreed`, `RequestEntry` and `MatchEntry` `.match_percent` (all `None`).
- **notification:** `NotificationTextPart`, `NotificationView.parts / poster_path`,
  `NotificationUser.account_type`, `NotificationKind::RoomOwner` (`ALL` has 23), the `subjects.rs` port
  (`SubjectOf`, `Subject`, `SubjectFilm`, `NoticeSubjects`), `with_subjects`,
  `ReleasedFilm.poster_path`, `mark_conversation_read` (`Ok(())`).
- **chat:** the `notification` dependency; `ChatUser.photo_version`, the `ChatPhotos` port,
  `with_photos`, `with_notifications`; BG-CHAT-02 for real; `MemberView.joined_at` (real column);
  `RoomDetails.successor / other / muted`; `RemovalView` on `/removals`; the earlier-invites, preview
  and mute routes; `MyRoomView.last_message / muted`; `NewMessage.reply_to`, `MessageView.reply_to`;
  `MemberLeftFrame.owner`; `rooms_of` and `RoomNames` for real. New paths go into the list in
  `services/api/tests/chat_http.rs`.
- **screenings:** the `/movie-nights/mine` and `/film-events/mine` routes (empty pages after the page
  check); every new `MovieNight` and `FilmEvent` field; `NightDecision`; `CancelInput` as a required
  body and the `note` parameter of `cancel_night` / `cancel_event`; `ScreeningPerson`,
  `ScreeningPlatform`, `ScreeningFilm.directors` (real mapping) and `.platforms` (empty);
  `ScreeningSubjects` for real; the `MovieNight.ends_at` doc (BG-CAT-11).
- **moderation:** the `futures` dependency; `QueueQuery.source / report_reason / filter_reason`,
  `QueueSource`, `QueuePage.total`; `ModeratedUser`; `QueueItemDetail.author / context`;
  `ItemContext`, `ContextRoomView`, `ContextRoomKind`, `ContextMessage`, `ReviewContext`;
  `QueueItem.author_username / room / diary_entry_id`; `DecisionPage.user`; the `ContentSource::context`
  default method and the port types (`ContentContext`, `ContextRoom`, `ContextItem`, `ContextReview`),
  re-exported; `with_profile_cards`.
- **services/api:** the final `state.rs` wiring (below); in `adapters.rs` the new `ProfileChatPhotos`
  and `NoticeSubjectsAdapter`, `ProfileReviewSource::context` mapping `ReviewFacts`, and
  `WatchlistReleaseWatchers` filling `poster_path`.
- **docs/security.md:** all 16 new rows (list below) with status `planned`, so owners only fill the Test
  column and set `done`. `crates/chat/CLAUDE.md`: the new `notification` dependency.
- **The existing tests the contract changes:** the `201` test of `POST /api/conversations`, the tests
  that read `/removals`, the 21 `cancel_night` / `cancel_event` calls (`None`) and the three body-less
  cancel HTTP calls (`{}`), `AboutDto.display_name` as an `Option`, `QueueQuery` literals (derive
  `Default`).
- **Generated files and clients:** `yarn api:generate` (contract, TypeScript types, Dart client). The
  web and mobile code on this branch gets only the compile fixes the new contract forces (the changes
  above that break callers, the `room_owner` kind in exhaustive switches, test fakes that construct
  changed types), so `yarn typecheck`, the web tests, `flutter analyze` and `flutter test` stay green.
  No screen work: the rebuilt frontend wires the new fields later (decision 10 for the cancel body).

### `services/api/src/state.rs` after the contract stage

The order matters (no reference cycle, every builder before the first clone):

```rust
let events = EventBus::default();
let catalog = CatalogService::new(db.clone()).with_events(events.clone());
let identity = IdentityService::new(db.clone(), identity, mailer, events.clone());
let realtime = Hub::new();
// BG-STAFF-02 and -04: one lookup for both staff tools; it holds only the pool and the policy.
let profile_cards: Arc<dyn identity::ProfileCards> =
    Arc::new(profile::ProfileCardLookup::new(db.clone(), identity.policy()));
let moderation = ModerationService::new(db.clone(), identity.clone())
    .with_events(events.clone())
    .with_profile_cards(profile_cards.clone());
let verification = VerificationService::new(db.clone())
    .with_link_check(Arc::new(moderation.clone()))
    .with_events(events.clone())
    .with_profile_cards(profile_cards);
let mut profile = ProfileService::new(/* unchanged */);
// ... photo store as today ...
let recommender = RecommenderService::new(/* unchanged */)
    .with_popular(Arc::new(catalog.clone()))
    .with_people(identity.clone(), verification.clone())
    .with_film_summaries(catalog.clone())
    .with_display_names(profile.clone()); // BG-SOC-02
// Built before chat, which holds it (BG-CHAT-14). The subjects adapter holds pool-only lookups
// for chat and screenings (R1), so there is no cycle.
let notification = NotificationService::new(
    db.clone(), identity.clone(), verification.clone(), realtime.clone(),
)
.with_release_watchers(Arc::new(WatchlistReleaseWatchers::new(profile.clone(), catalog.clone())))
.with_subjects(Arc::new(NoticeSubjectsAdapter::new(
    chat::RoomNames::new(db.clone()),
    screenings::ScreeningSubjects::new(db.clone()),
    profile.clone(),
    catalog.clone(),
))); // BG-SOC-07
let chat = ChatService::new(/* unchanged */)
    .with_photos(Arc::new(ProfileChatPhotos::new(profile.clone()))) // BG-CHAT-01
    .with_notifications(notification.clone()); // BG-CHAT-14
// ... moderation sources, account deletion, relationships and admin as today ...
// Self { notification, screenings: ScreeningsService::new(..).with_events(..), .. }
```

`services/api/tests/state_drop.rs` must stay green.

### Shared files

| File                                                                                 | Who changes it                                                   | Items                                                                                                                                                                                                               |
| ------------------------------------------------------------------------------------ | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `services/api/src/state.rs`                                                          | contract stage only                                              | BG-STAFF-02, -04, BG-SOC-02, -07, BG-CHAT-01, -14                                                                                                                                                                   |
| `services/api/src/adapters.rs`                                                       | contract stage writes the shells; owners fill bodies             | `ProfileChatPhotos` (BG-CHAT-01, @tahacali), `NoticeSubjectsAdapter` (BG-SOC-07, @tahacali), `ProfileReviewSource::context` (BG-STAFF-05, @cigdemahmet27), `WatchlistReleaseWatchers` poster (BG-SOC-08, @tahacali) |
| `services/api/src/main.rs`                                                           | contract stage                                                   | the hourly `purge_deleted_entries` (BG-PROF-14)                                                                                                                                                                     |
| `services/api/src/bin/catalog_import.rs`, root `package.json`, root `CLAUDE.md`      | @akifdundar                                                      | `--relanguage`, `catalog:relanguage` (BG-CAT-09)                                                                                                                                                                    |
| `services/api/tests/adapters.rs`                                                     | @cigdemahmet27, @tahacali                                        | adapter tests (BG-PROF-19, BG-SOC-07); append only                                                                                                                                                                  |
| `services/api/tests/chat_http.rs` path list                                          | contract stage                                                   | chat routes                                                                                                                                                                                                         |
| `docs/security.md`                                                                   | contract stage adds the rows; each owner fills and closes theirs | see below                                                                                                                                                                                                           |
| `crates/<area>/CLAUDE.md`                                                            | each owner, their own crate                                      | every item                                                                                                                                                                                                          |
| `contracts/openapi.json`, `packages/api-types`, `apps/mobile/lib/api/generated`      | contract stage; @akifdundar once                                 | owners rerun `yarn api:generate` only to prove nothing changed; one exception: BG-CAT-09's `PersonPageDto.biography` doc (Turkish → English), regenerated and committed with BG-CAT-09                              |
| `design/copy.md`                                                                     | owners                                                           | BG-PROF-07 texts, BG-CHAT-13 and BG-SOC-07 notification texts                                                                                                                                                       |
| `design/` pages                                                                      | owners                                                           | BG-SOC-06 (mobile counter 500), BG-CHAT-04/-07/-08/-12: `design/open-questions.md` lines 62-63 and the W-CHAT-04, W-CHAT-05, M-CHAT-05, M-CHAT-07, M-CHAT-08, M-CHAT-10 frames (#155; @tahacali, chat PR)           |
| `db/CLAUDE.md` (the `removed_by` example, lines 41-44)                               | @tahacali (review @akifdundar)                                   | BG-CHAT-07: chat's `removed_by` now has its name snapshot                                                                                                                                                           |
| `db/seed/README.md`, comments of the notification page classes in `tests/acceptance` | @tahacali                                                        | BG-SOC-07's new texts (comments only, no locator or step change)                                                                                                                                                    |
| `db/seed/095_screenings_demo_nights.sql`                                             | @itu-itis23-ciftcia22 (review @akifdundar)                       | BG-SCR-04 (`winner_yes`, `decision` of the decided night, with migration 10)                                                                                                                                        |
| `docs/deployment.md`                                                                 | @akifdundar                                                      | BG-CAT-09 runbook step                                                                                                                                                                                              |
| `docs/superpowers/specs/2026-11-21-catalog-film-api-design.md` §3                    | @akifdundar                                                      | BG-CAT-08                                                                                                                                                                                                           |
| `docs/superpowers/specs/2026-11-28-notification-backend-design.md`                   | @tahacali                                                        | BG-SOC-07                                                                                                                                                                                                           |
| `docs/recommender-design-choices.md`                                                 | @Ysk18                                                           | BG-SOC-03, -04, -05                                                                                                                                                                                                 |

## Order of work and pull requests

**Waves.** The contract stage lands first. After it, every owner can write all code and the crate tests
(with fakes) at once. Only tests that need another owner's real code wait. Where a builder takes a
concrete service there is no fake: recommender's `with_display_names` takes `profile::ProfileService`,
so BG-SOC-02's display-name tests (and the `--recommender` PR) wait for BG-PROF-19. These must land
before the items that use them for real:

```
contract ─┬─> catalog: BG-CAT-12 ─────────────> profile: BG-PROF-04, -05
          ├─> catalog: BG-CAT-08, -13 ────────> screenings: BG-SCR-07
          ├─> profile: BG-PROF-19 display_names ─> recommender: BG-SOC-02
          ├─> profile: BG-PROF-19 photo_versions ─> chat: BG-CHAT-01 (HTTP test)
          ├─> profile: BG-PROF-19 review_film, list_title ─> notification: BG-SOC-07 (adapter test)
          ├─> profile: ProfileCardLookup ─────> verification: BG-STAFF-02; moderation: BG-STAFF-04 (HTTP tests)
          ├─> identity: staff_user_cards (--identity-providers) ─> moderation: BG-STAFF-04, -07
          ├─> verification: BG-SOC-01 ────────> recommender: BG-SOC-02; notification: BG-SOC-09
          ├─> chat: BG-CHAT-16 + profile: ReviewSource::context ─> moderation: BG-STAFF-05, -06 (HTTP tests)
          ├─> notification: mark_conversation_read (--notification-read) ─> chat: BG-CHAT-14 (HTTP test)
          └─> recommender: BG-SOC-05 publish  <──> notification: BG-SOC-05 handler
                (the second of the two PRs adds `answering_a_request_drops_the_bell_count`)
```

So: catalog and identity first; then profile (its provider items BG-PROF-19 and the staff parts first)
and verification; then recommender, chat and notification; then screenings and moderation. A PR whose
test needs a provider that has not landed stays a draft; when the provider lands, merge
`feat/backend-gaps` into the part branch (never rebase a pushed branch).

**Part branches.** Each owner works on `feat/backend-gaps--<area>` from `feat/backend-gaps` and opens a
PR into `feat/backend-gaps`: `--contract`, `--identity`, `--catalog`, `--profile`, `--verification`,
`--recommender`, `--chat`, `--notification`, `--screenings`, `--moderation`. An owner may open a first
small PR for the provider items others wait for (for example `--catalog-providers` for BG-CAT-12, -08,
-13, `--identity-providers` for BG-STAFF-04's `staff_user_cards`, which moderation cannot fake, and
`--notification-read` for `mark_conversation_read`, which chat's BG-CHAT-14 HTTP test needs).
The PRs wait for review (CODEOWNERS); they are merged with a merge commit, never squash or rebase. For
this round this flow overrides ADR 0012's "parts merge into the task branch without a PR"; `crates/identity/`
is still @eemreyazc's in CODEOWNERS, so the identity PRs request his review.

**A part that needs another part's real code** (the same owner's or another owner's) starts from
`origin/feat/backend-gaps` like the others, never from the other part branch. Its PR stays a draft
(the waiting tests red, named in the PR body) until that part is merged into `feat/backend-gaps`;
then merge `origin/feat/backend-gaps` into the part branch, make the tests green and mark the PR
ready. Example: profile's `--profile` waits for `--profile-providers` (BG-PROF-18 needs
`display_names`), and `--profile-release-dates` (BG-PROF-04, -05) waits for catalog's BG-CAT-12.

**Commits and PRs.**

- Conventional Commits with the crate as scope, citing the item, the finding ids and the frames:
  `feat(chat): last message per room in MyRoomView (BG-CHAT-10, UI-036, W-CHAT-07)`.
- Honest types: `fix(...)` only for a real defect. The fixes of this round: BG-CAT-10, BG-PROF-07,
  BG-SOC-05, BG-SOC-06, BG-SOC-10, BG-CHAT-02, BG-CHAT-03, BG-CHAT-14, and the block check of BG-CHAT-06 (its own
  commit). BG-CAT-11's doc is already in place; only a `test(screenings)` commit is left. Everything else is `feat(...)`.
- Failing tests first, as a separate `test(...)` commit; the PR shows the red run. Only behaviour
  tests must be red: tests the placeholder already satisfies (hiding tests, `NotFound` answers the
  placeholder already gives, validation that is already real) go into the same `test(...)` commit
  and are listed in the PR body as "green by placeholder".
- Before asking for review, run every check of the root `CLAUDE.md`: `cargo fmt`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test`, `yarn lint`, `yarn typecheck`,
  `yarn workspace @solaris/web test`, `yarn api:generate` (no diff), and `flutter analyze` /
  `flutter test` if the app changed. Report failures as they are.
- The PR body lists the items, finding and frame ids, the migration file, the security rows and the
  `CLAUDE.md` files changed. A change to the kernel, another area's public service or the API contract
  names its owner for review (the contract PR names everyone).

## Migrations

Fixed names, in this order. No two change the same constraint. Use the names as written (no new
timestamps). These fixed names override `db/CLAUDE.md`'s rule to make the timestamp with `date -u`.

| #   | File                                                      | Owner                 | Items                                           |
| --- | --------------------------------------------------------- | --------------------- | ----------------------------------------------- |
| 1   | `20261216130000_identity_add_password_changed_at.sql`     | @akifdundar           | BG-ID-05                                        |
| 2   | `20261216130100_catalog_add_text_language.sql`            | @akifdundar           | BG-CAT-09 (changes `import_runs_kind_check`)    |
| 3   | `20261216130200_catalog_create_person_films.sql`          | @akifdundar           | BG-CAT-07                                       |
| 4   | `20261216130300_profile_about_optional_display_name.sql`  | @cigdemahmet27        | BG-PROF-06                                      |
| 5   | `20261216130400_profile_lists_updated_at_backfill.sql`    | @cigdemahmet27        | BG-PROF-10                                      |
| 6   | `20261216130500_profile_create_deleted_diary_entries.sql` | @cigdemahmet27        | BG-PROF-14                                      |
| 7   | `20261216130600_chat_add_backend_gaps.sql`                | @tahacali             | BG-CHAT-07, -11, -12                            |
| 8   | `20261216130700_notification_add_room_owner.sql`          | @tahacali             | BG-CHAT-13 (changes `notifications_kind_check`) |
| 9   | `20261216130800_notification_add_subjects.sql`            | @tahacali             | BG-SOC-07, -08 (columns only)                   |
| 10  | `20261216130900_screenings_add_backend_gaps.sql`          | @itu-itis23-ciftcia22 | BG-SCR-04, -05, -06                             |

Migration 10 refuses a winner without a decision, so its commit also updates
`db/seed/095_screenings_demo_nights.sql` (`winner_yes = 2, decision = 'votes'`, review by
@akifdundar), `crates/screenings/tests/subjects.rs` and `store::nights::decide` (`screenings.md`,
"Migration").

**Notification kinds (decision 9).** The only new kind is `room_owner`. Migration 8 re-creates
`notifications_kind_check` with the 22 current kinds plus `room_owner` (23; the full list is in
`chat.md`, "Migrations"). No other migration touches it. `NotificationKind::ALL` has 23 entries.

## Kernel variants

```rust
/// `target` declined `requester`'s pending request (FR-09.4). Only for `target`'s own
/// notification (its "Match request" notice is marked read); the requester is never told.
MatchRequestDeclined { requester: UserId, target: UserId },

/// `owner` became the owner of `room` because the previous owner left or deleted their account
/// (FR-11.7); for the notice that tells `owner` (FR-12.1).
RoomOwnerChanged { room: RoomId, owner: UserId },
```

Every existing `match` on `DomainEvent` has a `_` arm, so nothing else must change.

## Security register

**New rows** (the contract stage adds them as `planned`; the owner closes them):

| Id           | Measure                                                                                                                                                                                    | Items                               | Owner                                             |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------- | ------------------------------------------------- |
| SEC-ID-26    | Username availability: anonymous, 60/minute per IP, no disclosure beyond `register`'s `409`                                                                                                | BG-ID-01                            | @akifdundar                                       |
| SEC-ID-27    | Password strength preview: 60/minute per IP, nothing stored, body never logged, same scoring as register                                                                                   | BG-ID-02                            | @akifdundar                                       |
| SEC-ID-28    | Reset link check: token in the body, never consumed or extended, shares the reset limit                                                                                                    | BG-ID-03                            | @akifdundar                                       |
| SEC-ID-29    | Suspension notice: proof without a session, no tokens, login's limits and answers, body never logged                                                                                       | BG-ID-04                            | @akifdundar                                       |
| SEC-PROF-12  | Deleted diary entries kept 10 minutes for Undo, purged hourly; owner only; removed reviews stay removed                                                                                    | BG-PROF-14                          | @cigdemahmet27                                    |
| SEC-PROF-13  | Display names, photo versions and profile cards for other areas follow `Scope::Profile` for the viewer; no staff bypass; bounded per call                                                  | BG-PROF-19, BG-STAFF-02, BG-CHAT-01 | @cigdemahmet27                                    |
| SEC-CHAT-10  | Chat photos follow the lobby rule per reader; live frames carry only public-profile photos                                                                                                 | BG-CHAT-01                          | @tahacali                                         |
| SEC-CHAT-11  | Replies quote only a visible text message of the same room; one answer for every refusal; hidden quotes read "unavailable" and are not pushed to members blocked with the quoted author    | BG-CHAT-11                          | @tahacali                                         |
| SEC-CHAT-12  | Room preview shows only Discover's fields of open public rooms; others `404`                                                                                                               | BG-CHAT-09                          | @tahacali                                         |
| SEC-CHAT-13  | `GET /api/rooms/{room}` applies the block check of a private conversation                                                                                                                  | BG-CHAT-06                          | @tahacali                                         |
| SEC-NOTIF-04 | Notice subjects: a snapshot of a name the recipient could see; the lookups take no actor and back no HTTP answer; removal deletes the notices                                              | BG-SOC-07                           | @tahacali                                         |
| SEC-MOD-08   | Moderation context: open items, staff only, queue item read only; 3 + 3 in public and club rooms; room and reported message only in private conversations; no paging                       | BG-STAFF-05, BG-CHAT-16             | @itu-itis23-ciftcia22 (chat's tests by @tahacali) |
| SEC-MOD-09   | Author card and history header: staff only; role, join date and counts; no e-mail or reasons; name and photo follow the profile's privacy                                                  | BG-STAFF-04, -07                    | @itu-itis23-ciftcia22                             |
| SEC-SCR-08   | "Mine" lists only rooms the viewer can open now (blocked conversations left out) and A2-filtered lists                                                                                     | BG-SCR-01, -02, BG-CHAT-15          | @itu-itis23-ciftcia22                             |
| SEC-SCR-09   | Cancel notes pass the content filter; a hidden room moderator canceller is hidden entirely; a creator canceller stays named (A2), their note is hidden from a viewer they are blocked with | BG-SCR-06                           | @itu-itis23-ciftcia22                             |
| SEC-SCR-10   | Only the creator may add a cancel note (a room moderator's note is `422`), so the note is screened as and in moderation's snapshot attributed to its real author                           | BG-SCR-06                           | @itu-itis23-ciftcia22                             |

**Existing rows updated:** SEC-03 (BG-ID-06's `preview_agrees_with_access_policy`), SEC-NOTIF-01
(BG-CHAT-14), SEC-REC-03 (BG-SOC-05, @Ysk18's recommender PR), SEC-REC-04 (BG-SOC-04), SEC-REC-06 (BG-SOC-03), SEC-PROF-02
(BG-PROF-01, -10, -13, -15), SEC-PROF-05 (BG-PROF-11, -12), SEC-PROF-07 (BG-PROF-06), SEC-PROF-09
(BG-PROF-16), SEC-PROF-11 (BG-PROF-17).

Every rule that hides data has a named hiding test in its item. Every new repeatable action has a limit:
the identity routes have their own `Rule`s; profile's new writes call `check_write_limit`; a reply is a
message (30 a minute); muting writes one column of the caller's own row and is bounded by the global
request limits. Every new list is bounded or paged (the bounds are in each item).

## Cargo dependency changes

| Crate               | Adds                            | Why                                                                          | Cycle?                                                         |
| ------------------- | ------------------------------- | ---------------------------------------------------------------------------- | -------------------------------------------------------------- |
| `crates/chat`       | `notification.workspace = true` | BG-CHAT-14 calls `NotificationService::mark_conversation_read` (layer 4 → 3) | No: notification depends on kernel, identity and realtime only |
| `crates/moderation` | `futures.workspace = true`      | BG-STAFF-06 asks the sources for up to 8 rows at a time                      | No: external crate                                             |

No other dependency changes. Recommender already depends on profile (BG-SOC-02); screenings already
depends on catalog and identity (BG-SCR-07). Moderation uses identity's `ProfileCards` and never
depends on profile (decision 6). Notification reaches chat, screenings and profile only through its
`NoticeSubjects` port and the adapter in `services/api`.

## Traceability: gap rows to items

Each row of the gap list (`backend-gaps-source.md`, kept with the frontend rebuild, not in this repository) maps to one item, or is out (above).

| Section    | Row (frame)                                | Item                                                  |
| ---------- | ------------------------------------------ | ----------------------------------------------------- |
| Identity   | W-AUTH-03 username check                   | BG-ID-01                                              |
| Identity   | W-AUTH-03 strength meter                   | BG-ID-02                                              |
| Identity   | W-AUTH-08 / W-AUTH-07 token check          | BG-ID-03 (verify: no change)                          |
| Identity   | W-AUTH-07 app links                        | out                                                   |
| Identity   | W-AUTH-09 suspension reason                | BG-ID-04                                              |
| Identity   | W-ACCOUNT-01 password "Last changed"       | BG-ID-05                                              |
| Identity   | Passkeys                                   | out                                                   |
| Identity   | W-PRIVACY-01 preview                       | BG-ID-06                                              |
| Identity   | W-SETTINGS-01 countries                    | BG-ID-07                                              |
| Identity   | About / rules / terms                      | out                                                   |
| Identity   | W-AUTH-01 store badges                     | out                                                   |
| Discovery  | FILM-01 release date                       | BG-CAT-01                                             |
| Discovery  | FILM-01 rating distribution                | BG-PROF-17                                            |
| Discovery  | FILM-01 per-film diary entries             | BG-PROF-08                                            |
| Discovery  | FILM-01 platform type and logo             | BG-CAT-08                                             |
| Discovery  | FILM-01 review author id                   | BG-PROF-18                                            |
| Discovery  | SEARCH-02 director on cards                | BG-CAT-02                                             |
| Discovery  | SEARCH-02 sort and total                   | BG-CAT-03                                             |
| Discovery  | SEARCH-01 genre "any of"                   | BG-CAT-04                                             |
| Discovery  | SEARCH-01 role filter                      | BG-CAT-05                                             |
| Discovery  | PERSON-01 known-for; watched flags         | BG-CAT-06; BG-PROF-09                                 |
| Discovery  | PERSON-01 full filmography                 | BG-CAT-07                                             |
| Discovery  | SOON-01 `on_watchlist`                     | BG-PROF-09                                            |
| Discovery  | SOON-01 order within a day; language       | BG-CAT-10; BG-CAT-09                                  |
| Discovery  | HOME-01 my Movie Nights                    | BG-SCR-01 (with BG-CHAT-15)                           |
| Discovery  | HOME-01 city                               | out                                                   |
| Discovery  | HOME-01 `ends_at`                          | BG-CAT-11                                             |
| Profile    | Lobby counts                               | BG-PROF-01                                            |
| Profile    | Shelf totals                               | BG-PROF-03                                            |
| Profile    | Watchlist release date, Unreleased         | BG-PROF-04, BG-PROF-05 (with BG-CAT-12)               |
| Profile    | Visible sections in the lobby              | BG-PROF-01                                            |
| Profile    | Empty display name                         | BG-PROF-06                                            |
| Profile    | Distinct image refusal                     | BG-PROF-07                                            |
| Profile    | Lists that hold a film                     | BG-PROF-08                                            |
| Profile    | List "updated" and director                | BG-PROF-10; BG-PROF-04                                |
| Profile    | Move and add in one call                   | BG-PROF-11                                            |
| Profile    | Director and "Watched 2×" in search        | BG-CAT-02; BG-PROF-09                                 |
| Profile    | Diary month counts                         | BG-PROF-13                                            |
| Profile    | Undo a deleted entry                       | BG-PROF-14                                            |
| Profile    | Current rating in the side panel           | no change needed                                      |
| Profile    | Highest rated this year                    | BG-PROF-16                                            |
| Profile    | One diary entry by id                      | BG-PROF-15                                            |
| Profile    | List owner id, name, photo                 | BG-PROF-10                                            |
| Profile    | Move one film                              | BG-PROF-12                                            |
| Profile    | Upload progress                            | out                                                   |
| Chat       | Last message per room                      | BG-CHAT-10                                            |
| Chat       | `POST /api/conversations` `201`            | BG-CHAT-02                                            |
| Chat       | Join date; "removed by"                    | BG-CHAT-04; BG-CHAT-07                                |
| Chat       | Order for the next owner                   | BG-CHAT-05                                            |
| Chat       | Author photos                              | BG-CHAT-01 (with BG-PROF-19)                          |
| Chat       | Earlier codes; invite deep link            | BG-CHAT-08; out                                       |
| Chat       | Public room by id                          | BG-CHAT-09                                            |
| Chat       | "Back online, 12 new"                      | out                                                   |
| Chat       | Reading marks notices read                 | BG-CHAT-14                                            |
| Chat       | Notice to the new owner                    | BG-CHAT-13                                            |
| Chat       | Trailing white space                       | BG-CHAT-03                                            |
| Chat       | Replies                                    | BG-CHAT-11                                            |
| Chat       | Mute                                       | BG-CHAT-12                                            |
| Social     | Twin display name; city                    | BG-SOC-02; out                                        |
| Social     | "You both rated 23 films"                  | BG-SOC-03                                             |
| Social     | Match percent on requests and matches      | BG-SOC-04                                             |
| Social     | Answering clears the notice                | BG-SOC-05                                             |
| Social     | One success status for conversations       | BG-CHAT-02                                            |
| Social     | Another user's account type                | BG-SOC-01 (shown by BG-PROF-02, BG-SOC-02, BG-SOC-09) |
| Social     | User search                                | out (decision 1)                                      |
| Social     | Description limit                          | BG-SOC-06                                             |
| Social     | Stale "Request sent" after a match         | BG-SOC-10                                             |
| Social     | Key part of a notification and its subject | BG-SOC-07 (with BG-CHAT-17, BG-SCR-08, BG-PROF-19)    |
| Social     | Posters on notifications                   | BG-SOC-08                                             |
| Social     | Community rules page                       | out                                                   |
| Screenings | Finished-voting marks                      | BG-SCR-03                                             |
| Screenings | Winner's yes count and how                 | BG-SCR-04                                             |
| Screenings | Previous time; previous venue              | BG-SCR-05; out (decision 11)                          |
| Screenings | Canceller and note                         | BG-SCR-06                                             |
| Screenings | The other person of a conversation         | BG-CHAT-06                                            |
| Screenings | IANA time zone                             | out                                                   |
| Screenings | Director and platform on `ScreeningFilm`   | BG-SCR-07 (with BG-CAT-08, BG-CAT-13)                 |
| Screenings | My nights and events                       | BG-SCR-01, BG-SCR-02 (with BG-CHAT-15)                |
| Staff      | Pending-application count                  | BG-STAFF-01                                           |
| Staff      | Applicant's display name                   | BG-STAFF-02                                           |
| Staff      | Queue total and filters                    | BG-STAFF-03                                           |
| Staff      | Author role, joined, earlier calls         | BG-STAFF-04                                           |
| Staff      | Content context                            | BG-STAFF-05 (with BG-CHAT-16)                         |
| Staff      | Room id of a message target                | BG-STAFF-06                                           |
| Staff      | Diary entry id of a review target          | BG-STAFF-06                                           |
| Staff      | The user on the decision history           | BG-STAFF-07                                           |

Supporting items that no row names on its own: BG-CAT-12, BG-CAT-13, BG-PROF-19, BG-CHAT-15,
BG-CHAT-16, BG-CHAT-17, BG-SCR-08, BG-SOC-09. No item is specified twice: where two specs touch one
item, one is canonical (the port types of BG-STAFF-05 are in `staff.md`; `ProfileCardLookup` and
`ReviewSource::context` are specified in `staff.md` and listed in `profile.md`).

## Contract-stage notes

Where the specs disagreed with each other or with the code, the contract stage took the smallest
option and wrote it down here.

1. **Decision 12.** An earlier draft of this plan left the suspended page's support e-mail line out;
   the binding decision of 2026-12-16 gives it an address (solaris.sinema@gmail.com). This page and
   `identity.md` now say so. It is frontend and design work, so the backend round has no item for it.
2. **Catalog.** `Platform::Mubi` exists in the contract without a TMDB provider mapping: the mapping
   is BG-CAT-08's, test first. The new query parameters `sort`, `genre_match` and `role` are already
   parsed and validated (a bad value is `422`), so only their effect is left. The
   `PersonPageDto.biography` doc stays as it is until BG-CAT-09 changes the language.
3. **Verification.** `ApplicationForm`'s doc already says 20–500 characters; `DESCRIPTION_CHARS`
   keeps its current value (`20..=1000`) until BG-SOC-06 changes it, test first. Neither it nor
   BG-STAFF-02's `display_name: None, photo_version: None` in `Application::try_from` carries a
   "contract placeholder" marker; `profile_cards` is stored but not read yet.
4. **Identity.** `POST /api/auth/suspension` already parses its proofs (the refresh cookie, or exactly
   one login proof; anything else is `422`); the lookup behind it is the placeholder.
5. **Profile.** `AboutRequest.display_name` is optional in the contract, but `None` is still refused
   ("Write a display name.") until BG-PROF-06's migration lets the column be empty. The `film_ids`
   parser (1–100 ids, duplicates dropped), the diary-months year check and its `Scope::Diary` check
   are real already; the answers behind them are placeholders.
6. **Recommender.** `with_display_names(profile)` stores the profile service in the same `People`
   as `with_people`, so it must be called after `with_people` (as `state.rs` does); called before,
   it does nothing.
7. **Chat.** Only the HTTP views gained `last_message` and `reply_to` (`LastMessageView`,
   `ReplyView`, `ReplyState`); the domain types `MyRoom` and `TimelineItem` are unchanged until the
   owner builds them, so those view types carry `#[allow(dead_code)]` with a reason. The store's
   `open_room_ids` now also returns the other member of a conversation (for `rooms_of`'s block
   filter); `subscribe_rooms` uses only the ids, as before. BG-CHAT-13 is split across the owner's
   two branches: chat publishes `RoomOwnerChanged` (`--chat`), the notice and migration 8 are on
   `--notification`.
8. **Moderation.** `ReviewContext.rating` is a float, so `ItemContext`, `ReviewContext` and
   `QueueItemDetail` derive `PartialEq` without `Eq`. `futures` is a dependency before BG-STAFF-06
   uses it; `use futures as _;` in `lib.rs` keeps cargo's unused-dependency warning away until then.
9. **Notification.** `NotificationKind::RoomOwner` is in the contract (23 kinds) before migration 8
   adds `room_owner` to the database constraint; nothing creates it until BG-CHAT-13, so no row can
   fail the constraint. `NoticeSubjectsAdapter` in `services/api/src/adapters.rs` is a shell that
   holds the four lookups and answers `Subject::default()`; @tahacali fills its body in BG-SOC-07.
10. **Apps (decision 14).** The web and the app only got what the new contract forces: the removals
    list reads `RemovalView.user`, both cancel calls send `{}`, "Message" reads
    `OpenedConversationView`, test fakes and helpers fill the new required fields with empty or
    `false` values, a picked favorite copies the film's directors, the app's router hides the
    generated `PrivacyPreview` model behind its own screen type, and `room_owner` opens the room
    in the web's `linkOf` and the app's exhaustive switches (as BG-CHAT-13's frontend line says).
    The acceptance tests call no API and needed no change.
11. **Security register.** The 16 new rows are in `docs/security.md` under A01 (access), A04 (design)
    and A07 (identification) with the status `planned (backend gaps, …)`; an owner sets `done` (the
    register's word for "in force") once the named tests exist and pass.
12. **Profile's order of work.** Profile works on three part branches (`profile.md` "Order of
    work"): `--profile-providers` (BG-PROF-19 and the staff parts) first, then `--profile` and
    `--profile-release-dates` (BG-PROF-04, -05, waiting for BG-CAT-12). The contract left three
    service shapes that the logic must change; the owner prompt names them as exceptions:
    `set_about` takes `Option<&str>` for the name (BG-PROF-06; three call sites in
    `services/api/tests`), `visible_watchlist` takes the sort and the `unreleased` flag
    (BG-PROF-05), and `FilmReview` gains `display_name` and `verified` (BG-PROF-18).
13. **Identity and catalog (builder check).** `crates/identity/src/countries.json` (TMDB's
    watch-provider regions) is committed by @akifdundar from his own terminal before his agent starts
    (BG-ID-07); no agent gets a TMDB token. BG-CAT-09 is split: its migration and writers first, its
    relanguage job after BG-CAT-07. **Frontend follow-up:** when BG-ID-07 removes
    `SUPPORTED_COUNTRIES`, two comments that cite it go stale
    (`apps/mobile/lib/features/account/account_parts.dart:10`,
    `apps/web/src/features/identity/RegionPage.tsx:9`); the backend round does not touch the apps, so
    the coordinator fixes them when the region pickers load `GET /api/users/countries`.
14. **Screenings and moderation (builder check).** Migration 10's pair rules have their own names
    (Postgres already names the column CHECKs `<table>_<column>_check`), and its commit updates
    `db/seed/095` (review @akifdundar), `tests/subjects.rs` and `decide` (`screenings.md`,
    "Migration"). BG-SCR-06: only the creator may add a cancel note; a room moderator's note is
    `422` "Only the creator can add a note." (the route descriptions are unchanged). **Frontend
    follow-up:** hide the cancel note field when the canceller is not the creator. BG-STAFF-04 and
    -07 start only after identity's real `staff_user_cards` is merged into `feat/backend-gaps` (a
    concrete method, no fake possible).
