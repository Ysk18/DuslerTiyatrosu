# Backend gaps: chat (BG-CHAT)

Implementer: **@tahacali** (owner of `chat`, `notification`, `realtime`). Base: `main` 160fb382,
branch `feat/backend-gaps`. Source: "Chat (W-CHAT-01..08, M-CHAT-01..10)" in
the gap list (`backend-gaps-source.md`, kept with the frontend rebuild, not in this repository), plus the chat rows the Screenings section hands to chat, plus the
coordinator's scope update of 2026-12-16 (replies, muting and earlier invite codes are in scope).
Each item lists the UI review findings it serves (UI-nnn from PR #324; no RR-nnn re-review id
applies to these rows) and the honest commit type, e.g.
`feat(chat): last message per room in MyRoomView (UI-036, W-CHAT-07)`.

Read first: `crates/chat/CLAUDE.md`, `crates/notification/CLAUDE.md`, `db/CLAUDE.md`. Every rule
there holds; this spec only adds. Times leave the database as RFC 3339 UTC text through
`chat.rfc3339` (design D9), as all chat answers do today.

> **Reconciled 2026-12-16 (coordinator).** BG-CHAT-17 becomes a pool-only lookup
> `chat::RoomNames::new(PgPool)` instead of a `ChatService` method: notification is built before chat
> (BG-CHAT-14) and its subjects adapter must not hold a `ChatService` (reference cycle). BG-CHAT-16
> implements the port shapes of staff.md BG-STAFF-05 (canonical; one more field `review`, which chat
> leaves `None`). Decision 2 is the access rule of BG-CHAT-16. Decision 9: `room_owner` is the only new
> notification kind of this round, so the kinds migration lists 23 kinds and no other migration touches
> that constraint. BG-CHAT-13's texts come from social.md BG-SOC-07's table. BG-CHAT-02, BG-CHAT-15 and
> BG-CHAT-17 are done for real, with their tests, in the contract stage. Migrations have fixed names (plan
> order 7 and 8). Security: SEC-CHAT-14 is folded into SEC-MOD-08 (one row for the moderation context);
> BG-CHAT-14 updates the existing SEC-NOTIF-01 instead of adding SEC-NOTIF-04 (that id now names the
> notice subjects of BG-SOC-07). Decision 8: the kernel variant `RoomOwnerChanged` is allowed; the PR
> names the kernel owners for review.

## Decisions that apply to several items

- **No change to `ChatService::new`.** New collaborators come in through builders, as
  `NotificationService::with_release_watchers` and `ScreeningsService::with_events` do:
  `ChatService::with_photos(Arc<dyn ChatPhotos>)` (BG-CHAT-01) and
  `ChatService::with_notifications(NotificationService)` (BG-CHAT-14). Without them chat answers
  `photo_version: null` and does not touch notifications, so `chat::testing::service`, the chat
  test harness and the screenings test `World` keep compiling unchanged. `services/api/src/state.rs`
  sets both; an HTTP test proves each one is wired (named in the items).
- `chat` gets one new dependency: `notification` (layer 3, below chat's layer 4; allowed by the
  layer graph). Add `notification.workspace = true` to `crates/chat/Cargo.toml` and update the
  "May depend on" line of `crates/chat/CLAUDE.md`. `profile` is **not** added: photos come
  through a port (BG-CHAT-01), so chat's tests need no `ProfileService`.
- `services/api/src/state.rs`: build `NotificationService` (today built inside `Self { .. }`)
  **before** `chat`, keep one value and clone it into `AppState.notification` and into
  `chat.with_notifications(..)`.
- All new routes take `actor: Actor`, declare `security(("bearer" = []))`, use `http::params::path`
  / `query` (malformed path id `404`, bad query `422`) and are listed in `ApiDoc`. Add every new
  path to the list in `services/api/tests/chat_http.rs` (`... "/api/conversations",`) and they are
  covered by `services/api/tests/protected_routes.rs::every_bearer_route_rejects_requests_without_a_token`.
- One chat migration for the whole round:
  `db/migrations/20261216130600_chat_add_backend_gaps.sql` (contents in the items, listed
  together in "Migrations" below). One notification migration:
  `20261216130700_notification_add_room_owner.sql` (BG-CHAT-13).

## Items

### BG-CHAT-01 Profile photos on `ChatUser`

1. **Frames:** W-CHAT-07, M-CHAT-10 (bubbles), W-CHAT-05, M-CHAT-08 (member rows), M-CHAT-01 (list).
   Implementer @tahacali; the profile side (`ProfileService::photo_versions`) is
   @cigdemahmet27's.
   Findings: UI-095 (no avatars in the timeline), UI-196 (avatar consistency). Commit type: `feat`.
2. **Contract:** `domain::ChatUser` gains one field:
   ```rust
   /// `null`: no photo, or the viewer may not see it; show initials. Otherwise the photo is at
   /// `GET /api/profiles/{username}/photo?v={photo_version}` (profile's lobby rule).
   pub photo_version: Option<String>,
   ```
   New port in chat (`crates/chat/src/photos.rs`, re-exported from `lib.rs`):
   ```rust
   #[async_trait]
   pub trait ChatPhotos: Send + Sync {
       /// The `photo_version` of each of `users` whose profile photo `viewer` may see (profile's
       /// lobby rule, `identity::Scope::Profile`); users without a photo or hidden from `viewer`
       /// are left out. `viewer: None` is an anonymous viewer (only public profiles).
       async fn photo_versions(
           &self,
           viewer: Option<&Actor>,
           users: &[UserId],
       ) -> Result<HashMap<UserId, String>, AppError>;
   }
   ```
   `ChatService::with_photos(self, photos: Arc<dyn ChatPhotos>) -> Self`; field
   `photos: Option<Arc<dyn ChatPhotos>>`.
3. **Behaviour:** `ChatService::people(viewer: Option<&Actor>, users)` (new first parameter) reads
   names, blue ticks and photo versions for the whole answer at once. Every HTTP answer passes
   `Some(&actor)`. Live frames go to a whole room, so `push_item` (the `chat.message` frame) passes
   `None`: the frame carries only public-profile photos; the history read later shows the viewer's
   own view (a match sees a `matches_only` photo). A failing port is logged
   (`tracing::warn!`) and the answer goes out with `photo_version: null` everywhere; it never fails
   the request.
4. **Access:** profile's rule decides (blocked either way, suspended owner, privacy level of the
   profile section): `AccessPolicy::visible_owners(viewer, users, Scope::Profile)` inside
   `ProfileService::photo_versions`. The photo route checks the same rule again on download.
5. **Data:** none in chat.
6. **Cross-crate:** new adapter `ProfileChatPhotos` in `services/api/src/adapters.rs` (only maps and
   forwards) over **`ProfileService::photo_versions(&self, viewer: Option<&Actor>, users: &[UserId])
-> Result<HashMap<UserId, String>, AppError>`** (profile.md BG-PROF-19:
   `visible_owners(..., Scope::Profile)` then the photo keys of the visible ones, mapped with the
   existing `photo_version(&key)`; at most 200 users per call). Wired in `state.rs`:
   `chat.with_photos(Arc::new(ProfileChatPhotos::new(profile.clone())))`.
7. **Tests:**
   - `crates/chat/tests/people.rs` (new) with a fake `ChatPhotos`:
     `live_frames_ask_for_the_anonymous_view` (fake records `viewer`; `send` calls it with `None`;
     the `chat.message` frame JSON carries the fake's version).
   - `services/api/tests/chat_http.rs` (the member list's `ChatUser`s exist only in the HTTP view:
     `member_list` returns user ids and `people` is crate-internal, so these two run over HTTP):
     `names_carry_the_photo_version_the_port_gives` (ada has a photo on a public profile, deniz has
     none: `GET /api/rooms/{room}/members` shows `photo_version` for ada and `null` for deniz);
     `a_failing_photo_port_leaves_the_photos_out` (build the `AppState`, replace `state.chat` with
     `state.chat.clone().with_photos(<failing fake>)` and build the app from it, as
     `TestApp::with_google` replaces `state.identity`: the member list still answers `200`, every
     `photo_version` `null`).
   - `services/api/tests/chat_http.rs`:
     `member_rows_show_a_public_photo_and_hide_a_blocked_users_photo` (ada uploads a photo,
     public profile → deniz sees `photo_version`; ada blocks deniz → deniz's view of ada's
     row (in a room they share) has `photo_version: null`). This also proves `state.rs` wires the
     adapter.
8. **Placeholder:** `photo_version: None` everywhere; `with_photos` exists and stores the port.
9. **Frontend:** bubbles, member rows, list rows and the conversation header show the photo from
   `/api/profiles/{username}/photo?v=…` instead of initials.

### BG-CHAT-02 `POST /api/conversations` answers `200` with `created`

1. **Frames:** W-CHAT-07, M-CHAT-10 (UI-028). Decided by the coordinator.
   Findings: UI-028. Commit type: `fix` (the generated clients cannot read the `201`: a real defect).
2. **Contract:** new view in `http/views.rs`:
   ```rust
   /// The caller's membership of the private conversation, and whether this call created it.
   #[derive(Serialize, ToSchema)]
   pub(crate) struct OpenedConversationView {
       #[schema(value_type = uuid::Uuid)]
       room: RoomId,
       kind: RoomKind,   // always `direct`
       role: RoomRole,   // always `member`
       created: bool,
   }
   ```
   Handler returns `Result<Json<OpenedConversationView>, AppError>`; `#[utoipa::path]` lists only
   `(status = 200, body = OpenedConversationView)` plus the existing 401/404/409/422. The JSON keeps
   `room`, `kind`, `role` at the top level, so callers reading `room` keep working.
3. **Behaviour:** unchanged service (`open_conversation` → `OpenedConversation`); only the status
   and body change. Add `OpenedConversationView` to `ApiDoc` schemas.
4. **Access:** unchanged.
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `services/api/tests/chat_http.rs::matched_users_open_their_conversation_from_either_side`:
   first call `StatusCode::OK` with `opened["created"] == true`, second `OK` with
   `created == false`. No acceptance step depends on `201` (checked: `tests/acceptance` never calls
   `/api/conversations` directly).
8. **Placeholder:** this item is the contract itself: the contract stage does it fully, test included.
9. **Frontend (callers the coordinator updates):** web `features/chat/data.ts` `openConversation`
   (reads `Schemas['Membership']`; switch to `OpenedConversationView`), web tests
   `features/social/twins/TwinsScreen.test.tsx:357` and `features/profile/cinema/CinemaPage.test.tsx:93`
   (fake `201` → `200` with `created`); mobile `lib/core/api/conversations.dart` (drop the `201`
   catch), `lib/features/twins/relation_button.dart`, tests
   `test/features/twins/twins_screen_test.dart`.

### BG-CHAT-03 Trailing white space is trimmed from messages

1. **Frames:** W-CHAT-07, M-CHAT-10 (UI-195).
   Findings: UI-195. Commit type: `fix`.
2. **Contract:** none (behaviour only).
3. **Behaviour:** `domain::message_text(raw)` returns `raw.trim_end()` (leading white space and
   inner line breaks stay, so indented text and code keep their shape). The length check (1 to
   2,000 characters) and the "only white space" check run on the trimmed text. The content filter
   screens and the store saves the trimmed text.
4. **Access:** unchanged. 5. **Data:** none; existing rows stay as they are.
5. **Cross-crate:** none.
6. **Tests:** `domain.rs`: rename `messages_have_1_to_2000_characters_and_keep_their_spacing` to
   `messages_have_1_to_2000_characters_and_lose_trailing_space`: `"  hi\n"` → `"  hi"`,
   `"a \n b \n\n"` → `"a \n b"`, `"ğ".repeat(2000) + "   "` is accepted (trimmed length 2,000).
   `crates/chat/tests/messages.rs::a_sent_message_is_stored_without_trailing_space` (send
   `"hello  \n"`, history body is `"hello"`).
7. **Placeholder:** none (no contract change).
8. **Frontend:** the clients may stop trimming.

### BG-CHAT-04 Member join date

1. **Frames:** W-CHAT-05, M-CHAT-08 ("Since 2 Sep").
   Findings: none in the review (design frame only). Commit type: `feat`.
2. **Contract:** `MemberView` gains `/// RFC 3339 UTC: when the member joined the room.
pub(super) joined_at: String`. `domain::Member` gains `pub joined_at: String`.
3. **Behaviour:** `store::members_with_roles` becomes `members_with_roles_and_dates` returning
   `(user, role, chat.rfc3339(joined_at))`, same order (`ORDER BY joined_at, user_id`). The
   ownership hand-over keeps using `members_with_roles`. The owner who received the room through a
   hand-over keeps their original `joined_at`.
4. **Access:** unchanged (`ensure_member`).
5. **Data:** `chat.members.joined_at` exists.
6. **Cross-crate:** none.
7. **Tests:** `crates/chat/tests/members.rs::members_come_with_their_join_dates_longest_standing_first`.
8. **Placeholder:** none: an empty string would break clients that parse the date, so the
   contract stage reads the real column (one SQL change, no logic; `store::members_with_roles_and_dates`,
   `ChatService::member_list`, the route text). The owner adds only the test, green from the start
   ("green by placeholder" in the PR body), in the `test(chat)` commit; no `feat` commit.
9. **Frontend:** member rows show "Since {date}".

### BG-CHAT-05 The next owner, and the order the server uses

1. **Frames:** W-CHAT-05, M-CHAT-07 (owner leaving: "{name} becomes the owner" / "as the
   longest-standing room moderator").
   Findings: none in the review (source row "member order"). Commit type: `feat`.
2. **Contract:** `domain::RoomDetails` gains
   ```rust
   /// Only for the owner of a group room with other members: who becomes the owner if the
   /// owner leaves now (the longest-standing room moderator, otherwise the longest-standing
   /// member). `null` for everyone else, in a private conversation and for a lone owner.
   pub successor: Option<ChatUser>,
   ```
   The member list's documented order stays "longest-standing first" (`joined_at`, then user id);
   the `#[utoipa::path]` text of `GET /api/rooms/{room}/members` says so and adds "the same order
   the ownership hand-over uses".
3. **Behaviour:** `ChatService::room` computes, when the viewer's role is `Owner`:
   `domain::next_owner(&others)` over `store::members_with_roles` minus the viewer. The same
   function `leave_locked` uses, so the confirmation names exactly who would get the room. A
   race (someone joins or leaves between reading and leaving) is acceptable: the leave itself
   decides under the room lock.
4. **Access:** the field is filled only for the owner.
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `crates/chat/tests/rooms.rs`: `the_owner_sees_the_longest_standing_room_moderator_as_successor`,
   `without_room_moderators_the_successor_is_the_longest_standing_member`,
   `only_the_owner_sees_a_successor` (a moderator and a member get `None`),
   `a_lone_owner_has_no_successor`. Domain tests for `next_owner` exist.
8. **Placeholder:** `successor: None`.
9. **Frontend:** the leave confirmation uses `successor` (and its role from the member list for
   the "as the longest-standing room moderator" wording); mobile `leaveText` stops mirroring
   `next_owner`.

### BG-CHAT-06 The other person of a private conversation in `RoomDetails` (screenings row)

1. **Frames:** M-NIGHT-02 ("for two"), W-NIGHT-03 ("With deniz"), M-CHAT-09 header. Listed in the
   Screenings section; it is chat's data.
   Findings: none in the review (source row, Screenings section). Commit type: `feat`; the block check of `GET /api/rooms/{room}` is a `fix(chat)` commit of its own (a real defect).
2. **Contract:** `domain::RoomDetails` gains
   ```rust
   /// The other member of a private conversation; `null` for a group room, or when the other
   /// account is being deleted.
   pub other: Option<ChatUser>,
   ```
3. **Behaviour:** `ChatService::room` reads the other member (`store::members` minus the viewer)
   for a `Direct` room and names it with `people(Some(actor), ..)` (so it carries the photo of
   BG-CHAT-01). A conversation hidden by a block is already `NotFound` (`ensure_member`).
   `room()` today calls `store::room_details` without `ensure_member`; keep that query, then for a
   direct room run the block check exactly as `ensure_member` does (`NotFound` when blocked).
   Today `GET /api/rooms/{room}` answers a blocked conversation (the store query has no block
   check): this closes that gap too.
4. **Access:** member of the room, not blocked with the other member (private conversation).
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `crates/chat/tests/conversations.rs::a_conversation_names_the_other_person`;
   `crates/chat/tests/blocks.rs::a_blocked_conversation_is_not_found_when_read_directly`
   (hiding test: block, then `room()` → `NotFound`).
8. **Placeholder:** `other: None`.
9. **Frontend:** M-NIGHT-02 / W-NIGHT-03 read `other` from `GET /api/rooms/{id}` instead of the
   extra members call.

### BG-CHAT-07 Removed users: date and "removed by"

1. **Frames:** W-CHAT-05.removed-users, M-CHAT-08 ("Removed 12 Nov by Deniz", "by you").
   Findings: none in the review (design frames). Commit type: `feat`.
2. **Contract:** `GET /api/rooms/{room}/removals` answers `[RemovalView]` (was `[ChatUser]`):
   ```rust
   #[derive(Serialize, ToSchema)]
   pub(crate) struct RemovalView {
       pub(super) user: ChatUser,
       /// RFC 3339 UTC.
       pub(super) removed_at: String,
       /// Who removed them; `null` after that account was deleted (then `removed_by_name` stays).
       pub(super) removed_by: Option<ChatUser>,
       /// The remover's username when they removed them (ADR 0020 snapshot); `null` only for
       /// removals made before this field existed whose remover's account was already gone.
       pub(super) removed_by_name: Option<String>,
   }
   ```
   Service: `removed_users(..) -> Result<Vec<Removal>, AppError>` with
   `pub struct Removal { pub user: UserId, pub removed_at: String, pub removed_by: Option<UserId>,
pub removed_by_name: Option<String> }` in `domain.rs`.
3. **Behaviour:** `remove_member` reads the actor's username (`identity.usernames(&[actor.id])`)
   **before** opening the transaction (never ask another area while holding a transaction) and
   `store::insert_removal` writes `removed_by_name`. Order and paging unchanged (newest first, 50 a
   page). A removed user whose account is gone is left out (as today).
4. **Access:** unchanged: owner and room moderators (`require_moderator`), others `403`,
   non-members `404`.
5. **Data:** `ALTER TABLE chat.removals ADD COLUMN removed_by_name text;` backfill
   `UPDATE chat.removals r SET removed_by_name = u.username FROM identity.users u WHERE u.id =
r.removed_by;` (a migration may read `identity.users`, as the recommender keys migration does).
   No check constraint (the pair would block account deletion; the name column is the record).
   The comment of this part goes in the new migration (see "Migrations" below; never edit an
   older migration): chat now shows the remover's name, so the snapshot exists (db/CLAUDE.md rule).
   The example in `db/CLAUDE.md` (lines 41-44: chat's `removed_by` takes `SET NULL` without a
   snapshot) becomes wrong: update it in the chat PR and name @akifdundar (owner of `db/`) for
   review. This item creates `20261216130600_chat_add_backend_gaps.sql`; BG-CHAT-12 and BG-CHAT-11
   add their parts to it.
6. **Cross-crate:** `IdentityService::usernames` (exists).
7. **Tests:** `crates/chat/tests/members.rs`: `removals_show_when_and_by_whom`,
   `a_removal_keeps_the_removers_name_after_their_account_is_deleted` (delete the remover's
   account → `removed_by: None`, `removed_by_name: Some("deniz")`).
   `services/api/tests/chat_http.rs::the_removed_users_list_names_the_remover`.
8. **Placeholder:** `RemovalView { user, removed_at: <real>, removed_by: None, removed_by_name: None }`
   (the contract stage may read `removed_at`, it exists).
9. **Frontend:** "Removed {date} by {name | you}"; a deleted remover reads "{name} (deleted)".

### BG-CHAT-08 Earlier invite codes (revoked and expired)

1. **Frames:** W-CHAT-04, M-CHAT-05 ("Earlier codes": "Revoked 10 Nov", "Expired 3 Nov").
   Note for the coordinator: `design/open-questions.md` still says "Remove Earlier codes" (#155);
   the coordinator's scope update overrides it, so that line should move to "Drawn" or be
   deleted in the design pages of the same PR.
   Findings: none in the review (design frames; coordinator scope update). Commit type: `feat`.
2. **Contract:** new route `GET /api/rooms/{room}/earlier-invites` (no query), `200` →
   `[EarlierInvite]`, `401`, `403` (not owner or room moderator), `404`.
   ```rust
   #[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
   pub struct EarlierInvite {
       pub code: String,
       #[schema(value_type = uuid::Uuid)]
       pub room: RoomId,
       pub ended: InviteEnd,
       /// RFC 3339 UTC: when it was revoked, or when it expired.
       pub ended_at: String,
   }
   #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
   #[serde(rename_all = "snake_case")]
   pub enum InviteEnd { Revoked, Expired }
   ```
   Service: `ChatService::earlier_invites(&self, actor: &Actor, room: RoomId) -> Result<Vec<EarlierInvite>, AppError>`.
   A separate path (not `/invites/earlier`) so it never overlaps `DELETE /rooms/{room}/invites/{code}`.
3. **Behaviour:** codes of the room that no longer work: revoked (`revoked_at`) or expired
   (`expires_at <= now()`), whichever came first is `ended`/`ended_at` (`revoked_at` when it is
   before `expires_at`). Only codes that ended within the last 30 days
   (`domain::EARLIER_INVITE_DAYS = 30`), newest `ended_at` first, at most 20
   (`domain::EARLIER_INVITES_MAX = 20`), no paging. Only private rooms have codes; a public room
   answers `[]`.
4. **Access:** `require_moderator` (owner or room moderator).
5. **Data:** nothing deleted today: `revoke_invite` sets `revoked_at` and expired rows stay, so
   **no migration is needed** to keep them (checked: no `DELETE FROM chat.invites` anywhere). The
   query uses `invites_room_id_idx`:
   `SELECT code, CASE WHEN revoked_at IS NOT NULL AND revoked_at < expires_at THEN 'revoked'
ELSE 'expired' END, chat.rfc3339(LEAST(COALESCE(revoked_at, expires_at), expires_at)) ...
WHERE room_id = $1 AND (revoked_at IS NOT NULL OR expires_at <= now())
AND LEAST(COALESCE(revoked_at, expires_at), expires_at) > now() - make_interval(days => $2)
ORDER BY 3 DESC, code LIMIT $3`.
6. **Cross-crate:** none.
7. **Tests:** `crates/chat/tests/invites.rs`: `revoked_and_expired_codes_are_listed_newest_first`
   (expire one by `UPDATE ... SET expires_at = now() - interval '1 day'` through a test-only SQL in
   the test file), `codes_ended_over_30_days_ago_are_left_out`, `active_codes_are_not_earlier_codes`,
   `members_cannot_read_earlier_codes` (`Forbidden`), `non_members_get_not_found`.
8. **Placeholder:** `Ok(vec![])` after `require_moderator`.
9. **Frontend:** the "Earlier codes" list under the active codes (struck-through code, "Revoked {date}" /
   "Expired {date}").

### BG-CHAT-09 Public room preview for a non-member

1. **Frames:** M-CHAT-03 opened as a link (`/rooms/:id/preview`), W-CHAT-08.
   Findings: UI-032 (shared room links dead-end). Commit type: `feat`.
2. **Contract:** new route `GET /api/rooms/{room}/preview`, `200` → `PublicRoomView` (the same
   type as a Discover row: `id, name, description, owner, members`), `401`, `404`.
   Service: `ChatService::public_room(&self, room: RoomId) -> Result<PublicRoom, AppError>`.
3. **Behaviour:** an open public room, for any logged-in user, member or not. `404` for a
   private room, a private conversation, a closed or removed room and an unknown id — the same
   answer for all. It reveals exactly what `GET /api/rooms/public` reveals (name, description,
   owner, member count), never messages or members. Store: `store::public_room(db, room)` — the
   `public_rooms` query with `WHERE r.id = $1` instead of the search and paging. Like Discover it
   is not filtered by blocks (Discover is not; a removed user still sees the room and gets `403` on
   join).
4. **Access:** login only; kind and state decide visibility.
5. **Data:** none.
6. **Cross-crate:** none.
7. **Tests:** `crates/chat/tests/rooms.rs`: `anyone_can_preview_an_open_public_room`,
   `a_private_room_has_no_preview` (`NotFound`, also for its members — they use `GET /rooms/{id}`),
   `a_conversation_and_a_closed_room_have_no_preview`. `services/api/tests/chat_http.rs::a_room_preview_shows_what_discover_shows`
   (same JSON as the Discover row for that room) and `a_private_room_preview_is_not_found`.
8. **Placeholder:** `Err(AppError::NotFound)`.
9. **Frontend:** `/rooms/:id/preview` opened as a link reads this route.

### BG-CHAT-10 Last message and its time in the room list

1. **Frames:** W-CHAT-07 list, M-CHAT-01 (UI-036): "Selin: Spoiler · Perfect Days", "21:02".
   Findings: UI-036. Commit type: `feat`.
2. **Contract:** `MyRoomView` gains `last_message: Option<LastMessageView>` (and `muted`, BG-CHAT-12):
   ```rust
   /// The newest item of the room the caller can see; `null` for a room without one.
   #[derive(Serialize, ToSchema)]
   pub(crate) struct LastMessageView {
       #[schema(value_type = uuid::Uuid)]
       id: MessageId,
       /// `null` only for a card whose creator deleted their account.
       author: Option<ChatUser>,
       /// RFC 3339 UTC.
       created_at: String,
       kind: ItemKind,                // text | deleted | card
       /// A text message that is not a spoiler: its first 140 characters, line breaks as spaces.
       #[serde(skip_serializing_if = "Option::is_none")]
       preview: Option<String>,
       /// As in `MessageView`: the author's tag or a room moderator's mark; no preview then.
       #[serde(skip_serializing_if = "Option::is_none")]
       spoiler: Option<Spoiler>,
       #[serde(skip_serializing_if = "Option::is_none")]
       #[schema(value_type = Option<RoomCardSchema>)]
       card: Option<RoomCard>,
   }
   ```
   `domain::MyRoom` gains `pub last: Option<TimelineItem>`; `domain::preview(body: &str) -> String`
   and `pub const PREVIEW_MAX: usize = 140`.
3. **Behaviour:** the newest item (`created_at DESC, id DESC`) that the history would show this
   caller, except that removed messages are left out for everyone (also staff; the list is not a
   moderation tool): not by a hidden author (`hidden_authors`: blocked either way, suspended for
   non-staff), not removed. A deleted message counts ("Message deleted"). A card counts (the client
   shows "Movie Night" / "Film Event"; chat does not know titles). A reply (BG-CHAT-11) is a normal
   text item here. The list's order becomes "the last visible item's time first, then the newest
   join" (`ORDER BY last.created_at DESC NULLS LAST, m.joined_at DESC, r.id`), so a blocked user's
   message no longer moves a room up. Still at most 100 rows (`ROOMS_PER_USER`).
4. **Access:** the list is the caller's own; hidden authors as above.
5. **Data:** one `LEFT JOIN LATERAL (SELECT ... FROM chat.messages g WHERE g.room_id = r.id AND
g.removed_at IS NULL AND (g.author_id IS NULL OR g.author_id <> ALL($2)) ORDER BY g.created_at
DESC, g.id DESC LIMIT 1) last ON true` in `store::my_rooms`, using `messages_room_created_idx`;
   the item columns through a new prefixed form of the macro, `item_columns!(g)`: today's
   `item_columns!()` has no prefix and its `marked` subquery names `chat.messages.id`
   (`store/messages.rs`), which breaks under an alias; the prefixed form qualifies every column and
   the subquery with the alias. No migration.
6. **Cross-crate:** none (authors named through `people(Some(actor), ..)`).
7. **Tests:** `crates/chat/tests/counts.rs` (where `my_rooms` is tested) or a new
   `crates/chat/tests/room_list.rs`: `the_list_shows_each_rooms_newest_message`,
   `a_blocked_users_message_is_not_the_last_message` (hiding test: block → the previous message is
   shown, and the room does not move up), `a_suspended_users_message_is_not_the_last_message_for_members`,
   `a_removed_message_is_never_the_last_message`, `a_deleted_message_shows_as_deleted`,
   `a_card_is_a_last_message`. Domain unit tests of `preview` (the preview exists only in
   `LastMessageView`; `MyRoom.last` holds the raw item): `previews_cut_at_140_characters_and_flatten_lines`,
   `a_spoiler_has_no_preview`, `a_long_message_is_cut_to_140_characters`.
8. **Placeholder:** `last_message: None`.
9. **Frontend:** list rows show "{author or You}: {preview | Spoiler · film | Message deleted |
   Movie Night}" and the time.

### BG-CHAT-11 Replies (quoting a message)

1. **Frames:** M-CHAT-10 (`.chat-message-long-press` Reply), W-CHAT-07 (hover bar). Scope update.
   Findings: none in the review (coordinator scope update). Commit type: `feat`.
2. **Contract:**
   - `domain::NewMessage` gains `#[serde(default)] #[schema(value_type = Option<uuid::Uuid>)]
pub reply_to: Option<MessageId>`.
   - `MessageView` (history, `send` answer and the `chat.message` frame) gains
     `#[serde(skip_serializing_if = "Option::is_none")] reply_to: Option<ReplyView>`:
     ```rust
     /// The message this one answers, as the reader may see it now.
     #[derive(Serialize, ToSchema)]
     pub(crate) struct ReplyView {
         #[schema(value_type = uuid::Uuid)]
         id: MessageId,
         state: ReplyState,
         /// `null` unless `state` is `text`, and for a card's creator who deleted their account.
         author: Option<ChatUser>,
         /// `text` only and not a spoiler: the first 140 characters (as `LastMessageView`).
         #[serde(skip_serializing_if = "Option::is_none")]
         preview: Option<String>,
         /// The quoted text is a spoiler (tag or mark): show "Spoiler", no preview.
         #[serde(skip_serializing_if = "std::ops::Not::not")]
         spoiler: bool,
     }
     #[derive(Serialize, ToSchema)]
     #[serde(rename_all = "snake_case")]
     pub(crate) enum ReplyState {
         Text,
         /// Deleted by its author or a room moderator: "Message deleted".
         Deleted,
         /// Removed by moderation, or its author is hidden from the reader (block, suspension):
         /// "This message is unavailable". No author, no text.
         Unavailable,
     }
     ```
   - `domain::TimelineItem` gains `pub reply: Option<Reply>` with a domain `Reply { id, author:
Option<UserId>, body: Option<String>, spoiler: bool, deleted: bool, removed: bool }` (raw;
     `MessageView::new` decides the state for the reader).
   - New `422` description on `POST /api/rooms/{room}/messages`: "`validation`: ... or the message
     to reply to cannot be replied to".
3. **Behaviour:**
   - `send`: when `reply_to` is set, before the content filter: the quoted row must exist, be in
     the **same room**, be a text message (not a card), not deleted, not removed, and its author
     must not be in `hidden_authors(actor)`. Anything else → `AppError::Validation("You can't reply
to this message.")` — one fixed text for every case (unknown id, other room, card, deleted,
     removed, hidden author), so the answer reveals nothing about a message the caller cannot see.
     (Not `NotFound`: on this route `404` means "you are not in this room" to the clients.) A reply
     is a message: same 30-a-minute limit, same filter, same length rules, no extra limit.
   - Reading (history, `item`): one `LEFT JOIN chat.messages q ON q.id = m.reply_to` (the item
     columns of `m` through `item_columns!(m)`, BG-CHAT-10, so the two `chat.messages` do not clash) brings
     `q.author_id, q.body, q.spoiler OR marked(q), q.deleted_at IS NOT NULL, q.removed_at IS NOT
NULL`. For the reader: `Unavailable` when removed (also for staff, kept simple) or the quoted
     author is in the reader's `hidden_authors`; `Deleted` when deleted; else `Text`. The domain
     `Reply` stays raw; the state is decided when the view is built: `MessageView::new` (crate
     internal) gains the reader's hidden authors, which the HTTP handlers pass from
     `hidden_authors(&actor)` and `push_item` from the neutral reader below.
   - Frames: `push_item` builds the view for a neutral reader: blocks unknown, suspension applies
     (as for a non-staff member). It **also skips the members blocked with the quoted author**
     (`blocked_with(quoted_author)` added to the existing skip list), so a member never gets live a
     quote of someone they blocked; they see the reply on their next history read with
     `state: unavailable`.
   - No notification to the quoted author (not asked; FR-12.1 lists none).
   - Deleting or removing the quoted message later changes only how the quote reads.
4. **Access:** membership of the room (existing `ensure_member`); hiding as above.
5. **Data:** `ALTER TABLE chat.messages ADD COLUMN reply_to uuid REFERENCES chat.messages (id) ON
DELETE SET NULL;` + `CREATE INDEX messages_reply_to_idx ON chat.messages (reply_to) WHERE
reply_to IS NOT NULL;` (deleting a text message by account deletion looks up its replies) +
   `ADD CONSTRAINT messages_reply_check CHECK (reply_to IS NULL OR body IS NOT NULL)` (only text
   messages reply). When the quoted row is deleted with its author's account, `reply_to` becomes
   `NULL` and the message reads as a plain message. Same-room is a service rule.
6. **Cross-crate:** `AccessPolicy::blocked_with` (exists).
7. **Tests:** `crates/chat/tests/replies.rs` (new): `a_reply_quotes_its_message`,
   `a_reply_to_another_rooms_message_is_refused`, `a_reply_to_a_card_a_deleted_or_a_removed_message_is_refused`,
   `a_reply_to_a_hidden_authors_message_is_refused_like_an_unknown_one` (hiding test: blocked author
   and unknown id give the same error text),
   `a_member_blocked_with_the_quoted_author_does_not_get_the_reply_live` (hub watch, hiding test),
   `a_reply_survives_the_quoted_authors_account_deletion` (`reply_to` gone, message stays).
   `services/api/tests/chat_http.rs` (the quote's state exists only in the view, so these read
   `GET /api/rooms/{room}/messages`): `a_reply_is_sent_and_read_back_with_its_quote`,
   `a_quoted_spoiler_has_no_preview`, `a_deleted_quote_reads_deleted`,
   `a_removed_quote_reads_unavailable`, `a_blocked_readers_history_shows_the_quote_unavailable`
   (hiding test).
8. **Placeholder:** `NewMessage.reply_to` accepted and ignored; `MessageView.reply_to: None`.
9. **Frontend:** "Reply" in the long-press sheet / hover bar; the composer shows the quote; bubbles
   show the quote above the text.

### BG-CHAT-12 Muting a room's counters

1. **Frames:** M-CHAT-10 (`.room-header` ⋯ "Mute room"), M-CHAT-07 ("Mute counters · Off"). Scope
   update. Note for the coordinator: `design/open-questions.md` (#155) says to remove the mute
   counters; this item overrides it.
   Findings: none in the review (coordinator scope update). Commit type: `feat`.
2. **Contract:**
   - `PUT /api/rooms/{room}/mute` → `204`; `DELETE /api/rooms/{room}/mute` → `204`; both `401`,
     `404`. No body. Operation ids `mute_room`, `unmute_room`.
   - `MyRoomView` and `RoomDetails` gain `/// The caller muted this room's counters. pub muted: bool`.
   - Service: `ChatService::set_muted(&self, actor: &Actor, room: RoomId, muted: bool) -> Result<(), AppError>`.
3. **Behaviour:** a per-member switch with no end time (the design shows On/Off only). Muted:
   - the room's `unread` is still computed and returned (the row can still show it greyed), but
     the clients leave muted rooms out of every total (nav badge, tab title, "Messages 1");
   - in a **private conversation**, a new message to a member who muted it does not publish
     `DirectMessageSent` for that recipient (so no `direct_message` notice); `MessageSent` is
     published as before. This needs no kernel or notification change.
   - nothing else changes (live frames still arrive; mentions do not exist).
     Muting twice or unmuting an unmuted room is `204`. The switch ends with the membership (the row
     is deleted on leave/removal), so rejoining starts unmuted.
4. **Access:** `ensure_member` (a hidden conversation is `404`). Only the caller's own row is
   written. No rate limit of its own: it writes one column of the caller's own row and tells
   nobody; the global `RequestLimits` of `services/api` bound it.
5. **Data:** `ALTER TABLE chat.members ADD COLUMN muted boolean NOT NULL DEFAULT false;`
   `store::set_muted(db, room, user, muted) -> rows`, `my_rooms` and `room_details` select it;
   `send` reads the recipient's flag with the members of a direct room.
6. **Cross-crate:** none.
7. **Tests:** `crates/chat/tests/mute.rs` (new): `a_member_mutes_and_unmutes_a_room`,
   `muting_is_per_member`, `a_muted_conversation_sends_no_direct_message_event` (event watch:
   `MessageSent` yes, `DirectMessageSent` no), `the_other_side_of_a_muted_conversation_still_hears`,
   `a_non_member_cannot_mute` (`NotFound`), `leaving_ends_the_mute`.
   `services/api/tests/chat_http.rs::mute_and_unmute_a_room`.
8. **Placeholder:** routes answer `204` after `ensure_member`; `muted: false`.
9. **Frontend:** "Mute room" / "Unmute room" in the header ⋯; "Mute counters On/Off" in Room info;
   totals skip muted rooms.

### BG-CHAT-13 A notice to the new owner when an owner leaves

1. **Frames:** W-CHAT-05, M-CHAT-07 (UI-163).
   Findings: UI-163. Commit type: `feat`.
2. **Contract:**
   - **Kernel** (allowed by ADR 0016, a new variant): `DomainEvent::RoomOwnerChanged { room:
RoomId, owner: UserId }` with doc "`owner` became the owner of `room` because the previous owner
     left or deleted their account (FR-11.7); for the notice that tells `owner` (FR-12.1)."
   - `notification::NotificationKind::RoomOwner` (`"room_owner"`). Add to `ALL` (length 23) and
     `as_str`. Text (social.md BG-SOC-07 table): **`You're now the owner`** ` of {room}`, fallback
     **`You're now the owner`** ` of a room`; until BG-SOC-07 lands, the fallback. Add the row text to
     `design/copy.md` (NOTIFICATIONS) in the same PR.
   - `MemberLeftFrame` gains `/// The new owner when the owner left; otherwise `null`.
#[schema(value_type = Option<uuid::Uuid>)] owner: Option<UserId>`, so open clients update
     the roles without a reload.
3. **Behaviour:** `leave_locked` returns `Left { closed: bool, new_owner: Option<UserId> }` instead
   of `bool`. `announce_left(hub, events, room, user, left: Left)` puts `owner` in the frame and,
   after `RoomMemberLeft`, publishes `RoomOwnerChanged { room, owner }` when `new_owner` is set.
   Both callers (`leave_room` and `AccountDeletion`) pass it through, so a deleted owner's room
   also tells its new owner. Notification's `handle_event` arm:
   `Notice::new(owner, NotificationKind::RoomOwner, "room", room.0)` with `notice.room =
Some(room.0)`, no actor (the previous owner is not named; they may be deleted), default key
   `room_owner:{room}` (a second hand-over to the same user while the first notice is unread is
   the same notice). Leaving or closing the room deletes it with the room's other notices (existing
   `delete_of_member` / `delete_of_room`).
4. **Access:** the recipient is a current member (just made owner). No actor, so no block check
   applies.
5. **Data:** notification migration `20261216130700_notification_add_room_owner.sql`: drop and
   re-add `notifications_kind_check` with the 22 current kinds plus `'room_owner'` (the full list is
   in "Migrations" below). Target kinds unchanged (`'room'` exists), so `notifications_target_kind_check`
   is not touched. Decision 9: no other migration of this round changes the kinds (BG-SOC-07's
   `20261216130800_notification_add_subjects.sql` only adds columns).
6. **Cross-crate:** chat publishes the kernel event; notification handles it
   (`services/api/src/jobs.rs`, `notify_from_events`, already forwards every event).
7. **Tests:** `crates/chat/tests/members.rs` (or `rooms.rs`):
   `an_owner_leaving_announces_the_new_owner` (event and frame `owner`),
   `a_member_leaving_announces_no_owner`, `the_last_member_leaving_announces_no_owner`;
   `crates/chat/tests/account_deletion.rs::a_deleted_owners_room_announces_its_new_owner`.
   `crates/notification/tests/notifications.rs::the_new_owner_hears_that_they_own_the_room`
   (one notice of kind `room_owner` to the new owner, nobody else; the same event twice gives one).
   `crates/notification/src/domain.rs` unit: text and round trip of `room_owner`.
8. **Placeholder:** the kernel variant, the enum variant and the frame field (`None`) exist;
   nothing publishes it yet. The contract stage wrote no migration: migration 8 is the owner's, on
   the `--notification` branch.
9. **Frontend:** the bell row "You're now the owner of a room" opens the room; open clients
   switch the owner badge from the frame.

### BG-CHAT-14 Reading a conversation marks its message notices read

1. **Frames:** W-CHAT-07 (UI-091), M-CHAT-09/10.
   Findings: UI-091. Commit type: `fix` (the bell keeps counting a read conversation).
2. **Contract:** no HTTP change. New public method in notification:
   ```rust
   /// `actor` read the private conversation `room` (chat's `mark_read`): their unread
   /// `direct_message` notice of it is marked read, and their other connections get
   /// `notification.read` with its id and the new counter. Nothing to mark is `Ok`.
   /// The caller has checked the membership.
   pub async fn mark_conversation_read(&self, actor: &Actor, room: RoomId) -> Result<(), AppError>
   ```
   `ChatService::with_notifications(self, notifications: NotificationService) -> Self`.
3. **Behaviour:** `ChatService::mark_read` after `ensure_member` and `store::mark_read`: when the
   room is `Direct` and notifications are set, call `mark_conversation_read(actor, room)`. A failure
   is logged (`tracing::warn!`) and the route still answers `204`: the read mark is stored and the
   next read repairs the bell. Group rooms cause no message notices today, so only conversations
   call it. Notification store: `mark_read_of_room(db, recipient, room) -> Vec<Uuid>`:
   `UPDATE notification.notifications SET read_at = now() WHERE recipient_id = $1 AND room_id = $2
AND kind = 'direct_message' AND read_at IS NULL RETURNING id` (uses `notifications_room`). For
   each id (normally one: unread direct messages combine into one notice) push
   `notification.read { id, unread }`, `unread` counted with `hidden(actor)` as `mark_read` does.
4. **Access:** chat checks membership first (a blocked conversation is `NotFound` before any
   notice is touched); notification only touches the actor's own rows.
5. **Data:** none.
6. **Cross-crate:** chat → **`NotificationService::mark_conversation_read`** (new, direct call,
   layer 4 → 3). Wired in `state.rs`: `chat.with_notifications(notification.clone())`.
7. **Tests:** `crates/notification/tests/notifications.rs`:
   `reading_a_conversation_marks_its_message_notice_read` (counter drops, frame sent),
   `reading_marks_only_that_conversations_notice` (another conversation's notice stays),
   `nothing_to_mark_is_fine`. `services/api/tests/chat_http.rs::opening_a_conversation_clears_its_message_notice`
   (deniz sends, ada's `GET /api/notifications/unread` is 1; ada `POST /api/rooms/{room}/read`; it is 0) — proves the wiring.
   Order: the notification side (`mark_conversation_read` and its three tests) is a small first
   `feat/backend-gaps--notification-read` PR; the chat side and this HTTP test are on `--chat`, whose
   PR stays a draft until the first one is merged into `feat/backend-gaps` (then merge it in and mark
   the chat PR ready).
8. **Placeholder:** `with_notifications` stores the service; `mark_conversation_read` returns
   `Ok(())`.
9. **Frontend:** nothing to change; the bell follows `notification.read`.

### BG-CHAT-15 Room contract: the rooms of a user (for screenings' "my plans")

1. **Serves:** BG-SCR-01, BG-SCR-02 (W-HOME-01, M-HOME-01). Changes the room contract: needs
   @itu-itis23-ciftcia22's review (R-07).
   Findings: UI-010 (Home without Movie Nights). Commit type: `feat`.
2. **Contract:**
   ```rust
   /// The open rooms and private conversations `user` is a member of and can open now: a
   /// conversation hidden by a block is left out (the same answer `ensure_member` gives room by
   /// room). At most `ROOMS_PER_USER` (100), in no particular order.
   pub async fn rooms_of(&self, user: UserId) -> Result<Vec<RoomId>, AppError>
   ```
3. **Behaviour:** `store::open_room_ids` extended to `(room_id, other)` where `other` is the other
   member of a direct room; drop direct rooms whose `other` is in `policy.blocked_with(user)` (one
   policy call, not one per room).
4. **Access:** the caller (screenings) passes the actor's id; this is a read of their own rooms.
5. **Data:** none.
6. **Cross-crate:** used by screenings (BG-SCR-01/02).
7. **Tests:** `crates/chat/tests/room_contract.rs`: `rooms_of_lists_open_rooms_and_conversations`,
   `rooms_of_leaves_out_closed_rooms`, `rooms_of_leaves_out_a_blocked_conversation` (hiding test).
8. **Placeholder:** real (one query + one policy call) with its three tests, in the contract stage.
9. **Frontend:** none directly.

### BG-CHAT-16 Moderation context for a message (chat side)

**Canonical shapes: staff.md BG-STAFF-05.** The block below is chat's view of them; the final
`ContentContext` also has `review: Option<ContextReview>`, which chat sets to `None`, and
`ContextRoomKind` is moderation's enum in `moderation::domain` (re-exported).

1. **Serves:** the Staff section rows "W-MOD-01 panel (room name, messages around)" and "W-MOD-01
   rows (message link): the room id of a `message` target". The moderation side is specced by the
   staff writer; this is the chat side and the agreed signature.
   Findings: UI-038 (queue item lacks room/time context). Commit type: `feat`.
2. **Contract (moderation owns the trait and the types; proposed so both specs agree):**
   `moderation::ContentSource` gets a method with a default, so other sources need no change:
   ```rust
   /// What a Moderator sees around the item in the queue (W-MOD-01). Only called by moderation's
   /// staff use cases. `around`: how many items before and after to include, at most 10.
   /// `Ok(None)`: this kind has no context.
   async fn context(&self, id: Uuid, around: u8) -> Result<Option<ContentContext>, AppError> {
       let _ = (id, around);
       Ok(None)
   }
   ```
   ```rust
   pub struct ContentContext {
       pub room: Option<ContextRoom>,
       /// Oldest first; the item itself is in it with `target: true`.
       pub around: Vec<ContextItem>,
       /// Reviews only (profile); chat always `None`.
       pub review: Option<ContextReview>,
   }
   pub struct ContextRoom {
       pub id: Uuid,
       pub kind: ContextRoomKind,    // Public, Private, Direct
       /// `None` for a private conversation.
       pub name: Option<String>,
   }
   pub struct ContextItem {
       pub id: Uuid,
       /// `None`: a card whose creator deleted their account.
       pub author: Option<UserId>,
       pub created_at: time::OffsetDateTime,
       /// `None` for a card or a deleted message.
       pub text: Option<String>,
       pub deleted: bool,
       pub removed: bool,
       pub target: bool,
   }
   ```
3. **Behaviour (chat's `MessageSource::context`):** the message's room (also when closed or
   removed: it is evidence); `around` capped at 10; the items of the same room before and after it
   by `(created_at, id)`, deleted and removed ones included (staff tool, FR-15.6), cards with
   `text: None`, the target included even if deleted or removed. `around = 0` gives only the room:
   `around: vec![]`, not even the target (cheap enough for queue rows, and the list carries no
   message text; staff.md BG-STAFF-06). Unknown message → `Ok(None)`. **Private conversations: only
   the room (kind `direct`, no name) and, when `around > 0`, `around: [target]`; never the
   neighbours** — the other messages of a
   conversation were not reported, and staff cannot read conversations today (history needs
   membership). Confirmed by decision 2 (public and club rooms: moderation asks for 3 before and 3
   after). Security row: SEC-MOD-08 (shared with moderation).
   `MessageSource` holds only `Parts` (pool, bus, hub): no `ChatService`, no cycle.
   `RoomSource::context` returns `Some(ContentContext { room: Some(..), around: vec![], review: None })`.
4. **Access:** the method takes no viewer: moderation calls it only from staff use cases
   (role ≥ Moderator checked there). Chat never exposes it on a chat route.
5. **Data:** `store::messages_around(db, room, message, around)` (two queries on
   `messages_room_created_idx`, `before` and `after`). It selects the raw `created_at timestamptz`
   into its own row type, because `ContextItem.created_at` is a `time::OffsetDateTime` while
   `ItemRow.created_at` is RFC 3339 text.
6. **Cross-crate:** moderation → chat through the existing port `ContentSource` (registered in
   `state.rs` already: `MessageSource`, `RoomSource`). No new wiring.
7. **Tests:** `crates/chat/tests/sources.rs`: `a_message_context_has_its_room_and_neighbours`,
   `context_includes_deleted_and_removed_neighbours`, `context_around_is_capped_at_10`,
   `a_conversation_context_has_no_neighbours` (privacy test), `around_zero_gives_only_the_room`.
8. **Placeholder:** the default method only (moderation's contract stage adds it); chat's
   override comes with the logic.
9. **Frontend:** W-MOD-01 panel shows the room name, an "Open" link and the messages around.

### BG-CHAT-17 Room name lookup for notification subjects (notification's `NoticeSubjects` port)

**Reconciled:** a pool-only struct, not a `ChatService` method (see the note at the top). Done for
real, with its tests, in the contract stage.

1. **Serves:** BG-SOC-07 (social.md: notification texts that name their room, night or event).
   Frames W-NOTIF-02, M-NOTIF-01 (`.every-row-type`), M-NOTIF-02.
   Findings: UI-103 (server notification texts name no room), UI-099. Commit type: `feat`.
2. **Contract:** no route. New public struct in `crates/chat/src/room_names.rs`, re-exported from
   `lib.rs` (like `ChatCounts`, it holds only the pool, so the notification adapter that holds it makes
   no reference cycle and can be built before `ChatService`):
   ```rust
   /// Room names for notification's subjects (BG-SOC-07). Holds only the pool.
   #[derive(Clone)]
   pub struct RoomNames { db: PgPool }
   impl RoomNames {
       pub fn new(db: PgPool) -> Self;
       /// The current name of `room`, whatever its state (open, closed by its last member, removed
       /// by moderation) and without an actor check: a server-side lookup for notification's
       /// subjects, only for rooms a notice already concerns. `None` for a private conversation (no
       /// name) and for an unknown room.
       pub async fn room_name(&self, room: RoomId) -> Result<Option<String>, AppError>;
   }
   ```
   social.md's adapter calls exactly this.
3. **Behaviour:** `store::room_name(db, room) -> Option<Option<String>>`:
   `SELECT name FROM chat.rooms WHERE id = $1`, flattened (`kind = 'direct'` has `name IS NULL`
   by the existing CHECK). No membership, block or suspension check: the caller (notification's
   adapter, when a notice is created for a member or someone who just was one) decides who sees
   the text. It must never back an HTTP answer to an arbitrary user; the doc comment says so and
   `crates/chat/CLAUDE.md` lists it under "Public API" with that rule.
4. **Access:** none in chat by design (see 3); the notice recipients are chosen by the publishing
   area. A room removed by moderation takes its notices with it (`delete_of_room`), so its name does
   not stay in the bells.
5. **Data:** none (primary key lookup).
6. **Cross-crate:** held and called by `NoticeSubjectsAdapter` in `services/api/src/adapters.rs`
   (notification's port, specced in social.md BG-SOC-07); chat calls nothing.
7. **Tests:** `crates/chat/tests/room_contract.rs`: `room_name_reads_an_open_room`,
   `room_name_reads_a_closed_and_a_removed_room`, `a_conversation_has_no_room_name`,
   `an_unknown_room_has_no_name`.
8. **Placeholder:** real (one query) with its four tests, in the contract stage.
9. **Frontend:** none directly; the notification rows name the room.

## Migrations

`db/migrations/20261216130600_chat_add_backend_gaps.sql` (plan order 7; one file, comments per part as
the existing chat migrations do). BG-CHAT-07 creates the file with its part; BG-CHAT-12 and BG-CHAT-11
add theirs in their own items (the file is not on `feat/backend-gaps` until the chat PR lands, so it may
still grow on the part branch). BG-CHAT-01 needs no migration:

```sql
-- BG-CHAT-07: the remover's name is now shown (db/CLAUDE.md: the screen adds the snapshot).
ALTER TABLE chat.removals ADD COLUMN removed_by_name text;
UPDATE chat.removals r SET removed_by_name = u.username
  FROM identity.users u WHERE u.id = r.removed_by;

-- BG-CHAT-11: replies; only text messages reply; a reply outlives the quoted row.
ALTER TABLE chat.messages
    ADD COLUMN reply_to uuid REFERENCES chat.messages (id) ON DELETE SET NULL,
    ADD CONSTRAINT messages_reply_check CHECK (reply_to IS NULL OR body IS NOT NULL);
CREATE INDEX messages_reply_to_idx ON chat.messages (reply_to) WHERE reply_to IS NOT NULL;

-- BG-CHAT-12: a member's mute switch; it goes with the membership row.
ALTER TABLE chat.members ADD COLUMN muted boolean NOT NULL DEFAULT false;
```

`db/migrations/20261216130700_notification_add_room_owner.sql` (plan order 8; the final union of this
round, decision 9):

```sql
-- "You're now the owner of {room}" (UI-163, FR-11.7, FR-12.1): the notice to the member who received a
-- room when its owner left or deleted their account. The notice links to the room ('room').
ALTER TABLE notification.notifications
    DROP CONSTRAINT notifications_kind_check,
    ADD CONSTRAINT notifications_kind_check CHECK (kind IN (
        'match_requested', 'match_approved', 'direct_message', 'room_moderator',
        'removed_from_room', 'content_removed',
        'night_created', 'vote_reminder', 'night_decided', 'night_pick_needed',
        'night_live', 'night_changed', 'night_cancelled',
        'event_changed', 'event_cancelled', 'event_reminder',
        'verification_approved', 'verification_rejected', 'verification_revoked',
        'release_reminder', 'report_reviewed', 'spoiler_marked', 'room_owner'));
```

The contract stage writes **no migration** (brief); the placeholders above need none.

## Order of work and estimates (coding agent hours)

1. `ChatUser.photo_version` / `people(viewer, ..)` / `ChatPhotos` port (BG-CHAT-01) — 3 h. Every view
   depends on `people`. No migration (the chat migration starts with BG-CHAT-07).
   Before the chat items: notification's `mark_conversation_read` (BG-CHAT-14's notification side) as a
   small first `--notification-read` PR, because chat's BG-CHAT-14 HTTP test needs it; the chat PR
   stays a draft until that PR is merged into `feat/backend-gaps`.
2. BG-CHAT-02 (status) — done in the contract stage (0.5 h there); BG-CHAT-03 (trim) — 0.5 h.
3. `RoomDetails` fields: BG-CHAT-04, -05, -06 — 2.5 h.
4. BG-CHAT-07 removals — 2 h; BG-CHAT-08 earlier codes — 1.5 h; BG-CHAT-09 preview — 1.5 h.
5. BG-CHAT-12 mute (before -10, the list selects `muted`) — 2 h.
6. BG-CHAT-10 last message — 3 h.
7. BG-CHAT-11 replies — 5 h.
8. BG-CHAT-13 owner notice (kernel variant + notification kind + migration) — 2.5 h.
9. BG-CHAT-14 notices read — 2 h.
10. BG-CHAT-15 `rooms_of` — done in the contract stage (1 h there).
11. BG-CHAT-17 `RoomNames` — done in the contract stage (0.5 h there).
12. BG-CHAT-16 moderation context — 2.5 h (after moderation's contract stage adds the trait method).

Total about 28 h for @tahacali's chat part: the hours listed above sum to 30 h (an earlier draft said
33.5 h), and the contract stage does 2 h of them (BG-CHAT-02, BG-CHAT-15, BG-CHAT-17). Docs in the same PR,
each on its own branch: the `--chat` PR updates `crates/chat/CLAUDE.md` (new routes, `with_photos`,
`with_notifications`, `rooms_of`, replies, mute, `RoomOwnerChanged`, the `notification` dependency),
the chat rows of `docs/security.md` below, the `db/CLAUDE.md` example (BG-CHAT-07) and the `design/`
pages (see "Needs the coordinator"); the `--notification-read` and `--notification` PRs update
`crates/notification/CLAUDE.md` (`room_owner`, `mark_conversation_read`; "Used by: chat calls
`mark_conversation_read`"), SEC-NOTIF-01 and the `room_owner` text in `design/copy.md`.

## Security register (`docs/security.md`, same PR)

- SEC-CHAT-10 (new): profile photos in chat follow the lobby's privacy rule per reader; live frames
  carry only public-profile photos (BG-CHAT-01).
- SEC-CHAT-11 (new): a reply can quote only a visible text message of the same room; one answer for
  every refusal; quotes of hidden authors read "unavailable" and are not pushed live to members
  blocked with the quoted author (BG-CHAT-11).
- SEC-CHAT-12 (new): the room preview reveals only Discover's fields of open public rooms; other
  rooms `404` (BG-CHAT-09).
- SEC-CHAT-13 (new): `GET /api/rooms/{room}` now applies the block check of a private conversation
  (BG-CHAT-06; it did not before).
- Moderation context of a private message (BG-CHAT-16): no chat row; it is SEC-MOD-08 (staff.md),
  whose Where and Test columns name `chat::MessageSource::context` and `crates/chat/tests/sources.rs`.
  The chat PR adds those to the row; its status is left to its owner (@itu-itis23-ciftcia22).
  SEC-PROF-13 (BG-CHAT-01's photo rule on profile's side) is @cigdemahmet27's row.
- SEC-NOTIF-01 (update): reading a conversation marks only the reader's own notices, after chat's
  membership check (BG-CHAT-14); add the three notification tests and the HTTP test.
- SEC-SCR-08 (screenings.md) names `rooms_of`'s block filter (BG-CHAT-15); its tests are listed there.

## Cross-crate calls this spec relies on

| Caller                                                                                  | Callee                                                                                    | New?                                                          | Signature                                                                                        |
| --------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- | ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| chat (port `ChatPhotos`, adapter `ProfileChatPhotos` in `services/api/src/adapters.rs`) | `ProfileService::photo_versions`                                                          | **new, profile writer**                                       | `(&self, viewer: Option<&Actor>, users: &[UserId]) -> Result<HashMap<UserId, String>, AppError>` |
| chat                                                                                    | `NotificationService::mark_conversation_read`                                             | new (this spec)                                               | `(&self, actor: &Actor, room: RoomId) -> Result<(), AppError>`                                   |
| chat → notification (event)                                                             | `DomainEvent::RoomOwnerChanged { room, owner }`                                           | new kernel variant                                            | handled in `NotificationService::handle_event`                                                   |
| chat                                                                                    | `IdentityService::usernames`, `AccessPolicy::blocked_with`, `is_blocked`, `suspended_now` | exist                                                         | —                                                                                                |
| screenings                                                                              | `ChatService::rooms_of`                                                                   | new (this spec)                                               | `(&self, user: UserId) -> Result<Vec<RoomId>, AppError>`                                         |
| notification (through `NoticeSubjectsAdapter`, `services/api/src/adapters.rs`)          | `chat::RoomNames::room_name` (`RoomNames::new(PgPool)`)                                   | new (this spec, BG-CHAT-17; asked for by social.md BG-SOC-07) | `(&self, room: RoomId) -> Result<Option<String>, AppError>`                                      |
| moderation                                                                              | `ContentSource::context` (default method), implemented by `MessageSource`, `RoomSource`   | new, **staff.md BG-STAFF-05 owns the trait and the types**    | `(&self, id: Uuid, around: u8) -> Result<Option<ContentContext>, AppError>`                      |

## Needs the coordinator

- Resolved. Moderation context of private conversations: no neighbours (decision 2). Notification kinds:
  `room_owner` is the only new kind; the union is in the migration above (decision 9). `photo_versions`
  is specified in profile.md BG-PROF-19 with exactly the signature above.
- `design/open-questions.md` (#155) still says to remove "Earlier codes", "Since {date}", "Removed by
  {name}" and the mute counters. The scope update brings them back: @tahacali updates those lines
  (62-63) and draws them in the W-CHAT-04, W-CHAT-05, M-CHAT-05, M-CHAT-07, M-CHAT-08 and M-CHAT-10
  frames of `design/` in the chat PR (ADR 0029).

## Not in this round

- Invite deep link to share (W-CHAT-04, M-CHAT-05): app links need a verified domain and app
  signing (brief).
- "Back online, 12 new" count (W-CHAT-07, M-CHAT-10 `.back-online-12-new`): frontend only (brief).
- Film titles in list previews of cards and spoilers ("Kadıköy Film Club: Doors at 19:30",
  "Spoiler · Perfect Days"): chat cannot ask screenings (higher layer); the clients name cards
  generically and resolve the spoiler film from its id, as the timeline does.
- Editing one's own message ("On my own messages: Copy, Edit and Delete", M-CHAT-10 note): not in
  the gap list.
