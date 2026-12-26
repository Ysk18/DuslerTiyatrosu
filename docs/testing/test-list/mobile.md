# Unit tests of the mobile client

Appendix of the [Test Specification](../../TestSpec.md), Section 2.4.2. CMP-02. The 10 screenshot suites (`*_visual_test.dart`, `brand_assets_test.dart`) render pictures for design reviews and run only on request; CI skips them, so they have no ID.

Names and results are those of CI run [51666012844](https://github.com/Ysk18/DuslerTiyatrosu/actions/runs/51666012844) of `main` at `25a66d73` (2026-12-24). A test ID is one test file; it passes when every test that runs in it passes.

### UNIT-02.1 — `apps/mobile/test/app/connection_test.dart` (9)

- `ConnectionMonitor (UI-178) a request that cannot connect is offline; an answer is back online`
- `ConnectionMonitor (UI-178) an error answer from the server still means online`
- `ConnectionMonitor (UI-178) the live connection dropping is "reconnecting" until it opens`
- `ConnectionMonitor (UI-178) a slow request is offline only without the live connection`
- `ConnectionMonitor (UI-178) stopping on purpose (signed out, background) is not offline`
- `ConnectionMonitor (UI-178) the socket opening clears an offline request too`
- `the offline banner on every screen shows when a request fails, says Back online, then goes`
- `the offline banner on every screen a screen can say what came back ("Back online · 3 new")`
- `the offline banner on every screen a screen with OnReconnect loads again when back`

### UNIT-02.2 — `apps/mobile/test/app/data_changes_test.dart` (2)

- `which requests change what`
- `a covered screen hears once, when it is shown again`

### UNIT-02.3 — `apps/mobile/test/app/ios_google_config_test.dart` (1)

- `Info.plist carries the iOS client id, the URL scheme and the server id`

### UNIT-02.4 — `apps/mobile/test/app/live_updates_test.dart` (1)

- `a screen hears frames while it is open, then stops`

### UNIT-02.5 — `apps/mobile/test/app/notification_center_test.dart` (4)

- `notification frames (moved with the NotificationCenter) created and updated carry the notice and the counter`
- `notification frames (moved with the NotificationCenter) read carries one id, or none for all`
- `notification frames (moved with the NotificationCenter) deleted carries the ids that went`
- `notification frames (moved with the NotificationCenter) other areas' frames and unknown shapes are ignored`

### UNIT-02.6 — `apps/mobile/test/app/router_test.dart` (29)

- `shows the launch screen while the session loads`
- `a signed-out user starts at Welcome`
- `a signed-out user cannot open a signed-in screen`
- `a signed-in user lands on Home with the four tabs`
- `the tabs open Search, Rooms and Profile`
- `the bell counts unread and opens the notification center`
- `Profile has Settings in its app bar`
- `system back (UI-179) on another tab goes to Home first, then leaves the app`
- `system back (UI-179) a pushed screen goes back to its tab`
- `system back (UI-179) tapping the current tab returns to its root`
- `the bottom nav hides while the keyboard is open (UI-180)`
- `signing in moves to Home, signing out back to Welcome`
- `a suspended account sees only the suspended screen`
- `restarting while suspended opens the suspended screen (UI-162)`
- `logging in after the session ended returns to the screen (UI-171)`
- `the messages of a session go when it ends`
- `another account that logs in after an expired session starts at Home (the first account is known)`
- `another account that logs in after an expired session starts at Home (the first account was never read)`
- `an expired session lands on Log in`
- `an unknown address shows Not found; Go back leads Home`
- `every screen of the design has its route signed in, each path opens its screen`
- `every screen of the design has its route signed out, the public screens open`
- `every screen of the design has its route ids in links stay one path segment`
- `redirectFor an expired session or logging out everywhere sends to Log in`
- `redirectFor logging out on this phone or a deleted account: Welcome`
- `redirectFor a new Google account chooses a username first`
- `redirectFor after logging in again, back to the remembered screen (UI-171)`
- `redirectFor which screen is remembered for after Log in (UI-171)`
- `redirectFor signed in never sees the public screens or the launch screen`

### UNIT-02.7 — `apps/mobile/test/app/screen_ids_test.dart` (2)

- `every screen id is a mobile design ID and used once`
- `every mobile screen of design/screen-map.md is listed, with its name`

### UNIT-02.8 — `apps/mobile/test/app/shell_badges_test.dart` (3)

- `the Rooms badge is read at start, before the Rooms tab opens`
- `signed out, nothing is asked`
- `a muted room stays out of the Rooms badge (BG-CHAT-12)`

### UNIT-02.9 — `apps/mobile/test/core/api/api_config_test.dart` (7)

- `the API address a release build takes an https address`
- `the API address a release build refuses an http address`
- `the API address a release build refuses an address that is not a URL with a scheme`
- `the API address a release build without an address does not start`
- `the API address a debug build may use plain http, and defaults to the dev proxy`
- `the web address a release build refuses an http web address`
- `the web address without its own address it is the API address`

### UNIT-02.10 — `apps/mobile/test/core/api/api_error_test.dart` (7)

- `reads the error contract of the API`
- `a body outside the contract is an unknown error`
- `no answer at all is a network error`
- `emulators reach the dev proxy on the host`
- `a rate limit carries the wait from Retry-After (seconds)`
- `other errors have no wait`
- `the web address defaults to the API address (one origin behind Caddy)`

### UNIT-02.11 — `apps/mobile/test/core/api/auth_interceptor_test.dart` (19)

- `every request says it comes from the app and carries the access token`
- `without a session no token is sent`
- `a 401 refreshes once, stores the new tokens and retries`
- `parallel 401s share one refresh`
- `a 401 for a token that was already refreshed retries without refreshing`
- `a rejected refresh ends the session and keeps the 401`
- `a refresh answered with a suspension shows the suspended screen`
- `any 403 account_suspended suspends the session`
- `a retried request that gets 401 again is not refreshed twice`
- `a network error during refresh keeps the session`
- `requests sent once (password change, SEC-MOB-06) a 401 is not refreshed and sent again: one wrong password is one attempt`
- `requests sent once (password change, SEC-MOB-06) an access token that expires within a minute is refreshed first`
- `requests sent once (password change, SEC-MOB-06) a rejected refresh before the call ends the session and sends nothing`
- `requests sent once (password change, SEC-MOB-06) a suspension found by that refresh sends nothing either`
- `requests sent once (password change, SEC-MOB-06) a token with more than a minute left is sent as it is`
- `after the session changed a refresh that answers after logOut leaves the store empty`
- `after the session changed a refresh that answers after another login keeps that login's tokens`
- `after the session changed a 401 for a request of an earlier session is not retried`
- `after the session changed a send-once request whose refresh answers after logOut is not sent`

### UNIT-02.12 — `apps/mobile/test/core/api/open_conversation_test.dart` (3)

- `openConversation (UI-028, BG-CHAT-02) an existing conversation (200) answers its room`
- `openConversation (UI-028, BG-CHAT-02) a new conversation (200, created) answers its room too`
- `openConversation (UI-028, BG-CHAT-02) a refusal still fails`

### UNIT-02.13 — `apps/mobile/test/core/api/token_refresher_test.dart` (8)

- `sends the refresh token in the body and returns the new tokens`
- `401 means the session is over`
- `403 account_suspended is reported as AccountSuspended`
- `another 403 is rethrown, not taken as a suspension`
- `429 and server errors are rethrown and keep the session`
- `a network error is rethrown and keeps the session`
- `an answer without a refresh token ends the session (the old one is spent)`
- `with the app client: an expired token is refreshed once and the call retried`

### UNIT-02.14 — `apps/mobile/test/core/live/live_connection_test.dart` (13)

- `opens with a ticket when a screen listens, then resyncs`
- `an HTTPS API gets wss:`
- `frames reach every listener; other text is ignored`
- `it stays 1 s after the last screen stops listening`
- `a lost connection retries after 1 s, doubling up to 60 s`
- `4001: the session ended, Log in says "You've been logged out"`
- `4003: suspended, the suspended screen shows`
- `4008: replaced, it opens again when the app comes back from the background`
- `4008: replaced, a new screen that listens opens it again`
- `the background closes it; coming back opens it and resyncs`
- `signing out closes it; signing in opens it again`
- `signed out: no ticket is asked for`
- `a socket that opens after the stop is closed at once`

### UNIT-02.15 — `apps/mobile/test/core/live/live_socket_io_test.dart` (1)

- `a real socket: the ticket in the URL, frames, and the close code`

### UNIT-02.16 — `apps/mobile/test/core/session/session_controller_test.dart` (26)

- `starts loading until the stored tokens are read`
- `restores a signed-in session from stored tokens`
- `without stored tokens the user is signed out`
- `signing in stores the tokens and tells listeners`
- `signing out forgets the tokens`
- `a suspended account forgets the tokens and stays suspended`
- `a restart while suspended stays suspended (UI-162)`
- `a successful login forgets the suspended marker (UI-162)`
- `tokens are never printed (SEC-MOB-03)`
- `log in (POST /api/auth/login) stores both tokens and keeps the account`
- `log in (POST /api/auth/login) an answer without a refresh token signs nobody in`
- `log in (POST /api/auth/login) wrong credentials (401) leave the user signed out`
- `log in (POST /api/auth/login) a suspended account goes to the suspended screen`
- `log in (POST /api/auth/login) an unverified e-mail is reported, not a session`
- `log in (POST /api/auth/login) a new login forgets why the last session ended`
- `log out sends the refresh token to POST /api/auth/logout and forgets it`
- `log out offline, the phone is still logged out`
- `a session that ends expire() remembers why and the e-mail used`
- `a session that ends end(deleted) forgets the tokens and says why`
- `a session that ends endWith(): an expiry while the call runs is the ending asked for`
- `a session that ends endWith(): a failed call keeps the session`
- `a session that ends endWith(): a failed call after an expiry leaves the session expired`
- `a session that ends an expiry after the session ended keeps the reason`
- `a session that ends clearEnded() forgets the reason once it was shown`
- `updateMe() replaces the account and tells listeners`
- `a suspension forgets why an earlier session ended`

### UNIT-02.17 — `apps/mobile/test/core/test_id_test.dart` (4)

- `a widget test finds the element by its id`
- `device tools see the id as the semantics identifier`
- `ids follow the design ID and a kebab-case element name`
- `a debug build refuses an id that does not follow the convention`

### UNIT-02.18 — `apps/mobile/test/design/button_test.dart` (6)

- `C-BUTTON a tap runs it; it is at least 48 dp high`
- `C-BUTTON disabled: no tap, and the reason under it`
- `C-BUTTON loading shows the verb and ignores taps`
- `C-BUTTON rate limited: counts down, refuses taps, then comes back`
- `C-BUTTON screen readers hear the semantic label`
- `formatWait: m:ss, h:mm:ss past an hour`

### UNIT-02.19 — `apps/mobile/test/design/feedback_test.dart` (18)

- `C-CONFIRMATION the verb answers true, Cancel false; Cancel has the focus`
- `C-CONFIRMATION the verb is the outlined destructive button; Cancel shows no focus ring on touch (RR-020)`
- `C-CONFIRMATION explicit ids keep a screen's existing acceptance ids`
- `C-CONFIRMATION closing it some other way is a no`
- `C-TOAST shows the text and its action`
- `C-TOAST with an action goes after 6 s`
- `C-TOAST from a sheet lies over the sheet and works`
- `a person has one avatar colour whatever name is shown`
- `C-EMPTY-STATE and C-ERROR-STATE offer their one action`
- `C-NOT-FOUND never says why; Go back and Go to Home`
- `C-SPOILER-VEIL hides the text from everyone until shown`
- `C-SKELETON is read once as Loading`
- `C-BANNER is a status the screen reader hears`
- `the inline C-BANNER card has a title, a text and an action`
- `C-DOTTED-BORDER draws around its child, dotted or dashed`
- `C-GOOGLE-BUTTON Google's dark button: named, tappable, quiet while busy`
- `C-RELATION-BUTTON each relation has its action and the acceptance ids`
- `the count and wait texts`

### UNIT-02.20 — `apps/mobile/test/design/images_test.dart` (2)

- `tmdbImage builds the TMDB address at a size, or null without a path`
- `PosterImage: a 2:3 poster that is no link and is silent for screen readers`

### UNIT-02.21 — `apps/mobile/test/design/inputs_test.dart` (13)

- `C-RATING-INPUT a star gives it whole; the same star again gives the half`
- `C-RATING-INPUT a tap anywhere on a star gives that star; the half needs a second tap (RR-022)`
- `C-RATING-INPUT dragging across the stars scrubs in half stars`
- `C-RATING-INPUT device tools see every star by its id`
- `C-RATING-INPUT screen readers get one slider moving by half a star`
- `C-TEXT-FIELD label, error with its id, and the counter near the limit`
- `C-TEXT-FIELD a prefix sits inside the field before the text`
- `C-TEXT-FIELD a hidden label is not drawn but still names the field`
- `C-TEXT-FIELD a password can be shown`
- `C-CHIP and C-SEGMENTED say what is selected`
- `C-COMPOSER Send is off while empty and sends the trimmed text`
- `C-COMPOSER a removed member sees why instead of the field`
- `C-SWIPE-CARD Yes and No are buttons; dragging right is Yes`

### UNIT-02.22 — `apps/mobile/test/design/links_test.dart` (9)

- `links push the target and are named for screen readers FilmLink opens the film`
- `links push the target and are named for screen readers PersonLink opens the person`
- `links push the target and are named for screen readers UserLink opens the user's cinema`
- `links push the target and are named for screen readers a back press returns from the pushed page`
- `C-POSTER-CARD is always a link to the film, read as one phrase`
- `C-POSTER-CARD without a poster it shows the title on stripes`
- `C-POSTER-CARD long press runs the menu, not the link`
- `a ticket with an event opens the event`
- `a user chip opens the cinema and says who it is`

### UNIT-02.23 — `apps/mobile/test/design/motion_test.dart` (5)

- `a pressed button gives way while it is held and springs back`
- `a pressed button gives way for a quick tap too`
- `a pressed button springs back when it stops being usable under the finger`
- `a pressed button stays still when it cannot be used, or under reduced motion`
- `a picture fades in when it arrives; one in memory just stays`

### UNIT-02.24 — `apps/mobile/test/design/narrow_labels_test.dart` (2)

- `"Matches only" stays in whole words when chosen, 360 dp wide (MOB-040)`
- `the first button of an event card is not cut, 360 dp wide (MOB-033)`

### UNIT-02.25 — `apps/mobile/test/design/navigation_test.dart` (9)

- `C-BOTTOM-NAV four tabs with the acceptance ids; a tap selects`
- `C-BOTTOM-NAV the selected tab says so; the Rooms badge is read`
- `C-BELL no badge at 0, the count, 99+ above 99`
- `C-APP-BAR Back is labelled and pops; the title is read as written`
- `C-APP-BAR a tab root has no Back; the brand shows the wordmark`
- `SolarisScaffold (UI-180) the primary button stays above a 300 dp keyboard`
- `SolarisScaffold (UI-180) the focused field scrolls into view above the keyboard`
- `SolarisScaffold (UI-180) extendBehindAppBar lays the body under a transparent bar`
- `SolarisScaffold (UI-180) the screen id is on the root`

### UNIT-02.26 — `apps/mobile/test/design/round2_components_test.dart` (14)

- ``C-CHAT-BUBBLE the text carries `<id>.text`; https links are underlined spans``
- `C-CHAT-BUBBLE the avatar and the name are 48 dp tall targets (RR-086)`
- `C-CHAT-BUBBLE a veiled spoiler keeps its text out of the tree until shown`
- `C-CHAT-BUBBLE the deleted text is the screen's to say`
- `C-TABS underlined tabs: ids, the selected one, a count with words`
- `C-MATCH-BADGE the ring is amber and says MATCH under the number`
- `C-TEXT-FIELD a large code is big mono text (M-CHAT-06)`
- `C-NOTIF-ROW the key part: the name that starts it, else the first sentence`
- `C-BLUE-TICK a tick that explains itself opens M-VERIFIED-05`
- `C-EVENT-CARD a cancelled event with nothing else shows its reason`
- `the date picker starts the week on Monday (en-GB, UI-190)`
- `the date picker for a past day is the drawn sheet (MOB-016) a day closes it; future days are not there to pick`
- `the date picker for a past day is the drawn sheet (MOB-016) Yesterday, and a year alone chooses nothing yet`
- `a toast stands above the composer, also one from the page before (MOB-046)`

### UNIT-02.27 — `apps/mobile/test/design/scaffold_test.dart` (4)

- `a phone uses the whole width`
- `a tablet centres the body at 600 dp; the app bar stays full width (UI-067)`
- `in landscape the body keeps out of the cutout (UI-188)`
- `a toast from the page before stands above the docked button, which stays free to tap (#515)`

### UNIT-02.28 — `apps/mobile/test/features/chat/chat_forms_test.dart` (8)

- `a refused room text names its field (MCB-025) the name, the description, or either`
- `M-CHAT-04 a refused description is not blamed on the name; the name has at most 50 characters (MCB-025, MCB-026)`
- `M-CHAT-04 a status that did not load says nothing about being verified, and Public asks again (MCB-027)`
- `Room info reads the next owner again after Members (MCB-023)`
- `Members: owner, room moderators, members with their number, and a search (MCB-031)`
- `× in Search rooms brings every room back (MCB-032)`
- `the spoiler film picker suggests the room’s films, and says when it found nothing or failed (MCB-028)`
- `a refusal goes with the text it is about (MOB-031)`

### UNIT-02.29 — `apps/mobile/test/features/chat/chat_gaps_test.dart` (29)

- `BG-CHAT-01 profile photos on ChatUser a bubble shows its author's photo (M-CHAT-10, UI-095)`
- `BG-CHAT-01 profile photos on ChatUser member rows show the photo (M-CHAT-08)`
- `BG-CHAT-01 profile photos on ChatUser a conversation row shows the other person's photo (M-CHAT-01)`
- `BG-CHAT-06 the other person of a conversation in RoomDetails the header names them from the room, without the members (M-CHAT-09)`
- `BG-CHAT-04 member join date member rows say since when (M-CHAT-08.on-mert)`
- `BG-CHAT-05 the next owner from the server the owner's leave confirmation names the server's successor (M-CHAT-07.owner-leaving)`
- `BG-CHAT-05 the next owner from the server with members left but no successor, the owner is told the room will be closed (SR-42, #518)`
- `BG-CHAT-05 the next owner from the server a room moderator as successor is named as the longest-standing one (M-CHAT-07.owner-leaving)`
- `BG-CHAT-07 removed users: date and "removed by" each row says when and by whom (M-CHAT-08.removed-users)`
- `BG-CHAT-08 earlier invite codes revoked and expired codes are listed under the active one (M-CHAT-05)`
- `BG-CHAT-08 earlier invite codes no earlier codes (or no answer) leaves the section out`
- `BG-CHAT-10 last message and its time in the room list rows read "{author | You}: {preview}" with the time (M-CHAT-01.rooms-tab, UI-036)`
- `BG-CHAT-10 last message and its time in the room list without last_message a row keeps the room's kind and size`
- `BG-CHAT-12 muting a room's counters a muted room keeps its counter but stays out of the tab total (M-CHAT-01)`
- `BG-CHAT-12 muting a room's counters Mute room in the room's ⋯ menu (M-CHAT-10.room-header)`
- `BG-CHAT-12 muting a room's counters Room info switches Mute counters (M-CHAT-07.owner)`
- `BG-CHAT-11 replies quoting a message Reply in the long-press sheet quotes the message over the composer and sends reply_to (M-CHAT-10.chat-message-long-press)`
- `BG-CHAT-11 replies quoting a message Cancel reply takes the quote away`
- `BG-CHAT-11 replies quoting a message a reply shows its quote as the reader may see it`
- `BG-CHAT-11 replies quoting a message a refused reply keeps the text and drops the quote`
- `BG-CHAT-09 public room preview for a non-member a room link opened without the room shows the server's preview (M-CHAT-03, UI-032)`
- `BG-CHAT-09 public room preview for a non-member a 404 preview (private, closed, unknown) stays Not found`
- `BG-CHAT-13 the new owner after an owner leaves chat.member_left with owner makes me the owner in the open room (M-CHAT-10)`
- `BG-CHAT-13 the new owner after an owner leaves the owner badge moves to the new owner`
- `BG-CHAT-13 the new owner after an owner leaves Room info reads the room again and offers the owner's tools (M-CHAT-07)`
- `chat.room_changed reads the open room again the room shows its new name and my new tools (M-CHAT-10)`
- `chat.room_changed reads the open room again the room reads its messages again (SEC-CHAT-16)`
- `chat.room_changed reads the open room again Members shows who joined (M-CHAT-08)`
- `chat.room_changed reads the open room again Room info shows the new name (M-CHAT-07)`

### UNIT-02.30 — `apps/mobile/test/features/chat/data_test.dart` (1)

- `room tiles use the one initials rule of the app (UI-196)`

### UNIT-02.31 — `apps/mobile/test/features/chat/room_info_test.dart` (12)

- `M-CHAT-07 room info the owner sees Edit, Members, Invite codes, Removed users, Leave and Report`
- `M-CHAT-07 room info a member sees no Edit, Invite codes or Removed users`
- `M-CHAT-07 room info leaving as the owner names the next owner, then goes to Rooms`
- `M-CHAT-07 room info the last member is told the room will be closed`
- `M-CHAT-07 room info a hidden room is Not found`
- `M-CHAT-08 members lists members by role`
- `M-CHAT-08 members the owner removes a member after confirming`
- `M-CHAT-08 members the owner appoints a room moderator`
- `M-CHAT-08 members Message opens the conversation, also when it is new (201, UI-028)`
- `M-CHAT-08 removed users Allow to rejoin takes one off the list`
- `M-CHAT-05 invite codes shows the active code; Copy copies it; New code adds one`
- `M-CHAT-05 invite codes revoking asks first`

### UNIT-02.32 — `apps/mobile/test/features/chat/room_live_test.dart` (16)

- `after a reconnect deletions and spoiler marks that were missed show (MCB-004)`
- `after a reconnect more than one page of messages leaves no gap (MCB-005), and they are read (MCB-017)`
- `quotes follow the message (MCB-009) deleted: every quote and the bar over the composer`
- `quotes follow the message (MCB-009) marked as a spoiler: the quote says Spoiler`
- `blocks coming back from their cinema, their words are gone (MCB-008, M-CHAT-10.back-in-the-room-deniz-gone)`
- `blocks a conversation gone by a block is Not found, not "removed" (MCB-007)`
- `blocks a blocked member’s collapsed message stays collapsed in its menu and after a mark (MCB-029, SR-16)`
- `my words a refused message stays when I am already typing the next (MCB-006)`
- `my words Retry after a timeout does not send a stored message twice (MCB-018)`
- `my words a message written offline waits and goes when I am back (MCB-019, M-CHAT-10.offline)`
- `my words sending goes to the newest message; Jump to latest counts what came (MCB-010)`
- `a new message leaves a card as it is (MCB-011)`
- `a card offers no Delete, which is always refused (MCB-030)`
- `the room itself a member who leaves changes the count (MCB-020)`
- `the room itself a new name and role show after coming back (MCB-021, MCB-022)`
- `the room itself leaving elsewhere is not called removed; a removal is (MCB-024)`

### UNIT-02.33 — `apps/mobile/test/features/chat/room_screen_test.dart` (26)

- `M-CHAT-10 room shows the messages with names and 24-hour times, and marks it read`
- `M-CHAT-10 room a spoiler stays veiled until shown`
- `M-CHAT-10 room the owner sees a blocked member's message collapsed, with its actions (SR-16)`
- `M-CHAT-10 room sending posts the text and shows the message`
- `M-CHAT-10 room a refused message keeps the text and says why`
- `M-CHAT-10 room a refused message leaves a newer draft alone`
- `M-CHAT-10 room a message that cannot reach the server offers Retry`
- `M-CHAT-10 room deleting my message asks first and leaves "You deleted this message"`
- `M-CHAT-10 room a member’s menu on someone else’s message has Report and Block, not Delete`
- `M-CHAT-10 room while the room loads a message that arrives then is shown after`
- `M-CHAT-10 room while the room loads a message the page already has is not doubled`
- `M-CHAT-10 room while the room loads a message deleted then does not come back`
- `M-CHAT-10 room while the room loads a message missed before the connection keeps its place`
- `M-CHAT-10 room while the room loads the connection opening then reads the messages again`
- `M-CHAT-10 room a hidden or missing room is Not found`
- `M-CHAT-10 room a send answered 404 means I was removed`
- `M-CHAT-10 room a new private room asks its owner to invite people`
- `M-CHAT-10 room a member of a room without messages is asked to say hello`
- `M-CHAT-10 room a Movie Night card opens the night`
- `M-CHAT-10 room a Movie Night card is the night's own card (M-NIGHT-08)`
- `M-CHAT-10 room a Film Event card is the event's own card (M-EVENT-03)`
- `M-CHAT-10 room the composer's + opens New… (M-NIGHT-01)`
- `M-CHAT-10 room a 40-character word wraps inside the bubble`
- `M-CHAT-09 private conversation shows the match with the score and its own composer`
- `M-CHAT-09 private conversation a tap on the other's blue tick explains it (M-VERIFIED-05)`
- `M-CHAT-09 private conversation the menu offers View cinema, Report and Block`

### UNIT-02.34 — `apps/mobile/test/features/chat/rooms_screen_test.dart` (24)

- `M-CHAT-01 rooms tab lists my rooms with unread counters; Messages lists conversations`
- `M-CHAT-01 rooms tab signed out, a room link goes to Welcome and nothing is asked`
- `M-CHAT-01 rooms tab a room opens the room screen`
- `M-CHAT-01 rooms tab Create, Join code and Discover open their screens`
- `M-CHAT-01 rooms tab a room joined with a code is listed after Back`
- `M-CHAT-01 rooms tab no rooms yet: the empty state offers Discover rooms`
- `M-CHAT-01 rooms tab only conversations: opens on Messages (UI-148)`
- `M-CHAT-01 rooms tab unread only in conversations: opens on Messages; the user may switch (UI-148)`
- `M-CHAT-01 rooms tab rooms with unread messages: opens on Rooms (UI-148)`
- `M-CHAT-01 rooms tab no conversations: find film twins`
- `M-CHAT-01 rooms tab a long room name without spaces stays on one line`
- `M-CHAT-02 discover and M-CHAT-03 preview lists public rooms; a full one says so`
- `M-CHAT-02 discover and M-CHAT-03 preview asks for page 0 first and the next page after it (RR-002)`
- `M-CHAT-02 discover and M-CHAT-03 preview searching asks the server`
- `M-CHAT-02 discover and M-CHAT-03 preview no results offers Create a room`
- `M-CHAT-02 discover and M-CHAT-03 preview the preview joins the room and opens it with a toast`
- `M-CHAT-02 discover and M-CHAT-03 preview a full room cannot be joined`
- `M-CHAT-04 create a room leaving with a typed name asks first (UI-184)`
- `M-CHAT-04 create a room a private room is created and opens`
- `M-CHAT-04 create a room an unverified account is told public rooms need verification`
- `M-CHAT-04 create a room a refused name says why under the field`
- `M-CHAT-06 join with a code a valid code opens the room`
- `M-CHAT-06 join with a code an invalid code says so`
- `M-CHAT-06 join with a code a full room says so`

### UNIT-02.35 — `apps/mobile/test/features/discovery/coming_soon_screen_test.dart` (11)

- `M-SOON-01 groups films by month with their dates`
- `M-SOON-01 puts the films without a poster in a last group`
- `the bookmark adds the film to the watchlist`
- `the bookmark sits at the poster's top right (RR-088)`
- `a genre with nothing coming says so and Show all resets`
- `genres with nothing coming are not offered (UI-118)`
- `2 columns at 390.0 dp (UI-118)`
- `3 columns at 820.0 dp (UI-118)`
- `the end of the reel and the TMDB credit close the list`
- `a failure offers Try again`
- `the bookmarks come from one call for the page, not one per film (BG-PROF-09, UI-049)`

### UNIT-02.36 — `apps/mobile/test/features/discovery/discovery_fresh_test.dart` (21)

- `marks after a change on another screen (MCA-008) Search`
- `marks after a change on another screen (MCA-008) Person`
- `marks after a change on another screen (MCA-008) Coming soon`
- `M-SEARCH-02 typing while the next page loads does not leave "Load more" loading for good (MCA-011)`
- `M-SEARCH-02 "Nothing for" comes only after a search that found nothing (MCA-022)`
- `M-SEARCH-02 genres that failed say so in the filters and load again (MCA-038)`
- `M-SEARCH-02 the keyboard stays closed after the filters (MOB-017)`
- `Read more is there whenever three lines are too few (MCA-045)`
- `M-SOON-01 the genres are those of the upcoming films, from their own route (MCA-043)`
- `M-SOON-01 a failed next page is not asked again by every scroll (MCA-043), and the month at its edge has no count (MCA-036)`
- `M-SOON-01 a bookmark that is not known says neither (MCA-038); the dates are Turkish for everyone (MCA-034)`
- `M-SOON-01 adding a film says I will be reminded and can be undone (MOB-041)`
- `M-PERSON-01 Share hands over the page on the web (MOB-043)`
- `M-HOME-01 the film of the day and the vote follow the clock (MCA-018, MCA-044)`
- `M-HOME-01 a vote says when it closes, with the date when it is not this week (MOB-008)`
- `M-HOME-01 a ticket a month away names the month (MOB-034)`
- `M-HOME-01 ... a month away`
- `M-HOME-01 a night that goes live says so while Home is open (MOB-047)`
- `M-HOME-01 a part that fails is named, with Try again (MCA-017)`
- `M-HOME-01 For you and Coming soon carry their labels (MOB-007, MCA-048)`
- `M-HOME-01 the match badges of film twins stand in one column (MOB-005)`

### UNIT-02.37 — `apps/mobile/test/features/discovery/film_actions_test.dart` (12)

- `sliding over the stars saves once, where the finger was lifted (MCA-010)`
- `ratings chosen while one is on its way: the server ends on the last one (MCA-010)`
- `a refused rating goes back to the one the server holds, with one message (MCA-010)`
- `after I rate, the average is read again (MCA-009, MOB-013)`
- `clearing the rating of a film I reviewed says so, with Undo (MCA-049)`
- `Load more shows the next reviews, each once (MCA-019)`
- `reviews and my state that fail say so, with Try again (MCA-017)`
- `a film that is not out yet offers only the watchlist (MCA-026)`
- `a saved film says "On watchlist" on the button (MOB-012)`
- `Back stands on its own background: round over the picture, the bar once scrolled (MOB-011)`
- `a block made on a cinema takes the review away here (MCA-001)`
- `a long name has the whole row before the stars (MOB-038)`

### UNIT-02.38 — `apps/mobile/test/features/discovery/film_screen_test.dart` (23)

- `M-FILM-01 shows the film, its facts, people and reviews`
- `Where to watch names my country with Change, and the page follows it (UI-011)`
- `the action row keeps every label and icon at 360.0 (RR-075)`
- `the action row keeps every label and icon at 390.0 (RR-075)`
- `Log opens the diary's Log screen with this film chosen`
- `after Log saves, the film page shows the new state and reviews (RR-021)`
- `Add to list opens the profile area's sheet over the film`
- `the director opens the person page`
- `Rate saves the stars and Watchlist toggles the film`
- `a spoiler review stays veiled until it is shown`
- `my own review links to my diary`
- `without details the basics stay and Try again reloads`
- `an unknown film shows Nothing here`
- `a 40-character title without spaces wraps`
- `backend gaps contract M-FILM-01.upcoming: "Releases in Turkey on 12 Dec 2026" under the title (BG-CAT-01)`
- `backend gaps contract a worldwide date says so; a released film has no banner`
- `backend gaps contract Where to watch: Stream, Rent and Buy groups with TMDB logos (BG-CAT-08)`
- `backend gaps contract "You watched this 2 times, last on 3 Nov 2026" opens the last entry (BG-PROF-08)`
- `backend gaps contract logged without a count says "You watched this"`
- `backend gaps contract the rating distribution shows next to the average (BG-PROF-17)`
- `backend gaps contract an empty distribution (the placeholder) draws no bars`
- `backend gaps contract review cards name the author with the tick, and Block uses the author id (BG-PROF-18)`
- `backend gaps contract a review shows its author's photo, and the initials without a version (#431)`

### UNIT-02.39 — `apps/mobile/test/features/discovery/home_screen_test.dart` (19)

- `M-HOME-01 shows the pick of the day and every section`
- `M-HOME-01.pick · today's pick is another film every day, the same all day`
- `M-HOME-01.pick · today's pick shows director and runtime, and saves to the watchlist`
- `M-HOME-01.pick · today's pick a popular film is not called a pick for me`
- `M-HOME-01.nights · posters a vote shows its first films`
- `M-HOME-01.nights · posters a decided night shows only its film`
- `a ticket has the poster of its film on every day (FR-14.4)`
- `Coming soon leaves out films For you already shows (UI-118)`
- `with few ratings the shelf is Popular with the hint`
- `a new account gets the first steps`
- `the match request card and film twins show photos, else initials (#431)`
- `without a photo the match request card shows the initials`
- `Film twins opens from the app bar`
- `Home reads everything again when shown again (UI-041)`
- `pull to refresh reads every section again (UI-041)`
- `an open vote I have not joined is on Home with Join (RR-087)`
- `a failed For you offers Try again`
- `BG-SCR-01 my Movie Nights across my rooms Home reads GET /api/movie-nights/mine once, in the server's order, named by their rooms (UI-010)`
- `BG-SCR-01 my Movie Nights across my rooms an empty answer (the contract placeholder) falls back to my rooms' nights`

### UNIT-02.40 — `apps/mobile/test/features/discovery/person_screen_test.dart` (6)

- `M-PERSON-01 shows the person, the bio and the films by role`
- `a film row opens the film page`
- `without a biography it says so`
- `an unknown person shows Nothing here`
- `backend gaps contract known for comes first, watched marks and "You've watched 1 of 2 films" (BG-CAT-06, BG-PROF-09)`
- `backend gaps contract without watched films there is no count line`

### UNIT-02.41 — `apps/mobile/test/features/discovery/search_screen_test.dart` (16)

- `M-SEARCH-02 opens with the field, Coming soon and genres`
- `typing shows people and films, each opens its page`
- `no match says so`
- `filters open in the sheet and show as removable chips`
- `the search field has the focus when Search opens (UI-055)`
- `Filters: Clear all beside the title, Show films pinned, no year counters (UI-054, RR-083)`
- `director suggestions stay above the keyboard (UI-186)`
- `actor suggestions stay above the keyboard (UI-186)`
- `the Filters button says how many filters are on (UI-185)`
- `a failed search offers Try again`
- `Coming soon opens from the app bar`
- `backend gaps contract list rows say "2010 · {director}", the count is the total, watched marks come in one call`
- `backend gaps contract a total of 0 (the placeholder) counts what is shown`
- `backend gaps contract several genres send genre_match=any and the sheet says "Show N films" (BG-CAT-03/04)`
- `backend gaps contract the director picker asks for role=director (BG-CAT-05)`
- `backend gaps contract the actor picker asks for role=actor (BG-CAT-05)`

### UNIT-02.42 — `apps/mobile/test/features/identity/account_screens_test.dart` (68)

- `M-SETTINGS-01 Settings hub the Profile tab opens Settings`
- `M-SETTINGS-01 Settings hub rows: Account, Region with the country, Log out`
- `M-SETTINGS-01 Settings hub M-SETTINGS-01.log-out asks first, then returns to Welcome`
- `M-ACCOUNT-01 Account and security shows the e-mail, the username and Change password`
- `M-ACCOUNT-01 Account and security M-ACCOUNT-01.google-only-account: Set a password instead`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row without an application it says Not verified (RR-080)`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row pending: "Sent 13 Nov 2026"`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row approved: "Film club · since 20 Nov 2026"`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row rejected: "You can apply again"`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row revoked: "You can apply again"`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row opens the verified account screen`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row after applying, Back leads from the status to Settings and on to Profile`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row a send that answers under another screen leaves that screen open`
- `M-ACCOUNT-01 Account and security M-VERIFIED-01 Verified account row a failed read leaves the row without a value`
- `M-ACCOUNT-01 Account and security Log out ends this session only, without asking`
- `M-ACCOUNT-01 Account and security M-ACCOUNT-01.log-out-of-all-devices: confirm, then Log in without a banner`
- `M-ACCOUNT-01 Account and security M-ACCOUNT-01.log-out-of-all-devices: an end announced first shows no banner`
- `long texts M-ACCOUNT-01 keeps a long e-mail and Google address on one line`
- `long texts M-ACCOUNT-04 and M-AUTH-03 wrap a long e-mail`
- `M-ACCOUNT-02 Change username saves and shows the new name on the account`
- `M-ACCOUNT-02 Change username Save waits for a new name (UI-058)`
- `M-ACCOUNT-02 Change username an unexpected server error is a banner (UI-130)`
- `M-ACCOUNT-02 Change username a verified account (403 forbidden) is told why it keeps its name (SR-34, #407)`
- `M-ACCOUNT-02 Change username a taken username (409) says so`
- `M-ACCOUNT-03 Change password M-ACCOUNT-03.password-changed: the toast on the account`
- `M-ACCOUNT-03 Change password a wrong current password (401) is shown and the user stays logged in`
- `M-ACCOUNT-03 Change password a session that ended before the call goes to Log in, without a request or a wrong-password message`
- `M-ACCOUNT-03 Change password an empty current password asks for it, without a request`
- `M-ACCOUNT-03 Change password a short new password is caught before any request`
- `M-ACCOUNT-04 Set a password e-mails a link to the account address`
- `Delete account (FR-01.19) confirmed with the password, then Welcome says so`
- `Delete account (FR-01.19) an end announced before the answer still says it was deleted`
- `Delete account (FR-01.19) a wrong password deletes nothing and says so`
- `Delete account (FR-01.19) without a password, Google confirms it (never the username)`
- `Delete account (FR-01.19) without a password, a confirmed Google deletes the account`
- `Delete account (FR-01.19) a cancelled Google confirmation deletes nothing`
- `Delete account (FR-01.19) without Google on this phone, set a password first`
- `Delete account (FR-01.19) too many attempts (429) gives the wait in minutes`
- `Delete account (FR-01.19) a short 429 wait is not "1 minutes" (UI-122)`
- `Delete account (FR-01.19) a second tap while deleting sends nothing`
- `Delete account (FR-01.19) an Admin cannot delete and is told why`
- `M-SETTINGS-02 Region lists the API countries, Turkey first and Default`
- `M-SETTINGS-02 Region picking a country saves it (PATCH /api/users/me/country)`
- `M-SETTINGS-02 Region lists the server's countries and searches them by name (BG-ID-07)`
- `M-SETTINGS-02 Region the Region row names the server's country`
- `M-SETTINGS-02 Region the settings Region row opens the picker`
- `a guest asking for the settings goes to Welcome`
- `review fixes closing the delete sheet mid-request still ends the session`
- `review fixes a 409 on delete (made Admin elsewhere) gives the Admin text`
- `review fixes a wait of hours is shown with hours`
- `M-ACCOUNT-01 Connected accounts (Google) shows the connected address; Disconnect removes it`
- `M-ACCOUNT-01 Connected accounts (Google) M-ACCOUNT-01.google-only-account: Disconnect is disabled with the reason`
- `M-ACCOUNT-01 Connected accounts (Google) Connect asks for no password and links the Google account`
- `M-ACCOUNT-01 Connected accounts (Google) someone else's Google account is refused`
- `M-ACCOUNT-01 Connected accounts (Google) a cancelled picker says so and links nothing`
- `M-ACCOUNT-01 Connected accounts (Google) an unexpected Google error says so and Connect works again`
- `M-ACCOUNT-01 Connected accounts (Google) a refused Disconnect says to set a password, whatever the server wording`
- `M-ACCOUNT-01 Connected accounts (Google) without Google and nothing linked there is no section`
- `M-ACCOUNT-01 Connected accounts (Google) Log out of all devices names Google when it is connected`
- `A settings screen with nothing below it M-ACCOUNT-01: Back opens M-SETTINGS-01`
- `A settings screen with nothing below it M-SETTINGS-02: Back opens M-SETTINGS-01`
- `A settings screen with nothing below it M-PRIVACY-01: Back opens M-SETTINGS-01`
- `A settings screen with nothing below it M-SAFETY-03: Back opens M-SETTINGS-01`
- `A settings screen with nothing below it M-ACCOUNT-02: Back opens M-ACCOUNT-01`
- `A settings screen with nothing below it M-ACCOUNT-03: Back opens M-ACCOUNT-01`
- `A settings screen with nothing below it M-ACCOUNT-04: Back opens M-ACCOUNT-01`
- `A settings screen with nothing below it a saved username opens the account`
- `A settings screen with nothing below it a changed password opens the account`

### UNIT-02.43 — `apps/mobile/test/features/identity/blocked_users_screen_test.dart` (10)

- `M-SAFETY-03 Blocked users the settings hub opens Blocked users`
- `M-SAFETY-03 Blocked users lists username and blocked date, newest first`
- `M-SAFETY-03 Blocked users loads the next page while there is more`
- `M-SAFETY-03 Blocked users after an unblock the next page does not skip anyone (review #3)`
- `M-SAFETY-03 Blocked users Unblock cannot be asked twice while it runs`
- `M-SAFETY-03 Blocked users empty: a hint where blocking lives (.empty)`
- `M-SAFETY-03 Blocked users Unblock asks, sends DELETE, the row leaves (.unblocked)`
- `M-SAFETY-03 Blocked users Cancel keeps the block`
- `M-SAFETY-03 Blocked users a failed unblock keeps the row, worded as on the web`
- `M-SAFETY-03 Blocked users a failed load offers to try again`

### UNIT-02.44 — `apps/mobile/test/features/identity/create_account_screen_test.dart` (11)

- `M-AUTH-02: a new account leads to Check your inbox`
- `the username is lowercased as it is typed`
- `M-AUTH-02.errors: client checks run on submit, nothing is sent`
- `a taken username (409) is shown under the username`
- `a weak password (422) shows the estimator text`
- `a malformed e-mail from the server goes under the e-mail`
- `offline, the No connection banner keeps what was typed`
- `Already have an account? leads to Log in`
- `an unexpected server error is a banner, not a field error (UI-130)`
- `a field error goes as soon as the field is edited (UI-058)`
- `Google sign-in is not offered`

### UNIT-02.45 — `apps/mobile/test/features/identity/google_sign_in_test.dart` (28)

- `M-AUTH-01 Welcome, the house lights come up over the poster wall, then all is still`
- `M-AUTH-01 Welcome, the house lights are up from the start under reduced motion`
- `M-AUTH-01 Welcome, the poster wall drifts up with popular films, and credits TMDB`
- `M-AUTH-01 Welcome, the poster wall stands still under reduced motion`
- `M-AUTH-01 Welcome, the poster wall keeps its tiles when the films cannot be read`
- `M-AUTH-01 Welcome with Google without Google there is no Google button`
- `M-AUTH-01 Welcome with Google Continue with Google comes first and signs in to Home`
- `M-AUTH-01 Welcome with Google M-AUTH-01.google-loading: the buttons wait for Google`
- `M-AUTH-01 Welcome with Google M-AUTH-01.google-cancelled: a neutral note, nothing else`
- `M-AUTH-01 Welcome with Google M-AUTH-01.google-failed: a 429 names the wait (UI-122)`
- `M-AUTH-01 Welcome with Google M-AUTH-01.google-failed when Google gives no token`
- `M-AUTH-01 Welcome with Google M-AUTH-01.google-failed when the API refuses the token`
- `M-AUTH-01 Welcome with Google an existing account Google cannot open is told to use its e-mail`
- `M-AUTH-01 Welcome with Google an unexpected Google error is google-failed, and Google can be tried again`
- `M-AUTH-01 Welcome with Google a suspended account goes to M-AUTH-08`
- `M-AUTH-06 Pick your username a first Google sign-in suggests the generated name`
- `M-AUTH-06 Pick your username a suspension or leaving drops the username step`
- `M-AUTH-06 Pick your username signing out, or in with other tokens, drops the username step`
- `M-AUTH-06 Pick your username keeping the suggestion goes on to Home`
- `M-AUTH-06 Pick your username a new name is saved, then Home`
- `M-AUTH-06 Pick your username a taken name stays here with the reason`
- `M-AUTH-06 Pick your username a returning Google user goes straight to Home`
- `M-AUTH-02 Create account with Google Google first, then "or with e-mail"; a new account picks a username`
- `M-AUTH-02 Create account with Google without Google, only the e-mail form`
- `M-AUTH-02 Create account with Google M-AUTH-02.google-failed`
- `GoogleAuth a closed picker is a cancel; everything else a failure`
- `GoogleAuth the server client id is the web client id`
- `GoogleAuth after a first Google sign-in the router holds M-AUTH-06 until the name is chosen`

### UNIT-02.46 — `apps/mobile/test/features/identity/identity_checks_test.dart` (10)

- `M-AUTH-02 username availability (BG-ID-01) M-AUTH-02.username-checking, then Available 400 ms after typing stops`
- `M-AUTH-02 username availability (BG-ID-01) a taken name says so under the field before submit`
- `M-AUTH-02 username availability (BG-ID-01) a reserved name says it is not available`
- `M-AUTH-02 username availability (BG-ID-01) a name the client rule refuses is not asked; a failed check shows nothing`
- `M-AUTH-02 password strength (BG-ID-02) the meter shows the score, "STRONG · 4/4" and Strong password`
- `M-AUTH-02 password strength (BG-ID-02) a weak password shows the reason; Create account stays enabled`
- `M-AUTH-02 password strength (BG-ID-02) an answer without a verdict (the placeholder) hides the meter and keeps the hint`
- `M-ACCOUNT-02 username availability (BG-ID-01) a new name is checked; the current one is not`
- `M-ACCOUNT-02 username availability (BG-ID-01) a taken name says so before Save`
- `M-ACCOUNT-03 password strength (BG-ID-02) "GOOD · 3/4" with the account as hints`

### UNIT-02.47 — `apps/mobile/test/features/identity/identity_fresh_test.dart` (11)

- `M-AUTH-06 (MCA-021) our own suggestion is free without asking`
- `M-AUTH-06 (MCA-021) a taken name says so while typing, is not NOW OPEN, and free names are offered`
- `M-AUTH-04 too many attempts stop that e-mail only, and the banner goes with the wait (MCA-028)`
- `M-AUTH-04 a corrected field loses its error (MOB-002)`
- `M-AUTH-04 the keyboard takes the place of Google (MOB-003)`
- `a wait goes on while the app is away (MCA-031)`
- `M-ACCOUNT-03 (MCB-039) no connection is not the new password's fault`
- `M-ACCOUNT-03 (MCB-039) neither is a server error`
- `M-SETTINGS-02 a search without a match says so (MCB-040)`
- `M-PRIVACY-02 it is my cinema with my films, not a list of names (MCB-015)`
- `M-PRIVACY-02 the server is asked after the change is saved (MCB-045)`

### UNIT-02.48 — `apps/mobile/test/features/identity/log_in_screen_test.dart` (18)

- `M-AUTH-04: logging in stores the session and opens Home`
- `M-AUTH-04.wrong-e-mail-or-password: one message, the password is kept`
- `M-AUTH-04.e-mail-not-verified: resend leads to Check your inbox`
- `M-AUTH-04.too-many-attempts: the button counts down from Retry-After`
- `M-AUTH-04.too-many-attempts: a 15-minute lockout says 15 minutes (UI-122)`
- `M-AUTH-04.network-error: banner, typed values kept`
- `M-AUTH-04.logging-in: fields are read-only and a second tap sends nothing`
- `a malformed e-mail is caught before any request`
- `the password can be shown and hidden`
- `a suspended account is sent to M-AUTH-08`
- `Forgot password? and Create account are linked`
- `M-AUTH-04.session-expired: a rejected session lands here with the e-mail`
- `a session that ended before the app start fills in the e-mail`
- `logging out forgets the e-mail`
- `Log in opened later is the plain one, with Back`
- `after logging out everywhere, Log in shows no banner`
- `an unexpected failure stops the spinner and says so`
- `after deleting the account Log in does not prefill its e-mail`

### UNIT-02.49 — `apps/mobile/test/features/identity/privacy_rules_test.dart` (28)

- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile public × section public`
- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile public × section matches_only`
- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile public × section private`
- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile matches_only × section public`
- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile matches_only × section matches_only`
- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile matches_only × section private`
- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile private × section public`
- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile private × section matches_only`
- `effectiveLevel (spec §11.2 rule 5: the stricter wins) profile private × section private`
- `canSee visitors and logged-in users see public only`
- `canSee a match sees public and matches only, never private`
- `Section five sections in the design order with their labels`
- `Section levelOf reads the matching field`
- `Section change sets only its own field`
- `visibleSections (what a viewer of my cinema gets) visitor: only the public sections`
- `visibleSections (what a viewer of my cinema gets) match: everything but the private sections`
- `visibleSections (what a viewer of my cinema gets) a hidden profile shows nothing at all`
- `previewSentence (M-PRIVACY-02 banner) the design example for a visitor`
- `previewSentence (M-PRIVACY-02 banner) the design example for a match`
- `previewSentence (M-PRIVACY-02 banner) one hidden section reads in the singular`
- `previewSentence (M-PRIVACY-02 banner) nothing hidden`
- `previewSentence (M-PRIVACY-02 banner) a hidden profile gets the not-found screen`
- `previewSentence (M-PRIVACY-02 banner) three hidden sections are listed with commas`
- `texts level labels from the design`
- `texts profile explanation (copy.md, Help)`
- `texts section explanation, limited by the profile or not`
- `texts who can see my ratings follows the Diary (UI-187)`
- `texts isLimited: the profile is stricter than the section`

### UNIT-02.50 — `apps/mobile/test/features/identity/privacy_screen_test.dart` (24)

- `M-PRIVACY-01 Privacy settings the settings hub opens Privacy`
- `M-PRIVACY-01 Privacy settings shows the stored levels and the defaults text`
- `M-PRIVACY-01 Privacy settings a change sends only its own field and says it saved`
- `M-PRIVACY-01 Privacy settings "Saving" shows while the change is on its way`
- `M-PRIVACY-01 Privacy settings two quick changes are sent one after another and both stay`
- `M-PRIVACY-01 Privacy settings a failed change goes back and "Try again" resends it (.save-failed)`
- `M-PRIVACY-01 Privacy settings 429 counts down on "Try again"`
- `M-PRIVACY-01 Privacy settings a stricter profile limits the sections; every option stays open`
- `M-PRIVACY-01 Privacy settings under a private profile a section can be set to matches only in advance`
- `M-PRIVACY-01 Privacy settings a failure with a second change queued: both go back, one retry`
- `M-PRIVACY-01 Privacy settings changes still save after leaving the screen (review #1)`
- `M-PRIVACY-01 Privacy settings the queue stops when the session changes`
- `M-PRIVACY-01 Privacy settings a change that fails after leaving still says so`
- `M-PRIVACY-01 Privacy settings the profile set to Private limits every section`
- `M-PRIVACY-01 Privacy settings with the Diary public it never says nobody can see my ratings (UI-187)`
- `M-PRIVACY-01 Privacy settings "Use my ratings for film twins" turns off`
- `M-PRIVACY-01 Privacy settings a failed load offers to try again`
- `M-PRIVACY-02 Profile preview preview as a visitor lists only what visitors see`
- `M-PRIVACY-02 Profile preview switch the viewer inside the banner, then exit`
- `M-PRIVACY-02 Profile preview a private profile previews as "not found"`
- `M-PRIVACY-02 Profile preview after a failed change the preview shows what is in place`
- `M-PRIVACY-02 Profile preview the server's answer decides what the viewer sees (BG-ID-06, UI-015)`
- `M-PRIVACY-02 Profile preview an extra that is not a preview goes back to Privacy`
- `M-PRIVACY-02 Profile preview without settings the route goes back to Privacy`

### UNIT-02.51 — `apps/mobile/test/features/identity/recovery_screens_test.dart` (13)

- `M-AUTH-03 Check your inbox the ticket shows the address as typed, in body text, breaking before the @ (RR-023)`
- `M-AUTH-03 Check your inbox resend waits 60 seconds after each link`
- `M-AUTH-03 Check your inbox Already verified? opens Log in`
- `M-AUTH-03 Check your inbox a long e-mail fits the ticket on a small phone`
- `M-AUTH-03 Check your inbox an extra that is not a CheckInbox opens Welcome`
- `M-AUTH-03 Check your inbox without an e-mail to show, Welcome opens instead`
- `M-AUTH-07 Forgot password sends the link and shows M-AUTH-03.reset`
- `M-AUTH-07 Forgot password No e-mail? resends the reset link, not a verification`
- `M-AUTH-07 Forgot password a server failure (5xx) does not say sent; the form stays for a retry`
- `M-AUTH-07 Forgot password offline: the banner, and the e-mail stays`
- `M-AUTH-01 Welcome and M-AUTH-08 Suspended Welcome offers log in and create account, no Google`
- `M-AUTH-01 Welcome and M-AUTH-08 Suspended after deleting the account Welcome says so once`
- `M-AUTH-01 Welcome and M-AUTH-08 Suspended M-AUTH-08.suspended-no-reason: Log out returns to Welcome`

### UNIT-02.52 — `apps/mobile/test/features/identity/suspension_notice_test.dart` (5)

- `a refused log-in proves the account with its e-mail and password; reason and end show`
- `suspended while using the app: the stored refresh token is the proof, no end date`
- `a refused Google sign-in proves the account with its ID token`
- `without a notice (404, the placeholder) no reason and no end`
- `after a restart there is no proof, so nothing is asked`

### UNIT-02.53 — `apps/mobile/test/features/identity/web_handoff_test.dart` (6)

- `statsOnWebUri (FR-01.20, identity spec §8.6) puts the code in the fragment only`
- `statsOnWebUri (FR-01.20, identity spec §8.6) ignores a trailing slash of the base and keeps its path`
- `the button asks for one code and opens the statistics page`
- `a failed request opens nothing and says why`
- `a session the API will not hand off asks the user to log in again`
- `a browser that does not open is reported`

### UNIT-02.54 — `apps/mobile/test/features/profile/cinema_test.dart` (59)

- `M-PROFILE-02 my cinema the lobby: everything the acceptance suite checks is on the first screen`
- `M-PROFILE-02 my cinema the jump row follows the sections below it (RR-079)`
- `M-PROFILE-02 my cinema the sections: watchlist shelf, watched shelf, lists, the year in film card and the diary row`
- `M-PROFILE-02 my cinema first time: an empty lobby invites the four favorites`
- `M-PROFILE-02 my cinema edit mode: Edit cinema shows Cancel and Save, Save says the lobby is saved`
- `M-PROFILE-02 my cinema edit mode is a draft (MCA-027, MOB-024) Cancel asks, and Discard sends nothing`
- `M-PROFILE-02 my cinema edit mode is a draft (MCA-027, MOB-024) Save sends the changes, then says so`
- `M-PROFILE-02 my cinema edit mode is a draft (MCA-027, MOB-024) a refused bio opens again with its reason`
- `M-PROFILE-02 my cinema my cinema can be shared (MOB-022)`
- `M-PROFILE-02 my cinema the Watched shelf loads its further pages (MCA-042)`
- `M-PROFILE-02 my cinema without a bio the owner sees where it goes`
- `M-PROFILE-02 my cinema Settings opens from the app bar`
- `M-PROFILE-02 my cinema my own /u/<me> is my cinema, not a visitor page`
- `M-PROFILE-02 my cinema the counts line names films, reviews and lists; a null count is left out (BG-PROF-01, M-PROFILE-02)`
- `M-PROFILE-02 my cinema no counts (the contract placeholder): no counts line`
- `M-PROFILE-02 my cinema the Diary and Watchlist rows give the totals: "212 entries in 2026", "27 films" (BG-PROF-03, M-PROFILE-02.cinema-profile-additions)`
- `M-PROFILE-02 my cinema the whole watchlist read: the Watchlist row counts the unreleased films too ("2 films · 1 unreleased")`
- `M-PROFILE-02 my cinema a total of 0 next to films is not known yet: the rows give no number`
- `M-PROFILE-02 my cinema unreleased watchlist films say "Coming soon · {date}", with "Worldwide date" when it is not the Turkish one (BG-PROF-04, UI-161)`
- `M-PROFILE-02 my cinema a 40+ character word in the name and bio does not overflow`
- `year in film (web hand-off) asks for a code and opens /stats with it in the fragment`
- `year in film (web hand-off) an older session (404) is asked to log in again`
- `year in film (web hand-off) the code goes in the fragment of the web address`
- `M-PROFILE-01 a visited cinema shows the lobby, the match and the relation button`
- `M-PROFILE-01 a visited cinema the relation comes from its own route, also for a match past the lists`
- `M-PROFILE-01 a visited cinema no match percent (404): no badge`
- `M-PROFILE-01 a visited cinema Send sends a match request for the cinema owner`
- `M-PROFILE-01 a visited cinema a request they sent: accept`
- `M-PROFILE-01 a visited cinema matched: Message opens the conversation room`
- `M-PROFILE-01 a visited cinema matched: Message opens a new conversation too (created, UI-028, BG-CHAT-02)`
- `M-PROFILE-01 a visited cinema a tap on the blue tick explains it (M-VERIFIED-05)`
- `M-PROFILE-01 a visited cinema a verified cinema names its account type under the name, and the tick explains it by the type (BG-PROF-02, M-PROFILE-01.verified-cinema-profile)`
- `M-PROFILE-01 a visited cinema a tick without an account type (the contract placeholder) is a "Verified account"`
- `M-PROFILE-01 a visited cinema sections the lobby says are hidden are neither asked nor shown (BG-PROF-01, UI-070)`
- `M-PROFILE-01 a visited cinema a lobby with every section false (the contract placeholder) still asks each section`
- `M-PROFILE-01 a visited cinema the ⋯ menu shares, reports and blocks`
- `M-PROFILE-01 a visited cinema private sections (404) are simply missing`
- `M-PROFILE-01 a visited cinema a hidden cinema (404) shows "not found" and nothing of it`
- `M-PROFILE-01 a visited cinema signed out, a cinema link goes to Welcome`
- `M-PROFILE-03 photo the sheet offers gallery, camera and (with a photo) remove`
- `M-PROFILE-03 photo gallery, crop, upload: the cropped photo goes up`
- `M-PROFILE-03 photo an unsupported file is refused before the upload`
- `M-PROFILE-03 photo a file over 5 MB is refused`
- `M-PROFILE-03 photo the camera is explained first`
- `M-PROFILE-03 photo a failed upload keeps the cropped photo for Try again`
- `M-PROFILE-03 photo a photo the server cannot read is refused with its words, not kept for Try again (BG-PROF-07, UI-172)`
- `M-PROFILE-03 photo an animated image is refused with the server text`
- `M-PROFILE-03 photo remove: the photo goes, with Undo`
- `M-PROFILE-04 name and bio prefills the saved name and bio`
- `M-PROFILE-04 name and bio saves the name and bio`
- `M-PROFILE-04 name and bio an empty name is saved as no name: the cinema shows the username (BG-PROF-06, UI-173)`
- `M-PROFILE-04 name and bio without a name the editor says the username shows`
- `M-PROFILE-04 name and bio a refusal keeps the text and says why`
- `M-PROFILE-04 name and bio a refused change of name and bio marks the refused one (MCA-020)`
- `M-PROFILE-04 name and bio closing with changes asks first; Keep editing stays`
- `M-PROFILE-05 four favorites an empty frame opens the search; a result fills it; Save sends the order`
- `M-PROFILE-05 four favorites four full: picking a fifth asks which frame to swap`
- `M-PROFILE-05 four favorites a long press drags a favorite to another place (MCA-047)`
- `M-PROFILE-05 four favorites the diary suggestions swap into a full set`

### UNIT-02.55 — `apps/mobile/test/features/profile/diary_test.dart` (41)

- `M-DIARY-04 diary my entries newest first, grouped by month, with their actions`
- `M-DIARY-04 diary my own spoiler review is open, with a Spoiler label (UI-074)`
- `M-DIARY-04 diary month chips: newest first; a month with nothing says so`
- `M-DIARY-04 diary first time: "Your first reel" invites a log`
- `M-DIARY-04 diary delete asks with what the server deletes; Undo restores the same entry (UI-071, BG-PROF-14, M-DIARY-04.deleted-undo)`
- `M-DIARY-04 diary Undo too late (404) says the entry cannot come back`
- `M-DIARY-04 diary month headings count the whole month from the diary month counts (BG-PROF-13)`
- `M-DIARY-04 diary month counts of all zero (the contract placeholder): the headings count the loaded entries`
- `M-DIARY-04 diary someone else's diary is read only`
- `M-DIARY-04 diary a visited diary with nothing in it`
- `M-DIARY-04 diary a hidden diary (404) shows not found`
- `M-DIARY-04 diary a 40+ character word does not overflow`
- `M-DIARY-03 entry mine: a page to read, ⋯ has Edit and Delete (MCA-046)`
- `M-DIARY-03 entry mine: edit the rating and rewatch, Save sends them`
- `M-DIARY-03 entry Clear removes the rating of the log`
- `M-DIARY-03 entry a link to any entry is read on its own: someone else's opens read only without scanning a diary (BG-PROF-15)`
- `M-DIARY-03 entry my entry read on its own (no scan) opens with its menu (BG-PROF-15)`
- `M-DIARY-03 entry an entry that is not mine or not there shows not found`
- `M-DIARY-03 entry closing with changes asks first`
- `M-DIARY-02 review editor the review and its spoiler switch are saved`
- `M-DIARY-02 review editor a refusal keeps the text and says why`
- `M-DIARY-02 review editor closing with new text asks before discarding`
- `M-DIARY-02 review editor delete asks, then removes the review`
- `M-DIARY-02 review editor a film I never logged: log it first`
- `M-DIARY-01 log a film find the film, rate, review with a spoiler, save`
- `M-DIARY-01 log a film a film on the watchlist: "Logged. Removed from your watchlist."`
- `M-DIARY-01 log a film Save without a film asks for one`
- `M-DIARY-01 log a film a failed save keeps the log`
- `M-DIARY-01 log a film the date picker has no future days`
- `M-DIARY-01 log a film leaving with a chosen film asks first (UI-184)`
- `M-DIARY-05 watchlist my films with Log and Remove, Remove has Undo`
- `M-DIARY-05 watchlist a long title stays on one line, so the actions line up (RR-077)`
- `M-DIARY-05 watchlist Log opens the log with the film chosen`
- `M-DIARY-05 watchlist empty: "Nothing saved yet"`
- `M-DIARY-05 watchlist someone else's is read only; hidden is not found`
- `M-DIARY-05 watchlist the count comes from the total: "27 FILMS" while more pages wait (BG-PROF-03, UI-019)`
- `M-DIARY-05 watchlist unreleased films carry their date on the poster and under the title, and the count names them (BG-PROF-04, M-DIARY-05)`
- `M-DIARY-05 watchlist Release date asks the server for the release order (BG-PROF-05)`
- `M-DIARY-05 watchlist Unreleased asks for the films still to come and shows only those (BG-PROF-05, UI-161)`
- `M-DIARY-05 watchlist Unreleased with nothing still to come says so`
- `M-DIARY-05 watchlist a hidden watchlist (404) shows not found`

### UNIT-02.56 — `apps/mobile/test/features/profile/lists_test.dart` (30)

- `M-LISTS-02 lists of a user my lists: rows and New list`
- `M-LISTS-02 lists of a user my lists, none yet: the invitation`
- `M-LISTS-02 lists of a user someone else's: no New list`
- `M-LISTS-02 lists of a user hidden lists (404) show not found`
- `M-LISTS-04 a list mine: title, description, owner, count and the owner actions`
- `M-LISTS-04 a list add several films in one sheet (UI-075)`
- `M-LISTS-04 a list delete asks first, then leaves`
- `M-LISTS-04 a list the grid view numbers the posters`
- `M-LISTS-04 a list an empty list of mine invites films`
- `M-LISTS-04 a list someone else's: bookmarks to my watchlist, share and report`
- `M-LISTS-04 a list the list names its owner from the list: display name, tick and the day it last changed; Block needs no lobby read (BG-PROF-10, UI-075)`
- `M-LISTS-04 a list no display name and the epoch time (the contract placeholder): the username, no date`
- `M-LISTS-04 a list list rows name the year and the director (BG-PROF-04)`
- `M-LISTS-04 a list a hidden list (404) shows not found and nothing of it`
- `M-LISTS-04 a list a 40+ character word in the title and a film does not overflow`
- `M-LISTS-03 list editor a new list: Create makes it and opens it`
- `M-LISTS-03 list editor an empty title is not sent`
- `M-LISTS-03 list editor a refusal keeps the title and says why`
- `M-LISTS-03 list editor a refused change of title and description marks the refused one (MCA-020)`
- `M-LISTS-03 list editor edit: ⋯ moves a film here; Save sends the texts and the whole list in one call (UI-075, BG-PROF-11)`
- `M-LISTS-03 list editor edit: a removed film goes on Save, in the same one call (UI-075, BG-PROF-11)`
- `M-LISTS-03 list editor edit: only the texts changed: no films call`
- `M-LISTS-03 list editor edit: leaving with a new order asks first (UI-075)`
- `M-LISTS-03 list editor a new list: An empty list · Add films, then Create adds them (UI-075)`
- `M-LISTS-03 list editor someone else's list cannot be edited`
- `M-LISTS-03 list editor closing with changes asks first`
- `M-LISTS-01 add to list ticks show where the film is; a tick saves at once`
- `M-LISTS-01 add to list 409 on add: the film is already there`
- `M-LISTS-01 add to list New list makes the list with the film on it`
- `M-LISTS-01 add to list a New list whose film could not be added shows unticked; its tick adds the film and makes no second list (MCA-039)`

### UNIT-02.57 — `apps/mobile/test/features/profile/log_and_diary_test.dart` (12)

- `log a film Change film drops the first film's rating (MCA-002)`
- `log a film a rating it filled in itself is no change to ask about (MCA-024)`
- `log a film a changed rewatch mark is one (MCA-024)`
- `log a film View in diary opens the year of the entry (MCA-023)`
- `logged, but not the review: the next Save sends a changed date and rating too (MCA-014)`
- `the diary Undo after deleting on the entry page brings the entry back into the diary (MCA-003)`
- `the diary what the acceptance suite looks for has its own name`
- `the diary no entry this year is not a first diary (MCA-013)`
- `the diary nor someone else's (MCA-013)`
- `the diary All years shows whole month counts (MCA-036)`
- `the diary the years go back to the first entry (MCA-042)`
- `an unreleased film has no Log on the watchlist (MCA-026)`

### UNIT-02.58 — `apps/mobile/test/features/profile/stale_test.dart` (20)

- `the photo of the former account (MCA-015) a photo that did not go up is not shown as my photo; Change photo offers it again`
- `the photo of the former account (MCA-015) logging out forgets it`
- `the photo of the former account (MCA-015) an upload that fails after the log out keeps nothing`
- `the photo of the former account (MCA-015) Undo of a removed photo does not give it to the next account`
- `back on a screen my cinema follows a new username (MCA-006)`
- `back on a screen a list deleted from my cinema leaves it (MCA-007)`
- `back on a screen my lists read again after a list page (MCA-007)`
- `back on a screen the watchlist follows the film page (MCA-008)`
- `back on a screen the Profile tab follows what happened on another tab (MCA-008)`
- `back on a screen the list of someone I blocked in their cinema is gone (MCA-001)`
- `older pages stay loaded (MCA-035) after an entry`
- `a quick second choice wins (MCA-012) diary months`
- `a failed refresh keeps what is shown (MCA-016) my cinema`
- `a failed refresh keeps what is shown (MCA-016) the watchlist, and pull to refresh says why`
- `the diary loads by itself when the connection is back (MCA-025)`
- `the watchlist by title is sorted over every page (MCA-037)`
- `the watchlist a failed Undo says so (MCA-038)`
- `no bookmarks while my watchlist is unknown (MCA-038)`
- `someone else's cinema an empty watchlist has no tab (MCA-040)`
- `someone else's cinema a relation that cannot be read says so and can be tried again (MCA-041)`

### UNIT-02.59 — `apps/mobile/test/features/screenings/create_screens_test.dart` (14)

- `M-NIGHT-02 · Create Movie Night names the room and starts with the default times`
- `M-NIGHT-02 · Create Movie Night leaving with a typed title asks first (UI-184)`
- `M-NIGHT-02 · Create Movie Night Create sends the night and opens it`
- `M-NIGHT-02 · Create Movie Night a refused deadline says so under the deadline`
- `M-NIGHT-02 · Create Movie Night for two it names the other person`
- `M-NIGHT-02 · Create Movie Night a room I cannot see is not found, never a form`
- `M-EVENT-01 · Create Film Event choose a film, fill the screening and create it`
- `M-EVENT-01 · Create Film Event leaving a started event asks first; fields go on with Next`
- `M-EVENT-01 · Create Film Event an http:// link is refused next to the field`
- `M-EVENT-01 · Create Film Event without a film it asks for one`
- `M-EVENT-01 · Create Film Event a private conversation has no Film Events`
- `M-EVENT-01 · Create Film Event a room I cannot see is not found`
- `the form rules the deadline must close before the start, both in the future`
- `the form rules links must be https; an event needs a film and a venue`

### UNIT-02.60 — `apps/mobile/test/features/screenings/event_screen_test.dart` (15)

- `M-EVENT-02 · Film Event the film, date, venue, links, note and who is going`
- `M-EVENT-02 · Film Event Going, I have a ticket, then Leave`
- `M-EVENT-02 · Film Event the creator cancels after confirming`
- `M-EVENT-02 · Film Event a room moderator edits the time with the texts read-only (#440, SR-24)`
- `M-EVENT-02 · Film Event the creator edits every field`
- `M-EVENT-02 · Film Event the one who cancelled reads "You cancelled it." (RR-084)`
- `M-EVENT-02 · Film Event an event that started cannot be joined`
- `M-EVENT-02 · Film Event an event I cannot see is not found`
- `M-EVENT-02 · Film Event a long venue without spaces fits the phone`
- `M-NIGHT-01, M-NIGHT-08, M-EVENT-03 · the room's pieces the New… sheet offers both in a room, a night for two`
- `M-NIGHT-01, M-NIGHT-08, M-EVENT-03 · the room's pieces in a private conversation only a Movie Night`
- `M-NIGHT-01, M-NIGHT-08, M-EVENT-03 · the room's pieces the night card: Vote for a participant, Join otherwise`
- `M-NIGHT-01, M-NIGHT-08, M-EVENT-03 · the room's pieces the event card: Going, then the ticket; cancelled says who`
- `M-NIGHT-01, M-NIGHT-08, M-EVENT-03 · the room's pieces the event card when I am going: I have a ticket and Leave (RR-025)`
- `M-NIGHT-01, M-NIGHT-08, M-EVENT-03 · the room's pieces a decided night tells someone who did not join that joining closed (RR-025)`

### UNIT-02.61 — `apps/mobile/test/features/screenings/night_back_test.dart` (8)

- `M-NIGHT-04 · all voted Back to the room goes back to the room below`
- `M-NIGHT-04 · all voted Back to the room opens the room above when it is not below`
- `M-NIGHT-04 · all voted See the candidates goes back to the night below`
- `M-NIGHT-04 · all voted See the candidates opens the night above when it is not below`
- `M-NIGHT-05 · result Open the room keeps a way back to the result`
- `M-NIGHT-05 · result Open the room goes back to the room below`
- `M-NIGHT-07 · live Join the night keeps a way back`
- `M-NIGHT-07 · live Open the room keeps a way back`

### UNIT-02.62 — `apps/mobile/test/features/screenings/night_screens_test.dart` (20)

- `M-NIGHT-03 · Movie Night the programme, the people and the candidates with my votes`
- `M-NIGHT-03 · Movie Night Join for someone not taking part, then Leave`
- `M-NIGHT-03 · Movie Night the last one leaving is told the night will be cancelled`
- `M-NIGHT-03 · Movie Night Add a film: a film already on the list cannot be added`
- `M-NIGHT-03 · Movie Night a full list: Add a film says why it is off`
- `M-NIGHT-03 · Movie Night the creator cancels the night after confirming`
- `M-NIGHT-03 · Movie Night a member who does not manage it can report it`
- `M-NIGHT-03 · Movie Night a night I cannot see is not found`
- `M-NIGHT-03 · Movie Night signed out, a night link goes to Welcome`
- `M-NIGHT-03 · Movie Night a long title without spaces fits the phone`
- `M-NIGHT-04 · Swipe voting opens at the first film without my vote and votes`
- `M-NIGHT-04 · Swipe voting the app bar names the night (RR-085)`
- `M-NIGHT-04 · Swipe voting Back returns to the night`
- `M-NIGHT-04 · Swipe voting someone not taking part sees the night, not the cards`
- `M-NIGHT-05, M-NIGHT-06, M-NIGHT-07 · result, countdown, live the winner and where to watch it`
- `M-NIGHT-05, M-NIGHT-06, M-NIGHT-07 · result, countdown, live someone who did not join is told why there is no Join`
- `M-NIGHT-05, M-NIGHT-06, M-NIGHT-07 · result, countdown, live nobody said yes: the creator picks the film`
- `M-NIGHT-05, M-NIGHT-06, M-NIGHT-07 · result, countdown, live others wait for the creator`
- `M-NIGHT-05, M-NIGHT-06, M-NIGHT-07 · result, countdown, live a live night points to the room chat`
- `M-NIGHT-05, M-NIGHT-06, M-NIGHT-07 · result, countdown, live a live night for someone who did not join (RR-082)`

### UNIT-02.63 — `apps/mobile/test/features/screenings/people_photos_test.dart` (2)

- `a Movie Night: the avatar row and the people sheet`
- `a Film Event: the avatar row and the people sheet`

### UNIT-02.64 — `apps/mobile/test/features/screenings/screenings_audit_test.dart` (13)

- `MCB-001 a night is managed until it is live with a chosen film: change its times, then cancel it`
- `MCB-001 a night is managed until it is live while the creator picks; nobody else, and never when live`
- `MCB-012 gone while it is open a night: Nothing here; a failed refresh is said`
- `MCB-012 gone while it is open an event: Nothing here; a failed refresh is said`
- `MCB-016 the vote goes to the film on the card, and new films get their turn`
- `MCB-016 a film that comes while a vote is sent keeps its turn`
- `MCB-033 the voting card: Leave after asking, and Change votes once every film has one`
- `M-EVENT-02 MCB-034 a refused link stands at its own field`
- `M-EVENT-02 MCB-035 Going closes when the event starts`
- `M-EVENT-02 MCB-043 the notice says what changed`
- `MOB-034 a time further away than a week has its date`
- `MOB-045 a time zone without a name says it is one`
- `MOB-035 the winner stands between open curtains, to both edges of the screen`

### UNIT-02.65 — `apps/mobile/test/features/screenings/screenings_gaps_test.dart` (15)

- `BG-CHAT-06 the other person of a conversation M-NIGHT-02 for two names them from the room, without the members`
- `BG-SCR-03 per-participant "finished voting" marks a mark beside each person who voted on every film, never what (M-NIGHT-05 people, UI-024)`
- `BG-SCR-03 per-participant "finished voting" marks no ids (the contract placeholder) leaves only the count`
- `BG-SCR-04 the winner's yes count and how it won votes: "The votes are in · 6 yes" (M-NIGHT-05)`
- `BG-SCR-04 the winner's yes count and how it won a pick never says "the votes are in" (UI-145)`
- `BG-SCR-07 directors and platforms on ScreeningFilm the swipe card says the director and where to watch (M-NIGHT-04.swipe-3-of-5, UI-021)`
- `BG-SCR-07 directors and platforms on ScreeningFilm the result takes Where to watch from the night, without the film page (M-NIGHT-05)`
- `BG-SCR-06 who cancelled, and an optional note the creator may add a note when cancelling (M-NIGHT-03)`
- `BG-SCR-06 who cancelled, and an optional note a room moderator cancelling someone else's gets no note and sends {}`
- `BG-SCR-06 who cancelled, and an optional note a note the content filter refuses says so in the sheet`
- `BG-SCR-06 who cancelled, and an optional note a cancelled night names the canceller and quotes the note (M-NIGHT-08.cancelled)`
- `BG-SCR-06 who cancelled, and an optional note a cancelled event names the canceller and quotes the note (M-EVENT-03.event-cancelled)`
- `BG-SCR-06 who cancelled, and an optional note a deleted canceller keeps their name`
- `BG-SCR-05 the previous start of a changed night or event a moved night says when it was (M-NIGHT-08.time-changed, UI-082)`
- `BG-SCR-05 the previous start of a changed night or event a moved event says when it was (M-EVENT-02)`

### UNIT-02.66 — `apps/mobile/test/features/social/banner_test.dart` (7)

- `M-NOTIF-02 an arrival slides in; a tap opens its target`
- `the banner shows the actor's photo version`
- `it hides by itself after 5 seconds without marking read`
- `swiping it up dismisses it`
- `no banner for the screen already open (UI-183)`
- `opening the center while a banner shows hides it without an error`
- `a tap on a gone notification opens the center instead of its target`

### UNIT-02.67 — `apps/mobile/test/features/social/notifications_test.dart` (14)

- `where a notification opens (UI-031) every kind with a target has a path`
- `where a notification opens (UI-031) relative times`
- `M-NOTIF-01 notification center signed out, it goes to Welcome`
- `M-NOTIF-01 notification center rows by day, Mark all as read`
- `M-NOTIF-01 notification center a row opens its target and is marked read`
- `M-NOTIF-01 notification center a gone notification is dropped from the list`
- `M-NOTIF-01 notification center nothing: all caught up`
- `M-NOTIF-01 notification center more pages load at the end`
- `M-NOTIF-01 notification center a long text without spaces stays in its row`
- `backend gaps: parts, posters and the actor type the server's parts set the bold run, the subject plain (BG-SOC-07, M-NOTIF-01.every-row-type)`
- `backend gaps: parts, posters and the actor type one plain run (the contract placeholder) keeps the guessed key part`
- `backend gaps: parts, posters and the actor type a film notice leads with its poster (BG-SOC-08)`
- `backend gaps: parts, posters and the actor type a row shows the actor's photo, else the initials`
- `backend gaps: parts, posters and the actor type a verified actor's tick names the account type (BG-SOC-09)`

### UNIT-02.68 — `apps/mobile/test/features/social/social_audit_test.dart` (7)

- `M-NOTIF-01 MCB-013 the error goes when the list has loaded`
- `M-NOTIF-01 MCB-036 a slow answer does not hold the target back, and two taps open it once`
- `M-NOTIF-01 MCB-038 a failed pull to refresh says so`
- `M-TWINS-02 MCB-014 quick rate says when its films did not load`
- `M-TWINS-02 MCB-037 a failed change keeps the saved rating`
- `M-TWINS-02 MCB-038 a failed pull to refresh says so`
- `M-VERIFIED-03 MCB-044 Cancel and Back ask before typed answers go`

### UNIT-02.69 — `apps/mobile/test/features/social/twins_test.dart` (24)

- `M-TWINS-02 film twins signed out, the twins go to Welcome`
- `M-TWINS-02 film twins the twins: each with its match and relation`
- `M-TWINS-02 film twins in a row Send request is quiet, only Accept is red (MOB-029)`
- `M-TWINS-02 film twins sending a request, then withdrawing it after asking`
- `M-TWINS-02 film twins Keep request changes nothing`
- `M-TWINS-02 film twins a twin row and the matched moment show the photo, else the initials`
- `M-TWINS-02 film twins a request that matches at once shows the matched moment`
- `M-TWINS-02 film twins Message opens the conversation, also when it is new (201)`
- `M-TWINS-02 film twins too few ratings: rate popular films to find twins`
- `M-TWINS-02 film twins a failed load offers Try again`
- `M-TWINS-02 film twins a long username stays on its row`
- `M-TWINS-02 requests and matches Decline asks first, then declines`
- `M-TWINS-02 requests and matches a request withdrawn in the meantime: a toast, and the lists are read again (UI-182)`
- `M-TWINS-02 requests and matches no requests`
- `M-TWINS-02 requests and matches matches have Message`
- `M-TWINS-01 twin detail the sheet: match, Visit cinema, shared and unseen films`
- `M-TWINS-01 twin detail Send request in the sheet turns into Request sent at once (RR-024)`
- `M-TWINS-01 twin detail a private diary shows no films`
- `M-TWINS-01 twin detail a twin who is gone or hidden: Nothing here`
- `backend gaps: names, account types and match percent a twin card shows the display name, "@username · …" and the type on the tick (BG-SOC-01, BG-SOC-02)`
- `backend gaps: names, account types and match percent requests and matches show the match percent the server sends (BG-SOC-04)`
- `backend gaps: names, account types and match percent a match shows its percent and the club type (BG-SOC-04)`
- `backend gaps: names, account types and match percent the twin sheet: display name, @username and "You both rated 23 films; you agree on most of them." (BG-SOC-02, BG-SOC-03)`
- `backend gaps: names, account types and match percent agreeing on half or fewer leaves the second half out`

### UNIT-02.70 — `apps/mobile/test/features/social/verified_test.dart` (18)

- `signed out, the verified page goes to Welcome`
- `the description limit counts code points, as the server and the web do`
- `M-VERIFIED-02 intro without an application: the blue tick and Apply`
- `M-VERIFIED-03 form empty fields say what to fix and nothing is sent`
- `M-VERIFIED-03 form a short description shows the minimum and nothing is sent`
- `M-VERIFIED-03 form sending adds https:// to a bare link, then shows pending`
- `M-VERIFIED-03 form a refusal starting "Description" marks the description`
- `M-VERIFIED-03 form a refusal starting "Link" marks the link`
- `M-VERIFIED-03 form a failed send keeps the answers`
- `M-VERIFIED-03 form after a rejection the last answers and the reason show`
- `M-VERIFIED-03 form the description counts to 500 and takes no more (BG-SOC-06, UI-151)`
- `M-VERIFIED-03 form a kept description longer than 500 is refused before it is sent (BG-SOC-06)`
- `M-VERIFIED-03 form while pending the form leads to the status`
- `M-VERIFIED-04 status pending: what was sent`
- `M-VERIFIED-04 status approved: Create a public room`
- `M-VERIFIED-04 status not approved: the reason and Apply again`
- `M-VERIFIED-04 status tick removed, with a long reason`
- `M-VERIFIED-04 status a failed load offers Try again`

### UNIT-02.71 — `apps/mobile/test/safety/block_sheet_test.dart` (7)

- `M-SAFETY-01 Block sheet asks in plain words (.block-confirmation)`
- `M-SAFETY-01 Block sheet Block sends PUT, closes and says so`
- `M-SAFETY-01 Block sheet a swipe cannot close the sheet while it blocks (review #2)`
- `M-SAFETY-01 Block sheet Cancel sends nothing`
- `M-SAFETY-01 Block sheet an account that is gone shows the one "not found" screen`
- `M-SAFETY-01 Block sheet 429 counts down on the Block button`
- `M-SAFETY-01 Block sheet another failure keeps the sheet open, worded as on the web`

### UNIT-02.72 — `apps/mobile/test/safety/report_sheet_test.dart` (13)

- `M-SAFETY-02 Report sheet one sheet for every target; only the title changes`
- `M-SAFETY-02 Report sheet no reason yet: Send stays disabled (.no-reason-yet)`
- `M-SAFETY-02 Report sheet reason and note are sent, then thanks (.thanks)`
- `M-SAFETY-02 Report sheet a blank note is left out`
- `M-SAFETY-02 Report sheet the note stops at 500 characters`
- `M-SAFETY-02 Report sheet reasons and note lock while sending (.sending)`
- `M-SAFETY-02 Report sheet a swipe cannot lose a report on its way (review #2)`
- `M-SAFETY-02 Report sheet Also block opens the block sheet (M-SAFETY-01)`
- `M-SAFETY-02 Report sheet no Also block for a room`
- `M-SAFETY-02 Report sheet content that is gone (.report-content-no-longer-available)`
- `M-SAFETY-02 Report sheet 429 counts down on Send`
- `M-SAFETY-02 Report sheet a refused note shows the API message (422)`
- `M-SAFETY-02 Report sheet no network: "Couldn't send. Try again."`

### UNIT-02.73 — `apps/mobile/test/safety/safety_menu_test.dart` (7)

- `SafetyMenuButton (FR-02.11) a review: Report review and Block @author`
- `SafetyMenuButton (FR-02.11) a user: Report @name and Block @name`
- `SafetyMenuButton (FR-02.11) rooms, Movie Nights and Film Events: report only`
- `SafetyMenuButton (FR-02.11) the owner's own items come first`
- `SafetyMenuButton (FR-02.11) Report opens the report sheet`
- `SafetyMenuButton (FR-02.11) Block opens the block sheet and tells the screen`
- `SafetyMenuButton (FR-02.11) a report followed by Also block tells the screen too`

### UNIT-02.74 — `apps/mobile/test/theme/solaris_theme_test.dart` (9)

- `the dark theme is dark and uses the token colors`
- `the dark theme reads with the design fonts`
- `the dark theme keeps touch targets and bars at the design sizes`
- `the light theme uses the light palette`
- `widgets reach every colour and text style through the context`
- `the colours blend for theme animations`
- `display text shows capitals and reads the words as written`
- `reduced motion shortens or drops the motion tokens`
- `the bundled fonts are listed with their licenses`

### UNIT-02.75 — `apps/mobile/test/tool/tokens_test.dart` (8)

- `says it is generated and from where`
- `colors become a palette with a dark and a light instance`
- `rgba() and #RRGGBBAA colors keep their alpha`
- `a gradient token becomes a top-to-bottom LinearGradient`
- `text styles carry family, size, weight, line height and letter spacing`
- `dimensions, shadows, motion and breakpoints`
- `an unknown token group fails instead of being dropped`
- `dark and light must have the same color names`
