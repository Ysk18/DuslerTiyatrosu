# Backend gaps: staff (W-ADMIN-01..08, W-MOD-01..08, web only)

Source: section "Staff" of the gap list (`backend-gaps-source.md`, kept with the frontend rebuild, not in this repository). Code base: `main` 160fb382
(this branch's base).

Owners:

- Verification applications (`crates/identity/src/verification/`): **@Ysk18** — BG-STAFF-01, BG-STAFF-02.
- The new identity port and staff lookup (`crates/identity/src/` outside `verification/`):
  **@akifdundar** — parts of BG-STAFF-02 and BG-STAFF-04.
- `moderation`: **@itu-itis23-ciftcia22** — BG-STAFF-03 … BG-STAFF-07.
- Implementations in other areas: `profile` (@cigdemahmet27) for the profile cards and the review
  context; `chat` (@tahacali) for the message location and window.

> **Reconciled 2026-12-16 (coordinator).** Decision 6: moderation uses identity's `ProfileCards` trait
> (accepted; no moderation port, no adapter). Decision 7: **no staff bypass** — `ProfileCards::cards`
> takes the viewer and follows exactly the visibility of profile's `display_names` (`Scope::Profile`
> for that viewer); a hidden user gets no card, and the tools show the username. No SEC-MOD bypass
> row. Decision 2 is the access rule of BG-STAFF-05. BG-STAFF-01 needs no migration (the index
> `verification_requests_pending` exists). The port types of BG-STAFF-05 are canonical here (chat.md
> BG-CHAT-16 implements them); profile's review facts get their own type `profile::ReviewFacts`.
> `moderation` gains the `futures` dependency (BG-STAFF-06). Security rows: SEC-MOD-08 (context,
> chat's side included), SEC-MOD-09 (author card and history header), SEC-PROF-13 (profile cards and
> the other per-viewer profile lookups).

Rules used throughout: staff routes check the role before reading path, query or body (existing
pattern); staff see other users' content only in the tools (`ensure_can_view_in_tools` semantics),
never on browsing routes; a deleted account shows its `*_name` snapshot. Commit types: `feat(...)`
for every item (all are new fields, filters or routes). Cite ids, e.g.
`feat(moderation): open-item total and source/reason filters (W-MOD-01)`.

## Items

| Id          | What                                                          | Crate · owner                                                                 | Frames                                                                       | Findings                       |
| ----------- | ------------------------------------------------------------- | ----------------------------------------------------------------------------- | ---------------------------------------------------------------------------- | ------------------------------ |
| BG-STAFF-01 | Pending-application total                                     | identity verification · @Ysk18                                                | W-ADMIN-01 tile, staff nav badge, W-ADMIN-08 "4 pending"                     | none given                     |
| BG-STAFF-02 | Applicant's display name and photo                            | identity verification · @Ysk18; port @akifdundar; impl profile @cigdemahmet27 | W-ADMIN-08                                                                   | none given                     |
| BG-STAFF-03 | Queue total and source / reason filters                       | moderation · @itu-itis23-ciftcia22                                            | W-MOD-01 ("8 open", Source, Reason), `.filtered-film-events-from-the-filter` | none given                     |
| BG-STAFF-04 | Author card (role, joined, earlier removals and suspensions)  | moderation; identity lookup @akifdundar                                       | W-MOD-01 panel, `.author-is-a-moderator`                                     | none given                     |
| BG-STAFF-05 | Content context (message window, review facts)                | moderation; chat @tahacali; profile @cigdemahmet27                            | W-MOD-01 `.item-open`, `.1600-review`                                        | UI-038 (chat side, BG-CHAT-16) |
| BG-STAFF-06 | Room link of a message, diary entry of a review on queue rows | moderation; chat; profile                                                     | W-MOD-01 rows                                                                | none given                     |
| BG-STAFF-07 | The user on `/api/moderation/users/{id}/decisions`            | moderation                                                                    | W-MOD-04 (`.user-mertkaya`, no decisions)                                    | none given                     |

---

## BG-STAFF-01 · Pending-application total

**Frames:** W-ADMIN-01 pending verification tile, staff nav badge, W-ADMIN-08 "4 pending · oldest first".
**Findings:** none given. **Owner:** @Ysk18.

**Contract.** `PendingApplications` (`crates/identity/src/http/verification.rs`) gets:

```rust
/// Pending applications in all, all pages together.
total: u64,
```

**Behaviour.** `VerificationService::pending_count(&self, actor: &Actor) -> Result<u64, AppError>` (Admin
only, `Forbidden` otherwise, like `pending`); store `SELECT count(*) FROM identity.verification_requests
WHERE status = 'pending'`. The handler calls `pending` and `pending_count` (`tokio::try_join!`). Counted on
every page.

**Access.** Admin only (unchanged route rule).

**Data.** None. The partial index `verification_requests_pending` (migration
`20261120192315_identity_create_verification_requests.sql`) already serves the count and the page; no
migration.

**Tests.** `crates/identity/tests/verification.rs` (extend): `pending_count_counts_only_pending`;
`pending_count_is_admin_only`. HTTP (`services/api/tests/verification_http.rs`): `pending_page_has_total`.

**Contract placeholder.** `total: 0`.

**Frontend use.** W-ADMIN-01 tile and the staff nav badge read `total` from page 0; W-ADMIN-08 header too.

---

## BG-STAFF-02 · Applicant's display name and photo

**Frames:** W-ADMIN-08 (`.queue-application-open`: "Moda Film Club · @modafilm · joined 2 Feb 2025" with
an avatar). **Findings:** none given. **Owners:** port @akifdundar; verification @Ysk18; profile
implementation @cigdemahmet27.

**Port (identity, layer 1, asks profile, layer 2 → upward trait).** New file
`crates/identity/src/profile_cards.rs`, re-exported from `lib.rs` (already complete from the contract
stage: @akifdundar has nothing to build here, only to check it matches):

```rust
/// A user's display name and photo version from their profile, for the staff tools (verification
/// queue, moderation panel). Implemented by `profile::ProfileCardLookup` (pool and access policy
/// only), bound in `services/api/src/state.rs`. Staff get no privacy bypass (FR-02.4, decision 7):
/// the answer is exactly what `ProfileService::display_names` / `photo_versions` give `viewer`.
#[async_trait]
pub trait ProfileCards: Send + Sync {
    /// Cards of those `users` whose profile (`Scope::Profile`) `viewer` may see and who have a
    /// display name or a photo; everyone else is left out (the tools then show the username).
    /// At most 100 distinct ids (`AppError::Internal` above: a caller bug).
    async fn cards(
        &self,
        viewer: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, ProfileCard>, AppError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileCard {
    pub display_name: Option<String>,
    /// As in `LobbyDto.photo_version`.
    pub photo_version: Option<String>,
}
```

**Profile implementation (@cigdemahmet27).** `pub struct ProfileCardLookup { db: PgPool, policy:
AccessPolicy }` in `crates/profile/src/` (`ProfileCardLookup::new(db: PgPool, policy: identity::AccessPolicy)`),
holding only the pool and the policy, like `ReviewSource` (no service: reference cycle,
`services/api/tests/state_drop.rs`). `impl identity::ProfileCards for ProfileCardLookup`: de-duplicate,
`policy.visible_owners(Some(viewer), &users, Scope::Profile)`, then one query over the visible ids
`SELECT u.id, a.display_name, p.object_key FROM unnest($1::uuid[]) u(id) LEFT JOIN profile.about a …
LEFT JOIN profile.photos p …` (own schema only), `photo_version` computed with the lobby's
`photo_version(&key)`; rows with neither value are left out. It shares one internal helper with
`ProfileService::display_names` and `photo_versions` (profile.md BG-PROF-19), so the three answers can
never disagree (decision 7). The helper takes its bound as an argument: `cards` passes the new
`profile::domain::MAX_CARD_USERS = 100` (more distinct ids → `AppError::Internal`), the other two
`MAX_LOOKUP_USERS = 200`.

**Contract (verification).** `Application` (`crates/identity/src/verification/service.rs`) gets:

```rust
/// The applicant's display name; `null` when they have none (show `@username`). Admin answers only.
pub display_name: Option<String>,
/// The applicant's photo version (`GET /api/profiles/{username}/photo?v=…`); `null`: no photo.
pub photo_version: Option<String>,
```

`MyApplication` does not map them (the applicant knows their own).

**Behaviour.** `VerificationService::with_profile_cards(mut self, cards: Arc<dyn ProfileCards>) -> Self`,
applied in `state.rs` where the verification service is built (before any clone), with the shared
`profile_cards` value (`Arc::new(profile::ProfileCardLookup::new(db.clone(), identity.policy()))`, the
same Arc as BG-STAFF-04). Unbound (tests): no cards, fields `null`. Filled by one `cards(actor, ..)` call
per answer in `pending`, `application`, `approve`, `reject`; `apply` and `my_status` leave them `None`.
An applicant whose profile is hidden from the Admin (private, `matches_only` without a match, a block
either way) gets `null` for both, exactly as on browsing routes; the photo route applies the same rule.

**Access.** Admin-only answers (unchanged).

**Data.** None.

**Cross-crate.** identity → profile through `identity::ProfileCards` (new, upward trait, decision 6),
bound in `state.rs`.

**Security register.** SEC-PROF-13 (profile's per-viewer lookups for other areas, see profile.md).
@Ysk18 appends the verification side's hiding test (`a_private_applicants_display_name_is_null`)
to its Test column; @cigdemahmet27 owns the row and sets it `done`.

**Tests.** Profile `crates/profile/tests/profile_cards.rs`: `cards_have_display_name_and_photo_version`,
`users_without_profile_are_left_out`, hiding tests `a_private_profile_gives_staff_no_card` (decision 7:
an Admin and a Moderator get nothing for a private profile) and `a_blocked_users_card_is_left_out`;
`cards_agree_with_display_names_and_photo_versions` (same viewer, same users: equal answers);
`more_than_100_ids_is_internal`. Identity `verification.rs`: `pending_applications_carry_profile_cards`
(bind a fake `ProfileCards`), `unbound_cards_give_null`. HTTP `verification_http.rs`:
`application_has_display_name` (real wiring); `a_private_applicants_display_name_is_null` (hiding test,
real wiring); `my_status_has_no_display_name_field`.

**Contract placeholder.** `display_name: None, photo_version: None` (set in
`Application::try_from`, `crates/identity/src/verification/service.rs`, with no "contract
placeholder" marker; the stored `profile_cards` field is not read yet).

**Frontend use.** W-ADMIN-08 rows and panel show the display name over `@username` and the photo.

---

## BG-STAFF-03 · Queue total and source / reason filters

**Frames:** W-MOD-01 ("8 OPEN · OLDEST FIRST", Type / Source / Reason menus),
`.filtered-film-events-from-the-filter`. **Findings:** none given. **Owner:** @itu-itis23-ciftcia22.

**Contract.** `QueueQuery` (`crates/moderation/src/domain.rs`) gets three optional filters; `QueuePage`
gets `total`:

```rust
pub struct QueueQuery {
    pub kind: Option<ContentKind>,
    pub after: Option<Uuid>,
    /// Only items with at least one signal of this source.
    pub source: Option<QueueSource>,
    /// Only items with at least one report of this reason.
    pub report_reason: Option<ReportReason>,
    /// Only items with at least one filter flag of this reason.
    pub filter_reason: Option<Reason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueueSource {
    /// Users' reports.
    Reports,
    /// The content filter's flags (words, links, blocked domains).
    Filter,
    /// Room moderators' spoiler marks (`user` items, FR-15.12).
    SpoilerMarks,
}

pub struct QueuePage {
    pub items: Vec<QueueItem>,
    pub next: Option<Uuid>,
    /// Open items matching `kind`, `source` and the reasons, all pages together.
    pub total: u64,
}
```

The query rejection message becomes "Use a content kind for `kind`, `reports`, `filter` or
`spoiler_marks` for `source`, a report reason for `report_reason`, a filter reason for `filter_reason`,
and an item id for `after`."

**Behaviour.** `store::open_items` and new `store::count_open_items` share one `WHERE`:
`i.closed_at IS NULL AND ($1::text IS NULL OR i.kind = $1)` plus

- `source = reports`: `EXISTS (SELECT 1 FROM moderation.reports r WHERE r.item_id = i.id)`;
- `source = filter`: `EXISTS (… moderation.flags f WHERE f.item_id = i.id)`;
- `source = spoiler_marks`: `EXISTS (… moderation.spoiler_marks s WHERE s.item_id = i.id)`;
- `report_reason`: `EXISTS (… reports r WHERE r.item_id = i.id AND r.reason = $n)`;
- `filter_reason`: `EXISTS (… flags f WHERE f.item_id = i.id AND $n = ANY (f.reasons))`.
  All filters combine with AND. Bound parameters only. `total` ignores `after`. The `reports` table has
  `UNIQUE (item_id, reporter_id)` (index usable by `item_id`), `flags_item` and the spoiler-marks primary key
  serve the EXISTS. Role check stays first.

**Access.** Moderator and Admin (unchanged).

**Data.** None.

**Tests.** `crates/moderation/tests/queue.rs` (extend): `source_reports_lists_only_reported_items`;
`source_filter_lists_only_flagged_items`; `source_spoiler_marks`; `report_reason_filters`;
`filter_reason_filters`; `filters_combine_with_kind`; `total_counts_all_pages_and_ignores_after`.
HTTP (`services/api/tests/moderation_http.rs`): `unknown_source_is_422_json`; `non_staff_gets_403_before_query_errors`.

**Contract placeholder.** Filters parsed and ignored; `total: 0`.

**Frontend use.** W-MOD-01 menus send the filters; the header shows "`total` open".

---

## BG-STAFF-04 · Author card on the queue item

**Frames:** W-MOD-01 panel ("Mert Kaya · @mertkaya · User · Member since Jun 2025 · 1 earlier removal · 1
earlier suspension"), `.author-is-a-moderator`. **Findings:** none given. **Owners:** moderation
@itu-itis23-ciftcia22; identity lookup @akifdundar.

**Identity part (@akifdundar).** New staff lookup in `crates/identity/src/service/lookup.rs`:

```rust
/// What the moderation tools show about users (W-MOD-01, W-MOD-04). Moderator or Admin only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffUserCard {
    pub username: String,
    pub role: UserRole,
    /// Account creation ("Member since").
    pub joined_at: OffsetDateTime,
    /// Every suspension ever given (queue and admin panel), lifted and ended ones included.
    pub suspensions: i64,
    /// Under an active suspension now.
    pub suspended_now: bool,
}

impl IdentityService {
    /// Cards of verified accounts among `users` (at most 100); others are left out.
    /// `Forbidden` for a caller below Moderator.
    pub async fn staff_user_cards(&self, actor: &Actor, users: &[UserId])
        -> Result<HashMap<UserId, StaffUserCard>, AppError>;
}
```

One query over `identity.users` with a `LEFT JOIN LATERAL (SELECT count(*), bool_or(<active>) FROM
identity.suspensions s WHERE s.user_id = u.id)`; `email_verified_at IS NOT NULL`. `<active>` is
`is_active`'s condition with the service clock's `now`. Order: role check (already in the contract),
then de-duplicate `users` (a repeated id counts once), then more than 100 distinct ids is
`AppError::Internal` (a caller bug, as in `ProfileCards`), then the query; an empty list answers an
empty map without a query. It lands first and alone on `feat/backend-gaps--identity-providers`
(moderation cannot fake a concrete method in its tests).

**Moderation contract.** New DTO in `crates/moderation/src/domain.rs` and a field on the detail:

```rust
/// A user as the moderation tools show them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ModeratedUser {
    pub id: Uuid,
    /// Current username.
    pub username: String,
    /// `null`: no display name set, or the profile is hidden from this staff viewer (decision 7).
    pub display_name: Option<String>,
    /// `null`: no photo, or hidden from this staff viewer.
    pub photo_version: Option<String>,
    pub role: identity::UserRole,
    #[serde(with = "time::serde::rfc3339")]
    pub joined_at: OffsetDateTime,
    /// Removal decisions about this user's content; on a queue item, the item itself is not counted.
    pub removals: i64,
    /// Suspensions ever given (from identity).
    pub suspensions: i64,
    pub suspended_now: bool,
}

pub struct QueueItemDetail {
    // existing fields …
    /// The author now; `null` after the account was deleted (`item.author_name` stays).
    pub author: Option<ModeratedUser>,
}
```

**Behaviour.** In `queue_item`: when `author_id` is set, call `identity.staff_user_cards(actor, &[author])`,
the profile cards (below) and `store::removals_about(conn, author, except_item)`:
`SELECT count(*) FROM moderation.decisions d JOIN moderation.queue_items i ON i.id = d.item_id WHERE
i.author_id = $1 AND d.action = 'remove' AND ($2::uuid IS NULL OR i.id <> $2)` (index
`queue_items_author`; `except_item: Option<Uuid>`, `None` from BG-STAFF-07 counts every removal — a
plain `i.id <> $2` with `NULL` would count nothing). A missing card
(account deleted between) → `author: None`. Do the identity and profile calls before acquiring the
connection or after releasing it (no other-area call while holding a connection, the #174 rule).

**Profile cards for moderation.** `ModerationService::with_profile_cards(mut self, cards: Arc<dyn
identity::ProfileCards>) -> Self`, applied in `state.rs` where moderation is built (before it is cloned
into verification, profile and chat) with the same `profile_cards` Arc as BG-STAFF-02. Moderation consumes
identity's trait (a lower crate it already depends on; decision 6); it never depends on profile, so no
same-layer edge and no adapter is needed. The call is `cards(actor, &[author])`: a hidden profile gives
`display_name`/`photo_version` `null` (decision 7). Unbound: both `null`.

**Access.** Moderator and Admin (route rule). The card shows role, join date and counts only; no e-mail,
no suspension reasons. Display name and photo version follow the author's profile level for the staff
viewer (no bypass, decision 7).

**Security register.** New row SEC-MOD-09 "Author card and history header: staff only (identity's
`staff_user_cards` refuses below Moderator); role, join date and counts only, no e-mail or suspension
reasons; display name and photo follow the profile's privacy for the staff viewer" (BG-STAFF-04,
BG-STAFF-07).

**Data.** None.

**Tests.** Identity `crates/identity/tests/staff_user_cards.rs` (new): `staff_user_cards_need_moderator` (User →
Forbidden; green by placeholder); `counts_lifted_and_ended_suspensions`; `suspended_now_flag`;
`unverified_left_out`; `repeated_ids_count_once`; `more_than_100_ids_is_internal`.
Moderation `crates/moderation/tests/queue.rs`: `item_detail_has_author_card`;
`removals_leave_out_the_item_itself`; `author_card_null_after_account_deletion`;
`moderator_author_shows_role_moderator`; hiding test `a_private_authors_card_has_no_display_name`
(decision 7, fake `ProfileCards` honouring the viewer, and the same through real wiring in
`services/api/tests/moderation_context.rs`). HTTP: `item_detail_author_has_no_email`.

**When to start (moderation).** `IdentityService::staff_user_cards` is a concrete method, not a port, so
moderation's tests cannot fake it, and its contract placeholder returns an empty map. BG-STAFF-04 (and
BG-STAFF-07) start, tests and code, only after the identity providers PR with the real
`staff_user_cards` is merged into `feat/backend-gaps`. The profile cards are a port: the crate tests use
a fake `ProfileCards`; only the real-wiring tests wait for profile's `ProfileCardLookup`.

**Contract placeholder.** `author: None`.

**Frontend use.** W-MOD-01 panel's Author block (role badge; the Suspend button disabled for staff authors).

---

## BG-STAFF-05 · Content context in the item panel

**Frames:** W-MOD-01 `.item-open` (room name, private room, the messages around the reported one),
`.1600-review` (film, rating, spoiler flag). **Findings:** none given in the source row; chat.md cites UI-038
(queue item lacks room/time context) for its side. **Owners:** moderation @itu-itis23-ciftcia22 (trait,
types, use case); chat @tahacali (`MessageSource`, `RoomSource`, chat.md **BG-CHAT-16**); profile
@cigdemahmet27 (`ReviewSource`).

**Port (agreed with chat.md BG-CHAT-16).** Extend moderation's existing `ContentSource` trait (moderation is
layer 2; chat, layer 4, implements it directly; profile's sources are wrapped by the adapters in
`services/api/src/adapters.rs`, as today). The new method has a default, so `MovieNightSource`,
`FilmEventSource`, `ProfileListSource` and `ProfileAboutSource` compile unchanged:

```rust
#[async_trait]
pub trait ContentSource: Send + Sync {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError>;
    async fn remove(&self, id: Uuid) -> Result<(), AppError>;

    /// What a Moderator sees around the item in the queue (W-MOD-01). Only called by moderation's
    /// staff use cases (role ≥ Moderator checked there); never behind another area's route.
    /// `around`: how many items before and after to include, at most 10. `Ok(None)`: this kind has
    /// no context, or the item is unknown.
    async fn context(&self, id: Uuid, around: u8) -> Result<Option<ContentContext>, AppError> {
        let _ = (id, around);
        Ok(None)
    }
}
```

Types in `crates/moderation/src/service.rs`, `pub` and re-exported from `moderation`'s `lib.rs` so chat and
the adapters can build them (not serialised; moderation owns them). `ContextRoomKind` is the one enum of
`domain.rs` below (it is also in the DTO). **These shapes are canonical; chat.md BG-CHAT-16 implements
them.**

```rust
pub struct ContentContext {
    /// Set for messages and rooms (chat).
    pub room: Option<ContextRoom>,
    /// Oldest first; the item itself is in it with `target: true`. Empty for rooms and reviews.
    pub around: Vec<ContextItem>,
    /// Set for reviews (profile). Chat leaves it `None`.
    pub review: Option<ContextReview>,
}
pub struct ContextRoom {
    pub id: Uuid,
    pub kind: ContextRoomKind,      // Public, Private, Direct (serialised snake_case in the DTO)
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
pub struct ContextReview {
    pub entry: Uuid,
    pub film: FilmId,
    pub film_title: String,
    pub film_year: Option<i32>,
    /// 1–10 half stars of that log; `None`: not rated.
    pub half_stars: Option<i16>,
    pub spoiler: bool,
    pub watched_on: time::Date,
}
```

(Compared with chat.md's proposal, moderation adds only the `review` field; chat sets it to `None`.)

**Moderation contract.** `QueueItemDetail` gets:

```rust
/// What surrounds the content, while the item is open: `null` for closed items and for kinds
/// without context (users, lists, nights, events).
pub context: Option<ItemContext>,
```

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ItemContext {
    /// Messages and rooms.
    pub room: Option<ContextRoomView>,
    /// Messages: oldest first, the reported one marked `target`. Empty otherwise.
    pub around: Vec<ContextMessage>,
    /// Reviews.
    pub review: Option<ReviewContext>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ContextRoomView {
    pub id: Uuid,
    pub kind: ContextRoomKind,
    /// `null` for a private conversation.
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContextRoomKind { Public, Private, Direct }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ContextMessage {
    pub id: Uuid,
    /// `null`: a card whose creator deleted their account.
    pub author_id: Option<Uuid>,
    /// Current username; `null` with `author_id`.
    pub author_name: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub sent_at: OffsetDateTime,
    /// Plain text; `null` for a card or a deleted message.
    pub text: Option<String>,
    pub deleted: bool,
    pub removed: bool,
    /// The reported message.
    pub target: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ReviewContext {
    pub diary_entry_id: Uuid,
    pub film_id: i64,
    pub film_title: String,
    pub release_year: Option<i32>,
    /// Stars of that log (half steps); `null`: not rated.
    pub rating: Option<f32>,
    pub spoiler: bool,
    #[schema(format = Date)]
    pub watched_on: String,
}
```

**Profile's side of the port.** Profile cannot name moderation's types (same layer), so
`ReviewSource` gets its own method and type, and the adapter maps:

```rust
// crates/profile/src/service.rs, exported from lib.rs
/// The facts of a review a Moderator sees in the queue (W-MOD-01 `.1600-review`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFacts {
    pub entry: Uuid,
    pub film: FilmId,
    pub film_title: String,
    pub film_year: Option<i32>,
    /// 1–10 half stars of that log; `None`: not rated.
    pub half_stars: Option<i16>,
    pub spoiler: bool,
    pub watched_on: time::Date,
}
impl ReviewSource {
    /// Removed reviews included; `None` for an unknown review. Staff tools only (no viewer).
    pub async fn context(&self, review: Uuid) -> Result<Option<ReviewFacts>, AppError>;
}
```

`ProfileReviewSource::context(id, _around)` in `services/api/src/adapters.rs` calls it and maps
`Some(facts)` to `ContentContext { room: None, around: vec![], review: Some(ContextReview { .. }) }`.

**Behaviour.**

- Moderation `queue_item`: after the role check, if the item is **open** and its kind has a source, call
  `source.context(target_id, PANEL_AROUND)` with `domain::PANEL_AROUND = 3`. `Ok(None)` → `context: None`
  (the panel still has the stored text). Errors fail the request. Authors' names: one
  `identity.usernames(&ids)` call; an id missing from the answer (account deleted between) gives
  `author_name: None`. No other-area call while holding a connection (#174). Mapping of the port
  types to the DTO: `ContextRoom` → `ContextRoomView` field by field; `ContextItem` →
  `ContextMessage` (`author` → `author_id`, `created_at` → `sent_at`); `ContextReview` →
  `ReviewContext` with `diary_entry_id = entry`, `film_id = film.0`, `release_year = film_year`,
  `rating = half_stars.map(|h| f32::from(h) / 2.0)` (stars in half steps), and `watched_on` as
  `YYYY-MM-DD` (`time::Date`'s ISO 8601 date).
- Chat (`MessageSource::context`, `RoomSource::context`): as chat.md BG-CHAT-16 — the message's room;
  neighbours by `(created_at, id)` in the same room, deleted and removed ones included (deleted ones without
  text), cards with `text: None`, the target always included; `around` capped at 10; **a private
  conversation (`direct`) gives the room (no name) and the target only, never neighbours**; a room item gives
  the room and no messages.
- Profile (`ReviewSource::context`, @cigdemahmet27): `SELECT e.id, e.film_id, e.half_stars, e.watched_on,
r.spoiler FROM profile.reviews r JOIN profile.diary_entries e ON e.id = r.entry_id WHERE r.id = $1`
  (removed reviews included; unknown → `Ok(None)`); `around` ignored; film title and year from
  `CatalogService::summaries(&[film])` — add a `catalog: CatalogService` field to `ReviewSource`
  (`CatalogService` holds no identity or moderation, so no reference cycle). The adapter `ProfileReviewSource`
  in `services/api/src/adapters.rs` forwards `context` and only maps types.

**Access rule (privacy of rooms and conversations).** Only Moderators and Admins, only on
`GET /api/moderation/queue/{id}`, only while the item is **open**:

- public rooms and private (club) rooms: the reported message and **at most 3 items before and 3 after** it in
  the same room;
- private conversations (`direct`): **the room and the reported message only, never its neighbours** — the
  other messages were not reported, and staff cannot read conversations today (chat history needs membership);
- there is no route, parameter or paging to read further; the queue list carries only the room (BG-STAFF-06);
  closed items lose the context; the histories (W-MOD-04, W-MOD-05) never carry it.
  Row in `docs/security.md` (decision 2): new SEC-MOD-08 "Moderation context: open items only, staff only,
  on the queue item read only; 3 before and 3 after in public and club rooms; the room and the reported
  message only in private conversations; no route or paging to read further". It names both sides (Where:
  `moderation::queue_item`, `chat::MessageSource::context`; Tests: moderation's and chat's). There is no
  separate chat row. The moderation owner fills in moderation's tests and sets it `done` only once chat's
  BG-CHAT-16 tests have landed; until then it stays `planned`, as the PR says.

**Data.** None (read-only queries on existing indexes; chat uses `messages_room_created_idx`).

**Tests.**

- Chat: as listed in chat.md BG-CHAT-16 (including `a_conversation_context_has_no_neighbours`).
- Profile `crates/profile/tests/sources.rs`: `review_context_has_film_rating_spoiler`,
  `review_context_for_a_removed_review`, `unknown_review_has_no_context`.
- Moderation crate (`crates/moderation/tests/queue.rs`, with the `FakeSource` of
  `crates/moderation/tests/common/mod.rs` answering `context`; needs no other owner, so it is written
  first): `context_maps_the_fake_sources_window` (room, `around` in order, `target`, author names),
  `context_maps_a_review_with_half_star_rating`, `closed_item_skips_the_context_call`,
  `queue_rows_take_room_and_diary_entry_from_the_fake_source` (BG-STAFF-06).
- Moderation (`services/api/tests/moderation_context.rs`, real wiring): `open_message_item_has_three_around`;
  `conversation_message_item_has_only_the_target` (hiding test at the HTTP level); `closed_item_has_no_context`;
  `queue_list_items_carry_no_messages`; `user_role_gets_403_before_anything`;
  `context_names_authors_and_marks_the_target`; `review_item_has_film_and_rating`.

**Contract placeholder.** `context: None`; the trait method with the default above.

**Frontend use.** W-MOD-01 panel draws the room header ("PRIVATE ROOM · STAFF VIEW") and the window around the
reported message, or the film, rating and spoiler veil of a review.

---

## BG-STAFF-06 · Links on queue rows (room of a message, diary entry of a review)

**Frames:** W-MOD-01 rows ("Open" link). **Findings:** none given. **Owners:** moderation
@itu-itis23-ciftcia22; uses chat's and profile's `context` from BG-STAFF-05 (no further method).

**Contract.** `QueueItem` gets:

```rust
/// The author's current username, for links; `null` after the account was deleted.
pub author_username: Option<String>,
/// `message` and `room` items: the room; `null` for other kinds or when it is gone.
pub room: Option<ContextRoomView>,
/// `review` items: the diary entry the review belongs to; `null` for other kinds or when gone.
pub diary_entry_id: Option<Uuid>,
```

**Behaviour.** Wherever `QueueItem`s are built for a response (`queue`, `queue_item`, `content_history`): for
each `message`, `room` and `review` item of the page (≤ 50), call `source.context(target_id, 0)` (chat: room
only, "cheap enough for queue rows" per BG-CHAT-16; profile: the review facts), at most 8 at a time
(`futures::stream::iter(..).buffer_unordered(8)`; add `futures.workspace = true` to
`crates/moderation/Cargo.toml` in the contract stage), with no connection held; take `room` and
`review.entry`. One `identity.usernames` call for the page's author ids. A `context` call that fails
fails the request, as in BG-STAFF-05 (no silent `null`; `Ok(None)` is the "gone" answer). In
`content_history` every item has the same target, so ask its source once and use the answer for all
rows. The client links a `public` room
directly; private rooms and conversations open the panel instead (staff cannot browse them). The diary link
follows browsing rules (a private diary shows "not found" to staff browsing; intended, FR-02.4).

**Access.** Staff routes only (unchanged). `around = 0` returns no message text, so the list reveals no
neighbours.

**Data.** None.

**Tests.** Moderation (`services/api/tests/moderation_context.rs`): `message_rows_carry_room_and_kind`;
`review_rows_carry_diary_entry`; `deleted_content_rows_have_null_links`;
`author_username_is_current_after_rename`; `rows_never_carry_message_texts_of_neighbours`.

**Contract placeholder.** All three `None`.

**Frontend use.** Queue rows: "Open" to the public room or the diary entry; others open the panel.

---

## BG-STAFF-07 · The user on a user's decision history

**Frames:** W-MOD-04 `.user-mertkaya` and the header of a user with no decisions. **Findings:** none given.
**Owner:** @itu-itis23-ciftcia22.

**Contract.** `DecisionPage` gets:

```rust
/// The user whose history this is (W-MOD-04 header). `removals` counts all removal decisions.
pub user: ModeratedUser,
```

**Behaviour.** `user_history` replaces its `identity.usernames` existence check with
`identity.staff_user_cards(actor, &[user])` (missing → `NotFound`, as now), the profile card and
`store::removals_about(conn, user, None)`. Same struct as BG-STAFF-04, so the header and the panel agree.
Intended change: `staff_user_cards` leaves out unverified accounts (`usernames` did not), so an existing
but unverified account now answers `NotFound` too; it cannot have content to decide on. Starts only after
identity's real `staff_user_cards` is merged into `feat/backend-gaps` (see BG-STAFF-04, "When to start"):
against the placeholder's empty map every history would be `NotFound`.

**Tests.** `crates/moderation/tests/history.rs`: `history_page_names_the_user_with_no_decisions`;
`history_user_counts_all_removals`; `an_unknown_user_has_no_history` (exists, keep).

**Contract placeholder.** A `ModeratedUser` with the requested id, empty `username`, `role: User`,
`joined_at: OffsetDateTime::UNIX_EPOCH`, zero counts (compiles; replaced by the logic).

**Frontend use.** W-MOD-04 header for Moderators (no more `/api/admin/users/{id}` detour for Admins).

---

## Docs in the same PR (moderation)

- `crates/moderation/CLAUDE.md`: the queue filters (`source`, `report_reason`, `filter_reason`) and
  `QueuePage.total`; `ModeratedUser` (from `IdentityService::staff_user_cards`, `ProfileCards` bound
  with `with_profile_cards`, no staff bypass); `ContentSource::context` with its default, the port
  types and `domain::PANEL_AROUND = 3` (open items only, private conversations: target only); the
  queue-row links and the `futures` use (remove `use futures as _;` from `crates/moderation/src/lib.rs`).
- `docs/security.md`: SEC-MOD-08 (Test column; `done` only after chat's BG-CHAT-16 tests) and
  SEC-MOD-09 (Test column, `done`).

---

## Order of work and estimate

1. @akifdundar: `identity::ProfileCards` port and `StaffUserCard` lookup — 2.5 h (unblocks 02, 04, 07).
2. @cigdemahmet27: `ProfileCardLookup` (1.5 h, sharing BG-PROF-19's helper); `ReviewSource::context` +
   adapter mapping (1.5 h).
3. @tahacali: `MessageSource::context`, `RoomSource::context` — chat.md BG-CHAT-16 (2.5 h, counted there).
4. @Ysk18: BG-STAFF-01 (1 h), BG-STAFF-02 verification side (1.5 h).
5. @itu-itis23-ciftcia22: BG-STAFF-03 (3 h) first (independent); BG-STAFF-04 and BG-STAFF-07 (2.5 h,
   only after step 1's real `staff_user_cards` is merged into `feat/backend-gaps`);
   BG-STAFF-05 mapping and its fake-source crate tests (2.5 h); BG-STAFF-06 (2 h). The trait method, the port types and the DTOs
   come from the contract stage.

The contract stage adds the trait method with its default, so 2–3 and 5 can run in parallel; the moderation
tests that need real chat/profile data go last. Total about **18 h** in this file (identity 2.5, profile 3,
verification 2.5, moderation 10; chat's 2.5 h are in chat.md; an earlier draft said 21 h).

## Not in this round

Nothing from the Staff section is left out.

## Needs the coordinator

- Resolved. ADR 0017 reading for BG-STAFF-04: accepted, moderation uses `identity::ProfileCards`
  (decision 6). Tools-only bypass: rejected, the cards follow the viewer's visibility, no SEC-MOD bypass
  row (decision 7). Private conversations in the panel: room and reported message only; public and club
  rooms 3 before and 3 after (decision 2).

## Cross-crate calls this spec relies on

- identity (new, @akifdundar): trait `identity::ProfileCards::cards(&self, viewer: &Actor, users:
&[UserId]) -> Result<HashMap<UserId, ProfileCard>, AppError>` — implemented by **profile** (new,
  @cigdemahmet27): `profile::ProfileCardLookup::new(PgPool, identity::AccessPolicy)`; bound in `state.rs`
  via `VerificationService::with_profile_cards` and `ModerationService::with_profile_cards`. Specified
  here; profile.md lists it under "Profile provides".
- identity (new, @akifdundar): `IdentityService::staff_user_cards(&self, &Actor, &[UserId]) ->
Result<HashMap<UserId, StaffUserCard>, AppError>` — used by moderation.
- identity (exists): `IdentityService::usernames(&[UserId])` — moderation, for context authors and row links.
- moderation trait (extended, @itu-itis23-ciftcia22): `ContentSource::context(&self, id: Uuid, around: u8) ->
Result<Option<ContentContext>, AppError>` with a default `Ok(None)` — the shape of chat.md **BG-CHAT-16**,
  plus one field `review: Option<ContextReview>` that chat leaves `None`. Implemented by chat `MessageSource`
  and `RoomSource` (@tahacali, BG-CHAT-16) and by profile `ReviewSource::context -> Option<ReviewFacts>`
  through the `ProfileReviewSource` adapter (@cigdemahmet27, this file).
- profile → catalog (exists): `CatalogService::summaries(&[FilmId])` inside `ReviewSource::context`; profile
  passes a `CatalogService` into `ReviewSource` (constructor change of `ProfileService::review_source()`).
