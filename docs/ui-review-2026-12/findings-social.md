# UI/UX review 2026-12: social findings (46)

Back to the [summary](README.md).

<a id="ui-028"></a>

## UI-028 · high · First 'Message' after a match always fails in the app: the generated Dart client accepts only 200, POST /api/conversations answers 201

- **Area:** social · **Owner:** `tahacali` · **Platform:** mobile · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-TWINS-02, M-CHAT-09
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-03; code code-social-01

### Observed

openConversation in the generated client has validateStatus status == 200. The handler returns 201 CREATED for a new conversation and 200 for an existing one, so every first conversation throws a DioException. relation_button.dart _message maps any unknown code to 'Something went wrong. Please try again in a moment.' The room is created anyway, so a second tap works. This is the only operation in the contract with two 2xx codes (checked all paths).

Seen by walkers:

- mobile-discovery-social-03 (mobile; phone 390x844): First 'Message' after a new match always fails with 'Something went wrong': the generated Dart client rejects the 201 of POST /api/conversations

Native check (Android 15 emulator): reproduced. Native walker 1: After matching with demo22, the first tap on 'Message' on the twins row shows 'Something went wrong'; the second tap opens the conversation. Native walker 2: demo24 accepted demo23 and tapped Message in 'You're matched': 'Something went wrong. Please try again in a moment.'; a second tap opens the conversation.

### Expected

Message opens the new conversation (main flow 'Film twin → message', copy 'You can message each other now').

### Steps

- mobile-discovery-social-03: demo14 sends demo15 a match request. demo15: Home → Film twins → Requests → Accept → in 'You're matched with demo14' tap Message.

### Evidence

![UI-028 evidence 1: p15-matched-moment.png](img/UI-028-1.webp)

![UI-028 evidence 2: p15-conversation.png](img/UI-028-2.webp)

![UI-028 evidence 3: 22-message-from-twins.png](img/UI-028-3.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The contract has two success codes (200 and 201) for one operation. swagger_parser generates a validateStatus for one code only. The web client is fine because it accepts any 2xx.

- `crates/chat/src/http/conversations.rs:39`
- `crates/chat/src/http/conversations.rs:23`
- `apps/mobile/lib/api/generated/chat/chat_client.dart:57`
- `apps/mobile/lib/features/twins/relation_button.dart:100`

### Fix

Have open_conversation always return 200 (drop the 201 row from #[utoipa::path], keep `created` out of the status), then run yarn api:generate. As an alternative, configure swagger_parser or scripts/api-generate-dart.sh to accept every documented 2xx. Add a mobile test that mocks a 201 answer and a chat HTTP test for the status. This changes the API contract, so the PR needs `tahacali`'s review.

---

<a id="ui-029"></a>

## UI-029 · high · No person in the social area links to their cinema (twins, requests, members, messages, notifications)

- **Area:** social · **Owner:** `Ysk18` (with tahacali) · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02, W-TWINS-01, W-CHAT-05, W-CHAT-06, W-CHAT-07, W-CHAT-02, W-CHAT-08, M-TWINS-01, M-TWINS-02, M-CHAT-08, M-CHAT-09, M-CHAT-10, M-NOTIF-01, M-CHAT-03
- **Viewports:** phone 390x844, desktop 1440, laptop 1280, tablet 820, phone 390, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-04, web-social-04; code code-social-02

### Observed

Web: recommender UserName and Avatar (parts.tsx:5-33) and chat UserName (parts.tsx:21-28) render spans. They are used in TwinCard, TwinDetailPanel:82-84, RequestsTab:22-24, MatchesTab:24-26, Timeline:428-430 (message author), RoomInfo:270-271 (members), DiscoverPage:215 ('Owner: deniz') and the conversation pane. TwinDetailPanel has no Visit link. Mobile: twin_widgets.dart UserAvatar and UserName have no tap. In twins_screen.dart the Requests and Matches _UserRow have no onTap (268-303). twin_detail_sheet.dart:85-103 has only the RelationButton. members_screen.dart _MemberRow ListTile has no onTap, and its ⋯ sheet has only Appoint, Demote and Remove (members_screen.dart:141-190). The room_screen _Header (1057-1099) and message sender (1264-1273) cannot be tapped. The only 'Visit cinema' on both platforms is in the one-time matched dialog or sheet.

Seen by walkers:

- mobile-discovery-social-04 (mobile; phone 390x844): People are dead ends: no way to open another user's cinema from twins, requests, matches, room members, messages, conversation header or notifications
- web-social-04 (web; desktop 1440, laptop 1280, tablet 820, phone 390): People are never links: the Film twin → message flow has no way to reach the other person's cinema

Native check (Android 15 emulator): reproduced. Twin detail name, Matches row, room Members rows, conversation header and More menu (Report/Block only): none opens the cinema. The only way in is 'Visit cinema' in the one-time matched sheet.

### Expected

screen-map M-TWINS-01 and M-TWINS-02 'Goes to' M-PROFILE-01. Design W-TWINS-02 twin detail has 'Visit'. W-CHAT-06 and M-CHAT-09 header and pane have 'Visit cinema'. W-CHAT-05 and M-CHAT-08 member menus have 'View cinema' and 'Message'. A name or avatar opens /u/:username (web) or Routes.cinema(username) (app).

### Steps

- mobile-discovery-social-04: 1) Film twins: tap a twin row, then look in the detail sheet. 2) Requests tab: tap demo14's row. 3) Matches tab: tap the row. 4) Room → info → Members: tap demo15, then its ⋯ menu. 5) Room: tap the sender name 'demo15'. 6) Private conversation: tap the header, then More. 7) Notifications: tap 'demo15 accepted your match request'.
- web-social-04: As cem: /twins → select baran (no Visit). /twins?tab=matches → click demo06 (nothing). /rooms → demo06 conversation → header and info pane (no cinema link). Acceptance Lounge → click 'deniz' on a message or in Members (nothing).

### Evidence

![UI-029 evidence 1: twins-detail-full-cem-laptop.png](img/UI-029-1.webp)

![UI-029 evidence 2: p15-twin-detail.png](img/UI-029-2.webp)

![UI-029 evidence 3: M-CHAT-08.removed-users.png](img/UI-029-3.webp)

_16 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The UserName and Avatar parts were built as display-only, and the 'Goes to' links in screen-map were never wired. The conversation and members designs (View cinema / Message) were reduced to the safety and moderation actions.

- `apps/web/src/features/recommender/parts.tsx:5`
- `apps/web/src/features/chat/parts.tsx:21`
- `apps/web/src/features/recommender/TwinDetailPanel.tsx:82`
- `apps/web/src/features/chat/Timeline.tsx:428`
- `apps/web/src/features/chat/RoomInfo.tsx:270`
- `apps/mobile/lib/features/twins/twin_widgets.dart:8`
- `apps/mobile/lib/features/twins/twins_screen.dart:268`
- `apps/mobile/lib/features/twins/twin_detail_sheet.dart:85`
- `apps/mobile/lib/features/chat/members_screen.dart:300`
- `apps/mobile/lib/features/chat/room_screen.dart:1057`

### Fix

Make one linked user chip per platform: web `<Link to={`/u/${encodeURIComponent(username)}`}>` wrapping Avatar and UserName (skip the link for 'You'); app InkWell or Semantics(link) to context.push(Routes.cinema(username)). Use it in every row listed. Add 'Visit cinema' next to the relation button in TwinDetailPanel and the twin sheet, 'View cinema' and 'Message' (when matched) to the member menu, and 'Visit cinema' to the conversation header and pane. Add tests that click a name and expect the cinema route.

Co-owners to involve: tahacali.

---

<a id="ui-030"></a>

## UI-030 · high · Films in the social area never open the film page (twin posters, shared favourites, loved-unseen, spoiler titles)

- **Area:** social · **Owner:** `Ysk18` (with tahacali) · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02, W-TWINS-01, W-CHAT-07, M-TWINS-01, M-CHAT-10
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-05; code code-social-03

### Observed

Web: recommender Poster (parts.tsx:48-67) is an img or span with no link. It is used in TwinCard:49-57 and TwinDetailPanel FilmRow:76-93. The spoiler label 'Spoiler · {title}' is plain text (Timeline.tsx:539). Mobile: twin_detail_sheet.dart _FilmSection (139-165) lists 'Title (year)' as Text, with no poster, no tap and no watchlist control. Neither platform shows the 'You both rated N films' line.

Seen by walkers:

- web-social-05 (web; desktop 1440, laptop 1280, tablet 820, phone 390): Film posters and titles on the twins page and in spoiler tags do not open the film page

Native check (Android 15 emulator): reproduced. Shared favourites and 'They loved, you haven't seen: Coco (2017)' are plain text; tapping does nothing.

### Expected

A film poster or title opens W-FILM-01 or M-FILM-01. W-TWINS-02.twins-desktop and M-TWINS-01.sheet show poster strips, with a bookmark (watchlist) toggle on 'Loved by them, not seen by you'.

### Steps

- web-social-05: As cem: /twins → click any poster. Select baran → click 'John Wick' under 'They loved, you haven't seen'.

### Evidence

![UI-030 evidence 1: twins-detail-full-cem-laptop.png](img/UI-030-1.webp)

![UI-030 evidence 2: p15-twin-detail.png](img/UI-030-2.webp)

![UI-030 evidence 3: design-W-TWINS-02-0.png](img/UI-030-3.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The film cards in recommender and chat were built without a link target, and the mobile detail renders titles instead of posters.

- `apps/web/src/features/recommender/parts.tsx:48`
- `apps/web/src/features/recommender/TwinDetailPanel.tsx:15`
- `apps/web/src/features/recommender/TwinCard.tsx:49`
- `apps/web/src/features/chat/Timeline.tsx:539`
- `apps/mobile/lib/features/twins/twin_detail_sheet.dart:139`

### Fix

Web: wrap Poster in `<Link to={`/film/${film.id}`} aria-label={label}>`, and link the spoiler film title (the reader stays on the spoiler veil until they open the page). Add catalog's watchlist toggle (through the catalog public component or API) on loved-unseen. Mobile: render a horizontal poster strip with InkWell → Routes.filmOf(film.id) and the same watchlist toggle.

Co-owners to involve: tahacali.

---

<a id="ui-031"></a>

## UI-031 · high · App notifications for Movie Nights and Film Events open nothing, and match notifications open the wrong tab

- **Area:** social · **Owner:** `tahacali` (with itu-itis23-ciftcia22) · **Platform:** mobile · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-NOTIF-01, M-NIGHT-03, M-EVENT-02, M-TWINS-02, M-NIGHT-05
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-07, mobile-screenings-nav-02; code code-social-04

### Observed

notification_data.dart targetOf returns null for every night_* and event_* kind and for vote_reminder. The stale comment says nights and events have no page, but /movie-nights/:id and /film-events/:id exist in screenings_routes.dart:14,28. match_requested and match_approved both return '/twins', although router.dart:156-160 already reads ?tab= (TwinsTab.fromQuery). The web linkOf (notification/data.ts:16-50) maps these correctly: /twins?tab=requests, /twins?tab=matches, and /movie-nights/{id} or /film-events/{id} by target_kind.

Seen by walkers:

- mobile-discovery-social-07 (mobile; phone 390x844): Movie Night / Film Event notifications open nothing, and match notifications open the wrong place
- mobile-screenings-nav-02 (mobile; phone 390x844): Movie Night and Film Event notifications go nowhere: tapping only marks them read

Native check (Android 15 emulator): reproduced. Native walker 1: Tapping the live 'Match request from demo22' banner opens Film twins on the Twins tab, not Requests. Native walker 2: 'Match request from demo23' opened Film twins on the Twins tab (Requests shows '1'). 'A new Movie Night was planned in your room' only marked itself read and stayed on Notifications.

### Expected

M-NOTIF-01 design note: 'Opening one marks it read and opens its target'. Same targets as the web's linkOf.

### Steps

- mobile-discovery-social-07: Read apps/mobile/lib/features/notification/notification_data.dart targetOf(). On the device: demo15 taps the 'Match request from demo14' notification.
- mobile-screenings-nav-02: demo16 changes the time of a night demo17 has joined, it gets decided and goes live. demo17: Home > bell > tap each row.

### Evidence

![UI-031 evidence 1: p15-notifs.png](img/UI-031-1.webp)

![UI-031 evidence 2: M-NOTIF-01.all-caught-up.png](img/UI-031-2.webp)

![UI-031 evidence 3: p15-notif-tap.png](img/UI-031-3.webp)

_6 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

targetOf was written before the screenings routes landed and was not updated. Match kinds were never given their tab.

- `apps/mobile/lib/features/notification/notification_data.dart:15`
- `apps/mobile/lib/features/notification/notification_data.dart:32`
- `apps/mobile/lib/features/screenings/screenings_routes.dart:14`
- `apps/web/src/features/notification/data.ts:16`

### Fix

Port linkOf exactly: matchRequested → '/twins?tab=requests', matchApproved → '/twins?tab=matches' (or the conversation once one exists), and for the remaining kinds switch on targetKind: 'movie_night' → '/movie-nights/$id', 'film_event' → '/film-events/$id'. Remove the stale comment. Add a table test with one case per NotificationKind, shared with the web test cases.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-032"></a>

## UI-032 · high · Signed-out visitors to social pages get one sentence and no Log in link, so shared room and invite links dead-end

- **Area:** social · **Owner:** `tahacali` (with Ysk18) · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02, W-CHAT-01, W-CHAT-02, W-CHAT-03, W-CHAT-07, W-NOTIF-02
- **Viewports:** desktop 1440
- **Sources:** walks web-social-06; code code-social-05

### Observed

Each page checks the session itself and returns a bare <p>: RoomsPage.tsx:21-23, DiscoverPage.tsx:24, CreateRoomPage.tsx:19, JoinWithCodePage.tsx:16 ('Log in to use rooms.'), TwinsPage.tsx:165 ('Log in to find your film twins.'), NotificationsPage.tsx:24. None of these routes uses RequireLogin, while identity routes do (identity/routes.tsx:34-47).

Seen by walkers:

- web-social-06 (web; desktop 1440): Guests opening social pages hit a dead end: one plain sentence, no login link

### Expected

apps/web/CLAUDE.md and RequireLogin.tsx: guests go to /login?next=<path> and return after login.

### Steps

- web-social-06: Log out → open http://localhost:56580/rooms/join (or /twins, /notifications).

### Evidence

![UI-032 evidence 1: anon-desktop-rooms_join.png](img/UI-032-1.webp)

![UI-032 evidence 2: anon-desktop-twins.png](img/UI-032-2.webp)

![UI-032 evidence 3: anon-desktop-notifications.png](img/UI-032-3.webp)

### Cause

The social routes predate RequireLogin and were never moved under it.

- `apps/web/src/features/chat/routes.tsx:8`
- `apps/web/src/features/recommender/routes.tsx:5`
- `apps/web/src/features/notification/routes.tsx:5`
- `apps/web/src/features/chat/RoomsPage.tsx:21`
- `apps/web/src/features/recommender/TwinsPage.tsx:165`

### Fix

Wrap chatRoutes, recommenderRoutes and notificationRoutes in `{ element: <RequireLogin />, children: [...] }`, and delete the per-page anonymous branches. Update the Gate tests to expect a redirect to /login?next=…

Co-owners to involve: Ysk18.

---

<a id="ui-033"></a>

## UI-033 · high · Create room lets unverified users pick Public and refuses only after submit, with no 'Get verified →' path

- **Area:** social · **Owner:** `tahacali` (with Ysk18) · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-01, M-CHAT-04, W-VERIFIED-04, M-VERIFIED-02, W-VERIFIED-01
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-07, mobile-discovery-social-13; code code-social-06

### Observed

Web CreateRoomPage.tsx:109-123 and mobile create_room_screen.dart:171-182 always enable Public. The verified state is never read. A 403 becomes 'Only verified accounts can create public rooms.' (CreateRoomPage.tsx:50-51, create_room_screen.dart:73-74), with no link to /settings/verified or Routes.verified. The web radios are bare 13 px inputs, there is no Cancel, and there are no counters. Neither codebase has the text 'Get verified' (grep).

Seen by walkers:

- web-social-07 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): Create room lets unverified users choose Public and refuses only after they submit; no 'Get verified →' path
- mobile-discovery-social-13 (mobile; phone 390x844): Unverified users can choose 'Public' and only learn on submit that they can't; the refusal has no 'Get verified' path

Native check (Android 15 emulator): reproduced. demo24 (unverified) can select Public; 'Only verified accounts can create public rooms.' appears only after Create, with no 'Get verified →'.

### Expected

copy.md VERIFIED row: Disabled 'Only verified accounts can create public rooms. Get verified →'. W-CHAT-01.not-verified and M-CHAT-04.unverified show Public as aria-disabled before submit. M-CHAT-04 goes to M-VERIFIED-02.

### Steps

- web-social-07: As cem: /rooms/new → type a name → choose Public → Create room.
- mobile-discovery-social-13: demo15 (not verified) → Rooms → Create → choose Public → name 'QA public test 15' → Create.

### Evidence

![UI-033 evidence 1: cem-desktop-rooms_new.png](img/UI-033-1.webp)

![UI-033 evidence 2: p15-create-public-submit.png](img/UI-033-2.webp)

![UI-033 evidence 3: design-W-VERIFIED-04-1.png](img/UI-033-3.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Me has no verified flag, and the create forms do not call GET /api/verification/me.

- `apps/web/src/features/chat/CreateRoomPage.tsx:109`
- `apps/web/src/features/chat/CreateRoomPage.tsx:50`
- `apps/mobile/lib/features/chat/create_room_screen.dart:171`
- `apps/mobile/lib/features/chat/create_room_screen.dart:73`

### Fix

Load /api/verification/me (already used by VerifiedAccountPage.tsx:32 and the app's verified screen). When the user is not verified, render Public with aria-disabled and the copy.md text, with 'Get verified →' linking to /settings/verified or Routes.verifiedIntro. Keep the 403 handling as a fallback, with the same link. Web: make each option a full-row radio card.

Co-owners to involve: Ysk18.

---

<a id="ui-034"></a>

## UI-034 · high · Below 1024 px the twin detail is appended under the whole list, so selecting a twin seems to do nothing

- **Area:** social · **Owner:** `Ysk18` · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02, W-TWINS-01
- **Viewports:** tablet 820, phone 390, smallphone 360
- **Sources:** walks web-social-02; code code-social-07

### Observed

TwinsTab uses `grid gap-6 lg:grid-cols-[1fr_380px]` (TwinsPage.tsx:52), and TwinDetailPanel is rendered after the <ul> (66-83). Below lg it falls to the end of the list. Nothing scrolls to it or moves focus, and it has no close or back control. At lg the panel is a stretched grid item, so `lg:sticky` (TwinDetailPanel.tsx:62) has no effect and the panel spans the list height.

Seen by walkers:

- web-social-02 (web; tablet 820, phone 390, smallphone 360): Below 1024 px, tapping a twin seems to do nothing: the detail is added at the very bottom of the long list

### Expected

Design C1 note 'Below 1280 the panel becomes a full page'. W-TWINS-02.detail-phone-web is a bottom sheet over the list with a close control.

### Steps

- web-social-02: Phone or tablet, as cem: /twins → tap 'baran'.

### Evidence

![UI-034 evidence 1: twins-detail-cem-phone.png](img/UI-034-1.webp)

![UI-034 evidence 2: design-W-TWINS-02-6.png](img/UI-034-2.webp)

![UI-034 evidence 3: twins-detail-full-cem-phone.png](img/UI-034-3.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The side-panel layout has no small-screen variant.

- `apps/web/src/features/recommender/TwinsPage.tsx:52`
- `apps/web/src/features/recommender/TwinsPage.tsx:66`
- `apps/web/src/features/recommender/TwinDetailPanel.tsx:62`

### Fix

Below xl (design says 1280), render the detail as a dialog or sheet (or hide the list when /twins/:userId is open). Give it a close button that navigates to /twins, Escape handling, and focus moved to its heading. At xl add `self-start` so sticky works.

---

<a id="ui-035"></a>

## UI-035 · high · Below 1280 px the Room info overlay covers its own toggle and cannot be closed

- **Area:** social · **Owner:** `tahacali` · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07, W-CHAT-05, W-CHAT-06
- **Viewports:** tablet 820, phone 390, smallphone 360
- **Sources:** walks web-social-03; code code-social-08

### Observed

RoomPane.tsx:119-124: when infoOpen, the aside is `absolute inset-y-0 right-0 w-72`, positioned against the `relative` grid that also holds the header. It covers the header and the 'Room info' button (97-105). The aside has no close button, Escape handler or backdrop, and focus does not move into it.

Seen by walkers:

- web-social-03 (web; tablet 820, phone 390, smallphone 360): Once opened, the Room info pane cannot be closed on tablets and phones

### Expected

W-CHAT-07.1280-right-pane-over-the-timeline and W-CHAT-05 show a × in the pane header. An overlay closes on Esc or an outside click and returns focus to the toggle.

### Steps

- web-social-03: Tablet 820: as cem, open /rooms/<Acceptance Lounge> → 'Room info' → try to close it.

### Evidence

![UI-035 evidence 1: info-stuck-tablet.png](img/UI-035-1.webp)

![UI-035 evidence 2: design-W-CHAT-07-2.png](img/UI-035-2.webp)

![UI-035 evidence 3: conv-info-phone.png](img/UI-035-3.webp)

### Cause

The overlay was added as a CSS toggle without dialog behaviour.

- `apps/web/src/features/chat/RoomPane.tsx:119`
- `apps/web/src/features/chat/RoomPane.tsx:97`

### Fix

Start the overlay below the header (top offset) or render it as a non-modal dialog with a × button. Handle Escape and backdrop click (setInfoOpen(false)) and restore focus to the toggle. On phones, use a full-screen panel with a back arrow.

---

<a id="ui-036"></a>

## UI-036 · high · Room/conversation lists show no last message, time or icon; the Rooms nav item has no unread badge (web and app)

- **Area:** social · **Owner:** `tahacali` (with itu-itis23-ciftcia22) · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07, M-CHAT-01, C-BOTTOM-NAV
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360, phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-08, mobile-discovery-social-12, mobile-screenings-nav-14; code code-social-10, code-profile-22

### Observed

- (code-social-10) MyRoomView has only id, kind, members, name, other, role and unread, so neither client can show a preview or time. Web RoomList.tsx:76-96 rows show the name plus kindLabel. The three action links sit in a `flex flex-wrap` row (25-38) inside an 18 rem column, so they wrap onto two rows. There is no search. The page sits inside the max-w-6xl main column (Layout.tsx:62) instead of filling the screen. Mobile rooms_screen.dart:293-305 shows 'Private room · 2/100'. app_shell.dart:33-41 NavigationDestination has no Badge, and web Layout.tsx:44-49 'Rooms' has no count.

- (code-profile-22) AppShell builds the four NavigationDestinations from a static tuple list with no Badge. The per-room `unread` exists (rooms_screen.dart sums it for the segment labels), but nothing app-wide holds it, unlike the notification center in AppScope.

Seen by walkers:

- web-social-08 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): The Rooms page is far from its design: bare room list, buttons wrap onto two rows, names cut off
- mobile-discovery-social-12 (mobile; phone 390x844, smallphone 360x740): Rooms and Messages lists show no last message or time, and the Rooms tab has no unread badge in the bottom nav
- mobile-screenings-nav-14 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): The Rooms tab has no unread badge

Native check (Android 15 emulator): reproduced. Native walker 1: The Rooms list row and the segment showed '1' unread, but the bottom-nav Rooms item had no badge. Native walker 2: No last message, time or icon on room or conversation rows; the bottom-nav Rooms item has no badge. The rows and the Rooms segment DO show unread counts ('7 unread', 'Rooms 7', '1 unread').

### Expected

C-ROOM-ROW (design-W-CHAT-07-0 and -1, M-CHAT-01.rooms-tab): avatar, lock or public icon, 'Selin: Spoiler · Perfect Days', time and unread badge. 'Search your rooms'. An unread badge on the Rooms nav item.

components.md C-BOTTOM-NAV: Rooms with an unread badge, read as 'Rooms, 3 unread'.

### Steps

- web-social-08: As deniz: /rooms and /rooms/<Acceptance Lounge> at 1440 and 1280.
- mobile-discovery-social-12: demo14 after demo15 posted 2 messages in 'QA review room 14' → Rooms tab; Messages segment.
- mobile-screenings-nav-14: Any account with room activity: look at the tab bar.

### Evidence

![UI-036 evidence 1: rooms-deniz-desktop.png](img/UI-036-1.webp)

![UI-036 evidence 2: p14-rooms-list.png](img/UI-036-2.webp)

![UI-036 evidence 3: design-W-CHAT-07-0.png](img/UI-036-3.webp)

_12 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

(code-social-10) The list API returns no last-message data, and the row component was built as a minimal placeholder.

- `apps/web/src/features/chat/RoomList.tsx:25`
- `apps/web/src/features/chat/RoomList.tsx:87`
- `apps/mobile/lib/features/chat/rooms_screen.dart:293`
- `apps/mobile/lib/app/app_shell.dart:37`
- `apps/web/src/app/Layout.tsx:44`
- `apps/mobile/lib/app/app_shell.dart:33`
- `apps/mobile/lib/features/chat/rooms_screen.dart:124`

### Fix

- (code-social-10) Add last_message {author, preview (or 'Spoiler · {film}'), at} to MyRoomView in chat's store (one lateral query, hidden or deleted messages respected) and regenerate. Build the C-ROOM-ROW row on both platforms. Sum unread into a nav badge: the app shell from GET /api/rooms/mine plus live frames, and the web header. Use a compact icon-button row for Create, Join code and Discover. This is a contract change, so `tahacali` reviews.

- (code-profile-22) Add a rooms-unread ChangeNotifier to AppScope, loaded from my rooms and updated by the realtime frames. Wrap the Rooms icon in Badge(isLabelVisible: n>0) with a Semantics label 'Rooms, n unread'. The chat owner reviews this.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-089"></a>

## UI-089 · medium · Room names are clipped without an ellipsis; on phones the title is squeezed to a few letters

- **Area:** social · **Owner:** `tahacali` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07, W-CHAT-06, W-NIGHT-02
- **Viewports:** phone 390, smallphone 360, tablet, phone, smallphone
- **Sources:** walks web-social-12, web-screenings-16; code code-social-11

### Observed

RoomPane.tsx:80-86: the h1 is `flex flex-1 items-center gap-1 truncate` with the name as a bare text node. text-overflow does not apply to a flex container's anonymous item, so the name is clipped ('Accept', 'Screeni'). The header also holds two text buttons, 'Nights and events' and 'Room info' (88-105). RoomList.tsx:89 has the same flex+truncate pattern ('Acceptance Screening Roor'). On phones the site header and a separate '← All rooms' line (RoomsPage.tsx:81-83) push the timeline to about y=160.

Seen by walkers:

- web-social-12 (web; phone 390, smallphone 360): On phones the room title is cut to a few letters, and the room gives up about 160 px to chrome
- web-screenings-16 (web; tablet, phone, smallphone): On phone and tablet the room name is cut to 'Screeni' by the 'Nights and events' and 'Room info' links

### Expected

design-W-CHAT-07-5 and W-CHAT-06.conversation-phone: one bar with back arrow, avatar, name, meta and icon buttons. The name gets priority and has an ellipsis.

### Steps

- web-social-12: Phone 390: as deniz open Acceptance Lounge; as cem open the demo06 conversation.
- web-screenings-16: demo07 opens /rooms/<id> at 390 and 820.

### Evidence

![UI-089 evidence 1: room-deniz-phone.png](img/UI-089-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

truncate is set on a flex container instead of a text span, and secondary actions are text buttons that never collapse.

- `apps/web/src/features/chat/RoomPane.tsx:80`
- `apps/web/src/features/chat/RoomList.tsx:89`
- `apps/web/src/features/chat/RoomsPage.tsx:81`

### Fix

Put the name in `<span className="min-w-0 truncate">` inside the h1 or row, and keep the tick outside it. Below md, use icon buttons with aria-labels for plans and info, merge '← All rooms' into the room bar as a back icon, and hide the site header inside a room on phones.

---

<a id="ui-090"></a>

## UI-090 · medium · The app's Rooms list never reloads after creating or joining a room (pushReplacement drops the awaited route)

- **Area:** social · **Owner:** `tahacali` · **Platform:** mobile · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-CHAT-01, M-CHAT-04, M-CHAT-06, M-CHAT-03, M-CHAT-10, M-NIGHT-02, M-EVENT-01, M-CHAT-07
- **Viewports:** phone 390x844, smallphone 360x740, phone 390 (app), Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-12, gap-scen-09; code code-social-12

### Observed

rooms_screen.dart _open (86-89) awaits context.push(location) and then calls _load(). Create (create_room_screen.dart:67), Join with code (join_with_code_screen.dart:98) and Discover join (discover_screen.dart:288) call context.pushReplacement(room). In go_router 18.1.4 (parser.dart:271-283), pushReplacement removes the original ImperativeRouteMatch without completing its completer, so the await never returns and the list stays 'No rooms yet'. The same applies to the screenings create screens (create_event_screen.dart:88) for the room timeline. On a device, live frames may hide this. The pull-to-refresh failure in the walk is Flutter-web mouse drag: the ListView already has AlwaysScrollableScrollPhysics.

Pass 2 (gap-scen-09, Flutter web build; not reproduced natively, see Dropped): the same stale list after leaving. demo24 (owner) left 'Gap Scenario Room', then gsc_emir left as the last member ('Leave and close'); both landed on Rooms with the room still listed ('Private room · 3/100', or '1/100' with '2 unread'), although the room no longer existed. A fresh login showed the right empty list.

Seen by walkers:

- mobile-screenings-nav-12 (mobile; phone 390x844, smallphone 360x740): Rooms list stays 'No rooms yet' after creating or joining a room, and the room does not show the night just created
- gap-scen-09 (pass 2; mobile; phone 390 (app)): The app's Rooms list still shows a room after leaving it or closing it as the last member

Native check (Android 15 emulator): partly reproduced. After Create → Back, and after switching tabs, Rooms still said 'No rooms yet'; only pull-to-refresh showed the room. Leaving a room DID update the list (live chat frames reload it). Join not checked.

### Expected

After creating or joining, the room appears in M-CHAT-01 at once, and a new night appears in its room.

### Steps

- mobile-screenings-nav-12: demo16: Rooms > Create > name > Create > Back to Rooms. demo17: Join code > FD29-3B36 > Join > Back. demo18: create room > New Movie Night > Create > Leave > Back.
- gap-scen-09: demo24: Room info > Leave room > Leave room. gsc_emir (last member): Room info > Leave room > Leave and close.

### Evidence

![UI-090 evidence 1: s5-m-demo24-after-owner-left.png](img/UI-090-1.webp)

_10 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Reload-on-return depends on the push future, which pushReplacement abandons.

- `apps/mobile/lib/features/chat/rooms_screen.dart:86`
- `apps/mobile/lib/features/chat/create_room_screen.dart:67`
- `apps/mobile/lib/features/chat/join_with_code_screen.dart:98`
- `apps/mobile/lib/features/chat/discover_screen.dart:288`

Pass 2: Room info leaves with `context.go(Routes.rooms)` (room_info_screen.dart:125), which returns to the kept Rooms branch state without the `_open` reload (rooms_screen.dart:86-89).

- `apps/mobile/lib/features/chat/room_info_screen.dart:125`

### Fix

Reload on route visibility instead of the push future (a RouteAware or GoRouter listener, or reload in didChangeDependencies when the shell branch becomes active). Or have the create and join screens pop with the new room id and let the caller push the room. Add a widget test: create → back → list shows the room.

Pass 2: the same reload-on-visibility fix covers leaving; alternatively pop back to the list with a 'left' result and drop the room locally.

---

<a id="ui-091"></a>

## UI-091 · medium · Reading a conversation leaves its 'new message' notification unread, so the bell keeps counting

- **Area:** social · **Owner:** `tahacali` · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-NOTIF-01, W-NOTIF-02, W-CHAT-06, M-NOTIF-01, M-CHAT-09
- **Viewports:** desktop 1440, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-13; code code-social-13

### Observed

POST /api/rooms/{room}/read (ChatService::mark_read, crates/chat/src/service/rooms.rs:257-261) only resets the room counter. It publishes no event, and notification never marks the direct_message notice for that room as read. Both clients call it when a room opens (RoomPane.tsx:56-64), so the bell and the '(1) Solaris' title stay up after the user has read everything.

Seen by walkers:

- web-social-13 (web; desktop 1440): Reading a conversation leaves its 'new message' notification unread, so the bell keeps counting

Native check (Android 15 emulator): reproduced. Native walker 1: After reading the conversation, the notification list still shows '4 new messages from demo22, unread'; a live message turned it into '5 new messages'. Native walker 2: demo23 read the demo24 conversation from Rooms → Messages; the bell stays 3 and 'New message from demo24, unread'.

### Expected

FR-12 and W-NOTIF-02: unread reflects what the user has not seen. Reading the conversation clears its message notice.

### Steps

- web-social-13: demo06 messages cem. As cem: /rooms → Messages → demo06 (do not use the bell) → check the bell, reload, check again.

### Evidence

![UI-091 evidence 1: flow3-conv-sent-desktop.png](img/UI-091-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

There is no link between the chat read marker and notification read state.

- `crates/chat/src/service/rooms.rs:257`
- `apps/web/src/features/chat/RoomPane.tsx:56`

### Fix

Add a kernel DomainEvent variant (RoomRead {user, room}, allowed without an ADR by ADR 0016), published after commit by mark_read. Notification handles it idempotently by marking that user's unread direct_message rows with target room = room as read and sending notification.read. Add a #[sqlx::test]. Owner review: `tahacali`, plus kernel review.

---

<a id="ui-092"></a>

## UI-092 · medium · App Twins screen: badge over 'Requests', stacked Accept/Decline with no gap, wrapping buttons at 360 px, plain-text detail

- **Area:** social · **Owner:** `Ysk18` · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-TWINS-02, M-TWINS-01
- **Viewports:** phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-11; code code-social-14

### Observed

twins_screen.dart:155-159 wraps Text('Requests') in Badge, so the count overlaps the label. relation_button.dart:300 uses Wrap(spacing: 8) with no runSpacing, and _UserRow (366-372) gives the button a Flexible, so Accept and Decline wrap onto touching lines of different widths. Full-size FilledButton 'Send request' takes about 35% of the row and wraps at 360 px. The rows have no max width, so on tablet the buttons float mid-row. twin_detail_sheet.dart shows a name row, a button and text lists only.

Seen by walkers:

- mobile-discovery-social-11 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): Twins screen: Requests badge covers the tab label, Accept/Decline stack unevenly, buttons wrap at 360 px and float mid-row on tablet

Native check (Android 15 emulator): reproduced. At phone size the '1' badge sits over 'Requests'; Accept and Decline are stacked with no gap and unequal widths; the detail sheet is plain text. 360 px and 820 px not checked.

### Expected

M-TWINS-02.twins and .requests (A1/A3): compact rows with the badge to the right of 'Requests', Accept and a close icon side by side, 'Small size: icon buttons with full screen-reader labels'. M-TWINS-01.sheet (A2): poster strips, Visit cinema.

### Steps

- mobile-discovery-social-11: demo15 with a pending request from demo14 → Home → Film twins. Look at the tabs, the Twins list and the Requests tab. Repeat at 360 and 820.

### Evidence

![UI-092 evidence 1: p15-notif-tap.png](img/UI-092-1.webp)

_7 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The C-RELATION-BUTTON 'S' (icon) size was not built, and Badge is used as a wrapper.

- `apps/mobile/lib/features/twins/twins_screen.dart:155`
- `apps/mobile/lib/features/twins/relation_button.dart:300`
- `apps/mobile/lib/features/twins/twins_screen.dart:366`
- `apps/mobile/lib/features/twins/twin_detail_sheet.dart:81`

### Fix

Put the count in a Row after the label (Text + SizedBox + Badge.count). Add a compact RelationButton size: an icon Accept and an × Decline in a Row, and a small tonal 'Request' button. Use Wrap(runSpacing: 4) as a fallback. Constrain list content (for example maxWidth 640) on tablets. Build the sheet per A2.

---

<a id="ui-093"></a>

## UI-093 · medium · Twin cards, detail and request rows differ from the design (badge, poster count, empty column, missing lines, dates)

- **Area:** social · **Owner:** `Ysk18` · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02, W-TWINS-01, M-TWINS-02
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-16; code code-social-15

### Observed

MatchBadge (web parts.tsx:36-45) is a solid rose-700 pill. The app's (twin_widgets.dart:51-93) uses accentContainer. The design draws an amber outlined '87% MATCH', while components.md says 'number + MATCH', so the design files themselves disagree. TwinCard shows shared_favorites (3) next to 'N shared favorites' (5). With nothing selected, the grid's 380 px column stays empty (TwinsPage.tsx:52). The detail lacks `handle` · city, the ring and 'You both rated N films', and has no close. RequestsTab rows have no match %. MatchesTab:28 uses toLocaleDateString() ('12/15/2026') while RequestsTab uses 'Dec 15' and the design 'Matched 3 Nov'. The subtitle is 'Your closest matches by taste.' on both platforms (TwinsPage.tsx:163, twins_screen.dart:226), not 'Your 20 closest matches by taste. Updated daily.' Phone-web uses big cards, not the compact rows.

Seen by walkers:

- web-social-16 (web; desktop 1440, laptop 1280, tablet 820, phone 390): Twin cards, detail panel and request rows differ from the design: badge, poster count, empty column, missing info

Native check (Android 15 emulator): partly reproduced. Twin rows: avatar initial, name, 'N shared favorites' and a % pill. The Matches row has no %, date or lines; Requests rows have no dates. Not compared pixel by pixel.

### Expected

design-W-TWINS-02-0, -1 and -5, M-TWINS-02.twins, and C-MATCH-BADGE in components.md.

### Steps

- web-social-16: As cem: /twins, /twins?tab=requests, /twins?tab=matches at 1440, 1280 and 390.

### Evidence

![UI-093 evidence 1: twins-cem-desktop.png](img/UI-093-1.webp)

_8 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

These components were built ahead of the final design and never brought in line with it.

- `apps/web/src/features/recommender/parts.tsx:36`
- `apps/web/src/features/recommender/TwinsPage.tsx:52`
- `apps/web/src/features/recommender/TwinsPage.tsx:163`
- `apps/web/src/features/recommender/MatchesTab.tsx:28`
- `apps/web/src/features/recommender/RequestsTab.tsx:21`
- `apps/mobile/lib/features/twins/twins_screen.dart:226`

### Fix

Match C-MATCH-BADGE to the design (and settle '%' in components.md). Show '+N' after the posters or say 'N shared favorites' only when all are shown. Only use the two-column grid when a twin is selected. Use one date helper ('3 Nov'). Add match % to request rows (the API would need it: RequestEntry lacks match_percent). Use the copy.md subtitle.

---

<a id="ui-094"></a>

## UI-094 · medium · Member and invite-code actions wrap onto their own line, away from the row they act on

- **Area:** social · **Owner:** `tahacali` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-05, W-CHAT-04
- **Viewports:** desktop 1440, laptop 1280
- **Sources:** walks web-social-09; code code-social-16

### Observed

RoomInfo.tsx:270 member rows and :492 invite rows are `flex flex-wrap` with the actions in `ml-auto` spans (275, 497), inside an 18 rem pane. Name, role and two text buttons do not fit, so the action pair wraps under the row, closer to the next member. The labels 'Make moderator' and 'Remove role' differ from the design's 'Appoint room moderator' and 'Dismiss as room moderator' (the app uses 'Appoint room moderator' and 'Make a member again'). Regular members get no per-member actions at all.

Seen by walkers:

- web-social-09 (web; desktop 1440, laptop 1280): Member actions (Remove role, Make moderator, Remove) float on their own line, detached from their member

### Expected

design-W-CHAT-05-0: one row per member with a ⋯ menu (View cinema / Message / Dismiss as room moderator / Remove from room).

### Steps

- web-social-09: As deniz: /rooms/<Acceptance Spoiler Room> at 1440 → look at Members.

### Evidence

![UI-094 evidence 1: room-d004-deniz-desktop.png](img/UI-094-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Inline text actions are used in a narrow pane.

- `apps/web/src/features/chat/RoomInfo.tsx:270`
- `apps/web/src/features/chat/RoomInfo.tsx:293`
- `apps/web/src/features/chat/RoomInfo.tsx:492`

### Fix

Replace the inline buttons with one ⋯ menu button per row (aria-label 'Actions for {name}'), shown to everyone with View cinema and Message, plus the moderation items for owners and moderators. Use the design labels on both platforms.

---

<a id="ui-095"></a>

## UI-095 · medium · Web timeline has no day separators, 'New messages' line or avatars, and shows 12-hour times (app: 24-hour)

- **Area:** social · **Owner:** `tahacali` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07
- **Viewports:** desktop 1440, tablet 820, phone 390
- **Sources:** walks web-social-10; code code-social-17

### Observed

Timeline.tsx:259-283 maps messages straight into <li>, with no grouping. Times use toLocaleTimeString([], {hour:'2-digit',minute:'2-digit'}) (432), which is 12 h with AM/PM in an en-US browser. The app's room_screen.dart:1020 inserts _DateDivider and timeLabel (1051-1055) is 24 h.

Seen by walkers:

- web-social-10 (web; desktop 1440, tablet 820, phone 390): Timeline has no day separators or 'New messages' line, and times have no date

### Expected

design-W-CHAT-07-0 and -1: date separators ('SAT 14 NOV'), a 'NEW MESSAGES' rule at the first unread message, avatars on incoming groups, and times like '22:02'.

### Steps

- web-social-10: As deniz: open Acceptance Unread Room and Acceptance Spoiler Room.

### Evidence

![UI-095 evidence 1: room-d005-deniz-desktop.png](img/UI-095-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The web timeline was not brought to parity with the app's timeline rows.

- `apps/web/src/features/chat/Timeline.tsx:259`
- `apps/web/src/features/chat/Timeline.tsx:432`

### Fix

Port dayLabel and the divider logic from the app. Capture the unread count before mark-read and draw the 'New messages' rule there. Format times with hourCycle 'h23' (or a shared helper). Group consecutive messages by author with one avatar, name and time.

---

<a id="ui-096"></a>

## UI-096 · medium · https links in messages are plain text on both platforms

- **Area:** social · **Owner:** `tahacali` · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07, W-CHAT-06, M-CHAT-10, M-CHAT-09
- **Viewports:** desktop 1440, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-11; code code-social-18

### Observed

Web Content renders `<p className="break-words whitespace-pre-wrap">{message.body}</p>` (Timeline.tsx:516). The app renders Text(message.body) (room_screen.dart:1240), and the revealed spoiler text the same way (1339). The server only accepts https links, so every link is safe to linkify, but none can be opened.

Seen by walkers:

- web-social-11 (web; desktop 1440): Links in messages are plain text, not clickable

Native check (Android 15 emulator): reproduced. Native walker 1: https://example.com/festival in a message is plain, untappable text. Native walker 2: The IMDb https link is plain text in sender and receiver bubbles; tapping does nothing; long-press offers Copy text.

### Expected

design-W-CHAT-07-0: links underlined in the accent colour with open_in_new, opening a new tab or the external browser.

### Steps

- web-social-11: As deniz: Acceptance Club → send 'Trailer: https://www.imdb.com/title/tt1375666/' → try to click it. Also visible as cem.

### Evidence

![UI-096 evidence 1: compose-spoiler-film-desktop.png](img/UI-096-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

No linkify step in either client.

- `apps/web/src/features/chat/Timeline.tsx:516`
- `apps/mobile/lib/features/chat/room_screen.dart:1240`

### Fix

Split the body on a strict https URL regex. Web: <a href target=_blank rel='noopener noreferrer'>. App: TextSpan with a TapGestureRecognizer calling url_launcher in external mode. Keep plain text for anything else. Add a test that uses a javascript: string and shows it is never linked.

---

<a id="ui-097"></a>

## UI-097 · medium · Private conversation has no mini cinema, match % or 'Matched' date; Block styled far louder than Report

- **Area:** social · **Owner:** `tahacali` (with Ysk18) · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-06, M-CHAT-09
- **Viewports:** desktop 1440, tablet 820, phone 390, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-14; code code-social-19

### Observed

Web RoomInfo.tsx:66-76 shows the name and 'Private conversation'. Safety (136-171) shows Report as a quiet button and Block as buttonStyles.danger (solid red-700, styles.ts:9). The app's _Header (room_screen.dart:1076-1080) meta is 'Private conversation', and its ⋯ has only Report and Block.

Seen by walkers:

- web-social-14 (web; desktop 1440, tablet 820, phone 390): Private conversation pane lacks the mini cinema, and Block is styled much louder than Report

Native check (Android 15 emulator): reproduced. Header 'DE demo24 / Private conversation'; no mini cinema, match % or Matched date. In More, Block is orange with an icon and Report is plain.

### Expected

design-W-CHAT-06-0 and M-CHAT-09.header: a CINEMA pane with avatar, `handle` · Matched date, 87% MATCH, shared favorites and Visit cinema. Report and Block as equal icon rows. Header '87% match · Matched 3 Nov'.

### Steps

- web-social-14: As cem: /rooms → Messages → demo06.

### Evidence

![UI-097 evidence 1: flow3-conv-sent-desktop.png](img/UI-097-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The conversation reuses the room info pane. Match data comes from recommender, and chat has no port to it.

- `apps/web/src/features/chat/RoomInfo.tsx:66`
- `apps/web/src/features/chat/RoomInfo.tsx:163`
- `apps/mobile/lib/features/chat/room_screen.dart:1076`

### Fix

In the clients, fetch GET /api/matches/twins/{user} (or /api/matches) for the other user and render the mini cinema with a Visit cinema link. Style Block as a danger-text row with an icon, the same weight as Report.

Co-owners to involve: Ysk18.

---

<a id="ui-098"></a>

## UI-098 · medium · Report and Block are on every incoming message, and message actions are tiny inline text buttons

- **Area:** social · **Owner:** `tahacali` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07, W-CHAT-06
- **Viewports:** desktop 1440, tablet 820, phone 390, 1600x1000, 1024x768
- **Sources:** walks web-social-15, gap-cov-09; code code-social-20

### Observed

Message header (Timeline.tsx:435-476) always shows 'Mark as spoiler', 'Delete', 'Report' and 'Block' as text-xs buttons with no padding (Delete is 39x16 px on touch). Every line of a 1:1 chat with a match offers Block in rose text.

Pass 2 (gap-cov-09): the inline actions also cost keyboard users: after the room list, Tab goes through 'Mark as spoiler', 'Delete message', 'Report message by demo22', 'Block `demo22`' for every loaded message before 'Spoiler' and the composer (about 200 stops with 50 messages). Opening a room does not focus the composer and there is no skip link. Enter sends and Shift+Enter breaks the line correctly.

Seen by walkers:

- web-social-15 (web; desktop 1440, tablet 820, phone 390): 'Report' and 'Block' sit on every incoming message, and the message actions are tiny tap targets
- gap-cov-09 (pass 2; web; 1600x1000, 1024x768): Keyboard users tab through four action buttons per message to reach the chat composer

### Expected

W-CHAT-07.hover-bar-and-right-click-menu: actions on hover or focus (desktop) or a ⋯ or long-press menu (touch), with targets of at least 32 to 40 px. Block stays in the conversation pane.

### Steps

- web-social-15: As cem: open the Acceptance Club or the demo06 conversation. Tablet/phone: try to tap Delete on your own message.
- gap-cov-09: demo21: open /rooms/<room id> at 1600, click empty space, press Tab repeatedly.

### Evidence

![UI-098 evidence 1: chat2-join-valid-desktop.png](img/UI-098-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The actions are rendered inline, with no hover bar or menu.

- `apps/web/src/features/chat/Timeline.tsx:435`

Pass 2: neither Composer.tsx nor RoomPane.tsx focuses the composer (no autoFocus or focus() call).

### Fix

Show a hover or focus-within action bar on pointer devices and a ⋯ menu button (min 40x40, aria-label 'Message actions') on touch. Move Block into that menu and drop it from 1:1 conversations, where the pane has it.

Pass 2: one '⋯' button per message (roving focus in the timeline) and focus the composer when a room opens.

---

<a id="ui-099"></a>

## UI-099 · medium · Notification rows show clock times and bold the whole sentence; web rows have no avatar/icon and no target panel

- **Area:** social · **Owner:** `tahacali` · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-NOTIF-01, W-NOTIF-02, M-NOTIF-01
- **Viewports:** desktop 1440, phone 390, phone 390x844, smallphone 360x740, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-17, mobile-discovery-social-14; code code-social-21

### Observed

Web NotificationRow (notification/parts.tsx:30-54) is a dot, the text and timeLabel. timeLabel (data.ts:104-110) is a locale clock time ('02:02 AM'). There is no avatar or kind icon, and the Bell header has no 'N UNREAD'. App notification_row.dart:68-71 sets w600 on the whole sentence. timeLabel (notification_data.dart:166-175) gives '01:16'. Film rows use an icon, not a poster (comment at 187).

Seen by walkers:

- web-social-17 (web; desktop 1440, phone 390): Notification rows show clock times and no avatars, and the page has no target panel
- mobile-discovery-social-14 (mobile; phone 390x844, smallphone 360x740): Notification rows don't follow the design: whole text bold, clock times instead of relative times, no posters or icons by kind

Native check (Android 15 emulator): reproduced. Rows show clock times (05:59, 03:39) under 'TODAY', and the whole sentence has the same weight.

### Expected

design-W-NOTIF-02-0 and -1 and M-NOTIF-01 A2: avatar for people, poster for films, icon otherwise, the key part in bold, relative times ('5 min', '2 h'), and on desktop a selected row opening its target in the right panel.

### Steps

- web-social-17: As demo06 after cem's request: open the bell. As cem: /notifications.
- mobile-discovery-social-14: demo14 → bell.

### Evidence

![UI-099 evidence 1: flow2-bell-open-desktop.png](img/UI-099-1.webp)

_7 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Rows use the server's flat text. There is no relative-time helper and no web leading element.

- `apps/web/src/features/notification/parts.tsx:30`
- `apps/web/src/features/notification/data.ts:105`
- `apps/mobile/lib/features/notification/notification_row.dart:68`
- `apps/mobile/lib/features/notification/notification_data.dart:166`

### Fix

Add a shared relative-time helper ('now', '5 min', '2 h', then 'Tue' or '28 Nov'). Port NotificationLeading to the web. Bold the actor name (actor.username is in the DTO; bold that prefix). Show the poster for rows with notification.film.

---

<a id="ui-100"></a>

## UI-100 · medium · The blue tick has five separate implementations, no tooltip, one with no accessible name

- **Area:** social · **Owner:** `Ysk18` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-VERIFIED-04
- **Viewports:** desktop 1440
- **Sources:** walks web-social-18; code code-social-22

### Observed

chat/parts.tsx:6-18 is an SVG in fill-sky-400. recommender/parts.tsx:10-16 is a ✓ in a sky-500 circle. notification/parts.tsx:5-11 is a text ✓ in a <span aria-label> with no role, so screen readers often ignore the label. Profile and admin have their own. None uses the token verified.tick #5AA9FF, and none shows 'Verified critic. This account was verified by the Solaris team.' on hover or focus. AccountMenu shows no tick.

Seen by walkers:

- web-social-18 (web; desktop 1440): The blue tick is drawn five different ways, has no explanatory tooltip and is missing from the top bar

### Expected

design-W-VERIFIED-04-0: one badge icon in #5AA9FF, aria-label 'Verified', a hover or focus tooltip naming the account type, and fixed placements including the top bar.

### Steps

- web-social-18: As deniz: look at the header. As cem: Discover ('by deniz' ✓), Acceptance Club members and messages. Twins cards for verified users use the recommender variant.

### Evidence

![UI-100 evidence 1: chat2-join-valid-desktop.png](img/UI-100-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

There is no shared design component, so each area drew its own tick.

- `apps/web/src/features/chat/parts.tsx:6`
- `apps/web/src/features/recommender/parts.tsx:10`
- `apps/web/src/features/notification/parts.tsx:5`

### Fix

Add one BlueTick component (role=img, aria-label, tooltip on focus and hover, token colour) in a shared folder, and replace all variants. The account type needs to be in UserCard or ChatUser for the tooltip text.

---

<a id="ui-101"></a>

## UI-101 · medium · Discover replaces the Rooms page, half-width list where only 'View' opens a room, no join confirmation

- **Area:** social · **Owner:** `tahacali` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-02, W-CHAT-08
- **Viewports:** desktop 1440, laptop 1280, phone 390
- **Sources:** walks web-social-19; code code-social-23

### Observed

DiscoverPage is its own route (chat/routes.tsx:10), so the room list disappears. Results are `grid gap-2 md:grid-cols-2` inside max-w-6xl (DiscoverPage.tsx:137), and only the 'View' button (161-166) opens the preview. Cards say 'N members', not 'N / 100'. Joining navigates (200) with no 'You joined the room' toast. The app shows that toast (discover_screen.dart:286).

Seen by walkers:

- web-social-19 (web; desktop 1440, laptop 1280, phone 390): Discover public rooms: half-width single column, my rooms list hidden, card not clickable, no join confirmation

### Expected

design-W-CHAT-02-0: a 3-column card grid beside the room list, the whole card opening W-CHAT-08, '64 / 100' and the owner with tick. copy.md toast 'You joined the room'.

### Steps

- web-social-19: As cem: /rooms → Discover public rooms → click a card → View → Join.

### Evidence

![UI-101 evidence 1: cem-desktop-rooms_discover.png](img/UI-101-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Discover was built as a standalone page.

- `apps/web/src/features/chat/DiscoverPage.tsx:137`
- `apps/web/src/features/chat/DiscoverPage.tsx:200`

### Fix

Render Discover in the Rooms page's main pane (keep the list). Make the card one button that opens the preview. Show 'n / 100'. Pass a 'joined' flag in navigation state so RoomsPage shows the toast.

---

<a id="ui-102"></a>

## UI-102 · medium · Web chat has no reconnecting/back-online banners, no composer placeholder or hint; film search button wraps

- **Area:** social · **Owner:** `tahacali` · **Platform:** web · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07
- **Viewports:** desktop 1440
- **Sources:** walks web-social-20; code code-social-24

### Observed

Nothing in apps/web/src handles 'reconnect' or 'back online' (grep). The app has _Connection (room_screen.dart:897-900). The textarea (Composer.tsx:93-105) has aria-label 'Message' and no placeholder or keyboard hint. The 'Search films' button (205-206) has no whitespace-nowrap and wraps in the narrow column.

Seen by walkers:

- web-social-20 (web; desktop 1440): Designed chat states are not built: reconnecting, back online, composer placeholder and hint

### Expected

W-CHAT-07 states .reconnecting and .back-online-12-new (copy.md banners). Placeholder 'Message {room}' and 'ENTER SENDS · SHIFT+ENTER NEW LINE'.

### Steps

- web-social-20: Open any room and look at the composer. Live connection loss could not be simulated (servers not to be stopped).

### Evidence

![UI-102 evidence 1: compose-spoiler-film-desktop.png](img/UI-102-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

useLive exposes resync but no connection state to the room UI.

- `apps/web/src/features/chat/Composer.tsx:93`
- `apps/web/src/features/chat/Composer.tsx:205`

### Fix

Expose the connection status from api/live.ts and render the copy.md banners in RoomPane. Add the placeholder and the hint text (aria-describedby). Use whitespace-nowrap or an icon button for the film search.

---

<a id="ui-103"></a>

## UI-103 · medium · Server notification texts name no room, night, film or event

- **Area:** social · **Owner:** `tahacali` (with itu-itis23-ciftcia22) · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** M-NOTIF-01, W-NOTIF-02
- **Viewports:** phone 390x844, desktop 1440, phone 390 (app), Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-13, gap-scen-07; code code-social-25

### Observed

crates/notification/src/domain.rs:161-186 gives fixed strings: 'You are now a moderator of a room', 'You were removed from a room', 'A new Movie Night was planned in your room', 'The film for the Movie Night was chosen', 'The Movie Night is starting', 'A Movie Night you joined was changed' and so on. Both clients show the server text, so with several rooms the rows are ambiguous.

Pass 2 (gap-scen-07): after two reports were handled (one removed, one dismissed), demo24 got two identical rows 'Your report was reviewed. Thanks for helping keep Solaris kind.' that open nothing, and gsc_ceren got 'Your review was removed because it broke the community rules. Spoiler. …' with no film. Note: copy.md (row 218, and the 'Differences still to fix' row 292) makes this generic wording the intended text, so naming the content is a design change, not a code bug.

Seen by walkers:

- mobile-screenings-nav-13 (mobile; phone 390x844): Night notifications are generic and do not name the night, room or film, unlike copy.md
- gap-scen-07 (pass 2; both; desktop 1440, phone 390 (app)): Moderation outcome notifications name nothing: the reporter gets identical 'Your report was reviewed' rows, the author is not told which film

Native check (Android 15 emulator): reproduced. 'A new Movie Night was planned in your room' and 'Your report was reviewed. Thanks for helping keep Solaris kind.' (×2) name no room, night or content.

### Expected

copy.md 215-217: 'You're now a room moderator in {room}', 'You were removed from {room}', 'New Movie Night in {room}', '{film} won the vote', 'Starting now: {film}', 'Time changed: {title}', 'Cancelled: {title}', 'Tomorrow: {film} at {venue}'.

### Steps

- mobile-screenings-nav-13: demo17: Home > bell after demo16 created, rescheduled and decided a night.
- gap-scen-07: demo24 reports two reviews; moderator removes one and dismisses the other; demo24 and gsc_ceren open notifications on web and in the app.

### Evidence

![UI-103 evidence 1: s2-m-demo24-notifs-report-reviewed.png](img/UI-103-1.webp)

_6 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The events do not carry the room, film or title (only `detail` for some kinds), so the text function has nothing to fill in.

- `crates/notification/src/domain.rs:161`
- `crates/notification/src/domain.rs:177`

Pass 2: ContentRemoved and ReportReviewed texts (crates/notification/src/domain.rs:162-176, 199) carry no content title by design (D7).

- `crates/notification/src/domain.rs:162`

### Fix

Carry room name and night or event title or film in the DomainEvent payloads (or a detail field) and use the copy.md templates. Keep a generic fallback when a value is hidden or missing. Add domain unit tests per kind.

Pass 2: update copy.md first ('Your review of {film} was removed…', 'Your report about {content} was reviewed'), then carry the title in the notification detail.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-104"></a>

## UI-104 · medium · Twins dead ends: the 'Rate N more films' gate has no way to rate, load failures have no Try again

- **Area:** social · **Owner:** `Ysk18` · **Platform:** both · **Kind:** ux · **Verdict:** PLAUSIBLE
- **Screens:** W-TWINS-02, M-TWINS-02
- **Viewports:** n/a (code review)
- **Sources:** walks -; code code-social-26

### Observed

The gate is plain text on both platforms (TwinsPage.tsx:23-33, twins_screen.dart:199-205, comment 'rating from here waits for profile's rating route'). Load failures show 'Something went wrong…' with no retry button on the web (TwinsPage.tsx:173-175 and 182-184, MatchesTab.tsx:15, TwinDetailPanel.tsx:77) or in the app (twins_screen.dart:179, twin_detail_sheet.dart:76-77). Chat uses LoadFailed with 'Try again' (chat/parts.tsx:58-69).

Native check (Android 15 emulator): could not be checked. Code-review finding; demo23 and demo24 are past the rating gate and a load failure could not be forced without touching the API.

### Expected

W-TWINS-02.not-enough-ratings-desktop and M-TWINS-02.not-enough-ratings-quick-rate: a quick-rate strip or at least a link to search or popular films. W-SYSTEM-02: a failure with a retry.

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

### Cause

The gate was left waiting on profile's rating route, which now exists. The twins area has no shared retry component.

- `apps/web/src/features/recommender/TwinsPage.tsx:23`
- `apps/web/src/features/recommender/TwinsPage.tsx:173`
- `apps/mobile/lib/features/twins/twins_screen.dart:179`
- `apps/mobile/lib/features/twins/twins_screen.dart:199`

### Fix

Add a 'Rate films' action (catalog search or a quick-rate strip using the profile rating API) to the gate. Reuse a LoadFailed-style component with Try again calling reload or _load.

---

<a id="ui-148"></a>

## UI-148 · low · A user with only conversations lands on an empty Rooms tab (web and app)

- **Area:** social · **Owner:** `tahacali` · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07, M-CHAT-01
- **Viewports:** desktop 1440, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-21, native2-06; code code-social-28

### Observed

RoomsPage.tsx:59-60 picks 'messages' only when the open room is direct. On /rooms the tab is always 'rooms', even when there are no rooms and there are unread conversations.

Seen by walkers:

- web-social-21 (web; desktop 1440): A user with only conversations lands on an empty 'Rooms' tab

App: rooms_screen.dart:42 starts on _Tab.rooms whatever the lists hold. demo24 (one conversation, no rooms) opened Rooms and got 'No rooms yet – Join a public room…'; the conversation was only behind the unselected Messages segment, with no hint that it exists.

- native2-06 (native; Pixel 7 Android 15): Rooms tab shows 'No rooms yet' to a user whose only chat is a private conversation

### Expected

Open the tab with content or unread messages first (.no-rooms-yet and .no-conversations exist per tab).

### Steps

- web-social-21: As cem after demo06's message: /rooms.
- native2-06: demo24 (one conversation, no rooms) → Rooms tab.

### Evidence

![UI-148 evidence 1: flow3-rooms-desktop.png](img/UI-148-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The default tab ignores the list contents.

- `apps/web/src/features/chat/RoomsPage.tsx:59`
- `apps/mobile/lib/features/chat/rooms_screen.dart:42`

### Fix

With no roomId: default to 'messages' when there are no non-direct rooms but there are direct ones, or when only messages have unread. App: choose the initial segment after the first load the same way (messages when there are no rooms but conversations, or only conversations are unread), and show the conversation count on the Messages segment.

---

<a id="ui-149"></a>

## UI-149 · low · Withdraw is hidden behind a 'Request sent' status pill (design and code)

- **Area:** social · **Owner:** `Ysk18` · **Platform:** both · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02, W-TWINS-01, M-TWINS-02
- **Viewports:** desktop 1440, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-social-22; code code-social-29

### Observed

Web RelationButton.tsx:143-153 and app relation_button.dart:262-268 show the label 'Request sent' (aria 'Request sent to X. Withdraw'). Sighted users get no cue that it is an action. screen-map W-TWINS-02 'Reached from: —'. The web adds a header link (Layout.tsx:38-43). The app reaches Twins only through a Home app-bar icon (twins_screen.dart:453-467, 'until M-HOME-01's requests and twins section is built').

Seen by walkers:

- web-social-22 (web; desktop 1440): Withdrawing a request is hidden behind the 'Request sent' label; no entry point to Film twins in the design

Native check (Android 15 emulator): reproduced. After Send request the button becomes a neutral 'Request sent' pill; Withdraw exists only in its accessibility label.

### Expected

An explicit Withdraw affordance (hover label or menu), and a defined navigation entry written into screen-map 'Reached from'.

### Steps

- web-social-22: As cem: send a request, then try to find how to cancel it.

### Evidence

![UI-149 evidence 1: flow1-sent-desktop.png](img/UI-149-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Design decision: C-RELATION-BUTTON uses a dashed status-like pill for an action.

- `apps/web/src/features/recommender/RelationButton.tsx:143`
- `apps/mobile/lib/features/twins/twins_screen.dart:453`

### Fix

Design: show 'Withdraw' on hover or focus (web) and a trailing × (app). Add the Home twins and requests section (M-HOME-01) and a nav or sidebar entry, and update screen-map.

---

<a id="ui-150"></a>

## UI-150 · low · The matched moment is the generic text Dialog

- **Area:** social · **Owner:** `Ysk18` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02
- **Viewports:** desktop 1440
- **Sources:** walks web-social-24; code code-social-31

### Observed

RelationButton.tsx:255-296 uses the recommender Dialog with a title, a sentence and Close / Visit cinema / Message pills. It has no avatars, match %, 'DOUBLE FEATURE' label or ×.

Seen by walkers:

- web-social-24 (web; desktop 1440): The matched moment is a plain text dialog

### Expected

design-W-TWINS-02-2 (matched-desktop).

### Steps

- web-social-24: As demo06: accept cem's request.

### Evidence

![UI-150 evidence 1: flow2-matched-desktop.png](img/UI-150-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Built with the shared generic dialog.

- `apps/web/src/features/recommender/RelationButton.tsx:255`

### Fix

Build a MatchedMoment component per the design (overlapping avatars, badge, icon buttons, × close).

---

<a id="ui-151"></a>

## UI-151 · low · Verified flow is plainer than designed; the link field rejects 'example.com'; description limits disagree

- **Area:** social · **Owner:** `Ysk18` (with eemreyazc) · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** M-VERIFIED-02, M-VERIFIED-03, M-VERIFIED-04, M-VERIFIED-01, W-VERIFIED-02, M-VERIFIED-05, M-ACCOUNT-01
- **Viewports:** phone 390x844, phone 390, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-17, gap-cov-13; code code-social-33

### Observed

verification_form.dart:21-30 and web VerificationForm.tsx:17-22 reject any link without 'https://' and never add it. The server also requires https (crates/identity/src/verification/domain.rs:164). The description max is 1000 in both clients and the server. The design gives 600 (mobile, an assumption noted in verified.dc.html:24) and 500 (web, twins-verified.dc.html:238). verified_entry_row.dart:69 shows 'Sent {date}' with no status pill. The pending status has no 'Back to settings'.

Pass 2 (gap-cov-13): for a user who never applied, Settings → Account shows 'Verified account – For film clubs, cinemas, festivals and critics ›' with no state; M-VERIFIED-01.settings-account draws a '○ NOT VERIFIED' pill and the other states 'at a glance'.

Seen by walkers:

- mobile-discovery-social-17 (mobile; phone 390x844): Verified flow is plainer than designed; link field rejects 'example.com'; blue tick sheet (M-VERIFIED-05) not built
- gap-cov-13 (pass 2; mobile; phone 390): App: the Verified account entry in Account & security shows no status (Not verified / Pending / Verified)

Native check (Android 15 emulator): reproduced. Empty submit gives 'Choose the kind of account.'; 'example.com' is refused with 'Enter a full web address, like https://example.com'; intro and form are plain lists. No valid application sent.

### Expected

M-VERIFIED-02.intro (press pass), M-VERIFIED-03 (url keyboard, counter), M-VERIFIED-04.pending with 'Back to settings', M-VERIFIED-01 status pill.

### Steps

- mobile-discovery-social-17: Profile → Settings → Account → Verified account → Apply. Submit empty, then type a link without https://, then send a valid application.
- gap-cov-13: demo21 in the app: Profile → Settings → Account.

### Evidence

![UI-151 evidence 1: account.png](img/UI-151-1.webp)

_8 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Strict client validation copies the server rule without normalising the input. The design has two different limits.

- `apps/mobile/lib/features/verification/verification_form.dart:17`
- `apps/mobile/lib/features/verification/verification_form.dart:21`
- `apps/web/src/features/identity/VerificationForm.tsx:17`
- `apps/mobile/lib/features/verification/verified_entry_row.dart:69`

### Fix

Prefix 'https://' when the trimmed input has no scheme (both clients) before validating. Decide one description limit, record it in copy.md and the design, and align them. Add the status pill and 'Back to settings'.

Co-owners to involve: eemreyazc.

---

<a id="ui-152"></a>

## UI-152 · low · A new invite code says 'Valid for 6 more days' in the app and a numeric US date on web

- **Area:** social · **Owner:** `tahacali` · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** M-CHAT-05, W-CHAT-04
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-19; code code-social-34

### Observed

chat_data.dart validFor (134-141) uses Duration.inDays, which rounds 6 d 23 h down to 6. The web shows `until {new Date(expires_at).toLocaleDateString()}` (RoomInfo.tsx:495), a locale numeric date.

Seen by walkers:

- mobile-discovery-social-19 (mobile; phone 390x844): A brand-new invite code says 'Valid for 6 more days' next to 'Codes last 7 days'

Native check (Android 15 emulator): reproduced. A new code shows 'Valid for 6 more days' under 'Codes last 7 days.'

### Expected

'Valid for 7 more days', matching 'Codes last 7 days', and the same wording on both platforms.

### Steps

- mobile-discovery-social-19: demo14 → own room → Invite people → New code.

### Evidence

![UI-152 evidence 1: p-invites-1.png](img/UI-152-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Floor rounding, and two separate formatters.

- `apps/mobile/lib/features/chat/chat_data.dart:139`
- `apps/web/src/features/chat/RoomInfo.tsx:495`

### Fix

days = (left.inHours + 23) ~/ 24 (round up). Use the same 'Valid for N more days' helper on the web.

---

<a id="ui-153"></a>

## UI-153 · low · 1:1 conversations reuse room wording and label every incoming bubble with the sender

- **Area:** social · **Owner:** `tahacali` (with itu-itis23-ciftcia22) · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** M-CHAT-09, W-CHAT-06, M-CHAT-10, W-NIGHT-03, M-NIGHT-01, M-NIGHT-02, M-NIGHT-03, W-NIGHT-01
- **Viewports:** phone 390x844, desktop 1440, phone 390 (app), Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-21, gap-scen-04; code code-social-35

### Observed

room_screen.dart:969 shows 'Say hello, or plan a Movie Night for the room.' for every kind. Bubbles add ChatUserName for every non-mine message (1264-1273), with no grouping or direct check. The web does the same (Timeline.tsx:428-430).

Pass 2 (gap-scen-04) found the same room wording in the Movie Night for two flow: the web form is the plain 'New Movie Night' page with 'The group gets film suggestions; everyone can vote until voting closes.' (CreateMovieNightPage.tsx:104); the app form says 'We suggest up to 5 films for this group…' (create_night_screen.dart:118) with no lock line; every candidate is 'Suggested for the group' (MovieNightPage.tsx:171, movie_night_screen.dart:397, swipe_voting_screen.dart:130); the partner's notification says 'A new Movie Night was planned in your room' (notification/src/domain.rs:177). Only the app's New… sheet says 'Just you and demo20'. Design W-NIGHT-03.movie-night-for-two / M-NIGHT-02.for-two draw a 'WITH {NAME}' eyebrow, 'Movie night with {name}' placeholder and 'Only you and {name} can see and join this Movie Night.'

Seen by walkers:

- mobile-discovery-social-21 (mobile; phone 390x844): Private conversation reuses room wording and room bubbles
- gap-scen-04 (pass 2; both; desktop 1440, phone 390 (app)): Movie Night for two is built as a group night: no 'with {name}' or 'only you two' line, group/room wording throughout

Native check (Android 15 emulator): reproduced. Native walker 1: The 1:1 conversation labels every incoming bubble 'demo22'. Native walker 2: The empty 1:1 conversation says 'Say hello, or plan a Movie Night for the room.'; every incoming bubble carries the sender name 'demo24'.

### Expected

Conversation wording ('Say hello to {name}'), and no per-bubble name in a 1:1. Name and time once per group in rooms (design M-CHAT-01 F2).

### Steps

- mobile-discovery-social-21: Open the demo14↔demo15 conversation before and after the first message.
- gap-scen-04: gsc_bora and demo20 are matched: Message > Nights and events > New Movie Night (web); gsc_ayla in the app: conversation > New… > New Movie Night; create the night; the partner opens notifications.

### Evidence

![UI-153 evidence 1: s1-w-bora-new-night-for-two.png](img/UI-153-1.webp)

_10 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

One timeline for both room kinds, with no kind-specific copy.

- `apps/mobile/lib/features/chat/room_screen.dart:969`
- `apps/mobile/lib/features/chat/room_screen.dart:1264`
- `apps/web/src/features/chat/Timeline.tsx:428`

Pass 2: the screenings create forms and candidate labels do not know the room kind; the notification text is fixed.

- `apps/web/src/features/screenings/CreateMovieNightPage.tsx:104`
- `apps/mobile/lib/features/screenings/create_night_screen.dart:118`
- `apps/web/src/features/screenings/MovieNightPage.tsx:171`
- `crates/notification/src/domain.rs:177`

### Fix

Branch the empty text on RoomKind.direct, and hide the author label when direct or when the previous message has the same author.

Pass 2: pass the room kind and the other user to the create forms (web and app) and render the for-two variant from the design (eyebrow, placeholder, lock line); label candidates 'Suggested for you two' in a direct room; name the partner in the notification (with UI-103).

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-154"></a>

## UI-154 · low · New… opens from the app bar, not the composer '+', and its sheet has no bottom padding

- **Area:** social · **Owner:** `tahacali` (with itu-itis23-ciftcia22) · **Platform:** mobile · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** M-NIGHT-01, M-CHAT-10, M-NIGHT-03
- **Viewports:** phone 390x844, smallphone 360x740, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-16; code code-social-36

### Observed

room_screen.dart:869-877 puts the ⊕ in the AppBar actions, and the composer has no '+'. The sheet (798-852) has the title 'New…' but relies on SafeArea for bottom space, which is 0 on devices without a home indicator, so the last ListTile sits on the screen edge. The Change time sheet (screenings) has no title.

Seen by walkers:

- mobile-screenings-nav-16 (mobile; phone 390x844, smallphone 360x740): New… lives in the room app bar instead of the composer '+'; sheets lack titles and bottom padding

Native check (Android 15 emulator): reproduced. 'New…' is the ⊕ in the app bar, not on the composer; the sheet's last item ends at 2337 px, right on the gesture bar, with no bottom padding.

### Expected

design/mobile/night-events.dc.html A1/B1: the + in the composer opens a titled sheet with a handle and bottom padding.

### Steps

- mobile-screenings-nav-16: Room > ⊕ New…; night detail (creator) > Change time.

### Evidence

![UI-154 evidence 1: p-night01-menu.png](img/UI-154-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The entry was placed where it was easy to add, and the sheet lacks explicit padding.

- `apps/mobile/lib/features/chat/room_screen.dart:869`
- `apps/mobile/lib/features/chat/room_screen.dart:803`

### Fix

Add a '+' IconButton to Composer that calls _newPlan. Add EdgeInsets.only(bottom: SolarisSpacing.s4) inside the SafeArea of both sheets, and give Change time a title and Cancel.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-155"></a>

## UI-155 · low · Verification 'Sent' dates are formatted in UTC, a day early for Istanbul evenings

- **Area:** social · **Owner:** `Ysk18` (with eemreyazc) · **Platform:** mobile · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-VERIFIED-04, M-ACCOUNT-01
- **Viewports:** phone 390x844
- **Sources:** walks mobile-discovery-social-18; code code-identity-34

### Observed

shortDate() calls `time.toUtc()` before taking day, month and year.

Seen by walkers:

- mobile-discovery-social-18 (mobile; phone 390x844): Verification 'Sent' date uses UTC: an application sent at 01:15 on 15 Dec (Istanbul) shows '14 Dec 2026'

Native check (Android 15 emulator): could not be checked. Needs an application sent between 00:00 and 03:00 Istanbul time; the walk ran 05:50–06:35.

### Expected

Local dates, as everywhere else (room_screen uses toLocal()).

### Steps

- mobile-discovery-social-18: Send a verification application between 00:00 and 03:00 Istanbul time and look at the status and the Account row.

### Evidence

![UI-155 evidence 1: p14-vstatus.png](img/UI-155-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/mobile/lib/features/verification/verification_parts.dart:56-59.

- `apps/mobile/lib/features/verification/verification_parts.dart:57`

### Fix

Use `time.toLocal()`. Add a unit test with a 22:30Z timestamp and TZ=Europe/Istanbul.

Co-owners to involve: eemreyazc.

---

<a id="ui-156"></a>

## UI-156 · medium · A declined match request stays 'Request sent' after the pair matches, and the same person shows under both Received and Sent

- **Area:** social · **Owner:** `Ysk18` · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02, M-TWINS-02
- **Viewports:** desktop 1440
- **Sources:** walks gap-scen-01

### Observed

gsc_bora sent demo20 a request and demo20 declined it. demo20 then sent gsc_bora a request. gsc_bora's Requests tab listed demo20 twice: under Received (Accept/Decline) and under Sent ('Request sent'). After gsc_bora accepted, the Matches tab showed demo20, but Sent still listed 'demo20 · Sent Dec 15 · Request sent', and that pill still opens Withdraw for someone already matched. GET /api/matches/requests still returns the declined request in `sent` after the match, so the app is affected too.

Seen by walkers:

- gap-scen-01 (pass 2; both; desktop 1440): A declined match request stays 'Request sent' after the pair matches, and the same person shows under both Received and Sent

Native check (Android 15 emulator): could not be checked. Needs a decline/re-request cycle between two of the walker's accounts; demo23 and demo24 were already matched (used for UI-028).

### Expected

Once two users are matched, neither side shows a pending sent or received request, and a person is never in Received and Sent at once (W-TWINS-02 .requests-desktop / .matched-desktop). The decline can stay hidden from the sender (SEC-REC-03), but it must go when the other user's request or a match replaces it.

### Steps

- gap-scen-01: 1) gsc_bora sends demo20 a request (web). 2) demo20 declines it. 3) demo20 sends gsc_bora a request. 4) gsc_bora opens Film twins > Requests. 5) gsc_bora accepts.

### Evidence

![UI-156 evidence 1: s1-w-bora-requests-both-directions.png](img/UI-156-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

`sent_requests` (crates/recommender/src/store.rs:267-283) lists every row of the requester that is not withdrawn and was declined less than DECLINED_REQUEST_RETRY_DAYS ago, to hide the decline from the sender. It never checks `recommender.matches` or a request in the other direction. `request_or_match` only matches at once against a _pending_ reverse request, so demo20's request becomes a new pending row, and `approve_request` (store.rs:309-321) deletes only that row and inserts the match; gsc_bora's declined row stays and keeps showing as sent.

- `crates/recommender/src/store.rs:267`
- `crates/recommender/src/store.rs:309`
- `crates/recommender/src/store.rs:59`

### Fix

In `approve_request` and in `request_or_match` (when the target sends back), delete the opposite declined row under the pair lock; and filter matched pairs out of `sent_requests`/incoming in SQL as a guard. Add `#[sqlx::test]` cases: decline → reverse request → approve leaves no sent row. Record the behaviour in docs/recommender-design-choices.md (product owner decision, SEC-REC-03 keeps the decline hidden until then).

---

<a id="ui-157"></a>

## UI-157 · medium · Accepting or declining a match request leaves its 'Match request from X' notification unread, so the bell keeps counting

- **Area:** social · **Owner:** `tahacali` (with Ysk18) · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-NOTIF-01, W-NOTIF-02, M-NOTIF-01, W-TWINS-02, M-TWINS-02
- **Viewports:** desktop 1440, phone 390 (app), Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks gap-scen-02

### Observed

Handling a request on the Requests tab does not touch its notification. demo20's bell still showed 'Match request from gsc_bora · Unread' after declining it, and again after the two were matched. gsc_bora's bell kept 'Match request from demo20 · Unread' after accepting. Clicking the row only goes to /twins?tab=requests, which is now empty. In the app demo20 had 7 unread, including the request already declined.

Seen by walkers:

- gap-scen-02 (pass 2; both; desktop 1440, phone 390 (app)): Accepting or declining a match request leaves its 'Match request from X' notification unread, so the bell keeps counting

Native check (Android 15 emulator): reproduced. Native walker 1: After matching, 'Match request from demo22' is still listed as unread. Native walker 2: demo24 opened the request through the notification, which marks it read, so accept-from-tab alone could not be isolated.

### Expected

Answering a request (accept or decline) marks its match_requested notification read, or removes it the way withdrawing does (#136). A notification never points at a request that no longer exists.

### Steps

- gap-scen-02: 1) gsc_bora requests demo20. 2) demo20 declines on the Requests tab (web). 3) Open the bell. 4) In another pair, accept a request from the Requests tab and open the bell. 5) Open Notifications in the app as demo20.

### Evidence

![UI-157 evidence 1: s1-w-demo20-bell-after-decline.png](img/UI-157-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The notification handler (crates/notification/src/service.rs:113-123) takes back the target's notice only on `MatchRequestWithdrawn`. On `MatchApproved {a, b}` it only notifies `a`; `b`'s unread `match_requested` notice about `a` stays. A decline publishes no event at all (recommender `decline`, crates/recommender/src/service/matches.rs:243; by design so the requester never learns of it), so notification never hears of it.

- `crates/notification/src/service.rs:119`
- `crates/recommender/src/service/matches.rs:243`
- `crates/kernel/src/events.rs:43`

### Fix

On `MatchApproved`, mark `b`'s unread match_requested notice from `a` read (a store call next to `delete_unread_match_request`) and send notification.read. For a decline, either add a `MatchRequestDeclined` DomainEvent consumed only by notification (a new variant is allowed without an ADR, ADR 0016; it must not reach the requester), or let the clients mark the notice read when they act on it. Add a `#[sqlx::test]` per path.

Co-owners to involve: Ysk18.

---

<a id="ui-158"></a>

## UI-158 · medium · The verified intro promises 'Your account type on your cinema, like "Film club"', but no cinema shows it (not in the design, the API or either app)

- **Area:** social · **Owner:** `Ysk18` (with cigdemahmet27, eemreyazc) · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-VERIFIED-01, M-VERIFIED-02, W-PROFILE-01, M-PROFILE-01, M-PROFILE-02
- **Viewports:** desktop 1440, phone 390, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks gap-scen-03

### Observed

After gsc_doga was approved as a Film club, her cinema (own and visited, web and app) shows only the blue tick after @gsc_doga. The account type appears nowhere outside Settings > Verified account, while the 'What it unlocks' list on both platforms still promises it.

Seen by walkers:

- gap-scen-03 (pass 2; both; desktop 1440, phone 390): The verified intro promises 'Your account type on your cinema, like "Film club"', but no cinema shows it (not in the design, the API or either app)

Native check (Android 15 emulator): partly reproduced. The intro still promises 'Your account type on your cinema, like "Film club"'; a verified user's cinema could not be reached natively to confirm it is missing.

### Expected

Either show the account type on a verified cinema (for example 'Film club' next to the tick in the lobby header), with the field in the lobby API and drawn in design/, or remove the promise from the intro on both platforms and in design/.

### Steps

- gap-scen-03: 1) gsc_doga applies as Film club. 2) admin approves. 3) Open /u/gsc_doga (own and visited) on web, and the Profile tab in the app.

### Evidence

![UI-158 evidence 1: s3-w-doga-cinema-verified.png](img/UI-158-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

`LobbyDto` (crates/profile/src/http.rs:621-639) has only `verified: bool`, no account type, and the cinema artboards do not draw one. The promise is in apps/web/src/features/identity/VerifiedAccountPage.tsx:133, apps/mobile/lib/features/verification/verified_screen.dart:155 and design/mobile/verified.dc.html:262. UI-100 needs the same field for the tick tooltip.

- `crates/profile/src/http.rs:621`
- `apps/web/src/features/identity/VerifiedAccountPage.tsx:133`
- `apps/mobile/lib/features/verification/verified_screen.dart:155`
- `design/mobile/verified.dc.html:262`

### Fix

Decide with the identity and profile owners. Either add `account_type` (verified users only, from identity's VerificationService, which the profile service already holds) to LobbyDto, draw it in W-PROFILE-01/M-PROFILE-01 .verified-cinema-profile and render it in both clients (contract change: owner review), or drop the bullet from both intros and design/.

Co-owners to involve: cigdemahmet27, eemreyazc.

---

<a id="ui-163"></a>

## UI-163 · low · The member who inherits a room when the owner leaves is never told

- **Area:** social · **Owner:** `tahacali` · **Platform:** both · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** M-CHAT-07, W-CHAT-05, M-NOTIF-01, W-NOTIF-02
- **Viewports:** phone 390 (app), Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks gap-scen-10

### Observed

demo24 left a room and the sheet said 'gsc_emir will become the owner'. gsc_emir got no notification about it (the only new item was an unrelated Movie Night notice) and found out only by opening Room info ('You own this room'). design/, copy.md and NotificationKind have no such notification.

Seen by walkers:

- gap-scen-10 (pass 2; both; phone 390 (app)): The member who inherits a room when the owner leaves is never told

Native check (Android 15 emulator): reproduced. The leave sheet tells demo24 'demo23 will become the owner…'; when demo23 opened the app afterwards there was no notification or banner about owning the room.

### Expected

The new owner gets a notification ('You're now the owner of {room}') and, ideally, the room shows a system line. This needs a design and copy.md addition first.

### Steps

- gap-scen-10: 1) demo24 owns a room with gsc_emir and others. 2) demo24 leaves; the sheet names gsc_emir as the next owner. 3) gsc_emir opens the app.

### Evidence

![UI-163 evidence 1: s5-m-demo24-owner-leaving.png](img/UI-163-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Leaving (crates/chat/src/service/rooms.rs:316-368) picks the next owner with `domain::next_owner` but publishes only `RoomMemberLeft` and `RoomClosed`; no event names the new owner, and notification has no kind for it (crates/notification/src/domain.rs, compare RoomModerator).

- `crates/chat/src/service/rooms.rs:336`
- `crates/chat/src/service/rooms.rs:366`

### Fix

Draw the row in design/ and copy.md, then publish an ownership event (e.g. `RoomOwnerChanged {room, owner}`, a new DomainEvent variant) after commit and add a `room_owner` notification kind, idempotent like the others.

---

<a id="ui-164"></a>

## UI-164 · low · A user removed while in the room keeps a stale info pane (themselves listed, '4 members', Leave room, Report room), and the text differs from copy.md

- **Area:** social · **Owner:** `tahacali` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-CHAT-07, W-CHAT-05
- **Viewports:** desktop 1440
- **Sources:** walks gap-scen-11

### Observed

The live update works: a toast says 'You were removed from a room' and the composer becomes 'You're no longer a member of this room.' But the right pane still lists 'gsc_bora (you)', says 'Private room · 4 members', and offers 'Leave room' and 'Report room'. The left list already says 'You're not in any room yet.'

Seen by walkers:

- gap-scen-11 (pass 2; web; desktop 1440): A user removed while in the room keeps a stale info pane (themselves listed, '4 members', Leave room, Report room), and the text differs from copy.md

### Expected

copy.md W-CHAT-07 Info: 'You were removed from this room. It will disappear from your list when you leave this page.' The info pane drops member actions and Leave for a room the user no longer belongs to.

### Steps

- gap-scen-11: 1) gsc_bora has the private room open on web. 2) The owner removes gsc_bora. 3) gsc_bora looks at the open room.

### Evidence

![UI-164 evidence 1: s5-w-bora-after-removed-send.png](img/UI-164-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

RoomPane keeps `ended` only to hide the plans link (apps/web/src/features/chat/RoomPane.tsx:49-53, 88); the info aside and `RoomInfo` are rendered regardless (RoomPane.tsx:116-130), with the members loaded before the removal. The live removal arrives as `chat.member_left` for the viewer and is mapped to 'left' (Timeline.tsx:167-168), so the composer shows the 'left on another device' text instead of the removed one (Timeline.tsx:50, copy.md:185).

- `apps/web/src/features/chat/RoomPane.tsx:116`
- `apps/web/src/features/chat/Timeline.tsx:167`
- `design/copy.md:185`

### Fix

Pass `ended` to RoomInfo and render a read-only state (no members actions, no Leave, no Report) once the room ended. Tell removal from leaving in the frame (or handle the removal frame separately) and use the copy.md W-CHAT-07 text. Add a Vitest case to RoomsPage.live.test.tsx.

---

<a id="ui-165"></a>

## UI-165 · low · On web, 'Apply again' drops the Not approved / Tick removed card, so the reason disappears while the user rewrites the form

- **Area:** social · **Owner:** `Ysk18` (with eemreyazc) · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-VERIFIED-02, W-VERIFIED-03
- **Viewports:** phone 390, desktop 1440
- **Sources:** walks gap-scen-12

### Observed

After a rejection with a note (or a revoked tick with a reason), 'Apply again' opens the form with the last answers filled in, but the status card with the reason is gone, so the user cannot see what to fix. The app (M-VERIFIED-03) keeps the card above the form.

Seen by walkers:

- gap-scen-12 (pass 2; web; phone 390, desktop 1440): On web, 'Apply again' drops the Not approved / Tick removed card, so the reason disappears while the user rewrites the form

### Expected

W-VERIFIED-02.reapply-after-rejection: 'Apply again opens the form with the Rejected card above it and the last answers filled in'.

### Steps

- gap-scen-12: 1) admin rejects gsc_doga's application with a note (or revokes the tick with a reason). 2) gsc_doga opens Settings > Verified account on web and clicks 'Apply again'.

### Evidence

![UI-165 evidence 1: s3-w-doga-apply-again-form-phone.png](img/UI-165-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

VerifiedAccountPage renders either the form (`formOpen`) or `Status` (which holds `StatusCard`), never both (apps/web/src/features/identity/VerifiedAccountPage.tsx:57-69, 153-175).

- `apps/web/src/features/identity/VerifiedAccountPage.tsx:57`
- `apps/web/src/features/identity/VerifiedAccountPage.tsx:160`

### Fix

When `formOpen && loaded.app !== null`, render `<StatusCard app={loaded.app} />` above `VerificationForm`. Add a Vitest case for the reapply state.

Co-owners to involve: eemreyazc.

---

<a id="ui-168"></a>

## UI-168 · low · Users with a 1–4% match are listed as film twins with the same prominent 'Send request'

- **Area:** social · **Owner:** `Ysk18` · **Platform:** both · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** W-TWINS-02, M-TWINS-02
- **Viewports:** desktop 1440, phone 390 (app), Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks gap-scen-15

### Observed

The twin list runs from 100 MATCH down to demo08 '4 MATCH', demo18 '3 MATCH' and demo03 '1 MATCH', each with 'No shared favorites yet' and the same red 'Send request' as the top twins.

Seen by walkers:

- gap-scen-15 (pass 2; both; desktop 1440, phone 390 (app)): Users with a 1–4% match are listed as film twins with the same prominent 'Send request'

Native check (Android 15 emulator): reproduced. ada is listed for demo24 at 6% ('No shared favorites yet') and for demo23 at 18%, with the same red 'Send request' as 90% twins.

### Expected

A twin list should mean taste overlap: hide very low matches, or group them as 'Other people' with a quieter action, so a 1% match is not presented as a film twin.

### Steps

- gap-scen-15: Open Film twins as demo20 (web) or gsc_ayla (app).

### Evidence

![UI-168 evidence 1: s1-w-demo20-twins-desktop.png](img/UI-168-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Documented choice: MIN_TWIN_SCORE = 0.005 (crates/recommender/src/domain/thresholds.rs:26, applied in taste.rs:497) only drops scores that would round to 0 % (docs/recommender-design-choices.md row for MIN_TWIN_SCORE, choice 66). Not a code defect; a product decision.

- `crates/recommender/src/domain/thresholds.rs:26`
- `crates/recommender/src/domain/taste.rs:497`

### Fix

Product owner decision: a minimum displayed match (for example 20 %) or a separate low-match section with a quieter action; record it as a new choice in docs/recommender-design-choices.md and draw it in W-TWINS-02/M-TWINS-02.

---

<a id="ui-175"></a>

## UI-175 · low · App report sheet for a message names only the room, not whose message is reported

- **Area:** social · **Owner:** `tahacali` (with eemreyazc) · **Platform:** mobile · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** M-SAFETY-02, M-SAFETY-01
- **Viewports:** phone 390, smallphone 360, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks gap-cov-16

### Observed

Long-press demo22's message → Report message opens a sheet titled 'Report message' with the subtitle 'In Gap coverage room'. There is no author or excerpt; 'Also block `demo22`' on the Thanks step is the first time the author is named. The rest of the flow (reasons, Sending, Thanks, Also block → M-SAFETY-01) matches the design.

Seen by walkers:

- gap-cov-16 (pass 2; mobile; phone 390, smallphone 360): App report sheet for a message names only the room, not whose message is reported

Native check (Android 15 emulator): reproduced. Long-press demo24's message → Report message: the sheet is titled only 'Report message', naming neither author nor conversation.

### Expected

M-SAFETY-02 names the target the way the design does ('Review by `mertkareler` on Past Lives'), e.g. 'Message by `demo22` in Gap coverage room'.

### Steps

- gap-cov-16: demo21 in the app: Rooms → Gap coverage room → long-press demo22's message → Report message.

### Evidence

![UI-175 evidence 1: report-sheet.png](img/UI-175-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

room_screen.dart `_report` (apps/mobile/lib/features/chat/room_screen.dart:622-631) builds the subtitle as 'In {room}' and passes the author only for the block step.

- `apps/mobile/lib/features/chat/room_screen.dart:628`

### Fix

Use 'Message by @{author} in {room}' (and 'Message by @{author}' in a conversation) as the subtitle; add the template to copy.md.

Co-owners to involve: eemreyazc.

---

<a id="ui-178"></a>

## UI-178 · high · App chat has no offline state, and a dropped connection is not noticed: no 'Reconnecting…', and messages sent meanwhile stay missing until the app is reopened

- **Area:** social · **Owner:** `tahacali` · **Platform:** mobile · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-CHAT-10, M-CHAT-09
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-02

### Observed

With Wi-Fi and mobile data off for about 3 minutes, the open conversation looked fully online: no 'You're offline' bar and no 'Reconnecting…'. Only a message sent from the phone got 'Not sent. Retry' (Retry works). After the network came back there was no 'Back online' line; new live messages arrived again, but the message demo22 sent during the outage stayed missing from the timeline, a gap with no hint. It appeared only after the app was backgrounded and reopened (resync on resume).

Code: room_screen.dart builds only 'Reconnecting…' (899-900), gated on LiveState.waiting/connecting (141-147), and 'Back online, N new' (400-402); M-CHAT-10.offline is not built and nothing listens to connectivity. LiveConnection learns about a drop only from the socket stream's onDone (live_connection.dart:226-230), which depends on dart:io's ping timeout (livePingEvery 30 s, 298-302). Here onDone never fired: the TCP connection survived the outage, so the socket was never reopened and onLiveResync (the REST reload that fetches missed messages, 235-237) never ran.

Seen by walkers:

- native1-02 (native; Pixel 7 Android 15): Losing the network in a conversation shows no offline or reconnecting state, and messages sent during the outage never appear after the network returns

### Expected

M-CHAT-10.offline ('You're offline. New messages will load when you're back.', composing still works), .reconnecting and .back-online-12-new ('Back online · N new' with the missed messages loaded). apps/mobile/CLAUDE.md: the connection reopens and onLiveResync reloads over REST after a drop. The web counterpart is UI-102.

### Steps

- native1-02: As demo21 open the private conversation with demo22. adb shell svc wifi disable; svc data disable; wait about 3 min. Meanwhile demo22 sends 'Do you get this while offline?' (POST /api/rooms/{id}/messages). Re-enable Wi-Fi and data and wait 60 s; demo22 sends another message. Finally background the app and reopen it.

### Evidence

![UI-178 evidence 1: 25-offline.png](img/UI-178-1.webp)

![UI-178 evidence 2: 26-offline-send.png](img/UI-178-2.webp)

![UI-178 evidence 3: 29-after-reenable.png](img/UI-178-3.webp)

### Cause

Connection loss is inferred only from the socket closing, and the offline state of the design was not built.

- `apps/mobile/lib/features/chat/room_screen.dart:141`
- `apps/mobile/lib/features/chat/room_screen.dart:899`
- `apps/mobile/lib/core/live/live_connection.dart:226`
- `apps/mobile/lib/core/live/live_connection.dart:298`

### Fix

Add connectivity_plus (or treat a failed REST call / missing pong as a drop): on 'no network' show the M-CHAT-10.offline bar, and on 'network back' close the socket at once and reopen it (LiveConnection.restart()), which runs onLiveResync. Also resync the open room after any reconnect and on network-change events, and add an app-level watchdog: if no frame or pong arrived for 2 × livePingEvery, drop and reopen. Widget-test the offline bar with a fake connectivity stream and LiveConnection with a socket that never closes.

---

<a id="ui-182"></a>

## UI-182 · medium · Film twins never updates live: an incoming request still shows 'Send request', and a withdrawn one keeps Accept/Decline and fails with 'This person isn't available.'

- **Area:** social · **Owner:** `Ysk18` (with tahacali) · **Platform:** mobile · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-TWINS-02
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-07

### Observed

(a) demo22 withdrew their pending request while demo21 had Film twins open: the row kept Accept/Decline and 'Requests, 1 waiting'; tapping Accept showed 'This person isn't available.' (wrong: the person exists, the request was withdrawn), and the row's buttons jumped sideways. (b) demo22 sent a request: the banner 'Match request from demo22' appeared, but the open list still offered 'Send request' to demo22 and the Requests tab got no badge until the screen was reopened.

Code: twins_screen.dart does not mix in LiveUpdates (only rooms, room, notifications, Movie Night and Film Event screens do). relation_button.dart maps every not_found to "This person isn't available." (111, 130), and the API answers not_found for a request that no longer exists.

Seen by walkers:

- native1-07 (native; Pixel 7 Android 15): Film twins never updates live: an incoming request still shows 'Send request', and a withdrawn one keeps Accept/Decline and fails with 'This person isn't available.'

### Expected

M-TWINS-02 reflects request, withdraw and match events while open. A request that is gone says so ('This request was withdrawn.') and the row returns to 'Send request'.

### Steps

- native1-07: As demo21 open Film twins. (a) demo22 withdraws their pending request (DELETE /api/matches/requests/{demo21}); demo21 taps Accept. (b) Reopen Film twins; demo22 sends a request; wait 7 s.

### Evidence

![UI-182 evidence 1: 19-accept-withdrawn.png](img/UI-182-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The twins screen has no live subscription, and the error mapping cannot tell a vanished request from a hidden person.

- `apps/mobile/lib/features/twins/twins_screen.dart`
- `apps/mobile/lib/features/twins/relation_button.dart:111`
- `apps/mobile/lib/features/twins/relation_button.dart:130`
- `apps/mobile/lib/app/live_updates.dart:9`

### Fix

Mix LiveUpdates into the twins screen state: reload twins and requests on match frames (request, withdraw, accept, decline) and in onLiveResync. On Accept/Decline not_found, reload the row and show 'This request was withdrawn.' (add to copy.md). Keep the button row width fixed while busy. Widget test with a fake live frame.

Co-owners to involve: tahacali.

---

<a id="ui-183"></a>

## UI-183 · medium · The 'New message from X' banner pops up inside the open conversation with X and covers its header (back, name, ⋯) for 5 s on every message

- **Area:** social · **Owner:** `tahacali` · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-NOTIF-02, M-CHAT-09
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-08

### Observed

With the demo22 conversation open, each message from demo22 appears in the timeline and at the same moment the M-NOTIF-02 banner 'New message from demo22 · Now · tap to open' slides over the conversation header, hiding the back arrow, title and More menu for about 5 s. The notification also counts on the bell (see UI-091 for it staying unread).

Code: NotificationBanner._arrived (notification_banner.dart:54-61) shows every arrival from NotificationCenter; the center suppresses banners only while the notification center itself is open (notification_center.dart:54). Nothing knows which room is on screen.

Seen by walkers:

- native1-08 (native; Pixel 7 Android 15): The 'New message from X' banner pops up inside the conversation with X and covers its header (back, name, ⋯) for 5 s

### Expected

No banner (and no unread notification) for the room or conversation that is open and visible; banners only for other rooms.

### Steps

- native1-08: As demo21 keep the conversation with demo22 open; demo22 sends a message.

### Evidence

![UI-183 evidence 1: 24-conv-live.png](img/UI-183-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Banner arrivals are not filtered by the room on screen.

- `apps/mobile/lib/features/notification/notification_banner.dart:54`
- `apps/mobile/lib/features/notification/notification_center.dart:54`

### Fix

Let RoomScreen register itself as the visible room in NotificationCenter (set on init/resume, cleared on dispose/pause); skip the banner for chat notifications whose target is that room and mark them read at once (which also helps UI-091). Widget test: room open + arrival for it → no banner.

---

<a id="ui-191"></a>

## UI-191 · low · Invite 'Copy' shows two overlapping confirmations on Android 13+, and says 'Code copied' although the whole invite sentence is copied

- **Area:** social · **Owner:** `tahacali` · **Platform:** mobile · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** M-CHAT-05
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-12

### Observed

Room info → Invite codes → Copy: Android 13+ shows its own clipboard preview ('Join "Gap coverage room" on Solaris: open Rooms, cho…') over the app's 'Code copied' toast; the two overlap at the bottom. The clipboard holds the full share sentence, not the code. Share opens the system share sheet correctly.

Code: invites_screen.dart:95-99 copies inviteMessage(...) and then shows 'Code copied' (copy.md M-CHAT-05 toast).

Seen by walkers:

- native1-12 (native; Pixel 7 Android 15): 'Copy' on an invite shows two overlapping confirmations, and 'Code copied' is shown although the whole invite sentence is copied

### Expected

On Android 13+ rely on the system clipboard confirmation; the wording matches what was copied ('Invite copied', or copy only the code).

### Steps

- native1-12: Room info → Invite codes → Copy.

### Evidence

![UI-191 evidence 1: 78-copy.png](img/UI-191-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

App toast shown unconditionally; copy text names the code.

- `apps/mobile/lib/features/chat/invites_screen.dart:95`
- `design/copy.md:178`

### Fix

Skip the toast when Platform.isAndroid && sdkInt >= 33 (device_info_plus) and change the copy to 'Invite copied' in copy.md, the app and the web (W-CHAT-04).

---

<a id="ui-195"></a>

## UI-195 · low · Messages keep trailing line breaks: a text ending in Enter shows an empty line in the bubble

- **Area:** social · **Owner:** `tahacali` · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** M-CHAT-09, M-CHAT-10, W-CHAT-05
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-08

### Observed

A message that ends in a line break (the keyboard's Enter before Send) is stored as is; sender and receiver see an empty line between the text and the time.

Code: the app composer sends _text.text untrimmed (composer.dart:66-68), the web composer sends `text` untrimmed (Composer.tsx:42), and the server keeps 'the message text as written' and rejects only all-whitespace text (crates/chat/src/domain.rs:316-328).

Seen by walkers:

- native2-08 (native; Pixel 7 Android 15): Messages are not trimmed: a trailing line break is sent and shows as an empty line in the bubble

### Expected

Trailing whitespace and line breaks are removed before the message is stored.

### Steps

- native2-08: Conversation → type text, press the keyboard's Enter, then Send.

### Evidence

![UI-195 evidence 1: 44-conv-link.png](img/UI-195-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

No end trimming anywhere.

- `crates/chat/src/domain.rs:318`
- `apps/mobile/lib/features/chat/composer.dart:66`
- `apps/web/src/features/chat/Composer.tsx:42`

### Fix

In chat::domain::message_text return raw.trim_end() (keep leading spaces, which may be intentional), with a domain unit test; optionally trimRight() in both composers for the optimistic bubble.

---
