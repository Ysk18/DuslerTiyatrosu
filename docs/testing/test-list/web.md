# Unit tests of the web client

Appendix of the [Test Specification](../../TestSpec.md), Section 2.4.2. CMP-01; the number is the tests run (a test with several values counts once for each value).

Names and results are those of CI run [51666012844](https://github.com/Ysk18/DuslerTiyatrosu/actions/runs/51666012844) of `main` at `25a66d73` (2026-12-24). A test ID is one test file; it passes when every test that runs in it passes.

### UNIT-01.1 — `apps/web/src/api/client.test.ts` (54)

- `sends JSON with a relative path and same-origin credentials, and parses the answer`
- `a file is sent as it is with its own type, and an image comes back as a Blob`
- `a 204 answer gives undefined`
- `a 202 answer without a body (register, resend, forgot) gives undefined`
- `only relative /api paths are allowed`
- `sends the access token only while signed in`
- `the error shape of the API becomes one ApiError`
- `an answer without the error shape still becomes an ApiError`
- `a network failure becomes an ApiError with status 0`
- `429 carries the waiting time from Retry-After`
- `403 account_suspended and email_not_verified keep their codes`
- `refreshes once and retries the request with the new token`
- `many requests that get 401 at the same time share one refresh`
- `a failed refresh signs out and does not retry again`
- `a retry that gets 401 again is not refreshed a second time`
- `a suspended account ends in the suspended state`
- `a 401 from an auth route is returned as it is, without a refresh`
- `the refresh runs inside the cross-tab lock when the browser has one`
- `the refresh sends the cookie and no stale access token`
- `on startup a valid refresh cookie signs the user in, with who they are`
- `a login answer starts the session with its user`
- `a changed account (new username or country) replaces the user, keeping the token`
- `a request refused because the account is suspended shows the suspended state`
- `a suspended account that logs in gets the suspended state too`
- `on startup no session, or no auth route yet, means anonymous`
- `on startup, %s keeps the session unknown and tries again` (one test per value)
- `on startup, a 401 after a failed try means anonymous`
- `a login while the startup refresh waits to try again stops the retry`
- `until the startup refresh answers, the session is unknown`
- `a request made while the startup refresh answers waits for it and carries the token`
- `a request while the startup refresh waits to try again is not held back`
- `a login that answers before the startup refresh keeps its session`
- `a refresh still in flight when the user logs out does not sign them back in`
- `a refused refresh after a logout elsewhere keeps the reason for Log in`
- `a session knows when its access token is about to expire`
- `the access token is never written to browser storage`
- `log out ends the server session with the cookie, forgets the token and tells other tabs`
- `log out forgets the session even when the server cannot be reached`
- `a logout refused with %s is sent again before the next startup, which does not refresh` (one test per value)
- `a logout answered %s is complete: the next startup only refreshes` (one test per value)
- `a pending logout that fails again stays pending, anonymous and without a refresh`
- `while a logout is pending, a refresh from anywhere sends the logout instead`
- `a login clears a pending logout: its new cookie is refreshed as usual`
- `ending the session after "log out of all devices" or a deletion tells other tabs`
- `the live connection closing first does not hide that it was another tab (WID-001)`
- `another tab's logout gives no reason to a tab that logged out itself (WID-001)`
- `a logout in another tab signs this tab out and says why`
- `a message that is not a logout changes nothing`

### UNIT-01.2 — `apps/web/src/api/live.test.ts` (21)

- `a listening screen opens /ws with a fresh ticket`
- `nothing opens while signed out or while no screen listens`
- `two screens share one connection and both get every frame`
- `every opening asks the screens to catch up over REST`
- `after 1006 or 1013 it waits 1–5 s, doubling up to 60 s, then reconnects`
- `an opened connection starts the waits again from 1–5 s`
- `4001 (the session ended) signs out and does not reconnect`
- `4001 from outside this tab says why the session ended (WID-001)`
- `4001 for the end this tab asked for leaves it to the caller, without a reason (WID-001)`
- `4003 shows the suspension and does not reconnect`
- `4008 (a newer connection replaced it) reconnects only when the tab is used again`
- `signing out closes it`
- `it closes a moment after the last screen stops listening, unless another starts`
- `a suspended account shows the suspension`
- `a failed request is tried again after the same waits`
- `an expired access token is refreshed once, then the ticket is asked again`
- `when the refresh fails the user is signed out and nothing tries again`
- `a refresh that is only rate limited keeps the session and tries again later`
- `a 429 waits as long as Retry-After says, not only the usual 1 s`
- `a screen that throws does not keep the frame or the catch-up from the others`
- `connecting, open, reconnecting after a drop, open again; idle when nobody listens`

### UNIT-01.3 — `apps/web/src/api/useProfilePhoto.test.tsx` (3)

- `two avatars of one photo read it once; the address goes with the last of them`
- `a read that failed is tried again by the next avatar`
- `without a version nothing is read`

### UNIT-01.4 — `apps/web/src/app/Bell.test.tsx` (23)

- `a signed-out visitor has no bell`
- `shows the unread counter in the header and the tab title`
- `opens the latest five, with "Mark all as read" and "See all"`
- `the dropdown says how many are unread and when each came, in words`
- `the dropdown draws the server's key part and a film notice's poster`
- `the bell, its counter, the dropdown and its rows carry test ids`
- `a row opens its target, marks it read and closes the dropdown`
- `each kind opens the page where it can be acted on; removals open nothing`
- `"Mark all as read" clears the counter`
- `a failed load says so and can be tried again`
- `arrow keys move through the rows; Esc closes and gives focus back to the bell`
- `a new notification raises the counter and shows a toast that opens it`
- `the toast leaves after 6 s, waits while hovered, and ✕ dismisses it`
- `a read frame that comes before the answer is not counted twice`
- `a counter change does not restart the toast timer`
- `reading on another device lowers the counter here`
- `a notification deleted on the server leaves the dropdown, and the counter follows`
- `when the connection opens, the counter is read again`
- `a refreshed access token keeps the counter`
- `a changed setting of the account keeps the counter`
- `another account does not see the counter of the one before`
- `a row shows the photo the server sent; without a version, the initial`
- `the toast of a new notice shows the photo too`

### UNIT-01.5 — `apps/web/src/app/Shell.test.tsx` (43)

- `gets the logo, the search, Coming soon, Log in and Create account; no sidebar`
- `the landing page has no search in the top bar, and Log in has no next`
- `on a phone: the logo and Log in, nothing that scrolls sideways`
- `on a phone: Search and Coming soon are in the top bar`
- `on the landing page of a phone too`
- `on a tablet: Coming soon next to the search`
- `the sidebar column stacks above the page, so its menus open over it`
- `the sidebar links scroll only up and down`
- `gets the open sidebar: Home, Search, Rooms, Profile, and no Staff section`
- `Rooms shows the unread count of my rooms`
- `the top bar has the search with the / shortcut, the bell and the account menu`
- `the account menu shows my photo, also when my profile is private`
- `without a photo, or when my lobby cannot be read, the account menu shows my initial`
- `a guest asks for no photo`
- `/ typed in a text field is just a slash`
- `a search goes to the search page with the words`
- `the account menu: My cinema, Settings, Log out; Escape closes it`
- `Log out ends the session and shows the landing page`
- `a page without a top bar keeps the bell and the account at the sidebar foot`
- `a page with the top bar has no second bell in the sidebar`
- `the rooms page runs to the edges at 1600 (no 1440 cap)`
- `a skip link leads to the content`
- `a Moderator gets the Staff section with Moderation only`
- `an Admin gets Admin and Moderation, opening in a new tab`
- `in the admin area its pages are listed under Admin, before Moderation`
- `the staff area has the wider sidebar; member pages keep theirs`
- `the staff area says who works here and marks only the page itself`
- `an Admin finds Admin in the account menu too`
- `at 1024 the sidebar is collapsed to icons that keep their names`
- `at %i px: the app bar with the bell and the menu button, and the bottom nav` (one test per value)
- `on a phone the menu button opens the account menu`
- `%s has no top bar at %i px; the bottom nav stays` (one test per value)
- `a guest keeps the guest top bar (Log in) on such a page`
- `on %s the current entry is %s at %i px` (one test per value)
- `a suspended account replaces the whole app, shell included`
- `while the startup refresh is rate limited, the shell says it is reconnecting`

### UNIT-01.6 — `apps/web/src/app/pageTitle.test.ts` (3)

- `a page names itself; the unread count is a prefix of that name`
- `the count keeps the name of a page that draws its own <title>`
- `leaving an inner page gives the outer page its title back`

### UNIT-01.7 — `apps/web/src/app/paths.test.ts` (1)

- `film twins: the tabs, one twin and the message hand-off`

### UNIT-01.8 — `apps/web/src/app/routeTitle.test.ts` (14)

- `%s is named %s` (one test per value)

### UNIT-01.9 — `apps/web/src/app/routes.test.tsx` (95)

- `%s → %s` (one test per value)
- `%s → %s for a guest` (one test per value)
- `/welcome/username → W-AUTH-06 after a first Google sign-in`
- `%s → %s for a Moderator` (one test per value)
- `%s → %s for an Admin` (one test per value)
- `/stats hands a member over to the stats tab of their cinema`
- `/settings opens Account`
- `a guest at %s is sent to Log in and comes back` (one test per value)
- `a guest can open %s` (one test per value)
- `a user at %s gets the ordinary not-found page` (one test per value)
- `a Moderator at %s gets the not-found page` (one test per value)
- `an unknown path is not found`
- `an Admin on a touch screen gets the desktop gate, not the admin screen`
- `an Admin in a window under 1024 px is asked to make it wider`
- `the landing page is for guests: W-AUTH-01`
- `/__design shows the components and tokens in development builds`

### UNIT-01.10 — `apps/web/src/app/section.test.ts` (14)

- `%s belongs to %s` (one test per value)

### UNIT-01.11 — `apps/web/src/app/shellOptions.test.tsx` (2)

- `on a phone the page's app bar: its title, Back to its parent and its actions`
- `on a desktop the page's action sits in the top bar`

### UNIT-01.12 — `apps/web/src/app/splash.test.tsx` (2)

- `on / the mark stays until the session is known, then goes`
- `any other page is not held back`

### UNIT-01.13 — `apps/web/src/app/topOfNewPage.test.tsx` (4)

- `a new page opens at the top`
- `Back, a filter in the address and a link to a part of a page keep the place`
- `a detail that opens beside its list keeps the place in the list`
- `a twin's detail that replaces the list opens at the top`

### UNIT-01.14 — `apps/web/src/auth/GoogleButton.test.tsx` (6)

- `without a client id nothing is shown and Google is not loaded`
- `renders Google's own dark pill button and hands over the ID token`
- `is drawn again at the new width after the window changed`
- `the button mounted last receives the token`
- `loads the Google script once when it is not there yet`
- `when the script cannot load, the page is told and nothing is shown`

### UNIT-01.15 — `apps/web/src/auth/GoogleSignIn.test.tsx` (3)

- `a rate-limited Google sign-in names the Retry-After wait (UI-122): %i s` (one test per value)

### UNIT-01.16 — `apps/web/src/auth/googleSignIn.test.ts` (1)

- `a credential that arrives when the session is already logged in leaves it ready again`

### UNIT-01.17 — `apps/web/src/auth/handoff.test.tsx` (16)

- `a valid code starts a web session with the user`
- `waits for a startup refresh in flight, so its answer cannot replace the session`
- `a startup refresh that is %s sends no code and is "failed"` (one test per value)
- `a logged-in browser sends its session with the code and never logs out first`
- `another user's code is refused and the browser keeps its own session`
- `a guest browser has no old session to end`
- `a used or expired code is "expired" and signs nobody in`
- `a suspended account is "suspended"`
- `no connection is "failed"`
- `redeems the code once, removes it from the address and opens the statistics`
- `a used or expired code asks to log in first, coming back to /stats`
- `a logged-in user without a code goes straight to their statistics`
- `a logged-in browser opened with another user's code stays logged in as itself`
- `a suspended account gets the suspended screen`
- `no connection: the page says so and can try the same code again`

### UNIT-01.18 — `apps/web/src/auth/load.test.ts` (1)

- `a 403 or a 404 hides the page as not found; anything else failed`

### UNIT-01.19 — `apps/web/src/auth/next.test.ts` (24)

- `a same-site path is kept: %s` (one test per value)
- `anything else goes home: %j` (one test per value)
- `an entry page goes home, so login never loops: %s` (one test per value)
- `carries the page to come back to`
- `home and unsafe pages need no next`
- `Create account and Forgot password carry the way back too (WID-005)`

### UNIT-01.20 — `apps/web/src/design/Banner.test.tsx` (3)

- `the bar across the content is a polite status`
- `the inline card has a title, a body and an action; a problem is an alert`
- `an inline note that is not a problem is a status`

### UNIT-01.21 — `apps/web/src/design/BlueTick.test.tsx` (3)

- `on its own the tick explains itself on keyboard focus and tap; Escape closes it`
- `inside a link it is not a second stop; the browser tooltip stays`
- `people have their own avatar colour, the same every time`

### UNIT-01.22 — `apps/web/src/design/Button.test.tsx` (8)

- `a primary button with an icon calls onClick`
- `loading shows the spinner and the verb, keeps the name and does not click`
- `disabled with a reason stays focusable, says why and does not click`
- `rate limited: "Try again in 0:42" counts down, then the button is back`
- `an icon-only button needs its label and shows it as a tooltip`
- `ButtonLink is a link with the button look`
- `a text colour given to a button replaces the variant's own`
- `a limited button is grey with a timer; a loading one keeps its colour`

### UNIT-01.23 — `apps/web/src/design/Chip.test.tsx` (4)

- `a selected filter chip shows a check icon, never colour only`
- `an unselected chip has no check, and toggles on click`
- `a removable chip is removed with a labelled button`
- `a disabled chip cannot be toggled`

### UNIT-01.24 — `apps/web/src/design/DateTimeField.test.tsx` (34)

- `%s` (one test per value)
- `looking back, a day without its year is the last one that has passed`
- `nonsense is not a date`
- `%s` (one test per value)
- `25:00 is not a time`
- `a date field and a 24-hour time field side by side, under one label`
- `typing a date keeps the time; a typed time keeps the date`
- `a date typed with its time sets both`
- `text that is not a date says how to write one`
- `unreadable text empties the value, so the form cannot save the old one`
- `an unreadable time empties the value until it can be read, whatever the date does`
- `a day picked in the calendar replaces unreadable text`
- `how to write it is said before the form's own error`
- `the calendar starts on Monday, strikes out the days that cannot be picked`
- `the calendar moves by month and closes with Escape`
- `the selected day gets the focus once the calendar is shown`
- `Escape on the calendar button closes the calendar`
- `the date and the time stack when the field is narrow`
- `a date-only field speaks YYYY-MM-DD and reads "Today · …" for today`
- `the error replaces the hint and marks both fields`

### UNIT-01.25 — `apps/web/src/design/Dialog.test.tsx` (6)

- `is a modal dialog named by its title, with the focus inside`
- `traps the focus: Tab from the last control goes back to the first`
- `Esc closes it and the focus returns to the opener`
- `has a labelled close button`
- `asks a question, focuses Cancel first, and the verb is the destructive confirm`
- `the page scrolls again when the last dialog closes, in any order`

### UNIT-01.26 — `apps/web/src/design/Icon.test.tsx` (1)

- `Icon draws a Material Symbol by name, hidden from screen readers and from the text`

### UNIT-01.27 — `apps/web/src/design/NotFound.test.tsx` (5)

- `one calm page, the copy of design/copy.md, never "blocked" or "private"`
- `opened from a link, its button goes to Home`
- `after the redirect of a log-in on its first page, the button goes to Home`
- `after another page of the app, the button goes back to it`
- `the tab names the page (RR-026)`

### UNIT-01.28 — `apps/web/src/design/PosterCard.test.tsx` (5)

- `is always a link to the film page`
- `is labelled with the title, year, watched and my rating`
- `shows the TMDB poster at a 2:3 ratio`
- `without a poster it shows the striped placeholder with the title`
- `a long title without spaces does not widen the card`

### UNIT-01.29 — `apps/web/src/design/RatingInput.test.tsx` (5)

- `is a slider read as "4.5 stars, adjustable"`
- `1–5 keys set full stars, Shift makes a half, arrows step by half`
- `a tap on a star gives the full star, a second tap the half`
- `` every half star is its own target: `<testId>.stars-3-5`, `<testId>.stars-4` ``
- ``clearable: Clear (`<testId>.clear`) removes the rating``

### UNIT-01.30 — `apps/web/src/design/RelationButton.test.tsx` (9)

- `matched: Message runs onMessage when the conversation must be opened first`
- `size S: Send request is an outlined square, not a filled one`
- `size S: a sent request is a dashed "sent" button that withdraws`
- `from %s, %s: the focus goes to the next state’s button` (one test per value)
- `the focus stays where the user moved it meanwhile`
- `in the profile header a sent request asks before it withdraws`
- `the twins pages ask in their own dialog, so the button does not ask again`

### UNIT-01.31 — `apps/web/src/design/Segmented.test.tsx` (5)

- `is a radiogroup with text labels; the chosen one is checked`
- `arrow keys move the choice and the focus; only the chosen one is in the tab order`
- `a click chooses`
- `the pills look draws each option on its own, the chosen one with a check`
- `limited by the profile: the reason is shown and tied to the group`

### UNIT-01.32 — `apps/web/src/design/Shelf.test.tsx` (9)

- `a subtitle under the title describes the shelf`
- `without items or an empty text it is not shown`
- `the row snaps its first item to the column edge, so it starts unscrolled (RR-028)`
- `the row has no scrollbar at any width`
- `the row follows the pointer, and letting go over a film does not open it`
- `a click that shakes a little still opens the film`
- `after a drag the next click and the Enter key open a film`
- `a finger is left to the browser, which scrolls the row itself`
- `a button let go outside the page ends the drag`

### UNIT-01.33 — `apps/web/src/design/Switch.test.tsx` (3)

- `is a switch named by its label and described by its line`
- `a click or Space turns it off and on`
- `disabled, it does not change`

### UNIT-01.34 — `apps/web/src/design/TextField.test.tsx` (9)

- `is labelled and takes typing`
- `an error is shown under the field and tied with aria-describedby`
- `a refusal keeps the text and shows the reason`
- `multi-line with a counter that appears near the limit`
- `a password can be shown and hidden`
- ``the error line carries `<testId>-error` for the acceptance tests``
- `a hidden label stays the accessible name`
- `the show-password button sits beside the input, not over it`
- `read-only`

### UNIT-01.35 — `apps/web/src/design/TicketCard.test.tsx` (4)

- `a Film Event ticket is a link read as film, day, time and venue`
- `the static ticket is no link: an eyebrow, a title, a line and the stub`
- `the stub has the weekday, the day and the time; tomorrow is named`
- `on the day, Open ticket page is its own link beside the event link`

### UNIT-01.36 — `apps/web/src/design/Toast.test.tsx` (6)

- `is a status message that leaves after 6 s`
- `pauses while hovered or focused`
- `its action runs and dismisses it`
- `useToast shows a toast from anywhere under the provider`
- `is drawn at the top of the page, outside the part that showed it`
- `a page can lift the toasts above its composer`

### UNIT-01.37 — `apps/web/src/design/chat.test.tsx` (10)

- `theirs: avatar and name link to the cinema, tick and role, text with its test id and links`
- `a spoiler is a veil with its test id; the text is not in the page until shown`
- `a moderator’s mark without a film reads "Marked as spoiler"`
- `deleted: the text is configurable`
- `actions: the hover bar has every action and the More button opens the menu`
- `on a touch screen there is no action bar, only the More button in the bubble row`
- `the field, Send and the spoiler eye carry their own test ids; Enter sends`
- `↑ in the empty field asks for the last message; a refusal is an alert`
- `opens at a point, focuses the first entry, runs one and gives the focus back`
- `Escape closes it`

### UNIT-01.38 — `apps/web/src/design/hooks.test.tsx` (2)

- `a section retries even when the connection is back as its error appears (RR-036)`
- `a section that did not fail, or is gone, does not retry (RR-036)`

### UNIT-01.39 — `apps/web/src/design/links.test.tsx` (3)

- `FilmLink, PersonLink and UserLink open the film, the person and the cinema`
- `a link can carry an element id (an option in a list box)`
- `paths keep the addresses of the current app`

### UNIT-01.40 — `apps/web/src/design/motion.test.ts` (10)

- `a picture still on its way is hidden and fades in when it has loaded`
- `one that fails to load is not left hidden`
- `one that is already there, or a browser without animations, is left alone`
- `crossfades the main part, shorter with reduced motion`
- `Issue 505: a row further down is shown until it comes into view`
- `its posters then come 40 ms apart, at most 440 ms in all, once a fifth is in view`
- `a row that stops at the edge of the window does not stay hidden`
- `a row in view from the start is held at once, and shown even if nobody reports it`
- `the clean-up leaves every poster shown`
- `with reduced motion, or without IntersectionObserver, posters are simply there`

### UNIT-01.41 — `apps/web/src/design/palette.test.ts` (1)

- `no default palette, arbitrary colours or font sizes under src/ (only tokens)`

### UNIT-01.42 — `apps/web/src/design/social.test.tsx` (6)

- `underlined page tabs: links, the current one marked, a count with its words`
- `the pill is amber from 60 % with the number and MATCH; lower ones stay neutral`
- `the ring says MATCH under the number`
- `look="outline" draws Send request and Message outlined; Accept stays filled`
- `the key part is bold, the rest is not`
- `labels are never cut: options keep their text width`

### UNIT-01.43 — `apps/web/src/design/staff.test.tsx` (9)

- `currentKey marks the row just added; a sorted column without onSort shows its order`
- `the arrows tell the page the row they reached; a page can keep j and k`
- `an empty table keeps its header, with the empty state and the footer inside`
- `Moderator is the amber gavel; Active has no box`
- `a read-only switch is not faded and does not change; the warning tone is amber`
- `a plain sans title with a small mono label above it`
- `the filled destructive verb uses danger.fill`
- `its radio covers the whole chip, not a 1 px dot`
- `the badge is read with the screen’s own word`

### UNIT-01.44 — `apps/web/src/design/tokens.test.ts` (7)

- `says it is generated`
- `has the semantic colours of the dark theme, with the agreed accent fill`
- `keeps the light theme available`
- `removes the default Tailwind palette`
- `has fonts, type scale, spacing, radius, elevation, motion and breakpoints`
- `has the durations and the easing that motion.ts repeats`
- `running the generator again changes nothing`

### UNIT-01.45 — `apps/web/src/design/veils.test.tsx` (4)

- `the text is not in the page until the reader shows it`
- `the keyboard focus goes to the text it shows`
- `staff text is absent until revealed; X reveals it too`
- `the cover says it opens; the compact one in a list says hidden (WST-006)`

### UNIT-01.46 — `apps/web/src/features/chat/Discover.test.tsx` (33)

- `lists public rooms sorted by members with their size; a full one says so`
- `the Discover button of the list shows it is the current page (RR-060)`
- `the card grid counts columns by the pane width`
- `searching asks the server with the words`
- `no results: names the search and offers Create room`
- `a room I am in opens directly`
- `shows the room and Join takes me in with a toast`
- `a full room cannot be joined`
- `a room that filled up meanwhile says so; Cancel closes`
- `a private room is created and opens`
- `an unverified account is told public rooms need verification, and nothing is sent`
- `a verified account can choose Public`
- `a refused name says why under the field`
- `on a phone it is a page with a way back (WSO-018)`
- `the new room says I created it, and when (WSO-025)`
- `a name under 3 characters is not sent`
- `says only that it is full, without the invitation to join (WSO-019)`
- `a valid code takes me into the room`
- `an invalid code says so in copy.md words`
- `a code for a full room says the room is full`
- `Join waits for all 8 characters`
- `Join looks off until all 8 are in (WSO-016)`
- `is offered by name and pasted (W-CHAT-03.paste)`
- `that is not a code is never shown`
- `%s is no code and is not shown` (one test per value)
- `is not read before the browser allows it`
- `closing goes back to the rooms page`
- `a code too long without spaces is cut to 8`
- `a public room’s link shows its preview, and Join opens the room`
- `Cancel goes back to Rooms`
- `without a preview (private, closed, unknown) the link stays Not found`

### UNIT-01.47 — `apps/web/src/features/chat/InfoPane.test.tsx` (25)

- `the owner sees the room, Edit room, Members, Invite codes, Removed users, Leave and Report`
- `a member sees neither Edit room, Invite codes nor Removed users`
- `Esc closes the pane over the timeline`
- `the pane over the timeline takes focus and gives it back when it closes`
- `the owner edits the name and description`
- `leaving as the owner names the next owner; leaving goes back to Rooms`
- `the last member is told the room will be closed`
- `lists the members with their roles; the count and my role on top`
- `the owner removes a member after confirming`
- `the owner appoints a room moderator`
- `a room moderator cannot remove another moderator or change roles`
- `a 40-character name without spaces stays in its row`
- `lists the active codes; Copy copies with a toast; New code adds one`
- `revoking asks first`
- `no codes yet: Create new code`
- `too many codes: the server’s limit is shown`
- `lists removed people and Allow to rejoin takes one off`
- `a member with a photo shows it; one without shows initials`
- `each member row says since when they are in the room`
- `the leave confirmation names the server’s successor`
- `with members left but no successor, the owner is told the room will be closed`
- `a successor who is a room moderator is named as the longest-standing one`
- `names the remover, "you", a deleted remover, and nobody when unknown`
- `revoked and expired codes are listed struck through with why`
- `no earlier codes (or no answer): no section`

### UNIT-01.48 — `apps/web/src/features/chat/RoomsPage.test.tsx` (75)

- `Rooms lists the rooms with their unread counters; Messages the conversations`
- `Create, Join code and Discover open their pages`
- `at 820 px the list is 320 px wide and its buttons are compact`
- `the rooms page lifts toasts above the composer`
- `searching my rooms filters the list by name`
- `no rooms yet: the empty state offers Discover rooms`
- `only conversations: Messages opens first, and its empty Rooms tab says so (UI-148)`
- `no conversations: Find film twins`
- `a list that fails to load offers Try again`
- `a guest is sent to Log in and back`
- `a 40-character room name without spaces is cut with an ellipsis, not overflowing`
- `shows the room, its messages with names, 24-hour times and a day separator; marks it read`
- `reading a room clears its share of the Rooms badge`
- `the timeline stays at the bottom while its content grows`
- `the rooms page fills the shell instead of the whole window`
- `an https link opens in a new tab; anything else stays text (UI-096)`
- `the unread messages start under a New messages rule`
- `a spoiler stays veiled until this reader shows it, and names its film as a link`
- `sending posts the text and shows the message; the composer empties`
- `a refused message keeps the text and says why in copy.md words`
- `too many messages: Send counts down and the text stays`
- `a message that cannot reach the server says Not sent and Retry sends it again`
- `a spoiler tag picks the film and is sent with the message`
- `the eye tags the next message at once, so typing and Send stay in reach`
- `a room moderator marks someone else’s message as a spoiler`
- `without hover: the visible More button opens the same actions (FR-11.17)`
- `the owner sees a blocked member’s message collapsed, with its actions (SR-16)`
- `a member sees no Mark as spoiler and no Delete on others’ messages`
- `deleting my own message asks first, then shows Message deleted`
- `a room that is gone or hidden shows Nothing here inside the page, with Back to Rooms`
- `a send answered 404 means I was removed: the composer is replaced (removed-while-inside)`
- `no messages yet: Say hello, and the owner can invite people`
- `a Movie Night card in the timeline is the night’s own card (W-NIGHT-01)`
- `a live night in its own room does not offer to open the room (RR-062)`
- `a Film Event card in the timeline is the event’s own card (W-EVENT-03)`
- `a card whose night is gone still opens it`
- `Nights and events opens the room’s plans`
- `a new message arrives live; a message I was shown is never doubled`
- `a message that arrives then is shown once the room has loaded`
- `a message the page already has keeps what the page says`
- `a message deleted then does not come back with the page`
- `the connection opening then reads the messages again`
- `another member who leaves then is counted out once`
- `removed while inside: the composer goes and the room says so`
- `a closed room says so`
- `a dropped connection says Reconnecting… until it is back`
- `back online: missed messages load and the banner counts them (UI-178)`
- `the header names the match with the score; the cinema pane links to their cinema`
- `the other person's messages offer Copy and Report, not Block`
- `an empty conversation says hello to the match by name (UI-153)`
- `a conversation with someone no longer a twin still opens, without a score`
- `the list has its own header`
- `a room opens full screen with a way back`
- `a room that fails to load keeps the way back`
- `a bubble shows the author’s photo, read once per author with my token`
- `a photo that cannot be read leaves the initials`
- `a conversation row, its header and the cinema pane show the other person’s photo`
- `without photos the rows keep their initials`
- `` the header names the other person from the room’s `other` ``
- ``without `other` the members still name them``
- `a room row reads "{author}: {preview}" and the time of today`
- `my own message reads "You:"; older ones say Yesterday or the day`
- `a spoiler names its film, a deleted message and a card say what they are`
- `a message in the open room changes its row and moves it, without an unread count`
- `a busy open room does not keep the list waiting`
- `a message in the open room does not hide the count of another room`
- `a muted room’s unread stays out of the tab and the Rooms badge`
- `Room info mutes and unmutes the room`
- `a private conversation is muted from its cinema pane`
- `` Reply quotes the message over the composer and sends `reply_to` ``
- `the quote can be dropped before sending`
- `a reply shows its quote: text, spoiler, deleted or unavailable`
- `a reply that cannot be sent keeps the text and drops the quote`
- `another member becomes the owner: their badge says Owner`
- `I become the owner: Room info offers the owner’s tools`

### UNIT-01.49 — `apps/web/src/features/chat/liveRoom.test.tsx` (40)

- `deleted by somebody else: its words are nowhere (WSO-001)`
- `marked as a spoiler: the quote says Spoiler (WSO-002)`
- `deleted while I answer it: its words leave the composer too`
- `a member’s own open room loses their messages at once (WSO-044)`
- `who runs the room gets them collapsed (SR-16)`
- `the blocked side loses them when they come back to the page (WID-033)`
- `the blocked side loses them as soon as the room changes (SEC-CHAT-16)`
- `coming back reads every loaded page, and keeps a message that arrives meanwhile`
- `takes the blocker back to Rooms`
- `hides the conversation before it says so`
- `is Not found for the other side when they write, never why`
- `is Not found for them when they come back to the page`
- `the newcomer’s first message brings the right member count (WSO-004)`
- `somebody who leaves is counted by the server, not from the old number (WSO-004)`
- `opening Members reads the count with the list (WSO-004)`
- `a new role and a new name show after coming back (WSO-005, WSO-006)`
- `the list hears of a new name with the next message, and the room follows (WSO-006)`
- `a room I was removed from stays in the list while it is open (WSO-007)`
- `somebody who joins is counted when the room tells it changed (WSO-004)`
- `a new role and a new name show when the room tells it changed (WSO-005, WSO-006)`
- `another room that changed leaves this one as it is`
- `the banner counts what the return to the page already read`
- `the banner shows when the return to the page overtakes the read of the reconnect`
- `without a lost connection there is no banner`
- `a message that came live while the tab was hidden is read on return`
- `messages a hidden tab reads after a reconnect stay unread until the return`
- `sending goes to my new message (WSO-008)`
- `others’ new messages are counted on a button that goes there (WSO-009)`
- `%s keeps the room and what I typed (WSO-017)` (one test per value)
- `a word: the name alone is not blamed`
- `a link in it: the description is wrong`
- `Edit room says the same`
- `deleting a message moves it to the next one`
- `a revoked code moves to Earlier codes and the focus to Back; Back returns to the row (WSO-022)`
- `New says what each kind is and opens its form over the room (WSO-041)`
- `a private conversation offers only a Movie Night`
- `the Messages tab without conversations does not speak of rooms (WSO-024)`
- `the phone list has one bar, with the bell (WSO-028)`
- `Mute counters is a row that says OFF or ON (WSO-026)`

### UNIT-01.50 — `apps/web/src/features/chat/notice.test.ts` (1)

- `a room_owner notice opens the room`

### UNIT-01.51 — `apps/web/src/features/chat/timeline.test.ts` (8)

- `is deleted in the replies that quote it too (WSO-001)`
- `is unavailable in them when moderation removed it`
- `changes a reply whose original is not loaded`
- `hides the words in the replies that quote it (WSO-002)`
- `taken off shows the message and the quote again`
- `taken off a message that is not loaded keeps the quote hidden`
- `takes away their messages and their words in replies`
- `collapses them for who runs the room (SR-16)`

### UNIT-01.52 — `apps/web/src/features/discovery/ComingSoonScreen.test.tsx` (17)

- `a guest sees the films by month, with dates, a worldwide label and the attribution`
- `the line under the title describes the order`
- `the films without a poster come last, in a group of their own`
- `in the list view the films without a poster show their whole date`
- `the last month shows its count only once it is whole`
- `a genre filters the list and is kept in the address`
- `only the genres with upcoming films are offered`
- `a genre with nothing coming says so and leads back to all genres`
- `a guest's bookmark asks to log in and stays on the page (WDI-033)`
- `a member adds a film to the watchlist and takes it off again`
- `the bookmarks come from one call for the whole page (BG-PROF-09)`
- `the list view is a choice kept in the address`
- `more films load at the end of the reel`
- `Back from a film shows the same films at the same place, without asking again`
- `opened again from a link, it starts at its top with fresh films`
- `a failed load offers Try again`
- `a long title without spaces wraps`

### UNIT-01.53 — `apps/web/src/features/discovery/FilmScreen.test.tsx` (38)

- `a guest sees the film, its facts, links to its people and the TMDB attribution`
- `Where to watch follows the account country and links to the region setting`
- `a guest sees Turkey with "Log in to change"`
- `no platform in the country: one quiet line, with the country and Change`
- `without details the basics show with a notice and Try again`
- `a guest who presses Rate, Log, Watchlist or Add to list is asked to log in`
- `a member's Log and Add to list open the profile area's dialogs for this film`
- `a member's Log → Add a review saves the log, then the review, and refreshes the page`
- `a member adds the film to the watchlist and takes it off again`
- `a member rates the film inline`
- `a logged film shows the logs card with the current rating`
- `reviews: average, a veiled spoiler, Report for others and Edit in your diary for mine`
- `a guest gets no Report menu on reviews`
- `"People who liked this also liked" links each film`
- `a missing or hidden film shows Nothing here`
- `an address that is not a film id shows Nothing here without calling the API`
- `a failed load offers Try again`
- `a long title without spaces wraps instead of overflowing`
- `an upcoming film says when it releases in Turkey (BG-CAT-01)`
- `a released film has no release banner`
- `Where to watch groups platforms by stream, rent and buy, with logos (BG-CAT-08)`
- `a platform opens only an https address, as on mobile`
- `the rating distribution draws bars next to the average; none without it (BG-PROF-17)`
- `my logs say how often and when, and link to the last entry (BG-PROF-08)`
- `without the viewings my logs keep "You watched this"`
- `a review's ⋯ menu can block its author by id (BG-PROF-18)`
- `a review shows its author's photo, and the initial without a version`
- `a photo that cannot be read leaves the initial`
- `my rating changes the Solaris rating without a reload (WDI-002)`
- `clearing my rating keeps the keyboard on Clear (WDI-020)`
- `my new review joins the list without a reload, from the fresh first page (WDI-003)`
- `a page asked for before the fresh first page is not added to it`
- `an unreleased film offers only Watchlist and Add to list (WDI-029)`
- `a film out abroad but not yet in Turkey can be logged and rated`
- `my last entry is a row with its date and the rating of that time (WDI-030)`
- `the count stands beside "Newest first" once every review is here (WDI-031)`
- `the directors open the cast (WDI-031)`
- `blocking an author from a review says so as a success (WID-013)`

### UNIT-01.54 — `apps/web/src/features/discovery/HomeScreen.test.tsx` (27)

- `match requests and film twins show the photos, else the initial`
- `shows every section`
- `For you tiles show the predicted rating; the shelves say what they hold`
- `popular films carry no predicted rating`
- `with too few ratings: popular films with the hint and the twins progress`
- `a new account gets the welcome steps`
- `the first step says 10 films while the recommender is unavailable`
- `on the day of the event the ticket says today`
- `a live night offers Join chat in its room`
- `my nights come from one read across my rooms, named by their room (BG-SCR-01)`
- `an empty "my nights" answer still looks in my rooms (placeholder, BG-SCR-01)`
- `without "my nights", nights are read from at most ten rooms`
- `a failed For you offers Try again`
- `is another film of For you every day, the same all day`
- `shows its wide picture, director and runtime, and opens the film`
- `without the film page the poster stands behind the title`
- `saves the film to my watchlist, on a touch screen too`
- `popular films are not called a pick for me; without films there is no pick`
- `a vote shows the first candidates, a decided night only its film`
- `it stands over the tickets, in the rail on a wide screen`
- `a night weeks away carries its date, one this week its weekday (WDI-008)`
- `every block that could not load says so and can be tried again (WDI-009)`
- `what failed offline loads again when the connection is back (WPR-051)`
- `a ticket has its poster (FR-14.4), on the day also the ticket page (WDI-026)`
- `Coming soon marks the films of my watchlist (WDI-028)`
- `match requests have their title; the first Home has one Rate films (WDI-034)`
- `the match requests card stands under its title (WDI-034)`

### UNIT-01.55 — `apps/web/src/features/discovery/PersonScreen.test.tsx` (12)

- `a guest sees the name, the filmography by role and the TMDB attribution`
- `Oldest first reverses the filmography`
- `without a photo or a biography: initials and "No biography yet."`
- `with no stored film the page says so without talking about caching`
- `an actor with a character`
- `a missing person shows Nothing here`
- `a person address that is not an id shows Nothing here`
- `a failed load offers Try again`
- `a long name without spaces wraps in its column`
- `known for comes from the server (BG-CAT-06)`
- `my watched films are marked and counted (BG-PROF-09)`
- `without states nothing is marked`

### UNIT-01.56 — `apps/web/src/features/discovery/SearchScreen.test.tsx` (37)

- `films and people for the words, with the heading`
- `nothing found says so`
- `a genre narrows the films; no match offers Clear filters`
- `a year range is sent; an impossible one is refused before asking`
- `a range is typed in one go: the focus stays in the year fields`
- `the list view is kept in the address`
- `Back from a film shows the same results at the same place, without asking again`
- `Back between two searches shows the first one again, and it can load more`
- `Load more appends the next page; a failure keeps what is shown`
- `a failed search offers Try again`
- `a guest who presses Rate on a poster is asked to log in`
- `a member adds a film to the watchlist from its poster`
- `on a phone the filters open in a sheet with their count`
- `on a phone the results are three a row and the toolbar is one row`
- `on a desktop the filters open in a dialog, not a side panel`
- `a member on a tablet types the search in the page field`
- `a guest on a tablet gets one search field, not one in the bar and one on the page`
- `a director filter shows the person as a removable chip`
- `a long title without spaces stays inside its card`
- `the count reads the server total, and the director shows in the list (BG-CAT-02, -03)`
- `without a total or director the page counts what it shows (placeholder)`
- `the sort menu sends sort; several genres send genre_match=any (BG-CAT-03, -04)`
- `a member sees "Watched 2×" on a rewatched film (BG-PROF-09)`
- `the director filter searches directors only (BG-CAT-05)`
- `rating from a poster starts at my rating and changes the card (WDI-004)`
- `my rating can be cleared from a poster (WDI-004)`
- `the bookmark shows the watchlist and takes the film off again (WDI-004)`
- `a log from a poster marks the film as watched (WDI-004)`
- `a guest who presses Log is asked to "log films" (WID-039)`
- `in the list each film has a menu with the same actions (WDI-032)`
- `× clears the search, not only the field, and keeps the focus (WDI-010)`
- `"Single year" applies at once when a range is active (WDI-011)`
- `the year slider sets the range when it is let go (WDI-032)`
- `the focus stays near a control that goes away (WDI-020)`
- `the last Load more moves the focus to the first new film (WDI-020)`
- `the filter sheet says how many films it shows (WDI-032)`
- `while loading the page says "Searching…" (WDI-035)`

### UNIT-01.57 — `apps/web/src/features/discovery/TopBarSearch.test.tsx` (10)

- `focus opens suggestions: Coming soon and genres`
- `typing suggests films and people; a film opens its page`
- `a person is suggested with their role`
- `arrows highlight a row with aria-selected, Enter opens it`
- `Enter without a highlighted row opens the results page and remembers the search`
- `"See all results" opens the results page`
- `no match says so`
- `Escape closes the dropdown`
- `a results page opened from its address has its words in the field (WDI-001)`
- `removing a recent search by keyboard goes back to the field (WDI-020)`

### UNIT-01.58 — `apps/web/src/features/discovery/parts.test.tsx` (2)

- `after the redirect of a log-in on the first page of a tab, it goes to Home`
- `after another page of the app, it goes back to it`

### UNIT-01.59 — `apps/web/src/features/discovery/film/Reviews.test.tsx` (2)

- `a review card shows the author’s display name and tick, linking to the cinema`
- `without a display name the card shows the username`

### UNIT-01.60 — `apps/web/src/features/discovery/search/query.test.ts` (4)

- `logging out forgets them, so the next user of the browser does not see them`
- `a suspended account forgets them too`
- `a refreshed session keeps them`
- `a guest keeps them while no one signs in or out`

### UNIT-01.61 — `apps/web/src/features/identity/AccountScreen.test.tsx` (24)

- `a dialog keeps its text when the window crosses a layout width`
- `shows the sign-in details, sessions and deletion in the settings column`
- `changing the username saves it and says Saved.`
- `a verified account is told why it keeps its username (SR-34, #407)`
- `a taken username is said under the field`
- `the password row says when it was last changed, else just Set (BG-ID-05)`
- `without the date the password row says Set`
- `a new username is checked while typing; the current one is not (BG-ID-01)`
- `the new password gets the strength meter with the account as hints (BG-ID-02)`
- `a wrong current password is said under it, and the change is sent once`
- `a short new password is explained before anything is sent`
- `a changed password closes the dialog and says other devices were logged out`
- `without a password: Set a password e-mails a link`
- `disconnecting Google says other devices were logged out`
- `connecting Google sends the ID token and says so`
- `a Google account that is someone else's is said`
- `Log out ends the session and goes to the landing page`
- `Log out everywhere confirms by the sign-in methods, then ends every session`
- `a wrong password does not delete the account`
- `too many deletion attempts name the Retry-After wait (UI-122): %s s` (one test per value)
- `deleting the account ends the session and the landing page says so`
- `an Admin cannot delete the account and is told why`
- `a long e-mail (40+ characters, no spaces) wraps on a phone`

### UNIT-01.62 — `apps/web/src/features/identity/LinkPages.test.tsx` (31)

- `without an e-mail from the page before, it shows the general ticket and no resend`
- `the reset variant says the same for every address and goes back to Log in`
- `an address that is not an e-mail is explained before anything is sent`
- `a rate limit counts down instead of saying it failed (UI-131)`
- `opening the link verifies nothing: it names the account and asks for the password`
- `the password and the button verify once and offer Log in`
- `a wrong password is explained and the same link can try again`
- `an empty password is explained before anything is sent`
- `a used or expired link offers a new link and Log in (UI-059)`
- `without a token (a reload) it asks to open the mail link again (WID-002)`
- `a link pasted into the same tab opens it, and leaves the address`
- `a limited new link counts down instead of blaming the connection (WID-007)`
- `no connection can check the same link again`
- `without a link token the page asks to open the mail link again`
- `the token is kept in no storage and not in the address (WID-002)`
- `a link pasted into the same tab opens it and is kept nowhere either`
- `a newer link pasted over an expired one starts anew and saves with its own token`
- `a short password is explained and the link stays usable`
- `a new password is saved with the token, and Log in is offered`
- `a used link says it expired on open, before the form (BG-ID-03)`
- `a usable link shows the form, with the strength meter (BG-ID-02)`
- `a used link says it expired after Save and offers a new one`
- `opened by anyone but a first Google sign-in, it goes on to Home (UI-125)`
- `"Now open" shows only a name the user can have (WID-037)`
- `a guest is asked to log in first`
- `says the account is suspended and offers only Log out`
- `shows the reason and the end date from the suspension notice (BG-ID-04)`
- `a suspension without an end reads "Until it's lifted."`
- `without a notice the page has no date and no reason card`
- `a guest at the root address sees the landing page, not Home`
- `after an account deletion it says so once, then forgets it`

### UNIT-01.63 — `apps/web/src/features/identity/LoginScreen.test.tsx` (27)

- `the wordmark goes to the start page; a visit that began here also goes there with Back (RR-034)`
- `at %i px the logo is one link, never a link inside a link (#406)` (one test per value)
- `shows the form outside the shell, with the logo, labelled fields and the ways on`
- `logging in starts the session and goes back to the page in next`
- `a next that points to another site is ignored`
- `a logged-in user who opens Log in goes on to the page in next`
- `wrong e-mail or password: one message under the password, focused; the e-mail stays`
- `empty fields are asked for before anything is sent`
- `an unverified e-mail gets the notice, and Resend link sends a new one`
- `too many attempts: the notice, and the button counts down Retry-After`
- `too many attempts: a short Retry-After is said in seconds (UI-122)`
- `the limit of one account leaves the other accounts free (WID-003)`
- `a limited resend says how long to wait and keeps the notice (WID-007)`
- `Create account, Forgot password and back keep the way back (WID-005)`
- `a next to another site is not handed on (WID-005)`
- `goes to the page before`
- `goes to the start page when a guest was sent here from the first page of the tab`
- `no connection says so`
- `a suspended account gets the suspended screen`
- `a refused login asks the suspension notice with the typed e-mail and password`
- `the suspended screen names the support address as a mail link`
- `Forgot password carries the e-mail typed so far`
- `a first Google sign-in goes to Choose your username, then on to next`
- `a long e-mail (40+ characters, no spaces) in the unverified notice wraps`
- `asks to log in in the browser, then opens the statistics`

### UNIT-01.64 — `apps/web/src/features/identity/PosterWall.test.tsx` (7)

- `shows popular films on the landing page, for the eye only, with the TMDB credit`
- `on the sign-in pages at $width px only the wall in sight is drawn` (one test per value)
- `a phone has no wall on the sign-in pages, so it asks for no films`
- `the films are asked for once in a tab, and again only after a failure`
- `a column is made of equal copies, so its loop has no seam`
- `keeps its coloured tiles when the films cannot be read`

### UNIT-01.65 — `apps/web/src/features/identity/RegisterScreen.test.tsx` (17)

- `a valid form creates the account and opens Check your inbox with the e-mail`
- `invalid fields are explained before anything is sent, under each field`
- `the way back goes on through Check your inbox to Log in (WID-005)`
- `a next to another site is ignored after signing up (WID-005)`
- `Change it keeps what was typed and says why the name is held (WID-008)`
- `a message clears as soon as its field is fine (UI-058)`
- `a taken username is said under the username`
- `a weak password: the server's reason under the password`
- `a rate limit counts down on the button`
- `the consent line and the way to Log in`
- `Google comes first when configured`
- `the username is checked after a pause: Checking, then Available`
- `a taken or reserved username says so under the field before sending`
- `a failed check shows nothing: the server decides when the form is sent`
- `the strength meter shows the score and the reason, with the hints sent`
- `a strong password reads STRONG · 4/4 and Strong password`
- `an answer without a verdict leaves the plain hint and no meter`

### UNIT-01.66 — `apps/web/src/features/identity/SettingsScreens.test.tsx` (33)

- `a guest at %s is sent to Log in` (one test per value)
- `on a phone /settings is the list of sections with Log out`
- `on a phone the settings list keeps the app bar, a way back and Profile as current`
- `on a tablet a settings section keeps the app bar`
- `logged out in another tab: the page goes to Log in, which says why`
- `a section that failed offline loads again when the browser is back online (RR-036)`
- `what each level means is on phones too, under the sections (RR-033)`
- `shows each level, and a change saves only that field`
- `a failed save keeps the previous level and offers Try again`
- `while a rate limit runs the wait is said and no choice looks saved (WID-016)`
- `the choices work again when the wait is over (WID-016)`
- `the film-twins switch saves and explains what off means`
- `the switch does not claim nobody sees my ratings (UI-187)`
- `who sees my ratings follows the Diary after the profile limit (UI-187): profile %s, diary %s` (one test per value)
- `the visitor preview says a matches-only cinema is "not found"`
- `the preview shows what the server says a viewer sees (BG-ID-06)`
- `a server preview with the cinema hidden says "not found"`
- `a load error offers Try again`
- `lists blocked users as plain names with dates; Unblock confirms and removes`
- `Load more reads the next page`
- `a long username (no spaces) wraps`
- `choosing a country saves it; typing in the search does not`
- `the list comes from the server, Turkey first, and is searched by name (BG-ID-07)`
- `the keyboard picks a country with the arrows and Enter`
- `a failed save says the country is kept and offers Try again (WID-034)`
- `the arrow keys keep the active country in view (WID-014)`
- `ArrowDown on the closed picker opens it (RR-037)`

### UNIT-01.67 — `apps/web/src/features/profile/photo.test.ts` (4)

- `only JPEG, PNG and WebP up to 5 MB are offered for cropping`
- `the first crop is the largest centred square`
- `zooming keeps the centre and stays inside the image`
- `moving the image moves the kept square the other way, never past an edge`

### UNIT-01.68 — `apps/web/src/features/profile/cinema/CinemaPage.test.tsx` (50)

- `a guest sees the lobby, every film is a link and there is no owner or safety control`
- `a hidden or unknown cinema is the not-found page and shows nothing of it`
- `sections the owner keeps private are simply missing, with no lock or text`
- `a twin who is a match shows the match percent and Message`
- `the relation comes from its own route, also past the bounded match lists`
- `a received request shows Accept from the relation route`
- `a sent request shows Request sent and Withdraw from the relation route`
- `without a match Message waits with its reason, and Send request sends one`
- `the ⋯ menu shares the cinema link and says when copying failed`
- `after blocking, the blocker is told and pointed to Blocked users`
- `on a phone the owner's name is centred with the rest of the header`
- `a 40+ character name without spaces wraps instead of overflowing`
- `the owner gets Edit cinema, Share and the photo button, not the safety menu`
- `the Watchlist and Watched shelves have paging arrows when they overflow`
- `the Watched shelf sorts and filters in the Watched page’s words`
- `without a bio the owner sees where it goes; a visitor sees no bio line`
- `an empty lobby invites to set it up and its frames open the picker`
- `edit mode saves the name and bio and says the lobby is saved`
- `an unset display name stays unset: the username is only a placeholder (UI-173)`
- `clearing the display name removes it and the cinema shows the username (BG-PROF-06)`
- `a refused bio keeps the text and says why`
- `Cancel with changes asks before leaving edit mode`
- `the favorites picker adds from the search, moves and saves the four in order`
- `when the four are full the picker asks which one to replace`
- `a grid of watched films, each a link, with the way back to the cinema`
- `the caption gives the shelf total (BG-PROF-03)`
- `a hidden shelf is the not-found page`
- `the counts line shows films, reviews and lists and leaves out a hidden count`
- `without counts there is no counts line`
- `sections the lobby says are hidden are neither asked nor shown`
- `a lobby with every section false (not known yet) still asks each section`
- `a verified cinema names its account type next to the tick`
- `a tick without an account type has no type line`
- `shelf kickers give the exact total; a total of 0 next to films is unknown`
- `unreleased watchlist films carry "Coming soon" with their date`
- `Escape asks before changed favorites are lost, and not without changes (WPR-007)`
- `Replace on a frame in edit mode swaps that frame (WPR-008)`
- `a full four asks in the title, with the focus on the first frame (WPR-022, WPR-050)`
- `a selected frame moves with the arrow keys and goes with Delete (WPR-023)`
- `Escape on a selected frame only lets it go`
- `a frame is dragged to another place, a result into an empty slot (WPR-023)`
- `the name is focused, and Edit cinema again after leaving (WPR-046)`
- `a refused name is blamed on the name, also when the bio changed (WPR-009)`
- `a refused bio beside a clean new name is blamed on the bio (WPR-009)`
- `a half-failed save says which half, and shows what is stored (WPR-045)`
- `a frame is moved with the keys, by drag and from the handle’s menu (WPR-023)`
- `the shelves stay under the favorites (WPR-025)`
- `the hint about a missing name goes with the first letter (WPR-037)`
- `private statistics leave no trace on it (WPR-026)`
- `large counts are grouped (WPR-048)`

### UNIT-01.69 — `apps/web/src/features/profile/cinema/CinemaPage.verified.test.tsx` (2)

- `the header says "· Film club" and the tick names the type`
- `without the type the tick stays, with the general tooltip and no type`

### UNIT-01.70 — `apps/web/src/features/profile/cinema/ProfilePhoto.test.tsx` (1)

- `an uploaded photo shows in the top bar at once, and a removed one goes away`

### UNIT-01.71 — `apps/web/src/features/profile/diary/Diary.test.tsx` (58)

- `my diary lists the entries by month with their film links and actions`
- `a visitor reads the diary without any owner action`
- `a hidden diary is the not-found page`
- `a spoiler review stays veiled for a visitor until they show it`
- `my own spoiler review is open in my diary, with a Spoiler label`
- `deleting asks first, says what goes, removes the row and offers Undo (BG-PROF-14)`
- `the edit dialog changes the rating and saves the entry`
- `the year filter shows the month list with the counts of that year`
- `the diary opens on the newest entry’s year with its months`
- `my empty diary invites to log the first film`
- `a long film title wraps in its row`
- `on a phone the entry actions are one ⋯ menu`
- `saving without a film asks for it and keeps the form`
- `a film found by search is logged with its rating and the toast links to the diary`
- `while saving, Ctrl+Enter and Add a review do not log the film again`
- `the watched date reads "Today · …" and takes a typed day`
- `↓ and Enter choose a film from the results`
- `a film searched with no match says so`
- `the draft is kept on this device under its owner (#405)`
- `a review marked as a spoiler is saved for the entry`
- `a refused review keeps the text and gives the reason`
- `my watchlist is a grid; Remove takes a film off and Undo puts it back`
- `a visitor sees the films without Remove, and an empty visited watchlist says so`
- `a hidden watchlist is the not-found page`
- `the title is centred on the poster like the rest of the row (RR-042)`
- `the caption gives the watchlist total (BG-PROF-03)`
- `unreleased films carry their date on the poster and under the title (BG-PROF-04)`
- `the Unreleased chip asks only unreleased films and counts them (BG-PROF-05)`
- `an Unreleased answer with released films (not filtered yet) shows none of them`
- `the Release date sort asks the watchlist by release (BG-PROF-05)`
- `Undo brings the deleted entry back with its id (BG-PROF-14)`
- `an Undo that comes too late says the entry cannot come back`
- `the month list counts come from the diary even when statistics are hidden (BG-PROF-13)`
- `an entry link opens the entry over the diary (BG-PROF-15)`
- `the owner edits and deletes from the entry panel`
- `an entry link the API does not answer leaves the diary as it is`
- `a result I watched twice says "Watched 2×" and the line names the director`
- `the month counts follow a delete and its Undo (WPR-002)`
- `an entry moved to an earlier day takes its place in the order (WPR-003)`
- `an entry moved to another year leaves the year shown (WPR-003)`
- `an unreadable date is not saved in the edit dialog (WPR-001)`
- `a month heading gives the month’s whole count while more are on the next page (WPR-012)`
- `a failed Load more says so and can be tried again (WPR-013)`
- `a diary that failed offline loads again with the connection (WPR-051)`
- `the year and the month are in the address, for Back and links (WPR-004, WPR-021)`
- `a click on a row opens its entry beside the diary; Escape closes it (WPR-005)`
- `the keyboard opens an entry from its day`
- `on a phone the entry is a sheet`
- `Log a film is in the top bar and there is no back link (WPR-015)`
- `typing searches at once, and after choosing a film the keys rate it (WPR-006, WPR-016)`
- `an unreadable watch date is not logged (WPR-001)`
- `View in diary opens the entry in the year it was watched (WPR-004)`
- `a save that did not get through offers Try again (WPR-017)`
- `R saves and opens the review editor (WPR-035)`
- `the chosen film keeps its director (WPR-034)`
- `an unreleased film has no Log action (WPR-018)`
- `the caption follows a log from the watchlist, with the unreleased count (WPR-019, WPR-020)`
- `the sort and the Unreleased filter are in the address (WPR-021)`

### UNIT-01.72 — `apps/web/src/features/profile/diary/reviewDrafts.test.ts` (6)

- `logging out forgets every review draft and nothing else`
- `a suspension forgets them too`
- `a refreshed session of the same account keeps them`
- `signing in as another account without a logout (a hand-off) forgets the first one's`
- `after a guest page load (the session ran out while closed) the next account decides`
- `a draft without an owner, from before drafts had one, is forgotten at the next sign-in`

### UNIT-01.73 — `apps/web/src/features/profile/lists/Lists.test.tsx` (30)

- `my lists link to their pages and offer a new one`
- `a visitor sees no New list, and hidden lists are not found`
- `a hidden lists page is the not-found page`
- `the owner sees the numbered films as links and Edit list`
- `Add films ticks several results and adds them at once`
- `a signed-in visitor adds a film to their watchlist and can report the list`
- `on a phone a visitor adds to the watchlist or a list from one ⋯ menu`
- `a guest reads the list without the safety menu`
- `a hidden list is the not-found page`
- `a long title wraps`
- `a new list needs a title and opens its page once saved`
- `when the films fail to save, trying again keeps the created list`
- `moving and removing films is saved once, with the new order`
- `on a phone a film is moved and removed from its ⋯ menu`
- `Delete list asks first and goes back to my cinema`
- `someone else’s list cannot be edited: not found`
- `signed out, the editor asks to log in`
- `ticking a list adds the film at once and says so`
- `the list names its owner with the tick and its last update (BG-PROF-10)`
- `without an update time the line names only the owner`
- `a visitor can block the list’s owner from its ⋯ menu (BG-PROF-10)`
- `list rows name the directors as person links (BG-PROF-04)`
- `the lists page gives the total (BG-PROF-03)`
- `Add to list ticks the lists that hold the film from one read (BG-PROF-08)`
- `films ticked in Add films are saved with the list (WPR-010)`
- `a ticked film stays in sight in a new search; Add keeps the keyboard in the panel (WPR-029, WPR-046)`
- `Add to list offers every list and counts the added film (WPR-011, WPR-030)`
- `a list of several pages gives its whole size (WPR-027)`
- `reporting a list names it and its owner (WID-017, WID-035)`
- `my own list belongs to Profile in the navigation (WPR-055)`

### UNIT-01.74 — `apps/web/src/features/profile/stats/Stats.test.tsx` (16)

- `my year shows the figures, the charts with tables, the genres and director links`
- `Share copies the link and says who can open it`
- `the previous year is read and the next one leads back`
- `a year without films says so and points to the diary`
- `a visitor sees the year without Share or the visibility line`
- `hidden statistics are the not-found page`
- `the row shows the year’s best-rated films as posters with the rating`
- `without top-rated films (diary hidden, or not known) the row is missing`
- `one film in the year: the film instead of the charts, in the singular (WPR-032)`
- `one film whose diary is hidden is not named (WPR-032)`
- `the year list starts at the first entry and counts the films (WPR-033)`
- `one film is written in the singular (WPR-042)`
- `months count films only without rewatches (WPR-047)`
- `large counts are grouped, and short on a phone (WPR-048, WPR-049)`
- `a visitor’s failure names the owner; Try again reads it again (WPR-043)`
- `loading says what it does (WPR-052)`

### UNIT-01.75 — `apps/web/src/features/screenings/CreatePages.test.tsx` (20)

- `a guest is sent to log in first`
- `the form names the room, starts with the default times and the time zone`
- `it is a dialog over its room, and Cancel goes back to the room (WSO-040)`
- `Create sends the night and opens it`
- `moving the start moves the default deadline with it`
- `a deadline after the start is refused under the deadline, nothing is sent`
- `a start in the past asks for a time in the future`
- `the server refusing a start too far ahead says so under the start`
- `too many tries count down on the button`
- `in a private conversation it is a night for the two of us`
- `a room I cannot see is not found, never a form`
- `search a film, fill the screening and create it`
- `the date offers a year at most`
- `an http:// link is refused under the field, nothing is sent`
- `a blocked site is refused under the link`
- `the venue placeholder does not look like a filled-in value (RR-066)`
- `without a film or a venue it says what is missing`
- `a private conversation has no Film Events`
- `a room I cannot see is not found`
- `a long venue name without spaces stays in the form at 360 px`

### UNIT-01.76 — `apps/web/src/features/screenings/EventPage.test.tsx` (20)

- `a guest is asked to log in`
- `an event I cannot see is not found`
- `the ticket card, the note, the links and who is going; everything links`
- `Going, I have a ticket, then Leave (the acceptance flow)`
- `the creator edits the event with its current values`
- `a room moderator sees the texts read-only and still moves the event (#440, SR-24)`
- `the creator gets no read-only note`
- `Cancel event asks first, then the event shows as cancelled without who is going`
- `the creator may add a note to the cancel; the banner quotes it (BG-SCR-06)`
- `a room moderator cancelling the creator's event gets no note field (BG-SCR-06)`
- `a cancelled event names the room moderator who cancelled it (BG-SCR-06)`
- `a member who does not manage it can report it from ⋯`
- `changed while open: the page updates in place with a banner`
- `time and venue changed together: both are named, with the old venue (WSO-034)`
- `a past event counts who went, not who is going (WSO-037)`
- `who cancelled it and the note are said once (WSO-038)`
- `a marked ticket is green with a filled check (WSO-035)`
- `cancelled while open: the banner says who cancelled it and that the ticket card went`
- `a long venue without spaces wraps at 360 px`
- `a person with a photo I may see shows it; the others keep their initials`

### UNIT-01.77 — `apps/web/src/features/screenings/NightPage.test.tsx` (44)

- `a guest is asked to log in and comes back here`
- `a night I cannot see is not found`
- `the card, who is going, the candidates and my votes; everything links`
- `a vote on a row is sent and the night read again`
- `the Yes and No pills are 44 px tap targets (RR-064)`
- `Join sits at the top for someone who has not joined; no vote buttons until then`
- `Leave asks first; the last participant is told the night will be cancelled`
- `Add a film knows the candidates: Added for one already there, Add for a new one`
- `a full list: Add a film is disabled with the reason`
- `the creator changes the time or cancels; others get the ⋯ Report menu`
- `a mark beside each person who voted on every film, never what (BG-SCR-03)`
- `without per-person marks only the count says who voted`
- `the creator may add a note to the cancel; it shows with the creator's name (BG-SCR-06)`
- `a room moderator cancelling someone else's night gets no note field (BG-SCR-06)`
- `a member who does not manage it can report it`
- `Change time sends both times from the current night`
- `a change from the room reloads the night (live update)`
- `a long title without spaces wraps at 360 px`
- `"Couldn't reach Solaris" goes once the night is read again (WSO-045)`
- `why a vote was refused stays after the night is read again`
- `who cancelled it and the note are said once (WSO-038)`
- `opens at the first film without my vote; Yes and → vote and move on`
- `a key held down votes on one film only`
- `Enter held down on Yes votes on one film only`
- `a key pressed the moment the stage appears counts`
- `Backspace goes back to the last vote; Esc closes the stage`
- `on a computer: key hints that match, focus on the stage, the film announced`
- `on a touch screen: no key hints, a back button and a swipe to vote`
- `the card names the film's director between year and runtime (BG-SCR-07)`
- `Review my votes starts again from the first film`
- `on a phone it opens at its top, full screen and without key hints (WSO-030)`
- `closing it gives the focus back to the Vote button that opened it (WSO-032)`
- `opened from the room, closing it moves the focus to Vote (WSO-032)`
- `a vote stamps the film as it goes, once (WSO-031)`
- `someone not taking part never gets the stage`
- `the winner, the countdown and where to watch it`
- `nobody said yes: the creator picks the film`
- `others wait for the creator to pick`
- `the winner says how many said yes, from the stored count (BG-SCR-04)`
- `a tie decided by the group score still counts the yes votes (BG-SCR-04)`
- `a picked film never says the votes are in (BG-SCR-04, UI-145)`
- `the night's own film details: no film page read when they are there (BG-SCR-07)`
- `a live night points to the room chat`
- `a person with a photo I may see shows it; the others keep their initials`

### UNIT-01.78 — `apps/web/src/features/screenings/PlansPage.test.tsx` (28)

- `a guest is sent to log in and comes back to the plans`
- `the room, the New… choices and the cards of its nights and events`
- `a voting night I joined: badge, counters, countdown and Vote to the voting stage`
- `Join on a night I have not joined joins it and shows the card again`
- `after the deadline Join is disabled with its reason`
- `a decided night shows the winner as a link to the film`
- `a decided night's card counts the winner's yes votes (BG-SCR-04, W-NIGHT-01)`
- `a picked film's card does not count yes votes (BG-SCR-04)`
- `a cancelled night is struck through and says who cancelled it`
- `a cancelled night quotes its canceller's note (BG-SCR-06, W-NIGHT-01)`
- `a room moderator who cancelled is named; hidden, the card says a room moderator`
- `a blocked creator who cancelled is still named, without a note (BG-SCR-06)`
- `a moved night says when it was before (BG-SCR-05, UI-082)`
- `a moved night without its previous start shows only the badge`
- `open nights come first, soonest first; ended and cancelled after them`
- `Going, then "I have a ticket" (a toggle), then the ticket page`
- `an event that started: Going is disabled with "This event has started."`
- `a cancelled event is struck through with who cancelled it, and no actions`
- `a moved event says when it was before (BG-SCR-05, W-EVENT-03)`
- `a cancelled event quotes its canceller's note (BG-SCR-06)`
- `the film and the people are links (UI-022)`
- `a private conversation offers only a Movie Night`
- `a room I cannot see is not found, never its plans`
- `a failed load offers Try again`
- `no plans yet`
- `more nights load page by page`
- `a long title without spaces wraps inside the card at 360 px`
- `the avatar stack shows the photos I may see and initials for the rest`

### UNIT-01.79 — `apps/web/src/features/screenings/roomContext.test.tsx` (1)

- ``the room’s `other` names them, without asking for the members again``

### UNIT-01.80 — `apps/web/src/features/social/notifications/NotificationsScreen.test.tsx` (19)

- `a guest is sent to Log in`
- `the list: grouped by day, each row opens its target, the unread count`
- `opening an unread row marks it read`
- `Mark all as read, then the Unread tab is all caught up`
- `Mark all as read in Unread empties it, and the focus stays near (WDI-016, WDI-020)`
- `the filter is in the address (WDI-016)`
- `leaving Unread by its address never shows the unread rows under All`
- `Mark all as read and Load more say when they fail (WDI-015)`
- `the last page moves the focus to its first row (WDI-020)`
- `more pages load on demand`
- `Load more that answers after the tab changed adds nothing to the other tab`
- `a notification that arrives live joins the top of the list`
- `nothing at all: all caught up`
- `a failed load offers Try again`
- `a long text without spaces wraps inside its row`
- `the server's strong runs are the bold part of the text (BG-SOC-07)`
- `one plain run (no key part from the server) keeps the guessed key part`
- `a film notice leads with the film's poster, else the kind's icon (BG-SOC-08)`
- `the actor's tick names the account type (BG-SOC-09)`

### UNIT-01.81 — `apps/web/src/features/social/twins/TwinsScreen.test.tsx` (35)

- `a guest is sent to Log in and comes back to the twins`
- `the twins tab: names open the cinema, posters open the film, the badge reads the match`
- `sending a request, then withdrawing it after the confirmation`
- `Keep request closes the confirmation and changes nothing`
- `twins, requests, matches and the matched moment show the photos, else the initial`
- `a request that matches at once shows the matched moment`
- `too few ratings: the quick rate grid rates a popular film`
- `a failed load says so and Try again loads again`
- `a long username stays inside its card`
- `received requests: Decline asks first, then declines`
- `Accept matches and marks the request notice read (UI-157)`
- `after Decline the focus is on the next request, then on the tab (WDI-019)`
- `after Accept and closing the matched moment the focus is on the next request (WDI-019)`
- `on a phone a request shows the match, the word Accept and × (WDI-022)`
- `what failed offline loads again when the connection is back (WPR-051)`
- `sent requests show Request sent with Withdraw`
- `no requests`
- `matches: each match opens the cinema and Message opens the conversation`
- `the detail panel: ring, Visit cinema, shared favorites and films to save`
- `the tick is beside the name at %i px (WDI-023)` (one test per value)
- `a twin whose diary is private shows no films`
- `someone who is not a twin (or hidden) is no longer available`
- `with a twin open at 1440 px the list keeps two columns`
- `on a tablet the detail page has one way back and two equal actions`
- `on a phone the detail is a sheet over the list that closes back to it`
- `twin cards: the display name over @username, the tick names the account type (BG-SOC-02)`
- `requests and matches: the display name, @username and the pair percent (BG-SOC-02, BG-SOC-04)`
- `without a percent and off the twin list, a request row has no badge (BG-SOC-04)`
- `the detail: the display name and how many films both rated (BG-SOC-02, BG-SOC-03)`
- `the detail says "you agree on most of them" only when more than half agree (BG-SOC-03)`
- `without the counts the detail keeps the shared favorites line (BG-SOC-03 absent)`
- `on a phone the sheet is titled with the display name (BG-SOC-02)`
- `opens the private conversation`
- `a user who is no longer a match is not available`

### UNIT-01.82 — `apps/web/src/features/social/twins/useRelations.test.tsx` (2)

- `a reloaded relation replaces the one changed here (review of #372)`
- `a withdrawal shows at once, before the reload answers`

### UNIT-01.83 — `apps/web/src/features/social/verified/VerifiedScreen.test.tsx` (27)

- `a guest is sent to Log in`
- `without an application: what the blue tick is, and Apply`
- `on a phone the page leads back to Settings`
- `empty fields and a bare link say what to fix, and nothing is sent`
- `sending: a link without https gets it (UI-151), then the status shows pending`
- `a failed send keeps the answers`
- `a short description is told the minimum before anything is sent (WDI-012)`
- `the server's refusal is shown under the %s field: %s` (one test per value)
- `a link refusal is not read for words: "description" in it does not move it`
- `a refusal that names no field is the general failure, not a field error`
- `after Send the focus is on the first field to fix (WDI-014)`
- `after sending, the focus is on the status (WDI-019)`
- `opening the form while pending lands on the status`
- `after a rejection the form has the last answers and the reason above it`
- `a kept description over 500 characters is counted and must be shortened first`
- `500 characters are sent`
- `each card has its type icon and the radio on the right; the counter sits by the label`
- `pending: what was sent, in the viewer time zone`
- `on a phone the status page shows ← Verified account`
- `approved: the name with the tick and Create a public room`
- `not approved: the reason and Apply again`
- `blue tick removed: the reason, and a long one wraps`
- `the page follows a decision that arrives live (WDI-013)`
- `a failed load offers Try again`

### UNIT-01.84 — `apps/web/src/features/staff/StaffLayout.test.tsx` (11)

- `the admin area has the staff bar: crumbs, the logged badge and Back to Solaris`
- `the admin sub-navigation lists Statistics, Users and the pending requests count`
- `a Moderator gets the moderation sub-navigation, the decisions badge and no admin links`
- `flag-only mode shows its banner on every moderation page; an Admin can turn it off there`
- `a Moderator sees the flag-only banner without Turn off`
- `a moderation page on a phone keeps the staff bar and does not need the desktop`
- `a guest at a staff page is sent to Log in`
- `a user at a staff page gets the ordinary not-found page and no staff call is made`
- `a staff answer 403 (the role was taken away meanwhile) shows not found`
- `the moderation sub-navigation counts the open items`
- `on the queue the count drops with a decision, without a second request`

### UNIT-01.85 — `apps/web/src/features/staff/admin/StatisticsPage.test.tsx` (8)

- `shows the seven counts and the quick links`
- `the pending total from the server shows on the quick link and the nav badge (BG-STAFF-01)`
- `a total of 0 next to pending applications is unknown: the page is counted`
- `without pending applications the quick link says so`
- `a platform with nothing yet shows zeros`
- `Reload reads the counts again`
- `a failed load says so and Reload tries again`
- `a 403 (no longer an Admin) shows the not-found page`

### UNIT-01.86 — `apps/web/src/features/staff/admin/UserPage.test.tsx` (22)

- `shows the header, the facts, the actions and the history`
- `on their own page an Admin cannot change their role or suspend themselves`
- `a staff member cannot be suspended until their role is User`
- `Show older reads the next page of the history`
- `a %s shows the not-found page` (one test per value)
- `a failed load says so; Reload tries again`
- `a long username renders`
- `makes the user a Moderator with the Admin's password and says so on the page`
- `a wrong password keeps the dialog open and changes nothing`
- `an Admin without a password confirms with Google again`
- `a suspended user cannot become staff: the dialog says why`
- `a reason is required; a reason chip alone is not a reason`
- `suspends for 7 days and confirms with a toast`
- `until lifted sends no end date`
- `a failed suspension keeps the dialog open and says nothing changed`
- `shows the current suspension, needs a reason and lifts it`
- `revokes the tick with a reason the user sees`
- `after a revoked tick the focus is on a button that is still there`
- `an active user has the Active badge and a cinema link`
- `a suspended user has no cinema link: it would open "Nothing here"`
- `the Suspend dialog stays until the answer comes`

### UNIT-01.87 — `apps/web/src/features/staff/admin/UsersPage.test.tsx` (17)

- `lists users with e-mail, role, blue tick, status and registration date`
- `the own row says (you); a row opens the user page`
- `the username link is not a second tab stop in a row`
- `search goes into the address and asks the API`
- `typing on after the list follows a pause keeps the focus and the text`
- `the search text starts after the magnifier`
- `a search without results offers Clear search`
- `filters without results offer Clear filters, also next to a search`
- `the Status filter narrows the list`
- `the toolbar Clear filters is drawn as a link`
- `a page past the end offers the first page`
- `the pager shows the range and goes to the next page`
- `sorting by registration date puts the oldest first`
- `a failed load says so; Reload tries again`
- `a 403 shows the not-found page`
- `a long username and e-mail keep their full text as a title`
- `while users load the footer is there; arrows that lead nowhere are disabled`

### UNIT-01.88 — `apps/web/src/features/staff/admin/VerificationPage.test.tsx` (21)

- `lists the pending applications, oldest first, with a count`
- `the count is the server total of every page (BG-STAFF-01) and drops after a decision`
- `a total of 0 next to a full page is unknown: the loaded rows are counted with +`
- `rows and the panel show the applicant's display name over @username, and the photo (BG-STAFF-02)`
- `a photo that cannot be read keeps the initials (#484)`
- `without a display name (none, or a private profile) the username is shown and no photo`
- `a row opens the application in the panel with the applicant and the link`
- `a supporting link that is not http(s) is shown as text, not as a link`
- `Approve approves, says so and opens the next application`
- `Reject asks for an optional note and sends it`
- `an application another Admin decided first is shown, not overwritten`
- `an Admin cannot decide on their own application`
- `an unknown application in the address says it no longer exists`
- `no pending applications: the empty queue`
- `a failed load says so; a 403 shows not found`
- `a 403 shows the not-found page`
- `a long description and username render`
- `an application another Admin decided is counted and marked as decided`
- `the focus goes to the next application, or to the list when none is left`
- `the pager reaches the applications after the first page`
- `the Status column stays while an application is open`

### UNIT-01.89 — `apps/web/src/features/staff/moderation/DecisionDialogs.test.tsx` (8)

- `names the message with its room and time, and says the reporters are told`
- `names a Movie Night by its title`
- `a veiled title stays covered`
- `a missing reason moves the focus to the reasons and colours their label`
- `stays open while the removal is saved`
- `a role taken away meanwhile is said in words`
- `shows the person, the role and the earlier suspensions`
- `a missing reason moves the focus to the reasons`

### UNIT-01.90 — `apps/web/src/features/staff/moderation/HistoryPages.test.tsx` (20)

- `lists the decisions about a user, newest first, each opening its content history`
- `older decisions load with Load more`
- `an Admin sees the name with no decisions yet and a link to the admin user page`
- `the header names the user from the decision page, with no decisions yet (BG-STAFF-07)`
- `a profile hidden from staff gives the username only`
- `an Admin with the user on the page does not read the admin user page`
- `the contract placeholder (empty username) falls back to the decisions and the admin page`
- `a %s shows the not-found page` (one test per value)
- `a failed load says so; Reload tries again`
- `shows the content and every report, flag and decision about it`
- `every report and flag has its own entry with its time and reason`
- `an unknown kind or a 404 shows the not-found page`
- `a content kind the queue does not know is not found`
- `content without any history says so`
- `an Admin restores removed content and the history says who did`
- `content removed again after a restore is removed and can be restored`
- `a Moderator gets no restore button`
- `a restore that fails says so and keeps the button`
- `a long text renders`

### UNIT-01.91 — `apps/web/src/features/staff/moderation/ItemPanel.test.tsx` (17)

- `shows the display name over @username, the role, member since and earlier decisions`
- `a profile hidden from staff shows the username only; no earlier decisions says so`
- `an author under a suspension now says so`
- `for a Moderator a staff author cannot be suspended, from the card alone`
- `an Admin reads the role from the card, not from the admin user page`
- `a message shows its room and the messages around it, the reported one veiled`
- `a message in a public room links to the room`
- `a private conversation shows the reported message only`
- `a review shows the film, the rating and that the author did not mark a spoiler`
- `a review the author marked as a spoiler says so`
- `a Movie Night shows its room, when it starts and its participants`
- `a Film Event shows its room, when it starts and who is going`
- `a Movie Night of a private conversation names only the kind of room`
- `without a context (closed item or the contract placeholder) the stored text is shown`
- `shows what the person wrote, not the stored field names`
- `names the list, the masked entry, how it matched and the action`
- `a flag stored before matches were kept shows no match line`

### UNIT-01.92 — `apps/web/src/features/staff/moderation/ListsPages.test.tsx` (28)

- `shows the Turkish list with its entries; the tabs switch lists`
- `adds a word as Block, says so and highlights it`
- `a duplicate word is refused and the existing entry is highlighted`
- `an empty word asks for one`
- `search narrows the list; Remove asks first and removes the word`
- `Cancel keeps the word`
- `the Action of an entry can be changed`
- `a failed change or removal is shown as an error, not as a success`
- `a saved change is shown as a success`
- `a failed load says so; a 403 shows not found; a long word renders`
- `a long word renders`
- `lists the blocked domains`
- `something that is not a domain is refused before it is sent`
- `blocks a domain, shows the scan, and allows it again after a confirmation`
- `a failed removal is shown as an error and keeps the domain`
- `no blocked domains says so`
- `a 403 shows the not-found page`
- `an Admin turns flag-only mode on after a confirmation`
- `Cancel leaves the mode off`
- `a Moderator sees the mode but cannot change it`
- `a failed settings load says so`
- `a new word is shown although the Action filter was on`
- `after a removal the focus is on the row that took its place`
- `search and the duplicate highlight know the Turkish I and İ`
- `removing a word clears the error of the add before it`
- `both tabs count their entries`
- `the Remove dialog stays while the word is being removed`
- `removing a domain clears the error of the add before it`

### UNIT-01.93 — `apps/web/src/features/staff/moderation/QueuePage.test.tsx` (41)

- `lists open items with their target, author, reasons and counts`
- `offensive text is veiled in the list until revealed`
- `J opens the first item when none is open; X reveals its veiled text (RR-069)`
- `opening an item shows its reports, the author and the history links`
- `Dismiss closes the item with an Undo toast and sends the decision when the toast ends`
- `closing the tab during the Undo time still sends the dismissal`
- `Undo brings the dismissed item back and sends nothing`
- `holding D dismisses one item: a repeated key is ignored`
- `a dismissal that was not saved says so in a toast and brings the item back`
- `Remove needs a reason, removes the item and tells who was told`
- `removing a Movie Night says it cancels the night`
- `Suspend author removes the content and suspends for 1, 7 or 30 days`
- `an item another moderator closed first says so and offers the next item`
- `a moderator cannot decide on their own content`
- `for an Admin a staff author cannot be suspended from the queue`
- `an author who deleted their account has no link and cannot be suspended`
- `the Type filter asks the API for one kind`
- `the Source filter keeps the content filter flags only, also while the server ignores it`
- `Source and Reason ask the API; the header shows the server total (BG-STAFF-03)`
- `a report reason asks report_reason; Spoiler marks asks its source`
- `the header counts every page from the server total (BG-STAFF-03)`
- `a total of 0 next to items is unknown: the loaded items are counted`
- `rows link a public room, a diary entry and the current username (BG-STAFF-06)`
- `without the links (contract placeholder) a review opens the diary and a room its page`
- `Load more reads the next page`
- `an empty queue says there is nothing to review`
- `a failed load says so; Reload tries again`
- `a long text without spaces renders in the list and the panel`
- `on a phone an open item replaces the list and Back returns to it`
- `after a decision the next item has the focus`
- `on a tablet an opened item takes the focus`
- `already closed: the decision in words, and no Next item when nothing is left`
- `already closed without a history: the server sentence without the raw action`
- `J and K open the next and previous row and take the focus with them`
- `with an item open the arrows open the row they reach`
- `with nothing open the arrows only move the focus, and J opens the focused row`
- `the notice takes the focus`
- `Next item opens the item after the closed one`
- `J opens the item after the closed one`
- `rows with an open item keep the place, the author and the counts`
- `Load more moves the focus to the first new row`

### UNIT-01.94 — `apps/web/src/notifications/data.test.ts` (9)

- `a %s notice opens the verified account page` (one test per value)
- `the key part of "%s" (by %s)` (one test per value)
- `times read as the bell and the notifications page show them`
- `the runs of a notice: the server marks the key part, or the row guesses it`

### UNIT-01.95 — `apps/web/src/notifications/kindIcons.test.ts` (1)

- `night, event and room kinds have their own icon`

### UNIT-01.96 — `apps/web/src/safety/BlockDialog.test.tsx` (7)

- `W-SAFETY-02: asks with the consequences, Block is the destructive confirm`
- `W-SAFETY-02: Block sends the block and tells the page`
- `W-SAFETY-02: Cancel closes without sending`
- `W-SAFETY-02: an account that is gone is no longer available`
- `W-SAFETY-02: too many blocks waits for Retry-After`
- `W-SAFETY-02: any other failure says so and keeps Block`
- `W-SAFETY-02: when the account is gone, the focus moves to Cancel`

### UNIT-01.97 — `apps/web/src/safety/ReportDialog.test.tsx` (23)

- `the title names what is reported: %s` (one test per value)
- `a user is reported by name`
- `.report-review: the context, six reasons and an optional comment of up to 500`
- `a reason test id is the visible row a user taps, not the hidden radio`
- `.report-message: the reported message is quoted with its author`
- `Send without a reason asks for one and sends nothing`
- `sends the target, the reason and the trimmed comment, then thanks`
- `an empty comment is sent as null`
- `.thanks-also-block: Also block asks with the block dialog, then tells the page`
- `content that is gone or hidden cannot be reported`
- `too many reports waits for Retry-After`
- `a refused report shows the reason the server gives`
- `any other failure keeps the form to send again`
- `after Send and Done the focus returns to the Report button`
- `after Also block and Cancel the focus returns to the Report button`
- `a block without onBlocked still closes the dialog`
- `when the content is gone, the focus moves to Cancel`
- `a missing reason is tied to the reason group`

### UNIT-01.98 — `apps/web/src/safety/SafetyMenu.test.tsx` (6)

- `offers the page items, Report and Block, in that order, with test ids`
- `works with the keyboard; Escape gives the focus back`
- `a click outside closes it`
- `a page item runs and closes the menu`
- `Report opens the report dialog for the target`
- `Block asks first, then blocks by id and tells the page`

### UNIT-01.99 — `apps/web/src/test/screen.test.ts` (1)

- `a laptop has a mouse that hovers; a touch screen has none`
