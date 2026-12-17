# UI/UX review 2026-12: admin findings (12)

Back to the [summary](README.md).

<a id="ui-005"></a>

## UI-005 · high · Moderators have no entry to /moderation, and Admin and Moderation use two different staff shells

- **Area:** admin · **Owner:** `eemreyazc` (with itu-itis23-ciftcia22) · **Platform:** web · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-MOD-01, W-MOD-04, W-MOD-06, W-MOD-07, W-MOD-08, W-ADMIN-01
- **Viewports:** desktop, laptop
- **Sources:** walks web-screenings-17; code code-screenings-16

### Observed

AccountMenu passes only `isAdmin={user?.role === 'admin'}` (identity/AccountMenu.tsx:41) and lists 'Admin' only for admins (AccountMenu.tsx:114-121). There is no item for role 'moderator'. ModerationLayout renders its own top tab bar (moderation/ModerationLayout.tsx:35-51), not AdminLayout's STAFF sidebar, breadcrumb and 'Back to Solaris' (admin/AdminLayout.tsx:26-81). The only Moderation link in AdminLayout is one plain item (AdminLayout.tsx:42-47).

Seen by walkers:

- web-screenings-17 (web; desktop, laptop): Moderators have no way into Moderation, and moving from Admin to Moderation drops the staff navigation

### Expected

W-MOD-01 A1: one STAFF sidebar (Moderation › Queue, Word lists, Blocked domains, Settings; Admin items for admins), breadcrumb 'Moderation › Queue', 'STAFF AREA · DECISIONS ARE LOGGED', 'Back to Solaris'. screen-map 'Staff → Moderation (Moderators, Admins)'.

### Steps

- web-screenings-17: Log in as moderator@solaris.test and open the account menu. As admin, go to /admin and click 'Moderation' in the staff sidebar.

### Evidence

![UI-005 evidence 1: mod-desktop-00-account-menu.png](img/UI-005-1.webp)

![UI-005 evidence 2: design-W-MOD-01-0.png](img/UI-005-2.webp)

![UI-005 evidence 3: adm-desktop-14-moderation-as-admin.png](img/UI-005-3.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) apps/web/src/features/identity/AccountMenu.tsx:114-121

### Cause

The two staff areas were built separately (T-04 and T-15), and the account menu was not extended for moderators.

- `apps/web/src/features/identity/AccountMenu.tsx:41`
- `apps/web/src/features/identity/AccountMenu.tsx:114`
- `apps/web/src/features/moderation/ModerationLayout.tsx:35`
- `apps/web/src/features/admin/AdminLayout.tsx:26`

### Fix

Pass the role to UserMenu and add a 'Moderation' item for moderators and admins ('Staff' for both). Extract a StaffLayout from AdminLayout with role-dependent sections (Admin items only for admins) and the breadcrumb context, and mount ModerationLayout's routes under it (keeping its SettingsContext/flag-only banner inside). This touches identity (eemreyazc) and moderation (ciftcia22), so both need to review.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-006"></a>

## UI-006 · high · Admin users table collapses the USER and E-MAIL columns to a few characters (max-w-0 cells in auto layout)

- **Area:** admin · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-ADMIN-02
- **Viewports:** laptop, desktop, 1600x1000
- **Sources:** walks web-screenings-22, gap-cov-06; code code-screenings-21

### Observed

The table uses auto layout (`w-full border-collapse`, UsersPage.tsx:262). The USER and E-MAIL cells are `max-w-0` + truncate (UsersPage.tsx:312, 323). With auto layout, max-w-0 makes those columns' preferred width 0, so the browser gives the free width to the badge columns (Role/Verified/Status) and leaves '@c…'/'chat12…'. Search is a form that only submits on Enter (UsersPage.tsx:~90-110), with no button or debounce.

Pass 2 (gap-cov-06): at 1600x1000 the truncation remains ('`gap`…', '`gsc`…', 'gapcov.o…'). The admin area sits in the public layout's centred column (Layout.tsx:62, max-w-6xl = 1120 px of content), and the staff sidebar takes about 230 px of it, so the filters wrap (Status and the count on a second line). W-ADMIN-02.1600-filtered draws a full-width staff shell with search, chips and count on one row. Filters in the URL, reload, loading skeleton and 'Clear filters' work.

Seen by walkers:

- web-screenings-22 (web; laptop, desktop): Users table cuts usernames and e-mails to '@c…' / 'chat12…' at 1280 and 1440, while the Status column stays half empty
- gap-cov-06 (pass 2; web; 1600x1000): At 1600 the staff area stays a 1120 px column inside the public top bar: filters wrap and user/e-mail are still cut

### Expected

W-ADMIN-02.1280: full `username` and e-mail at 1280, narrow fixed columns for role/verified/status/registered.

### Steps

- web-screenings-22: Admin opens /admin/users at 1280x720 (and 1440x900).
- gap-cov-06: admin: /admin/users at 1600x1000, set Status: Suspended.

### Evidence

![UI-006 evidence 1: adm-laptop-02-users.png](img/UI-006-1.webp)

![UI-006 evidence 2: design-W-ADMIN-02-0.png](img/UI-006-2.webp)

![UI-006 evidence 3: adm-desktop-03-users-no-results.png](img/UI-006-3.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The truncate trick (max-w-0) needs `table-fixed` with explicit column widths. Without them it starves the truncated columns.

- `apps/web/src/features/admin/UsersPage.tsx:262`
- `apps/web/src/features/admin/UsersPage.tsx:312`
- `apps/web/src/features/admin/UsersPage.tsx:323`

Pass 2: the admin routes render inside Layout's `max-w-6xl` main (Layout.tsx:62); the staff shell (UI-005) is not full width.

- `apps/web/src/app/Layout.tsx:62`

### Fix

Use `table-fixed` with a <colgroup>: e.g. user 28%, e-mail 32%, role 110px, verified 130px, status 120px, registered 120px, open 40px. Keep truncate with a `title` attribute for the full text. Add a debounced search (300 ms) or a visible Search button.

Pass 2: render the staff area outside the public max-w container (its own full-width shell, with UI-005).

---

<a id="ui-037"></a>

## UI-037 · medium · /moderation renders the staff area for regular users and calls staff APIs (/admin correctly answers Not found)

- **Area:** admin · **Owner:** `itu-itis23-ciftcia22` (with eemreyazc) · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-MOD-01, W-SYSTEM-01
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-17; code code-identity-18

### Observed

moderationRoutes mount ModerationLayout with no role guard. A user sees 'STAFF AREA… Moderators only' and the page fires /api/moderation/queue and /settings (401 → refresh → 403).

Seen by walkers:

- web-identity-17 (web; desktop 1440): /moderation shows the staff area to regular users, while /admin answers Not found

### Expected

Hidden areas answer Not found without revealing themselves (CLAUDE.md security rule; RequireAdmin's behaviour).

### Steps

- web-identity-17: Log in as demo01 and open http://localhost:56580/moderation.

### Evidence

![UI-037 evidence 1: moderation-user-desktop.png](img/UI-037-1.webp)

### Cause

apps/web/src/features/moderation/routes.tsx:13-26 has no RequireStaff wrapper.

- `apps/web/src/features/moderation/routes.tsx:15`
- `apps/web/src/features/admin/RequireAdmin.tsx:14`

### Fix

Add `RequireStaff` (next to admin/RequireAdmin.tsx, roles moderator|admin) rendering NotFoundPage otherwise, and wrap the moderation layout route in it. Add a router test. Owner: moderation (`itu-itis23-ciftcia22`).

Co-owners to involve: eemreyazc.

---

<a id="ui-038"></a>

## UI-038 · medium · Moderation queue item lacks decision context (film/date, room/time, author card), filters, count and keys

- **Area:** admin · **Owner:** `itu-itis23-ciftcia22` (with cigdemahmet27) · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-MOD-01
- **Viewports:** desktop, laptop, desktop 1440
- **Sources:** walks web-screenings-18, gap-scen-06; code code-screenings-17

### Observed

The panel shows the kind, opened time, '{kind} by `author`' and `item.text` (ItemPanel.tsx:79-87). For a Film Event, `text` holds venue/address/note/URLs, without the film or the date. For a night it is only the title. The only history links are Content history and History of `author` (ItemPanel.tsx:88-97). There is no author card, no close button, and no keyboard shortcuts. Both Remove… and Suspend author… use buttonStyles.danger (ItemPanel.tsx:182, 192). The only filter is a 'Content' kind select (QueuePage.tsx:118-133): no Source/Reason filters and no open count. With nothing selected the right column is empty (QueuePage.tsx:210).

Pass 2 (gap-scen-06): a review the author had tagged 'Contains spoilers' and that was reported as a spoiler showed in the queue as 'Review by @gsc_ceren' with the full text, no spoiler marker and no film; the moderator removed it as an untagged spoiler. QueueItem / QueueItemDetail in contracts/openapi.json have no film and no spoiler field (spoiler_mark_count counts room-message marks).

Seen by walkers:

- web-screenings-18 (web; desktop, laptop): Queue items lack the context needed to decide: no film/date for events, no link to the content, no author card, no filters or count
- gap-scen-06 (pass 2; web; desktop 1440): A reported review in the queue does not show that its author tagged it as a spoiler, or which film it is about

### Expected

W-MOD-01 .item-open / .1600-review: content preview with context, AUTHOR card with moderation history, REPORTS AND FLAGS, Dismiss/Remove/Suspend with keys J/K/Enter/X/D/R/S/Esc, Type/Source/Reason filters and the 'n OPEN · OLDEST FIRST' count, plus an empty-panel hint.

### Steps

- web-screenings-18: demo08 reports Movie Night 'Review drama night' and the Cinema Paradiso Film Event. Moderator opens /moderation and opens the items.
- gap-scen-06: gsc_ceren logs The Lion King with a review tagged 'Contains spoilers' (app); demo24 reports it (reason Other); moderator opens it in /moderation.

### Evidence

![UI-038 evidence 1: mod-desktop-02b-item-open-viewport.png](img/UI-038-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

QueueItemDetail carries only reports/flags/spoiler marks. The panel was built without the author and context sections.

- `apps/web/src/features/moderation/ItemPanel.tsx:79`
- `apps/web/src/features/moderation/ItemPanel.tsx:192`
- `apps/web/src/features/moderation/QueuePage.tsx:118`
- `apps/web/src/features/moderation/QueuePage.tsx:210`

Pass 2: the review snapshot that moderation gets from profile (ReviewSource) carries no film and no spoiler flag.

- `apps/web/src/features/moderation/ItemPanel.tsx:87`

### Fix

Extend QueueItemDetail (moderation crate, contract change) with a context object per kind (night: room name, starts_at, candidates; event: film title, starts_at; message: room) and author facts (member since, earlier decisions count). Render them. Make 'Suspend author…' a secondary danger (outline) button. Add Source/Reason filters and a count from the API. Add a keydown handler on the queue for J/K/Enter/D/R/S/Esc. Show 'Open an item to review it' in the empty column.

Pass 2: include the review's film and its author spoiler flag in the review context (ReviewSource snapshot → QueueItemDetail) and show them in the panel header.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-039"></a>

## UI-039 · medium · User history rows do not link to the content; the page title takes the username from the first decision

- **Area:** admin · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-MOD-04, W-MOD-05
- **Viewports:** desktop
- **Sources:** walks web-screenings-19; code code-screenings-18

### Observed

UserHistoryPage takes the name from `history?.decisions[0]?.author_name` (HistoryPages.tsx:118, 124), so an empty history has no username. Each row has `target` available (HistoryPages.tsx:140), but the row is not a link: pages.contentHistory(target) is used only in ItemPanel. Neither history page has a back-to-queue link, and ModerationLayout's tab NavLinks do not match /moderation/users/* or /moderation/content/*, so no tab is active.

Seen by walkers:

- web-screenings-19 (web; desktop): User decision history cannot open an item's content history, and its empty state does not say whose history it is

### Expected

W-MOD-04.user-mertkaya: 'User · `username`' header and rows that open W-MOD-05.content-item. W-MOD-05 reached from W-MOD-04 per screen-map.

### Steps

- web-screenings-19: Moderator opens 'History of `demo07`' before and after removing demo07's Film Event.

### Evidence

![UI-039 evidence 1: mod-desktop-10-users.png](img/UI-039-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) apps/web/src/features/moderation/HistoryPages.tsx

### Cause

The username is derived from data instead of fetched, and the row was not wrapped in a link.

- `apps/web/src/features/moderation/HistoryPages.tsx:118`
- `apps/web/src/features/moderation/HistoryPages.tsx:140`

### Fix

Wrap each row's heading in `<Link to={pages.contentHistory(target)}>`. Have the decisions endpoint return the user's current username, or look it up, so the header works with zero decisions. Add a 'Back to the queue' link, and mark Queue as active for the history routes.

---

<a id="ui-040"></a>

## UI-040 · medium · Moderation is not desktop-gated like Admin; on phones 'Open' renders the panel below the whole list, off-screen

- **Area:** admin · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-MOD-01, W-MOD-06
- **Viewports:** phone, tablet
- **Sources:** walks web-screenings-20; code code-screenings-19

### Observed

Admin wraps its routes in RequireAdmin/DesktopGate (admin/DesktopGate.tsx:97-127), but moderationRoutes mount ModerationLayout directly (moderation/routes.tsx:13-26). The queue grid has one column below lg (QueuePage.tsx:159), so ItemPanel is placed after the list, and Open only sets `selected` (QueuePage.tsx:182-185) without scrolling or focusing the panel. The Flag/Block native radios on Word lists are 13x13.

Seen by walkers:

- web-screenings-20 (web; phone, tablet): Moderation is not gated on phones (Admin is), and 'Open' puts the panel below the list, off-screen

### Expected

Either the W-SYSTEM-04 gate (the moderation design is desktop-only, Devices '—' in screen-map) or a phone layout where Open shows the panel.

### Steps

- web-screenings-20: Moderator opens /moderation at 390x844 and presses 'Open' on the Movie Night item.

### Evidence

![UI-040 evidence 1: mod-phone-02b-item-open-viewport.png](img/UI-040-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

DesktopGate was applied only to the admin routes.

- `apps/web/src/features/moderation/routes.tsx:15`
- `apps/web/src/features/moderation/QueuePage.tsx:159`
- `apps/web/src/features/moderation/QueuePage.tsx:182`

### Fix

Wrap ModerationLayout in DesktopGate (generalise its text to 'The staff area opens on a computer'). Also, on Open, focus the panel heading (`ref.focus()` plus scrollIntoView) so keyboard and narrow-window users land on it.

---

<a id="ui-105"></a>

## UI-105 · low · Moderation pages call the API before the startup session refresh: one 401 per call on every direct load

- **Area:** admin · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** error · **Verdict:** CONFIRMED
- **Screens:** W-MOD-01, W-MOD-04, W-MOD-05, W-MOD-06, W-MOD-07, W-MOD-08
- **Viewports:** desktop, laptop, phone
- **Sources:** walks web-screenings-21; code code-screenings-20

### Observed

moderation/data.ts useLoad (line 182) and the hand-written effects in QueuePage.tsx:169-179 and HistoryPages.tsx (UserHistoryPage effect) fire at mount without waiting for useSession(). The api client then refreshes and retries on 401 (api/client.ts:32-37), so the page works but logs 401s and sends twice the requests. If the refresh fails, the 401 becomes 'Sign in to moderate'. Screenings waits for `session.status === 'authenticated'` (screenings/ui.ts useLoad(null)).

Seen by walkers:

- web-screenings-21 (web; desktop, laptop, phone): Every direct load of a moderation page first sends its API calls without a token (401), then retries

### Expected

No failed requests on a normal load.

### Steps

- web-screenings-21: Open /moderation, /moderation/words, /moderation/domains, /moderation/settings or a history URL directly (reload) as moderator or admin.

### Evidence

- (walker/reviewer note) walk/web-screenings/log.jsonl (entries mod-desktop-01-queue, mod-desktop-10-*)

- (walker/reviewer note) apps/web/src/features/moderation/ModerationLayout.tsx:19

### Cause

The moderation loaders do not read session state.

- `apps/web/src/features/moderation/data.ts:182`
- `apps/web/src/features/moderation/ModerationLayout.tsx:19`
- `apps/web/src/features/moderation/QueuePage.tsx:169`

### Fix

In moderation useLoad and the two custom effects, read useSession() and skip the request until status is 'authenticated'. Treat 'anonymous' as `refused, signedIn:false`.

---

<a id="ui-106"></a>

## UI-106 · low · Admin has no pending-verification count badge; the desktop gate names a hard-coded 'solaris.app/admin'

- **Area:** admin · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-ADMIN-01, W-SYSTEM-04, W-ADMIN-05
- **Viewports:** desktop, tablet, phone
- **Sources:** walks web-screenings-23; code code-identity-33

### Observed

AdminLayout's 'Verification requests' NavLink and the Statistics quick links show no count. DesktopGate says 'Open solaris.app/admin on a laptop', which is wrong on localhost and staging. The suspension toast does exist (UserPage.tsx:253-258), so that part of the walk finding is not a bug.

Seen by walkers:

- web-screenings-23 (web; desktop, tablet, phone): Admin details: no pending-count badge, no toast after suspension, gate copy names solaris.app

### Expected

W-ADMIN-01.1280 count badge. Gate copy built from the current origin.

### Steps

- web-screenings-23: Admin opens Statistics, suspends demo20 (7 days, reason), lifts it, and opens /admin on a tablet.

### Evidence

![UI-106 evidence 1: adm-desktop-01-stats.png](img/UI-106-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

AdminLayout.tsx:38, DesktopGate.tsx:27.

- `apps/web/src/features/admin/AdminLayout.tsx:38`
- `apps/web/src/features/admin/DesktopGate.tsx:27`

### Fix

Read the pending count (it is already in the statistics answer or add it) and show it as a badge. Use `${location.host}/admin` in the gate text.

---

<a id="ui-166"></a>

## UI-166 · low · The Suspend dialog's reason chip writes 'Spam: ' and the dialog accepts that prefix as the whole reason

- **Area:** admin · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-ADMIN-05
- **Viewports:** desktop 1440
- **Sources:** walks gap-scen-13

### Observed

Clicking the 'Spam' chip fills the textarea with 'Spam: ' (a prefix waiting for detail). The required-reason check passes, and the suspension is saved with the reason 'Spam:'. The history and the Lift dialog show 'Spam:'.

Seen by walkers:

- gap-scen-13 (pass 2; web; desktop 1440): The Suspend dialog's reason chip writes 'Spam: ' and the dialog accepts that prefix as the whole reason

### Expected

The user is meant to see this reason on the suspended screen (UI-014). A reason that is only a chip prefix counts as missing (W-ADMIN-05 .suspend-reason-missing), or the chips insert complete sentences.

### Steps

- gap-scen-13: admin > Users > gsc_emir > Suspend > click 'Spam' > 1 day > Suspend user.

### Evidence

![UI-166 evidence 1: s4-w-admin-suspend-filled.png](img/UI-166-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

`confirm()` checks only `reason.trim()` (apps/web/src/features/admin/SuspendDialog.tsx:103-108); the chip prefix 'Spam: ' (SuspendDialog.tsx:33) trims to 'Spam:', which is not empty.

- `apps/web/src/features/admin/SuspendDialog.tsx:103`
- `apps/web/src/features/admin/SuspendDialog.tsx:33`

### Fix

Treat `split(reason).rest.trim() === ''` with a chip other than Other as missing and show the reason error. Add a Vitest case.

---

<a id="ui-167"></a>

## UI-167 · low · Flag-only confirmation promises 'moderators see a banner on every page', but the banner appears only inside /moderation

- **Area:** admin · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** W-MOD-08, W-MOD-01
- **Viewports:** desktop 1440
- **Sources:** walks gap-scen-14

### Observed

With flag-only mode on, the banner shows on the moderation Queue and Settings, but not on Home or in the Admin area, while the confirmation says 'The queue will grow; moderators see a banner on every page.' (The mode was switched back off afterwards.)

Seen by walkers:

- gap-scen-14 (pass 2; web; desktop 1440): Flag-only confirmation promises 'moderators see a banner on every page', but the banner appears only inside /moderation

### Expected

Either show the banner to staff on every page (W-MOD-08 .on-banner), or say 'on every moderation page' in the confirmation (and in the design).

### Steps

- gap-scen-14: 1) admin turns flag-only mode on. 2) As moderator open /moderation, then Home. 3) As admin open /admin/users.

### Evidence

![UI-167 evidence 1: s6-w-admin-turn-on-confirm.png](img/UI-167-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The confirmation text is apps/web/src/features/moderation/SettingsPage.tsx:111 (from design/web/moderation.dc.html:267), but `FlagOnlyBanner` is rendered only by ModerationLayout (ModerationLayout.tsx:52-53, documented as 'across every moderation page').

- `apps/web/src/features/moderation/SettingsPage.tsx:111`
- `apps/web/src/features/moderation/ModerationLayout.tsx:52`

### Fix

Change the sentence to 'on every moderation page' in SettingsPage and the W-MOD-08 artboard, or move the banner into the shell for staff (one settings fetch for staff only).

---

<a id="ui-169"></a>

## UI-169 · low · Admin Users search: two clear '×' buttons, weak focus, and an empty state that offers only 'Clear search' when filters also apply

- **Area:** admin · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** a11y · **Verdict:** CONFIRMED
- **Screens:** W-ADMIN-02
- **Viewports:** 1600x1000
- **Sources:** walks gap-cov-05

### Observed

With text typed, the search field shows two clear icons side by side: the browser's type=search '×' and the app's own '×'. On keyboard focus the field shows no 2 px rose ring like every other control (the screenshot shows the grey border). Typing 'zzzznobody' and waiting leaves the old results with no hint that Enter is needed. With Status: Suspended also set, the empty state says 'Check the spelling…' and offers only 'Clear search', although the filter also narrows the results.

Seen by walkers:

- gap-cov-05 (pass 2; web; 1600x1000): Admin Users search: two clear '×' buttons, weak focus, and an empty state that offers only 'Clear search' when filters also apply

### Expected

W-ADMIN-02.search-no-results: one clear button, a visible focus ring, results that follow typing (debounced) or a 'Press Enter' hint, and 'Clear filters' when filters are on.

### Steps

- gap-cov-05: Log in as admin, open /admin/users at 1600, Tab to the search field, type a name and wait, then press Enter; set Status: Suspended and search for a name that does not exist.

### Evidence

![UI-169 evidence 1: focus-admin-search.png](img/UI-169-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

apps/web/src/features/admin/UsersPage.tsx:98-118: `type="search"` plus a custom × with no rule hiding ::-webkit-search-cancel-button; the input has `outline-none` and the form only `focus-within:border-rose-400` (a 1 px colour change, not the shared ring; the walker's capture showed none). The empty state (UsersPage.tsx:364-372) picks 'Clear search' whenever `query.q` is set. Enter-only search is already in UI-006.

- `apps/web/src/features/admin/UsersPage.tsx:101`
- `apps/web/src/features/admin/UsersPage.tsx:108`
- `apps/web/src/features/admin/UsersPage.tsx:364`

### Fix

Hide the native cancel button ([&::-webkit-search-cancel-button]:appearance-none) or use type=text with role=searchbox, give the form the shared focus-visible ring (focus-within:ring-2 ring-rose-400), and offer both 'Clear search' and 'Clear filters' when both apply. Debounce as in UI-006.

---

<a id="ui-170"></a>

## UI-170 · low · Admin Users table: every row is two tab stops (the focusable <tr> and its `username` link)

- **Area:** admin · **Owner:** `eemreyazc` · **Platform:** web · **Kind:** a11y · **Verdict:** CONFIRMED
- **Screens:** W-ADMIN-02
- **Viewports:** desktop 1440
- **Sources:** walks gap-cov-07

### Observed

Tabbing through /admin/users stops on the row (focus ring) and then on the '`name`' link inside it, for every row: 50 tab stops for 25 rows and 200 with 100 rows per page, before the pager. No arrow keys between rows and no skip past the table.

Seen by walkers:

- gap-cov-07 (pass 2; web; desktop 1440): Admin Users table: every row is two tab stops (the focusable <tr> and its `username` link)

### Expected

W-ADMIN-02 notes 'Keyboard focus ring on the focused row': one tab stop per row (or a grid with roving tabindex and arrow keys); Enter opens the user.

### Steps

- gap-cov-07: Log in as admin, open /admin/users, Tab from the sort button.

### Evidence

![UI-170 evidence 1: focus-row.png](img/UI-170-1.webp)

### Cause

Each `<tr>` has `tabIndex={0}` and its own key handler (apps/web/src/features/admin/UsersPage.tsx:301-306), and the USER cell holds a focusable `<Link>` (UsersPage.tsx:315-317).

- `apps/web/src/features/admin/UsersPage.tsx:303`
- `apps/web/src/features/admin/UsersPage.tsx:315`

### Fix

Give the link `tabIndex={-1}` while the row is focusable (the row's Enter already opens the user), or drop the row's tabIndex and style the link's focus on the whole row; optionally add ↑/↓ between rows.

---
