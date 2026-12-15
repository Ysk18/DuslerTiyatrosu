# UI/UX review 2026-12: discovery findings (39)

Back to the [summary](README.md).

<a id="ui-001"></a>

## UI-001 · critical · Web header has no phone layout: every page scrolls sideways; search, bell, account menu, Log in and dialog buttons end up off-screen

- **Area:** discovery · **Owner:** `cigdemahmet27` (with eemreyazc) · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-SYSTEM-05, W-AUTH-01, W-AUTH-02, W-AUTH-03, W-AUTH-07, W-ACCOUNT-01, W-ACCOUNT-02, W-PRIVACY-01, W-SAFETY-01, W-SAFETY-02, W-SETTINGS-01, W-SYSTEM-01, W-HOME-01, W-SEARCH-01, W-SEARCH-02, W-FILM-01, W-SOON-01, W-PROFILE-05, W-PROFILE-01, W-AUTH-04, W-AUTH-05, W-AUTH-08, W-PERSON-01, W-LISTS-03, W-STATS-01, W-DIARY-03, W-TWINS-02, W-CHAT-07, W-CHAT-06, W-CHAT-05, W-NOTIF-01, W-SAFETY-03
- **Viewports:** phone 390, smallphone 360, phone 390x844, desktop 1440, phone, smallphone, tablet, desktop
- **Sources:** walks web-identity-01, web-discovery-01, web-profile-01, web-social-01, mobile-identity-profile-27, web-profile-21, web-screenings-25, gap-scen-16; code code-identity-01, code-discovery-01, code-profile-01, code-screenings-22

### Observed

- (code-identity-01) Layout.tsx renders one flex row (`flex items-center gap-6`) with the logo, three `whitespace-nowrap` links, SearchBox, Bell and AccountMenu. There are no breakpoint classes and no min-w-0 or overflow guard. AccountMenu's guest links are also `whitespace-nowrap`. Below about 600 px the row cannot shrink, so the document scrolls sideways (607 px logged in, 672 px for guests). Chrome then widens the layout viewport, so `fixed inset-0` dialogs (Dialog.tsx), the bell dropdown and toasts are centred in the wider page and their buttons sit off-screen. Every walker saw this on every page, including the verify-email page that the mobile app's e-mail opens.

- (code-discovery-01) Anonymous on /coming-soon at 390 and 360 px, document scrollWidth is 672 px. Header items: logo x=16, Coming soon x=106, Film twins x=232, Rooms x=337, then the search field squeezed to 26 px wide at x=414, 'Log in' at x=464 and 'Create account' at x=528, all outside the viewport. Signed in (walker web-discovery phone-header) the search field, bell and `user` are off-screen in the same way. The search field is the only way into W-SEARCH-01/02 (SearchPage has no field of its own), so on a phone a user cannot search, log in or reach their account without scrolling the page sideways. Every page also scrolls sideways (this, not the shelves, causes the 'overflow' measured on Home in web-profile-21). The nav links have no current-page state (plain Link, no NavLink/aria-current).

- (code-profile-01) Layout.tsx puts the logo, Coming soon, Film twins, Rooms, SearchBox and the Bell/AccountMenu in one `flex items-center gap-6` row. It has no wrap, no overflow handling, no sidebar and no phone bottom nav. Measured as a guest on /u/ada at 360 px: the nav is 672 px wide (scrollWidth 672 > 360). The search input is squeezed to 26 px and starts at x=414. 'Log in' is at x=464 and 'Create account' at x=528-672, so both are off-screen. For a signed-in user (walk shot w02-phone-own-viewport) the bell and the `user` menu are off-screen too. That menu is the only way to reach My cinema, Settings and Log out. There is no Home or Profile item in the nav at all: you reach your own cinema only through the account menu. Nav links are 20 px tall (tap target).

- (code-screenings-22) Layout's nav is `flex items-center gap-6` with three whitespace-nowrap links, SearchBox, Bell and AccountMenu, and no breakpoint, wrap or menu (apps/web/src/app/Layout.tsx:18-55). At 390px the row is about 607px wide, so the page scrolls horizontally. HomePage still renders 'API: … (database: …)' (apps/web/src/app/HomePage.tsx:41-45). The bell is the emoji '🔔' (features/notification/Bell.tsx:160). Its missing-glyph box is an environment effect: the headless browser has no emoji font. It renders on real devices, but it is not the design's icon.

Pass 2 (gap-scen-16): on /film/8587 at 390 px, Report under a review opens the W-SAFETY-03 dialog 480 px wide at x=63, y=564, past the right edge, with the reasons and Send below the fold: the widened layout viewport of this finding reaching the report flow (design W-SAFETY-03.report-phone is a full-width sheet).

Seen by walkers:

- web-identity-01 (web; phone 390, smallphone 360): On phones the header does not fit, so the page scrolls sideways and the account menu, Log in and Create account are off-screen
- web-discovery-01 (web; phone 390, smallphone 360): Phone web: the header overflows; search, bell, account menu and Log in / Create account are off-screen and the search box is 26 px wide
- web-profile-01 (web; phone 390, smallphone 360): Phone header overflows: account menu and bell off-screen, page scrolls sideways, dialog buttons cut off
- web-social-01 (web; phone 390, smallphone 360): On phones every confirmation dialog and the bell open off-screen: the confirm buttons cannot be reached
- mobile-identity-profile-27 (web; phone 390x844): Web pages the app sends users to (e-mail verified, Your year in film) overflow at phone width
- web-profile-21 (web; desktop 1440, phone 390): Home still shows the developer health check 'Solaris · API: ok (database: ok)'
- web-screenings-25 (web; phone, smallphone, tablet, desktop): Shell header breaks every screenings page on phones: the page scrolls sideways and the account menu is off-screen
- gap-scen-16 (pass 2; web; phone 390): Report review dialog on a phone opens 480 px wide, half off-screen and low on the page

### Expected

W-SYSTEM-05.phone-360 / .tablet-768: a compact top bar (logo, bell, avatar) plus a bottom tab bar (Home, Search, Rooms, Profile), with no horizontal scroll from 360 px up (apps/web/CLAUDE.md: 'Works from 360 px wide screens up to desktop').

W-SYSTEM-05 shell and W-HOME-01.phone-web / .phone-home, W-SEARCH-02.phone / .guest-phone: a phone header that fits 360 px (logo, search icon or field, account), with the section links in a menu or bottom bar, and no horizontal page scroll.

design/components.md C-WEB-SHELL: a 232 px sidebar (collapsed to 72 px at 1024-1279) plus a top bar with search, bell and avatar. C-BOTTOM-NAV for `W-*` phone: Home, Search, Rooms, Profile. W-SYSTEM-05 states `.tablet-768` and `.phone-360`.

A phone header that fits 360px (W-SYSTEM shell phone states), and no health text on Home.

### Steps

- web-identity-01: Open http://localhost:56580/login (or /, /register, /settings/account as demo01) at 390x844 or 360x740 with touch. Scroll right, or open Settings → Change password.
- web-discovery-01: Open any discovery page (/, /film/27205, /person/525, /coming-soon, /search?q=blade) at 390 or 360 width, logged in as ada or logged out.
- web-profile-01: Log in as baran at 390 or 360 px and open /u/baran (or /lists/<id>, ?tab=stats). Then click 'Edit name and bio' and type in the bio.
- web-social-01: Phone 390: as ece, /twins?tab=requests → Decline. As demo06, Accept a request (matched moment). As cem, /rooms → Messages → demo06 → Room info → Block `demo06`. Look at the bell on any page.
- mobile-identity-profile-27: Register in the app → open the Mailpit link on a phone; in the app tap 'Your year in film'.
- web-profile-21: Log in as baran and land on /.
- web-screenings-25: Open any screenings/moderation page at 390 or 360 wide.
- gap-scen-16: demo24 on web at 390 px: open /film/8587, click Report under a review.

### Evidence

![UI-001 evidence 1: login-phone.png](img/UI-001-1.webp)

![UI-001 evidence 2: p-15-web-verify.png](img/UI-001-2.webp)

![UI-001 evidence 3: f-W-SYSTEM-05.phone-360.png](img/UI-001-3.webp)

_37 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) audit: 'page scrolls horizontally: scrollWidth 590 > 390'; user-menu box x=505.9; search box width 26

- (walker/reviewer note) node header.mjs: phone {vw:390, sw:672, 'Search films and peo x=414 w=26', 'Log in x=464', 'Create account x=528'}

- (walker/reviewer note) script shell.mjs smallphone: nav scrollWidth 672 > 360; 'Log in'`464-512`, 'Create account'`528-672`, search input@414-440

### Cause

(code-identity-01) apps/web/src/app/Layout.tsx:17-55 has a single desktop row and no responsive variant. Fixed elements only look broken because the header widens the layout viewport.

(code-screenings-22) The header has no responsive rules, and the dev health check was left on Home.

- `apps/web/src/app/Layout.tsx:21`
- `apps/web/src/app/Layout.tsx:50`
- `apps/web/src/features/identity/AccountMenu.tsx:23`
- `apps/web/src/features/identity/Dialog.tsx:70`
- `apps/web/src/features/notification/Bell.tsx:176`
- `apps/web/src/app/Layout.tsx:51`
- `apps/web/src/app/Layout.tsx:9`
- `apps/web/src/features/catalog/SearchBox.tsx:110`
- `apps/web/src/app/Layout.tsx:32`
- `apps/web/src/features/identity/AccountMenu.tsx:85`
- `apps/web/src/app/Layout.tsx:18`
- `apps/web/src/app/HomePage.tsx:41`
- `apps/web/src/features/notification/Bell.tsx:160`

### Fix

- (code-identity-01) Split Layout into a md+ header or sidebar and a phone shell. Below md show a top bar (logo, Bell, avatar menu) and a fixed bottom nav (NavLink Home / Search (/search) / Rooms / Profile (/u/<me>), 44 px targets, safe-area padding), and hide the text links and the inline SearchBox. Add `min-w-0` to the nav children and `overflow-x-clip` on the shell as a guard. Add an acceptance or e2e check that scrollWidth == clientWidth at 360 px for /, /login and /settings/account. The dialogs need no change once the page stops overflowing.

- (code-discovery-01) In Layout.tsx make the nav responsive: below md hide the three text links behind a menu button (or a bottom tab bar per the phone-web artboards), collapse SearchBox to an icon that opens a full-width field/overlay, keep Bell and AccountMenu visible with shrink-0, and add min-w-0 to the search wrapper. Use NavLink for the section links so the current page is marked (aria-current). Add a phone-width test (header items inside the viewport, scrollWidth == clientWidth).

- (code-profile-01) Build C-WEB-SHELL as designed: a sidebar nav (Home, Search, Rooms, Film twins, Coming soon, Profile) from lg up, collapsed from 1024 to 1279, and below md a top app bar (logo, search icon, bell) plus a fixed bottom nav (Home, Search, Rooms, Profile) with aria-current. Until then, a minimum fix: `flex-wrap` on the nav, `min-w-0` on SearchBox, and move the secondary links into a menu below md.

- (code-screenings-22) Below md, hide the text links behind a menu button (or bottom tab bar per design), collapse SearchBox to an icon, and keep Bell and the account button. Remove the health block from Home. Use an SVG/Material icon for the bell.

Pass 2: once the header fits, the identity Dialog (`w-full max-w-[480px]`, Dialog.tsx:77) is a bottom sheet at 390 px; no separate dialog change is needed.

Co-owners to involve: eemreyazc.

---

<a id="ui-002"></a>

## UI-002 · critical · Home posters (For you, Popular on Solaris, 'People who liked X also liked') do not open the film page on web or mobile

- **Area:** discovery · **Owner:** `cigdemahmet27` (with Ysk18) · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-HOME-01, M-HOME-01, W-PROFILE-01, W-PROFILE-05, M-PROFILE-02, M-NIGHT-03, M-EVENT-02, W-PROFILE-04, W-DIARY-03, W-DIARY-04, W-LISTS-02, W-LISTS-03, W-STATS-01, M-PROFILE-01, M-DIARY-04, M-LISTS-04, M-NIGHT-04, M-NIGHT-05, C-TICKET-CARD
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360, phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-identity-10, web-discovery-02, web-profile-02, mobile-identity-profile-01, mobile-discovery-social-01, mobile-screenings-nav-03; code code-discovery-02

### Observed

Web: Shelf renders a <Link> only when `linked` is true; ForYouShelf and BecauseYouLikedShelf never pass it, so each tile is a plain <div> (no cursor, not focusable, no navigation). Only FilmAlsoLikedShelf passes `linked`. Mobile: Shelf makes a tile tappable only when `onOpen` is given; ForYouShelf and BecauseYouLikedShelf build Shelf without onOpen, so _FilmTile is a bare image (role img). The X film in 'People who liked X also liked' is plain text on both. The same pattern (a poster component with no link) repeats outside this area: web profile/parts.tsx Poster and FilmCaption, mobile profile_parts.dart ProfilePoster, list rows, diary rows, Movie Night candidates/result and Film Event film (those causes belong to the profile and screenings reviews).

Seen by walkers:

- web-identity-10 (web; desktop 1440): Films on Home and on a visited cinema cannot be clicked to open the film page
- web-discovery-02 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): Home: film tiles in 'For you' and 'People who liked X also liked' are not links; clicking a poster does nothing
- web-profile-02 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): No film in the profile area opens its film page (favorites, Watched, Diary, Watchlist, lists, stats)
- mobile-identity-profile-01 (mobile; phone 390x844, smallphone 360x740, tablet 820): Films on My cinema, a visited cinema, the diary, lists and Home never open the film page
- mobile-discovery-social-01 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): Home film posters (For you, Popular on Solaris, People who liked X also liked) do nothing when tapped
- mobile-screenings-nav-03 (mobile; phone 390x844): Films and people shown in nights, events, Home and the cinema cannot be opened

Native check (Android 15 emulator): partly reproduced. Home: For you and 'People who liked Toy Story also liked' posters are not clickable (ImageView, no click action) and tapping does nothing. The film page's 'People who liked this also liked' posters DO open the film natively.

### Expected

Every film poster or title opens W-FILM-01 / M-FILM-01 (screen-map: M-PROFILE-02 and M-EVENT-02 go to M-FILM-01; W-HOME-01 notes 'hover actions as on the film grids'; M-FILM-01.film-page-extended-full-length 'each poster opens its film').

### Steps

- web-identity-10: Log in as demo01. On / click 'Inception'. Open /u/demo02 and click 'Dune'.
- web-discovery-02: Log in as ada (or demo03), open /, click any poster or title in the For you (or Popular on Solaris) shelf or in 'People who liked Parasite also liked'. Also press Tab through the page.
- web-profile-02: As baran open /u/baran. Click a favorite poster, a Watched poster or caption, a Diary row poster, a Watchlist poster, and a poster on /lists/<id> (own list, and demo04's list as a visitor). On the Stats tab, click a director. On Home, click a 'For you' poster.
- mobile-identity-profile-01: Log in as demo11 → Profile → tap any Watched poster, favourite, or Watchlist poster; open diary and tap an entry; open a list and tap a film; on Home tap a 'For you' poster.
- mobile-discovery-social-01: Log in as demo14 → Home → tap any poster in 'Popular on Solaris' / 'For you' (e.g. Psycho, Se7en) or in 'People who liked The Witch also liked'.
- mobile-screenings-nav-03: demo16 night detail: tap 'Stalker' candidate; result: tap the Inception poster; Film Event: tap the Stalker poster; tap the 'demo16' chip. demo18: Home > tap 'The Witch' poster; Profile > tap 'The Matrix' in Watched. Each stays on the same screen (hash unchanged).

### Evidence

![UI-002 evidence 1: newuser-home.png](img/UI-002-1.webp)

![UI-002 evidence 2: p-28-watched-poster-tapped.png](img/UI-002-2.webp)

![UI-002 evidence 3: design-W-STATS-01-0.png](img/UI-002-3.webp)

_28 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) script log: 'after watched poster click ... NO NAVIGATION', 'diary poster click -> NO NAVIGATION', 'watchlist poster click -> NO NAVIGATION', 'visited favorite click -> NO NAVIGATION', 'list poster click -> NO NAVIGATION', 'staging poster click -> NO NAVIGATION', 'home first poster click -> NO NAVIGATION'

### Cause

- `apps/web/src/features/recommender/Shelf.tsx:67`
- `apps/web/src/features/recommender/Shelf.tsx:76`
- `apps/web/src/features/recommender/ForYouShelf.tsx:29`
- `apps/web/src/features/recommender/ForYouShelf.tsx:38`
- `apps/web/src/features/recommender/BecauseYouLikedShelf.tsx:21`
- `apps/mobile/lib/features/home/shelf.dart:177`
- `apps/mobile/lib/features/home/for_you_shelf.dart:70`
- `apps/mobile/lib/features/home/because_you_liked_shelf.dart:47`
- `apps/web/src/features/profile/parts.tsx:6`
- `apps/mobile/lib/features/profile/profile_parts.dart:330`

### Fix

Web: drop the `linked` prop and always render the Link in Shelf (tile test id `<testId>.<film id>`), and render the X film in BecauseYouLikedShelf's title as a Link to /film/{id}. Mobile: make onOpen default to `(film) => context.push(Routes.filmOf(film.id))` inside Shelf (or pass it in both Home shelves), and make the X title tappable. Better: one shared FilmPosterLink (web) / FilmPosterButton (mobile) used by shelves, profile grids, lists, diary and screenings so no poster can be unlinked. Add tests that click a Home tile and expect the film route.

Co-owners to involve: Ysk18.

---

<a id="ui-007"></a>

## UI-007 · high · Web shell is an interim top bar: no sidebar, no Home/Profile/Search items, no active state, member-only links shown to guests

- **Area:** discovery · **Owner:** `cigdemahmet27` (with eemreyazc) · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-SYSTEM-05, W-HOME-01, W-PROFILE-05, W-AUTH-01, W-DIARY-01
- **Viewports:** desktop 1440, laptop 1280, tablet 820
- **Sources:** walks web-identity-02, web-profile-05; code code-identity-03

### Observed

Layout.tsx hard-codes Coming soon, Film twins and Rooms as plain `Link`s for everyone, including guests, for whom two of them lead to 'Log in to…' pages. There is no Home or Profile item: My cinema is only in the AccountMenu dropdown. No link uses NavLink, so nothing has aria-current or an active style. AccountMenu receives only `isAdmin` (role === 'admin'), so a Moderator has no link to /moderation anywhere. The Admin layout has one, but Moderators cannot open /admin. The bell is an emoji (Bell.tsx:160), and the 'Log a film' top-bar action of W-DIARY-01 does not exist.

Seen by walkers:

- web-identity-02 (web; desktop 1440, laptop 1280, tablet 820): The app shell is a plain top bar instead of the designed sidebar shell; Profile is hidden and there is no Moderation entry
- web-profile-05 (web; desktop 1440, laptop 1280, tablet 820): Shell has no Profile/Home navigation, no current-page state and no global 'Log a film'

### Expected

W-SYSTEM-05.desktop-shell-home / .1024-collapsed-sidebar: a sidebar with Home, Search, Rooms (badge) and Profile, plus Admin and Moderation for staff below a divider, and the active item highlighted. W-AUTH-01 guest header: logo, Coming soon, Log in, Create account.

### Steps

- web-identity-02: Log in as demo01 at 1440 or 1280 and compare the header with design/web/shell.dc.html A1/A3. Log out and compare / with W-AUTH-01.desktop.
- web-profile-05: Log in as baran on desktop and look for a way to your cinema, Home, or logging a film from any page.

### Evidence

![UI-007 evidence 1: account-desktop.png](img/UI-007-1.webp)

![UI-007 evidence 2: f-W-SYSTEM-05.desktop-shell-home.png](img/UI-007-2.webp)

![UI-007 evidence 3: landing-desktop.png](img/UI-007-3.webp)

_7 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) aria-current in nav: (none); tab order: Skip to content > Solaris > Coming soon > Film twins > Rooms > Search > 🔔 2 > `baran`

### Cause

Layout.tsx:31-53 is an interim header ('Feature owners add their top-level links here'). AccountMenu.tsx:41 checks only the admin role.

- `apps/web/src/app/Layout.tsx:31`
- `apps/web/src/features/identity/AccountMenu.tsx:41`
- `apps/web/src/features/identity/AccountMenu.tsx:114`
- `apps/web/src/features/notification/Bell.tsx:160`

### Fix

Build the W-SYSTEM-05 sidebar with NavLink (aria-current='page'). Gate member-only items on session.status === 'authenticated'. Pass `role` to the menu and show Moderation for moderator|admin. Keep Coming soon and Film twins reachable (see code-identity-36).

Co-owners to involve: eemreyazc.

---

<a id="ui-008"></a>

## UI-008 · high · Web ignores design/tokens: design fonts not loaded, per-area copies of Tailwind rose/neutral classes, emoji/glyph icons (🔔, ⊘)

- **Area:** discovery · **Owner:** `cigdemahmet27` (with eemreyazc, cigdemahmet27, tahacali, itu-itis23-ciftcia22) · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-SYSTEM-05, W-AUTH-02, W-AUTH-03, W-ACCOUNT-01, W-PRIVACY-01, W-SAFETY-01, W-PROFILE-05, W-FILM-01, W-PROFILE-01, W-DIARY-03, W-LISTS-03, W-STATS-01, W-PROFILE-03, W-TWINS-02, W-CHAT-07, W-CHAT-01, W-NOTIF-01, W-NIGHT-04, W-EVENT-02, W-MOD-01, W-ADMIN-02, W-AUTH-01, W-AUTH-04, W-AUTH-05, W-AUTH-07, W-AUTH-08, W-AUTH-09, W-SETTINGS-01, W-SYSTEM-01, W-HOME-01, W-SEARCH-02, W-PERSON-01, W-SOON-01
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360
- **Sources:** walks web-identity-03, web-discovery-06, web-profile-04, web-profile-16, web-social-23; code code-identity-04, code-profile-15, code-social-27, code-social-30, code-screenings-32

### Observed

- (code-identity-04) apps/web/src/index.css is only `@import 'tailwindcss'`. identity/styles.ts (and the profile and catalog style files) use rose-700/neutral-900 'until the design tokens are generated'. No `font-face`, so h1s render in the system sans. Icons are the 🔔 emoji (blank box without an emoji font), '⊘' on the suspended page and '✓' text. Fonts from Google Fonts would also be blocked by the production CSP (`font-src 'self'`).

- (code-profile-15) styles.ts `quiet` = `rounded px-3 py-1.5 text-sm text-neutral-300` with no border or background. It is used for Edit name and bio, Edit favorites, Write review/Edit/Delete, Report list, Delete list, Change, Cancel, the ‹ › year arrows and the ↑ ↓ ✕ glyphs, so they read as plain words shifted 12 px right of the text they align with (the team's 'shifted buttons'). styles.ts says 'until the design tokens are generated'. apps/web/src/index.css is only `@import 'tailwindcss'`, so the whole profile area uses neutral-950/rose-600 instead of the warm token palette (surface.0 #0D0A0A, accent.fill #B3202B, text.secondary #C5B7AF) and has no token typography.

- (code-social-27) There is no `theme` or CSS variable layer (the only CSS is `@import 'tailwindcss'`). chat/styles.ts says 'until the design tokens are generated' and uses bg-rose-600 and bg-red-700 for primary and danger. MatchBadge uses bg-rose-700, the ticks use sky-400 and sky-500, and role labels use amber-300. The tokens define accent.fill #B3202B, accent.text #FF6A63, danger.text #FF8A5C (orange, not red) and verified.tick #5AA9FF. The app uses the tokens (tokens.g.dart, context.palette), so the two platforms drift apart.

- (code-social-30) Bell.tsx:160 renders `<span aria-hidden="true">🔔</span>` in a p-2 button (157).

- (code-screenings-32) screenings/ui.ts:6-16 and moderation/data.ts (buttonStyles/fieldStyle near the end) are identical copies with raw colours (rose-600, red-700, neutral-*), both commented 'until the design tokens are generated'. Admin uses a third palette (hex #B3202B in AdminLayout.tsx:9). index.css only imports tailwind, with no token theme from design/tokens. Primary vs danger colours (rose-600 vs red-700) are nearly the same hue, which is part of why 'Cancel night' and 'Remove…/Suspend…' do not read as different weights.

Seen by walkers:

- web-identity-03 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): Design fonts, colours and icons are not applied, so every identity screen looks generic next to the design
- web-discovery-06 (web; desktop 1440, laptop 1280, tablet 820): Design tokens are not applied: no Big Shoulders Display, Instrument Sans or IBM Plex Mono, Tailwind default colours, and a top header instead of the designed sidebar shell
- web-profile-04 (web; desktop 1440, laptop 1280, tablet 820, phone 390): Web app does not use the design tokens or typography; every profile screen looks generic
- web-profile-16 (web; desktop 1440, tablet 820, phone 390): Borderless 'quiet' buttons look like plain text and sit indented from their column
- web-social-23 (web; desktop 1440, laptop 1280, tablet 820, phone 390): The bell is the 🔔 emoji, which shows as an empty box where no emoji font is installed

### Expected

design/CLAUDE.md: apps use semantic token names from design/tokens/solaris.tokens.json (display Big Shoulders Display, body Instrument Sans, mono IBM Plex Mono, the warm-dark palette), and Material Symbols icons.

design/components.md C-BUTTON variants (primary, secondary, ghost, destructive outlined) with visible affordance; colours and type from design/tokens/solaris.tokens.json (apps/web/CLAUDE.md).

design/CLAUDE.md and apps/web/CLAUDE.md: build from design/tokens. One colour per meaning on both platforms.

C-BELL: the Material Symbols 'notifications' icon and a target of at least 40x40.

design/tokens mapped to a Tailwind theme (`theme` in index.css) and one shared button/field set (C-BUTTON, C-TEXT-FIELD).

### Steps

- web-identity-03: Compare /login, /register, /settings/account and /settings/privacy at 1280/1440 with design/web/auth-settings.dc.html A1, A4, D1 and D10.
- web-discovery-06: Open any discovery screen and compare with its artboard (e.g. W-FILM-01.desktop, W-SOON-01.wall-desktop).
- web-profile-04: Compare /u/baran, ?tab=diary, ?tab=stats and /lists/<id> at 1280/1440 with design/web/cinema.dc.html and diary-stats.dc.html.
- web-profile-16: Look at the own cinema header, the Diary rows, the favorites heading, the list header and the stats year picker.
- web-social-23: Any signed-in page: top right.

### Evidence

![UI-008 evidence 1: login-desktop.png](img/UI-008-1.webp)

![UI-008 evidence 2: f-W-AUTH-02.png](img/UI-008-2.webp)

![UI-008 evidence 3: privacy-desktop.png](img/UI-008-3.webp)

_17 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

(code-identity-04) The token → Tailwind `theme` generation step was never done. Every feature inlines raw Tailwind colours.

(code-social-27) The token generation step for the web was never added.

(code-social-30) An emoji placeholder icon.

(code-screenings-32) Web tokens were never generated, so every area hard-codes colours.

- `apps/web/src/index.css:1`
- `apps/web/src/features/identity/styles.ts:1`
- `apps/web/src/features/identity/SuspendedPage.tsx:24`
- `infra/caddy/Caddyfile:24`
- `apps/web/src/features/profile/styles.ts:1`
- `apps/web/src/features/profile/styles.ts:9`
- `apps/web/src/features/chat/styles.ts:1`
- `apps/web/src/features/recommender/parts.tsx:38`
- `apps/web/src/features/chat/parts.tsx:12`
- `apps/web/src/features/notification/Bell.tsx:160`
- `apps/web/src/features/screenings/ui.ts:6`
- `apps/web/src/features/moderation/data.ts:226`

### Fix

- (code-identity-04) Generate `@theme { --color-surface…; --font-display… }` from the tokens file (a script like the Dart tokens.g.dart generator) into index.css. Self-host the three fonts with `fontsource` packages so CSP `font-src 'self'` stays. Replace the colour literals in identity/styles.ts with the semantic names, so every identity screen updates at once. Use an SVG icon set (Material Symbols as inline SVG or a self-hosted font).

- (code-profile-15) Generate Tailwind theme variables from solaris.tokens.json (an `theme` block in index.css) and map C-BUTTON variants onto them. Use icon buttons (≥44 px) for ↑ ↓ ✕ ‹ ›, a bordered secondary for Edit/Report, and an outlined destructive for Delete. Drop the horizontal padding, or use -mx-3, where a ghost button lines up with text.

- (code-social-27) Generate a Tailwind v4 `theme` block (CSS variables) from solaris.tokens.json, as the Dart tokens are generated, and replace the palette classes with semantic ones (bg-accent-fill, text-danger, fill-verified). This is a web-shell decision, so it needs owner review (`cigdemahmet27`).

- (code-social-30) Use an inline SVG of the Material 'notifications' icon (24 px) in a size-10 button.

- (code-screenings-32) Generate a `@theme` block from design/tokens into index.css, and create a shared `components/ui` (Button variants primary/secondary/danger/danger-outline, Field with error state). Replace the per-area copies. This is cross-area, so it needs the web shell owner's review.

Co-owners to involve: eemreyazc, cigdemahmet27, tahacali, itu-itis23-ciftcia22.

---

<a id="ui-009"></a>

## UI-009 · high · Home starts with a developer health check ('Solaris / API: ok (database: ok)') fetched with raw fetch()

- **Area:** discovery · **Owner:** `cigdemahmet27` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-HOME-01, W-NOTIF-02
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360, desktop, phone, smallphone, tablet
- **Sources:** walks web-identity-09, web-discovery-03, web-profile-21, web-social-26, web-screenings-24, web-screenings-25; code code-discovery-03

### Observed

HomePage.tsx fetches /api/health with fetch() (not api()), then renders a 5xl 'Solaris' h1 and 'API: ok (database: ok)' (or 'unreachable') above the shelves, in a flex column with items-center justify-center py-16. It is the first thing every signed-in user sees, including right after sign-up. Because the section is items-center, narrower children such as TicketCards (max-w-3xl) are centred and do not line up with the full-width shelves.

Seen by walkers:

- web-identity-09 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): Home shows a developer health line 'Solaris / API: ok (database: ok)' to every user
- web-discovery-03 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): Home is a placeholder: debug 'Solaris / API: ok (database: ok)' header, and no greeting, Movie Nights, Coming soon shelf, match requests or Film twins rail
- web-profile-21 (web; desktop 1440, phone 390): Home still shows the developer health check 'Solaris · API: ok (database: ok)'
- web-social-26 (web; desktop 1440): (Outside my area) Home shows a developer header 'Solaris / API: ok (database: ok)'
- web-screenings-24 (web; desktop): Movie Night notifications do not name the film or night, and the ticket card is narrower than the Home shelves
- web-screenings-25 (web; phone, smallphone, tablet, desktop): Shell header breaks every screenings page on phones: the page scrolls sideways and the account menu is off-screen

### Expected

W-HOME-01 / W-SYSTEM-05.desktop-shell-home: date and city kicker and 'Good evening, {name}', then the sections, left-aligned on the page grid. No diagnostics. apps/web rule: API calls only through api().

### Steps

- web-identity-09: Log in as demo01 (or a new account) at any viewport and look at /.
- web-discovery-03: Log in as ada and open /.
- web-profile-21: Log in as baran and land on /.
- web-social-26: Log in as demo06 → /.
- web-screenings-24: demo07 opens /notifications after n2/n3 decided and went live. Open Home with a ticket.
- web-screenings-25: Open any screenings/moderation page at 390 or 360 wide.

### Evidence

![UI-009 evidence 1: newuser-home.png](img/UI-009-1.webp)

![UI-009 evidence 2: design-W-HOME-01-0.png](img/UI-009-2.webp)

![UI-009 evidence 3: home-desktop.png](img/UI-009-3.webp)

_12 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/app/HomePage.tsx:20`
- `apps/web/src/app/HomePage.tsx:30`
- `apps/web/src/app/HomePage.tsx:40`
- `apps/web/src/app/HomePage.test.tsx`

### Fix

Delete the health state, effect, h1 and api-status paragraph (and their HomePage.test.tsx cases); keep /api/health for an internal/admin page if wanted. Replace with the greeting header from session.user and today's date. Change the section to a left-aligned stacked layout (flex-col gap-10, no items-center/justify-center) so TicketCards and shelves share one left edge.

---

<a id="ui-010"></a>

## UI-010 · high · Home on web and mobile is only tickets + one or two shelves: no greeting, Movie Nights, match requests, Film twins, Coming Soon or first-time block

- **Area:** discovery · **Owner:** `cigdemahmet27` (with Ysk18, itu-itis23-ciftcia22) · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-HOME-01, M-HOME-01, M-SOON-01, W-SOON-01, M-NIGHT-03, M-EVENT-02
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360, phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-discovery-03, web-social-26, mobile-discovery-social-02, mobile-identity-profile-26, mobile-screenings-nav-04; code code-discovery-04

### Observed

HomePage.tsx renders TicketCards, ForYouShelf and BecauseYouLikedShelf only. home_screen.dart renders the same three ('the other sections of the design come with their features'). Missing on both: greeting/date header, Movie Nights cards (Vote / Join chat / Result), match-request card, Film twins rail/section, Coming Soon shelf with See all, the first-time welcome block. A new account therefore sees one 'Popular on Solaris' shelf and an empty screen; a pending match request or a voting Movie Night is invisible on Home. On mobile Coming Soon (M-SOON-01, 'Reached from M-HOME-01') is reachable only via an unlabelled icon in the Search app bar.

Seen by walkers:

- web-discovery-03 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): Home is a placeholder: debug 'Solaris / API: ok (database: ok)' header, and no greeting, Movie Nights, Coming soon shelf, match requests or Film twins rail
- web-social-26 (web; desktop 1440): (Outside my area) Home shows a developer header 'Solaris / API: ok (database: ok)'
- mobile-discovery-social-02 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): Home is far from its design: no greeting, Movie Nights, match-request card, Film twins section, Coming Soon shelf or first-time welcome block
- mobile-identity-profile-26 (mobile; phone 390x844): First Home after sign-up: no greeting or date header, one shelf, then an empty screen
- mobile-screenings-nav-04 (mobile; phone 390x844, tablet 820x1180): Home has no 'Movie Nights' section, so a night can only be reached by scrolling a room's timeline

Native check (Android 15 emulator): reproduced. Home is the SOLARIS header + For you + one 'People who liked X' shelf; a Film Event ticket appears only after an app restart. No greeting, Movie Nights, pending match request block (demo24 had one), Film twins or Coming Soon.

### Expected

W-HOME-01.1280/.1600/.phone-web/.first-time-1280/.desktop-home-rail and M-HOME-01.everything-present/.first-time-home/.coming-soon-shelf/.few-ratings-fallback: greeting, tickets, Movie Nights, match requests, Film twins, For you, Coming Soon.

### Steps

- web-discovery-03: Log in as ada and open /.
- web-social-26: Log in as demo06 → /.
- mobile-discovery-social-02: Log in as demo14 or demo15 and look at Home. For demo15, also have a pending match request (demo14 → demo15).
- mobile-identity-profile-26: Register → verify through the Mailpit link → log in.
- mobile-screenings-nav-04: demo16: create and vote in a night, wait until it is live, open the Home tab.

### Evidence

![UI-010 evidence 1: ada-desktop-_.png](img/UI-010-1.webp)

![UI-010 evidence 2: p-home-0.png](img/UI-010-2.webp)

![UI-010 evidence 3: design-W-HOME-01-0.png](img/UI-010-3.webp)

_16 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/app/HomePage.tsx:49`
- `apps/mobile/lib/features/home/home_screen.dart:12`
- `apps/mobile/lib/features/home/home_screen.dart:38`

### Fix

Build the sections from existing APIs: Coming Soon shelf from GET /api/releases/upcoming (first page, See all to /coming-soon), match requests and twins from the recommender endpoints already used by TwinsPage/RequestsTab, Movie Nights from the screenings 'my nights' data, greeting from the session. Add the first-time block when the user has no ratings. Owners: home shell (cigdemahmet27) with recommender/screenings owners for their cards.

Co-owners to involve: Ysk18, itu-itis23-ciftcia22.

---

<a id="ui-011"></a>

## UI-011 · high · The Region setting has no effect: neither client sends ?country=, 'Turkey' is hard-coded, no Change link (main flow step broken)

- **Area:** discovery · **Owner:** `akifdundar` (with eemreyazc) · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-FILM-01, M-FILM-01, W-SETTINGS-01, M-SETTINGS-02
- **Viewports:** desktop 1440, all, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-discovery-04; code code-discovery-05, code-identity-06

### Observed

- (code-discovery-05) GET /api/films/{id} takes an optional `country` query (default TR, crates/catalog/src/http.rs). FilmPage.tsx requests `/api/films/${filmId}` and film_screen.dart calls `api.catalog.film(id:)` without it, so a user who sets Germany in W-SETTINGS-01 (which says 'Your country decides what "Where to watch" shows on every film page') still gets Turkey's platforms. Both clients also print the literal 'Turkey' next to WHERE TO WATCH, and the film page offers no link to the region picker although the screen map says W-FILM-01 goes to W-SETTINGS-01 (M-FILM-01 to M-SETTINGS-02). Walker flow-region (demo03 set DE) showed the film page still labelled Turkey.

- (code-identity-06) FilmPage requests `/api/films/${filmId}` with no `country` query, so the API uses TR. The 'Where to watch' header is the literal `<span>Turkey</span>`, and there is no link to /settings/region. RegionPage promises 'Your country decides what "Where to watch" shows on every film page.'

Seen by walkers:

- web-discovery-04 (web; desktop 1440, all): Region setting has no effect: the film page always asks for Turkey, says 'Turkey', and has no 'Change' link (main flow step 4 broken)

Native check (Android 15 emulator): partly reproduced. Region saves (Settings shows Turkey/Default; 8 countries). Locally where-to-watch never loads, so the effect cannot be seen; the code still hard-codes 'Turkey' (film_screen.dart:392). Coming Soon says 'Release dates for Turkey' with no Change link.

### Expected

FR-05.10: Where to watch follows the account's country (guests: Turkey). The section names the country and has a Change link to the region picker (copy.md M-SETTINGS-02/W-SETTINGS-01: 'Guest: Turkey · Log in to change').

FR-05.10 and the main flow 'film -> where to watch -> region (web)': the film page uses Me.country, names it, and offers 'Change' → W-SETTINGS-01.

### Steps

- web-discovery-04: Log in as demo03, open /settings/region, choose Germany (saved), then open /film/27205.

### Evidence

![UI-011 evidence 1: flow-region-demo03-desktop-1-set.png](img/UI-011-1.webp)

![UI-011 evidence 2: 74-region.png](img/UI-011-2.webp)

![UI-011 evidence 3: design-W-FILM-01-0.png](img/UI-011-3.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

(code-identity-06) apps/web/src/features/catalog/FilmPage.tsx:25 builds the path without the country. Line 236 hard-codes the name.

- `apps/web/src/features/catalog/FilmPage.tsx:25`
- `apps/web/src/features/catalog/FilmPage.tsx:236`
- `apps/mobile/lib/features/catalog/film_screen.dart:71`
- `apps/mobile/lib/features/catalog/film_screen.dart:391`
- `crates/catalog/src/http.rs:113`
- `apps/web/src/features/identity/RegionPage.tsx:13`

### Fix

- (code-discovery-05) Web: read session.user?.country and request `/api/films/${id}?country=${country}` (key the useApi path on it); mobile: pass country from the session's Me. Show the country name from the same code list RegionPage uses, with a 'Change' link to /settings/region (guest: 'Log in to change'). Alternatively let the API take Option<Actor> and default to the account's country, so no client can forget it (catalog owner).

- (code-identity-06) `useCurrentUser()?.country` → `/api/films/${id}?country=${country}` (refetch when it changes). Show the country name from a shared map (move COUNTRIES out of RegionPage.tsx into identity/countries.ts). Add a 'Change' link to /settings/region for members, or to /login?next=… for guests. Owner: catalog (`akifdundar`).

Co-owners to involve: eemreyazc.

---

<a id="ui-012"></a>

## UI-012 · high · Web film page has only Log and Watchlist: no Rate, no Add to list, no 'my logs'; empty reviews copy ignores the viewer's logs

- **Area:** discovery · **Owner:** `akifdundar` (with cigdemahmet27) · **Platform:** web · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-FILM-01, W-LISTS-01, W-LISTS-03
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390
- **Sources:** walks web-discovery-05, web-profile-08; code code-discovery-06

### Observed

FilmPage.tsx header renders LogFilmButton and WatchlistButton only. No inline rating, no Add-to-list (no W-LISTS-01 component exists in apps/web/src), and no card showing 'You watched this N times' or the current rating, although /api/profiles/me/films/{id} exists. FilmReviews shows 'No reviews yet. Log the film and write the first one.' to everyone, including users who already logged it. After logging, the only feedback is a 'Logged.' toast.

Seen by walkers:

- web-discovery-05 (web; desktop 1440, laptop 1280, tablet 820, phone 390): Film page has no Rate or Add to list, and no 'You watched this' history or current rating; a user who logged the film is told to 'Log the film and write the first one'
- web-profile-08 (web; desktop 1440, phone 390): No 'Add to list' anywhere; a visitor's list has no Add to my watchlist or Share

### Expected

W-FILM-01.desktop: Log, Rate, Watchlist, Add to list; side column with Solaris rating distribution and my logs (copy.md: 'Your current rating: {stars}. Each diary entry keeps the rating you gave that time.'). W-LISTS-01.add-to-list-from-a-poster dialog.

### Steps

- web-discovery-05: Log in as ada and open /film/843 (In the Mood for Love; ada logged it twice and rated it 5 stars in the seed). Compare with /film/27205.
- web-profile-08: As baran open /film/376867 (Moonlight) and look for a way to put it on a list. Open demo04's list /lists/01a276cb-… as baran.

### Evidence

![UI-012 evidence 1: ada-laptop-_film_843.png](img/UI-012-1.webp)

![UI-012 evidence 2: design-W-FILM-01-0.png](img/UI-012-2.webp)

![UI-012 evidence 3: ada-desktop-_film_27205.png](img/UI-012-3.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) script: 'add-to-list control present: false'

### Cause

- `apps/web/src/features/catalog/FilmPage.tsx:82`
- `apps/web/src/features/profile/FilmReviews.tsx:44`

### Fix

Add a FilmActions row (Log primary, inline Rate, Watchlist secondary, Add to list) owned by profile, and a MyLogs card in the aside fed by paths.filmState(id). Build the W-LISTS-01 dialog. Pick the empty-reviews copy by state: logged without review → 'Write a review'; guest → log-in prompt.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-013"></a>

## UI-013 · high · Search results below 1024 px: the whole filter panel stacks above the results; no Filters drawer, active chips, sort, count or grid/list

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-SEARCH-02
- **Viewports:** tablet 820, phone 390, smallphone 360
- **Sources:** walks web-discovery-07; code code-discovery-07

### Observed

SearchPage renders <Filters> as the first grid child; the grid has columns only at lg (16rem + 1fr), so on 820/390/360 every genre chip, the year form and both person pickers come before 'Results for…' (first result ≈ y 845 on a phone). There is no 'Filters · n' button, drawer or sheet, no removable active-filter chips with Clear all, no sort, no '{n} films · {n} people' count and no grid/list toggle at any width.

Seen by walkers:

- web-discovery-07 (web; tablet 820, phone 390, smallphone 360): Search results on tablet and phone: the full filter panel sits above the results (results start about 600-840 px down); no Filters button, drawer or sheet, active chips, sort, count or grid/list

### Expected

W-SEARCH-02.tablet-filter-drawer, .tablet-list-view, .phone, .phone-filter-sheet, .results-filter-panel-poster-hover.

### Steps

- web-discovery-07: Open /search?q=blade at 820 or 390 width.

### Evidence

![UI-013 evidence 1: ada-tablet-_search_q_blade.png](img/UI-013-1.webp)

![UI-013 evidence 2: design-W-SEARCH-02-1.png](img/UI-013-2.webp)

![UI-013 evidence 3: ada-phone-_search_q_blade.png](img/UI-013-3.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/SearchPage.tsx:99`
- `apps/web/src/features/catalog/SearchPage.tsx:100`

### Fix

Render Filters inside the aside only at lg+ (hidden lg:block) and, below lg, a 'Filters · n' button opening a dialog/drawer with the same Filters component. Above the results render the active filters as chips (genre names, years, person names) each with ×, plus Clear all, and a count line from the page data.

---

<a id="ui-041"></a>

## UI-041 · medium · Mobile Home has no loading or empty state and never reloads (stale shelves, a cancelled event's ticket stays)

- **Area:** discovery · **Owner:** `cigdemahmet27` (with itu-itis23-ciftcia22) · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-HOME-01, C-TICKET-CARD, M-EVENT-02
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-11; code code-discovery-29

### Observed

ForYouShelf and BecauseYouLikedShelf return SizedBox.shrink while loading and when empty, so Home is blank until answers arrive and stays blank for a user with no shelves and no tickets. Each shelf (and TicketCards) loads once behind a _started guard; Home lives in an IndexedStack branch, so it is never rebuilt: For you stays stale after rating films and a cancelled event's ticket card stays until restart. The ListView has no RefreshIndicator.

Seen by walkers:

- mobile-screenings-nav-11 (mobile; phone 390x844): A cancelled Film Event keeps its active 'Tickets' button and its Home ticket card until the app restarts

Native check (Android 15 emulator): reproduced. Native walker 1: After a cold start Home is empty (only the app bar) for about 2 s, with no loading indicator. Native walker 2: The new ticket did not appear on Home until an app restart; after cancelling the event, Back → Home still shows the Amélie ticket. No loading or empty state.

### Expected

M-HOME-01 states: skeleton while loading, first-time block when empty, fresh content when returning to the tab (FR-14.4: the ticket card leaves Home when the event is cancelled).

### Steps

- mobile-screenings-nav-11: demo16 (going, 'I have a ticket' on): Film Event > Cancel event > Cancel event. Back > Back > Home tab.

### Evidence

![UI-041 evidence 1: p-event-cancelled.png](img/UI-041-1.webp)

_8 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/home/home_screen.dart:36`
- `apps/mobile/lib/features/home/for_you_shelf.dart:36`
- `apps/mobile/lib/features/home/for_you_shelf.dart:67`
- `apps/mobile/lib/features/home/because_you_liked_shelf.dart:46`

### Fix

Wrap the ListView in RefreshIndicator that reloads all sections (expose a reload via keys or a HomeController). Reload when the Home tab is re-selected (StatefulNavigationShell index change) and on live frames. Show shelf skeletons while loading and the first-time block when everything is empty.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-042"></a>

## UI-042 · medium · No offline state on the web (W-SYSTEM-03 not built): offline Home shows 'API: unreachable' with no retry

- **Area:** discovery · **Owner:** `cigdemahmet27` (with tahacali, itu-itis23-ciftcia22) · **Platform:** web · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-SYSTEM-03, W-HOME-01, W-SYSTEM-02, W-SOCIAL-01, W-NOTIF-02, W-NIGHT-03
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-08, gap-cov-18; code code-identity-11

### Observed

HomePage fetches /api/health and shows 'API: unreachable' in red, with no retry. Nothing listens to online/offline events or to `networkError()` from api(), so W-SYSTEM-03 does not exist.

Pass 2 (gap-cov-18) walked 8 pages offline with client-side navigation: film, cinema, room and privacy show 'Couldn't load this. Check your connection (and try again). Try again'; the Movie Night page 'The server cannot be reached. Check your connection.' with no Try again; Twins 'Something went wrong. Please try again in a moment.' with no Try again (see UI-104) and live tabs; Notifications 'Couldn't load your notifications. Try again' while 'Mark all as read' and '3 unread' stay active. There is no shared offline banner. Odd deep links were handled calmly (wording in UI-043).

Seen by walkers:

- web-identity-08 (web; desktop 1440): There is no offline state: offline Home shows 'API: unreachable' and no way to retry
- gap-cov-18 (pass 2; web; desktop 1440): Offline, each web page reacts differently: four wordings, Twins has no Try again, 'Mark all as read' stays active

### Expected

W-SYSTEM-03: 'YOU'RE OFFLINE · …We will reconnect automatically · Try again'. copy.md banner 'You're offline. Showing saved content.' (FR-11.13).

### Steps

- web-identity-08: Log in as demo01, open /settings/account, set the network offline (DevTools), then click Privacy, Blocked users, and the logo.
- gap-cov-18: Log in, set the browser offline, navigate inside the app to /film/27205, /movie-nights/<id>, /twins and /notifications.

### Evidence

![UI-042 evidence 1: offline-home.png](img/UI-042-1.webp)

_7 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Not built. app/HomePage.tsx:19-46 is the scaffold's health probe.

- `apps/web/src/app/HomePage.tsx:19`
- `apps/web/src/app/Layout.tsx:58`
- `apps/web/src/api/client.ts:73`

### Fix

Add a `useOnline()` store (navigator.onLine + online/offline events + api() network failures). Render a shell banner (role=status) in Layout and a W-SYSTEM-03 full state for pages with nothing cached. Remove the health line from Home (move it to an admin/dev view).

Pass 2: build one shared LoadError (W-SYSTEM-02 wording, Try again) used by every page, next to the offline banner.

Co-owners to involve: tahacali, itu-itis23-ciftcia22.

---

<a id="ui-043"></a>

## UI-043 · medium · Not-found / not-available / error states are written many different ways: wrong copy ('This screening does not exist'), dead ends, no Try again

- **Area:** discovery · **Owner:** `cigdemahmet27` (with cigdemahmet27, akifdundar, itu-itis23-ciftcia22) · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** W-SYSTEM-01, W-SYSTEM-02, W-PROFILE-01, W-LISTS-03, W-NIGHT-04, W-EVENT-02, W-FILM-01, W-PERSON-01, W-NIGHT-05, W-NIGHT-02, M-NIGHT-03, M-EVENT-02
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360, desktop, phone 390x844
- **Sources:** walks web-identity-07, web-profile-17, web-screenings-10, web-discovery-24, mobile-screenings-nav-18; code code-identity-10, code-discovery-34, code-profile-24, code-screenings-28

### Observed

- (code-identity-10) app/NotFoundPage.tsx says 'Page not found / This screening does not exist, or it has already ended.' for every unknown URL. ErrorPage.tsx says 'tell us' with no way to, and has no retry. profile/CinemaPage.tsx and ListPage.tsx have their own 'Cinema/List not found' (the list version has no action). catalog/parts.tsx NothingHere uses copy.md but 'Go back' is navigate(-1), which leaves the app when the page was opened from a link. screenings pages print a bare 'This Movie Night is not available.' and 'Log in to see…' with no link and no RequireLogin.

- (code-discovery-34) NothingHere's only action calls navigate(-1). Opening /film/99999999 from a shared link (no history) leaves the user with a button that does nothing or leaves the site; there is no Home or Search action.

- (code-profile-24) ListPage's hidden branch shows only a heading and a sentence, with no 'Back to the lobby' link (CinemaPage's does have one) and no W-SYSTEM-01 test id. After 'Delete list', ListPage navigates to `/u/{name}?tab=lists`, but its toast state goes with it, so no 'List deleted' shows. The owner link also builds `/u/${list.username}` without encodeURIComponent (other places encode).

- (code-screenings-28) Web: 'This Movie Night/Film Event is not available.' and 'This room is not available.' are bare <p> elements (MovieNightPage.tsx:47-49; FilmEventPage.tsx:43-45; RoomPlansPage.tsx:156-158). A failed load returns `<ErrorLine>` with no padding, frame or 'Try again' (MovieNightPage.tsx:50; FilmEventPage.tsx:46; RoomPlansPage.tsx:159). Loading is a plain 'Loading…' line. Mobile: _Bare is a Scaffold with an empty AppBar and centred text, used for loading, not-found and errors with no retry (movie_night_screen.dart:102-110, 523-537; film_event_screen.dart:90-104). This is what notification links to a removed or left night lead to.

Seen by walkers:

- web-identity-07 (web; desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360): The generic 404 talks about a 'screening'; the error page has no Try again
- web-profile-17 (web; desktop 1440, phone 390): Three different off-copy not-found pages; 'List not found' has no way back
- web-screenings-10 (web; desktop): 'Not available' and 'Log in to see…' are bare sentences: no Not-found page, no Log in link, no way back
- web-discovery-24 (web; desktop 1440): 'Nothing here' offers only 'Go back', which leaves the app when the page was opened from a link
- mobile-screenings-nav-18 (mobile; phone 390x844): 'This Movie Night is not available.' is bare centred text with no way forward

Native check (Android 15 emulator): could not be checked. The app has no URL entry and no deep links, and no hidden or removed night, event or cinema was available from the walker's accounts.

### Expected

copy.md Shared patterns: W-SYSTEM-01 '**Nothing here** · This page doesn't exist, or it's no longer available. · Go back' (one screen for everything). W-SYSTEM-02 '**Couldn't load this.** Check your connection and try again. · Try again'. Protected pages go through RequireLogin.

A dead end always offers a way forward (Home / Search), as M-SYSTEM-01 offers 'Go to Home'.

W-SYSTEM-01 .not-allowed-not-found with a way back. Deletions are confirmed with a toast.

W-SYSTEM-01 .not-allowed-not-found / .room-disappeared and M-SYSTEM equivalents: an explanation and an action (Back to rooms / Home). A failed load offers Try again.

### Steps

- web-identity-07: Open http://localhost:56580/nope (guest or demo01) at any viewport.
- web-profile-17: Open /u/nobody-here-xyz, /u/demo05 (profile Private), /lists/00000000-0000-7000-8000-000000000000 and /lists/garbage, and any unknown path.
- web-screenings-10: As demo10 (not a member) open the night, event and plans URLs. Signed out, open the same URLs.
- web-discovery-24: In a new tab open /film/99999999 (or /film/abc) and click 'Go back'.
- mobile-screenings-nav-18: demo16: open #/movie-nights/01900000-0000-7000-8000-00000000c101 and #/film-events/nonsense-id.

### Evidence

![UI-043 evidence 1: notfound-in-desktop.png](img/UI-043-1.webp)

_15 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

(code-identity-10) No shared W-SYSTEM-01/02 component, so each area wrote its own.

(code-screenings-28) The screens use ad-hoc placeholders instead of the shared not-found or error components.

- `apps/web/src/app/NotFoundPage.tsx:13`
- `apps/web/src/app/ErrorPage.tsx:13`
- `apps/web/src/features/catalog/parts.tsx:25`
- `apps/web/src/features/profile/CinemaPage.tsx:45`
- `apps/web/src/features/profile/ListPage.tsx:32`
- `apps/web/src/features/screenings/MovieNightPage.tsx:48`
- `apps/web/src/features/screenings/FilmEventPage.tsx:44`
- `apps/web/src/features/screenings/RoomPlansPage.tsx:157`
- `apps/web/src/features/catalog/parts.tsx:13`
- `apps/web/src/features/profile/ListPage.tsx:29`
- `apps/web/src/features/profile/ListPage.tsx:261`
- `apps/web/src/features/profile/ListPage.tsx:116`
- `apps/web/src/features/screenings/MovieNightPage.tsx:47`
- `apps/web/src/features/screenings/FilmEventPage.tsx:43`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:523`
- `apps/mobile/lib/features/screenings/film_event_screen.dart:90`

### Fix

- (code-identity-10) Export one `NotFound` from app/NotFoundPage.tsx with the copy.md text and 'Go back', falling back to navigate('/') when `window.history.state?.idx === 0`, plus a secondary 'Go to Home'. Use it in the catch-all, CinemaPage, ListPage, catalog and screenings. Give ErrorPage the W-SYSTEM-02 copy and a Try again that calls `navigate(0)` / revalidate. Wrap the screenings routes in RequireLogin.

- (code-discovery-34) Show 'Go back' only when window.history.state?.idx > 0, and always add a 'Go to Home' link (and a search link for film/person).

- (code-profile-24) Reuse one NotFound component (as in CinemaPage) with a link home. Pass the toast via navigation state (`navigate(..., { state: { toast: 'List deleted' } })`) and show it on CinemaPage. Encode the username.

- (code-screenings-28) Web: render apps/web/src/app/NotFoundPage.tsx (or a variant with screenings copy) for `missing`, and a framed error with a 'Try again' button that calls reload() for `failed`. Mobile: reuse the system not-found screen (features/system) with a 'Back to rooms' button, and add a retry button on errors. Add RefreshIndicator to the detail ListViews.

Co-owners to involve: cigdemahmet27, akifdundar, itu-itis23-ciftcia22.

---

<a id="ui-044"></a>

## UI-044 · medium · Unreleased films show no release date and can be logged and rated before release

- **Area:** discovery · **Owner:** `akifdundar` (with cigdemahmet27) · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-FILM-01, M-FILM-01, W-SOON-01, M-SOON-01
- **Viewports:** desktop 1440, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-discovery-11, mobile-discovery-social-08; code code-discovery-08

### Observed

FilmInfoDto has only release_year (no release date), so neither client can show 'Releases in Turkey on {date}'. FilmPage.tsx and film_screen.dart have no upcoming state; both offer Log this film (and Rate on mobile) for a 2027 film, and the profile crate only rejects watch dates in the future, not films that are not out. demo03 logged 'Harbour of Echoes' (28 Jan 2027) on 2026-12-15.

Seen by walkers:

- web-discovery-11 (web; desktop 1440): Unreleased films can be logged as watched, and the upcoming film page has no 'Releases in Turkey on {date}'
- mobile-discovery-social-08 (mobile; phone 390x844): Upcoming film page lacks the release banner and offers rating and 'Log this film' for an unreleased film

Native check (Android 15 emulator): reproduced. The Lantern Keeper (26 Dec 2026) film page shows only '2026'; no release date; rating stars and 'Log this film' are offered.

### Expected

copy.md M-FILM-01/W-FILM-01 Info 'Releases in Turkey on {Fri 12 Dec 2026}' (M-FILM-01.upcoming); Watchlist as main action; no log/rate before release.

### Steps

- web-discovery-11: From /coming-soon open 'The Lantern Keeper' (26 Dec 2026) or open /film/9100003 'Harbour of Echoes' (28 Jan 2027) as demo03. Click 'Log this film', keep today's date (2026-12-15), click Save.
- mobile-discovery-social-08: Search → Coming soon icon → tap 'The Lantern Keeper' (releases 26 Dec 2026).

### Evidence

![UI-044 evidence 1: flow-log-demo03-desktop-1-log-dialog-unreleased.png](img/UI-044-1.webp)

_6 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/FilmPage.tsx:83`
- `apps/mobile/lib/features/catalog/film_screen.dart:232`
- `crates/profile/src/domain.rs:79`

### Fix

Catalog: add release_date (Turkish, else primary) and an `upcoming` flag to FilmInfoDto (contract change, catalog owner review). Clients: when upcoming, show the banner, make Watchlist primary and hide/disable Log and Rate. Profile: reject a log or rating whose film is not released yet (ask catalog through its service) with a validation error. Also fix the design: M-FILM-01.upcoming still draws Log/Review buttons.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-045"></a>

## UI-045 · medium · Guests get no actions and no log-in prompt on the film page, but are told to 'Log the film'

- **Area:** discovery · **Owner:** `akifdundar` (with cigdemahmet27) · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-FILM-01, W-SEARCH-02
- **Viewports:** desktop 1440, tablet 820, phone 390
- **Sources:** walks web-discovery-12; code code-discovery-09

### Observed

LogFilmButton returns null when not signed in and WatchlistButton returns null for guests, so a guest sees only 'Directed by …'. FilmReviews' empty state still says 'Log the film and write the first one.' Coming Soon handles guests (bookmark → /login?next=…), the film page does not.

Seen by walkers:

- web-discovery-12 (web; desktop 1440, tablet 820, phone 390): Guests see no Log, Rate or Watchlist actions and no 'Log in to …' prompt, yet the empty state tells them to 'Log the film and write the first one'

### Expected

copy.md Prompt W-SEARCH-02/W-FILM-01: 'Log in to {rate / log / save films} · Create a free account… · Log in / Create account' (W-SEARCH-02.guest-tries-to-rate).

### Steps

- web-discovery-12: Logged out, open /film/27205.

### Evidence

![UI-045 evidence 1: anon-desktop-_film_27205.png](img/UI-045-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/LogFilmButton.tsx:18`
- `apps/web/src/features/profile/WatchlistButton.tsx:32`
- `apps/web/src/features/profile/FilmReviews.tsx:44`

### Fix

Render the buttons for guests; on press open the log-in prompt dialog (or navigate to /login?next=current path like ComingSoonPage's bookmark). Give guests empty copy without the instruction to log.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-046"></a>

## UI-046 · medium · A reversed or out-of-range year range is sent unchecked; the 422 is shown as a connection error with no Clear filters

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** both · **Kind:** error · **Verdict:** CONFIRMED
- **Screens:** W-SEARCH-02, M-SEARCH-02, M-SEARCH-01
- **Viewports:** desktop 1440, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-discovery-08; code code-discovery-10

### Observed

Web Years only checks /^\d{4}$/ and silently drops anything else; mobile _year does the same. The API answers 422 'year_from must not be after year_to' (crates/catalog/src/domain.rs:333-336). SearchPage's catch maps every failure to 'Couldn't load results / Check your connection'; mobile _run maps every DioException to the same error. Try again repeats the same bad request; the error state has no Clear filters.

Seen by walkers:

- web-discovery-08 (web; desktop 1440): A reversed or out-of-range year range gives a 422 that is shown as 'Couldn't load results. Check your connection'; Try again repeats it and there is no Clear filters

Native check (Android 15 emulator): reproduced. Filters From 2015 To 1990 are accepted (chip '2015–1990'); result: "Couldn't load results | Check your connection and try again." with Try again; no Clear filters.

### Expected

Inline validation (1900..current year, from ≤ to; design uses a range slider in W-SEARCH-02.results-filter-panel). A validation error is shown at the field; Clear filters is available whenever filters are active.

### Steps

- web-discovery-08: Logged out, open /search, choose Drama and Comedy, type From 2015 and To 1990 (or 1800-1801), click 'Apply years'.

### Evidence

![UI-046 evidence 1: flow-filters-anon-desktop-3-years-reversed.png](img/UI-046-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/SearchPage.tsx:64`
- `apps/web/src/features/catalog/SearchPage.tsx:342`
- `apps/mobile/lib/features/catalog/search_filters.dart:132`
- `apps/mobile/lib/features/catalog/search_screen.dart:94`
- `crates/catalog/src/domain.rs:333`

### Fix

Validate in Years.onSubmit and in FiltersSheet before pop (show 'From must be before To'). In the catch, check ApiError code 'validation' and show its message with a Clear filters button; add Clear filters to the error state when `filtered`.

---

<a id="ui-047"></a>

## UI-047 · medium · Director/Actor pickers suggest any person, are not keyboard-operable on web, and never close

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-SEARCH-02, M-SEARCH-01
- **Viewports:** desktop 1440, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-discovery-09; code code-discovery-11

### Observed

Web PersonFilter and mobile _PersonPicker both list searchPeople results without filtering by role, so 'Leonardo DiCaprio · Actor' can be chosen as director (always 0 results). Web options are <li onClick> with aria-selected always false, no arrow/Enter/Escape handling, no aria-activedescendant; the list has no onBlur so it stays open over the Actor field until the text is cleared; no 'No one found' message.

Seen by walkers:

- web-discovery-09 (web; desktop 1440): Director picker offers any person (an actor can be chosen as director), and its options cannot be chosen with the keyboard

Native check (Android 15 emulator): partly reproduced. Keyboard operability is a web issue. Natively 'nol' suggested only Christopher Nolan and the list closed after picking (the unfiltered search is still in the code). The suggestion opens behind the soft keyboard (now UI-186).

### Expected

M-SEARCH-01.director-picker / W-SEARCH-02: directors for Director, actors for Actor; a keyboard combobox like W-SEARCH-01; a no-match message.

### Steps

- web-discovery-09: On /search type 'leo' in 'Search directors'. Press ArrowDown, then Enter. Then click the option.

### Evidence

![UI-047 evidence 1: flow-filters-anon-desktop-5-director-picker.png](img/UI-047-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/SearchPage.tsx:439`
- `apps/web/src/features/catalog/SearchPage.tsx:467`
- `apps/mobile/lib/features/catalog/search_filters.dart:349`

### Fix

Filter by known_for_department (Directing/Acting) or, better, add a role parameter to GET /api/people. Extract SearchBox's combobox logic (active index, keys, blur close) into a hook and reuse it in PersonFilter; show 'No {role}s found'.

---

<a id="ui-048"></a>

## UI-048 · medium · Search controls drift from the URL: stale year inputs after Clear filters/Back; header search empty on /search?q=…

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-SEARCH-02, W-SEARCH-01
- **Viewports:** desktop 1440
- **Sources:** walks web-discovery-10; code code-discovery-12

### Observed

Years initialises useState from params once and never re-reads them, so after 'Clear filters' or Back the inputs still show 2000–2001 while no year filter is applied. SearchBox keeps its own text state starting at '' and ignores ?q, so the query cannot be refined in place.

Seen by walkers:

- web-discovery-10 (web; desktop 1440): Year inputs keep old values after 'Clear filters' or Back, and the header search field is empty on /search?q=…

### Expected

Controls always reflect the address; the top field shows the current query (W-SEARCH-02 artboards).

### Steps

- web-discovery-10: Open /search?q=the&genre=37,16, enter years 2000-2001, Apply, then click 'Clear filters' under 'No films match'. Separately, open /search?q=blade directly.

### Evidence

![UI-048 evidence 1: flow-filters2-anon-desktop-1-no-match.png](img/UI-048-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/SearchPage.tsx:328`
- `apps/web/src/features/catalog/SearchBox.tsx:48`

### Fix

Render <Years key={`${year_from}-${year_to}`} …> (or sync with an effect). In SearchBox, when location.pathname is /search, initialise/sync text from searchParams.get('q').

---

<a id="ui-049"></a>

## UI-049 · medium · Search dropdown lacks the designed empty state, thumbnails, director, match highlight, key hints and '/' shortcut

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-SEARCH-01
- **Viewports:** desktop 1440, laptop 1280
- **Sources:** walks web-discovery-13; code code-discovery-13

### Observed

showList requires a non-empty query, so focusing the empty field shows nothing. Options render only name + role/year text; there is no poster/photo, no director under films (FilmCardDto has none), no bold match, no footer hints, and no global '/' shortcut.

Seen by walkers:

- web-discovery-13 (web; desktop 1440, laptop 1280): Search dropdown misses its empty state (recent and suggestions), thumbnails, film details, match highlight and keyboard hints

### Expected

W-SEARCH-01.empty-recent-and-suggestions, .results-keyboard-highlight.

### Steps

- web-discovery-13: As ada on /, click the header search field without typing, then type 'chris' and press ArrowDown.

### Evidence

![UI-049 evidence 1: flow-search-ada-desktop-1-focus-empty.png](img/UI-049-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/SearchBox.tsx:55`
- `apps/web/src/features/catalog/SearchBox.tsx:87`

### Fix

Keep recent searches in localStorage and show them plus suggestion chips (Coming soon, top genres) on empty focus; add the tmdbImage thumbnail per option, highlight the matched substring, add the hint footer and a '/' keydown listener in Layout that focuses the field.

---

<a id="ui-050"></a>

## UI-050 · medium · On tablet/phone 'Where to watch' falls below cast and reviews; no Stream/Rent/Buy grouping

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-FILM-01
- **Viewports:** tablet 820, phone 390, smallphone 360
- **Sources:** walks web-discovery-14; code code-discovery-14

### Observed

The aside with WhereToWatch is the second grid child, so below lg it renders after the whole main column (facts, overview, cast, reviews). Platforms are one flat list with coloured squares.

Seen by walkers:

- web-discovery-14 (web; tablet 820, phone 390, smallphone 360): On tablet and phone 'Where to watch' is pushed to the very bottom, below the reviews; it has no Stream/Rent/Buy groups or logos

### Expected

W-FILM-01.tablet/.phone: 'Where to watch moves under the overview'; desktop groups STREAM/RENT/BUY with logos.

### Steps

- web-discovery-14: Open /film/27205 at 820 or 390 width.

### Evidence

![UI-050 evidence 1: ada-phone-_film_27205.png](img/UI-050-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/FilmPage.tsx:91`
- `apps/web/src/features/catalog/FilmPage.tsx:113`

### Fix

Render WhereToWatch inside the main column right after the overview with `lg:hidden`, and in the aside with `hidden lg:block` (or use CSS grid areas/order). Grouping needs the platform type from the API.

---

<a id="ui-051"></a>

## UI-051 · medium · Person page: long name overflows into the filmography, 288 px empty photo box on phones, only the title text is a link

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-PERSON-01
- **Viewports:** laptop 1280, desktop 1440, phone 390
- **Sources:** walks web-discovery-15; code code-discovery-15

### Observed

h1 is text-5xl uppercase with no break-words/hyphens inside a 20rem grid column, so 'CHRISTOPHER' runs across the filmography at 1280 (staging). The no-photo placeholder is an empty w-48 aspect-[2/3] block (192x288) above the name on phones. In Credits only the title <Link> is clickable (≈19 px tall), not the row with year and poster. No initials placeholder, no back path on phone.

Seen by walkers:

- web-discovery-15 (web; laptop 1280, desktop 1440, phone 390): Person page: a long name overflows its column into the filmography; on the phone a 288 px empty photo block pushes the content down; no Watched markers or back arrow

### Expected

W-PERSON-01.person-desktop/.person-phone/.no-photo-long-name: name wraps in its column, compact phone header (small photo beside name), initials placeholder, whole-row links.

### Steps

- web-discovery-15: Open /person/525 (Christopher Nolan) at 1280 on staging (real data), and locally at 390.

### Evidence

![UI-051 evidence 1: staging-laptop-_person_525.png](img/UI-051-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/PersonPage.tsx:73`
- `apps/web/src/features/catalog/PersonPage.tsx:78`
- `apps/web/src/features/catalog/PersonPage.tsx:172`

### Fix

Add `break-words hyphens-auto` and a clamp(2rem,4vw,3rem) size to the h1; below lg lay the header out as a row with a w-24 photo; render initials in the placeholder; wrap the whole <li> content in the Link.

---

<a id="ui-052"></a>

## UI-052 · medium · Catalogue is fetched in Turkish (tr-TR) inside the English UI: titles, genres, overviews, biographies

- **Area:** discovery · **Owner:** `akifdundar` (with cigdemahmet27) · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** W-FILM-01, W-PERSON-01, W-SOON-01, W-SEARCH-02, M-FILM-01, M-SOON-01, W-PROFILE-01, W-PROFILE-04, M-PROFILE-01
- **Viewports:** laptop 1280, desktop 1440
- **Sources:** walks web-discovery-16, web-profile-22; code code-discovery-18, code-profile-18

### Observed

- (code-discovery-18) crates/catalog/src/tmdb.rs sets LANGUAGE = "tr-TR" for titles, overviews and genre names, so staging shows 'BAŞLANGIÇ', 'Aksiyon, Bilim-Kurgu' and Turkish biographies next to English labels. Local seed data is English, so the mix only shows with TMDB.

- (code-profile-18) crates/catalog/src/tmdb.rs sets `LANGUAGE = "tr-TR"` for every TMDB call, so staging stores 'Parazit' and 'Ay Işığı'. Local seed titles are English, so only staging shows it.

Seen by walkers:

- web-discovery-16 (web; laptop 1280): Staging mixes Turkish catalogue data into the English UI (titles, genres, overviews, biographies, genre chips)
- web-profile-22 (web; desktop 1440): On staging, film titles on a cinema come out in Turkish inside the English UI

Native check (Android 15 emulator): could not be checked. Staging-only (TMDB tr-TR); the local seed is English and TMDB details do not load locally.

### Expected

One UI language (English UI per project decision), catalogue text in the same language, original title in the facts.

UI language is English (project decision; design shows English titles).

### Steps

- web-discovery-16: Anonymously on staging open /film/27205, /person/525 and /coming-soon.
- web-profile-22: Open https://solaris-staging…/u/ada anonymously.

### Evidence

![UI-052 evidence 1: staging-laptop-_film_27205.png](img/UI-052-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `crates/catalog/src/tmdb.rs:19`

### Fix

- (code-discovery-18) Request language=en-US (keep region TR for release dates and providers), then re-sync stored titles/genres; or record a deliberate content-language decision in an ADR. Catalog owner decision.

- (code-profile-18) Catalog owner: switch to en-US (or store original_title and pick per UI language), then re-sync the stored films. Note the decision in an ADR if tr-TR was intentional.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-053"></a>

## UI-053 · medium · Coming Soon on real data is mostly worldwide-date foreign releases, burying Turkish releases; web lacks the subtitle

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** both · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** W-SOON-01, M-SOON-01
- **Viewports:** laptop 1280, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-discovery-17; code code-discovery-19

### Observed

upcoming_films orders by coalesce(Turkish date, primary date), then popularity, so small worldwide-dated releases fill the top of each month on staging. The web page has no 'Turkish release dates' subtitle (mobile shows 'Release dates for Turkey').

Seen by walkers:

- web-discovery-17 (web; laptop 1280): Coming Soon on real data is mostly 'WORLDWIDE DATE' foreign releases, so the wall no longer answers 'what opens in Turkey'

Native check (Android 15 emulator): partly reproduced. Staging data not checkable. Locally Coming Soon is titled 'Release dates for Turkey' but Paper Comets carries a 'WORLDWIDE DATE' tag.

### Expected

W-SOON-01.wall-desktop: Turkish release dates first, with worldwide-date films as the exception, and the subtitle.

### Steps

- web-discovery-17: Anonymously open staging /coming-soon.

### Evidence

![UI-053 evidence 1: staging-laptop-_coming_soon.png](img/UI-053-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `crates/catalog/src/store.rs:614`
- `apps/web/src/features/catalog/ComingSoonPage.tsx:131`

### Fix

Product decision (catalog owner): list only films with a Turkish date by default (or require a popularity/vote threshold for worldwide-only films), optionally a 'Include worldwide dates' toggle. Add the subtitle under the web h1.

---

<a id="ui-054"></a>

## UI-054 · medium · App sheets opened inside a tab (Filters, Name and bio) open under the bottom nav: 'Show films' is covered and a tap can switch tabs and lose the edit

- **Area:** discovery · **Owner:** `akifdundar` (with itu-itis23-ciftcia22) · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-SEARCH-01, M-SEARCH-02, M-PROFILE-04
- **Viewports:** phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator), Pixel 7 2400x1080 landscape (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-06, native1-13; code code-discovery-25

### Observed

showSearchFilters calls showModalBottomSheet without useRootNavigator from a tab-root screen, so the sheet is drawn inside the branch navigator, under the AppShell NavigationBar. The 'Show films' button is the last item of a shrinkWrap ListView (not pinned), so with suggestions open it is fully hidden; no drag handle.

Seen by walkers:

- mobile-discovery-social-06 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): Filters sheet opens under the bottom nav: 'Show films' is hidden, and tapping where it peeks switches to the Rooms tab
- native1-13 (native; Pixel 7 Android 15): Sheets opened inside a tab (Name and bio, Filters) leave the bottom nav visible and tappable below them; the 'Name and bio' scrim covers only the area above the sheet, and in landscape the Filters sheet gets about 750 px above the nav

Native check (Android 15 emulator): reproduced. Native walker 1: The Filters sheet sits above the bottom nav, which stays tappable; in landscape it gets about 750 px. The Name and bio sheet behaves the same (native1-13, merged here). Native walker 2: The Filters sheet opens under the bottom nav; 'Show films' is cut by the nav bar (visible strip 2058–2148); a tap a little lower hits the tabs.

### Expected

M-SEARCH-02.results-with-filter-chips: sheet over the nav, handle, a pinned 'Show {n} films' button.

### Steps

- mobile-discovery-social-06: Search tab → Filters icon → tap Drama → type 'nol' in Director (suggestions open) → tap near the bottom of the sheet where 'Show films' should be.
- native1-13: My cinema → pencil (Name and bio); Search → Filters (also in landscape).

### Evidence

![UI-054 evidence 1: p-filters-0.png](img/UI-054-1.webp)

_8 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

No showModalBottomSheet call in apps/mobile/lib passes useRootNavigator, so a sheet opened from a tab-root screen is pushed on the branch navigator inside the AppShell body, above the NavigationBar (seen natively for Filters and Name and bio).

- `apps/mobile/lib/features/catalog/search_filters.dart:83`
- `apps/mobile/lib/features/catalog/search_filters.dart:245`
- `apps/mobile/lib/features/profile/about_editor.dart:25`

### Fix

Pass useRootNavigator: true and showDragHandle: true; build the sheet as a Column with the scrolling content in Expanded/Flexible and the FilledButton pinned below in a SafeArea. Do the same for every showModalBottomSheet opened from a tab root (about_editor.dart:25 Name and bio, owner_sheets.dart, diary_screen.dart, photo_editor.dart), or wrap them in one helper that always uses the root navigator.

Co-owners to involve: itu-itis23-ciftcia22.

---

<a id="ui-055"></a>

## UI-055 · medium · App Search: field not focused, one-sentence idle state, Coming Soon behind an unlabelled icon, no clear button or count

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** mobile · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** M-SEARCH-02, M-SOON-01
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-10; code code-discovery-26

### Observed

The TextField has no autofocus and no suffix clear button; the idle state is only 'Search Solaris / Find a film…'; no recent searches, genre chips or 'Coming soon · Upcoming releases in Turkey' card; Coming Soon is an icon-only IconButton (tooltip only). Results have no 'N people · N films' line and no grid/list toggle.

Seen by walkers:

- mobile-discovery-social-10 (mobile; phone 390x844): Search on-open and results states are much thinner than designed; Coming Soon is hidden behind an unlabelled icon

Native check (Android 15 emulator): reproduced. Search tab: field not focused, no keyboard; idle state 'Search Solaris' plus one sentence; Coming soon is an unlabelled tray icon; no clear button or result count.

### Expected

M-SEARCH-02.on-open and .results-while-typing.

### Steps

- mobile-discovery-social-10: Tap the Search tab. Type 'bla', then 'nol'.

### Evidence

![UI-055 evidence 1: p-search-open.png](img/UI-055-1.webp)

_6 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/catalog/search_screen.dart:142`
- `apps/mobile/lib/features/catalog/search_screen.dart:158`
- `apps/mobile/lib/features/catalog/search_screen.dart:225`

### Fix

Autofocus the field when the tab is selected, add a × suffix when text is present, build the on-open body (recent searches from shared_preferences, genre chips that open filtered results, a Coming Soon card), add the count line.

---

<a id="ui-056"></a>

## UI-056 · medium · App film page: fixed 200 px header without a backdrop, Log below the fold on small phones, far from the compact action row

- **Area:** discovery · **Owner:** `akifdundar` (with cigdemahmet27) · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-FILM-01
- **Viewports:** phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-09; code code-discovery-27

### Observed

SliverAppBar always has expandedHeight 200, so a film without a backdrop (locally all, in production some) starts with 200 px of empty colour. FilmDiaryActions stacks a large half-star control, a watchlist button, an explanation sentence and a full-width 'Log this film' below poster, genres and title, so at 360x740 Log is below the fold. The design's compact action row (Log / rating / Watchlist) and the ratings histogram are missing.

Seen by walkers:

- mobile-discovery-social-09 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): Film page layout differs from the design; on a small phone the primary 'Log' action is below the fold

Native check (Android 15 emulator): partly reproduced. Fixed header with no backdrop: about 560 px of empty black above the poster. On the 1080×2400 Pixel 7 'Log this film' is visible at y≈1980 (not below the fold); 360 px and tablet not checked.

### Expected

M-FILM-01.rate-inline / .log-is-the-primary-action: action row near the top, inline rating that expands on tap, RATINGS histogram.

### Steps

- mobile-discovery-social-09: Search 'inter' → Interstellar. Scroll the page. Repeat at 360x740 and 820.

### Evidence

![UI-056 evidence 1: p-film-int-0.png](img/UI-056-1.webp)

_6 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/catalog/film_screen.dart:133`
- `apps/mobile/lib/features/catalog/film_screen.dart:232`
- `apps/mobile/lib/features/diary/film_diary.dart:93`

### Fix

Use expandedHeight only when details?.backdropPath != null (else a plain pinned AppBar). Replace FilmDiaryActions' column with a single row (Log filled, rating button that opens the stars, watchlist icon) placed right under the title (diary owner).

Co-owners to involve: cigdemahmet27.

---

<a id="ui-107"></a>

## UI-107 · low · Web tap targets under 44 px on touch screens, tablists without arrow-key navigation, and muted text below 4.5:1

- **Area:** discovery · **Owner:** `cigdemahmet27` (with eemreyazc, akifdundar, cigdemahmet27, Ysk18, tahacali) · **Platform:** web · **Kind:** a11y · **Verdict:** CONFIRMED
- **Screens:** W-SYSTEM-05, W-AUTH-02, W-AUTH-03, W-PRIVACY-01, W-SAFETY-01, W-FILM-01, W-PERSON-01, W-PROFILE-05, W-PROFILE-02, W-LISTS-03, W-STATS-01, W-PROFILE-04, W-CHAT-01, W-CHAT-03, W-NOTIF-02, W-CHAT-05, W-SOON-01, W-SEARCH-02
- **Viewports:** tablet 820, phone 390, smallphone 360, 1600, 1440
- **Sources:** walks web-identity-26, web-discovery-20, web-profile-19, web-social-25, gap-cov-08; code code-identity-31, code-profile-16, code-social-32

### Observed

- (code-identity-31) Header Links are text-only, the guest Create account is py-1.5, 'Forgot password?' and 'Create account' are inline links, and the privacy radio labels are px-3 py-2 text-sm. Discovery links and chips (catalog) are the same.

- (code-profile-16) The selects are 28 px tall (`px-2 py-1`), the glyph quiet buttons and nav links are about 20 px, and the 'A list by' link is 41×16. 'Empty frame' and the list position numbers are text-neutral-500 text-xs on neutral-950. The role=tablist buttons have no onKeyDown and no roving tabIndex, so ←/→ do nothing and every tab is a Tab stop. The own avatar (PhotoEditor) is the only photo entry point, with no camera badge.

- (code-social-32) '← Rooms' links (CreateRoomPage.tsx:68) are text-sm with no padding. The radios are bare inputs (97-123). Notification tabs and 'Mark all as read' are about 28 and 20 px high. Delete is 39x16 (Timeline.tsx:446-454). The TwinsPage tabs (107-128) and RoomList tabs use role=tab with no arrow-key handling. The twins tabpanel is labelled with the raw key ('twins', TwinsPage.tsx:169) and not aria-labelledby the tab.

Pass 2 (gap-cov-08) measured contrast from computed styles: the header search placeholder 'Films and people' is neutral-500 on neutral-900, 3.78:1, and it is the field's only visible label; 'Empty frame' captions and list rank numbers (12 px) are 4.18:1. The admin pager '‹' at 3.78:1 was disabled on page 1, which WCAG exempts (dropped). Login, register, film, room and settings had no failures.

Seen by walkers:

- web-identity-26 (web; tablet 820, phone 390, smallphone 360): Header links and auth text links are too small to tap on tablet and phone
- web-discovery-20 (web; tablet 820, phone 390, smallphone 360): Small tap targets on touch screens: header links 20 px tall, bell 26 px wide, director and filmography links 19 px, genre chips 30 px
- web-profile-19 (web; tablet 820, phone 390, smallphone 360): Small tap targets, low-contrast captions, tabs without arrow keys, hidden photo affordance
- web-social-25 (web; tablet 820, phone 390, smallphone 360): Small tap targets on touch screens in social forms and lists
- gap-cov-08 (pass 2; web; 1600, 1440): Muted neutral-500 text below 4.5:1: header search placeholder (its only visible label), 'Empty frame', list rank numbers

### Expected

At least 44x44 px on touch (components.md pills and rows are 40-44).

Tap targets ≥44 px, WCAG AA contrast, the ARIA tabs keyboard pattern, W-PROFILE-02 visible photo affordance.

Touch targets of at least about 40 px (usability NFR). A WAI-ARIA tabs pattern, or plain links styled as tabs.

### Steps

- web-identity-26: Run audit() on /login at 820 (touch) or 390.
- web-discovery-20: Run audit() on the discovery pages at 820 and 390.
- web-profile-19: Run audit() on /u/baran, ?tab=stats and /lists/<id> at 820, 390 and 360. Tab into the cinema tabs.
- web-social-25: Tablet/phone: /rooms/new, /rooms/join, /notifications, any room.
- gap-cov-08: Measure computed colour against the effective background on /, /u/demo21, /lists/<id>.

### Evidence

![UI-107 evidence 1: login-tablet.png](img/UI-107-1.webp)

_10 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) audit: 'small tap target 132x28: <select> Last watched…', 'small tap target 41x16: <a> "baran"'

### Cause

(code-identity-31) Layout.tsx:32-49, AccountMenu.tsx:24-37, LoginPage.tsx:169-190, PrivacyPage.tsx:273, SettingsLayout.tsx:23.

(code-social-32) Text-sized buttons with no minimum hit area.

- `apps/web/src/app/Layout.tsx:32`
- `apps/web/src/features/identity/AccountMenu.tsx:34`
- `apps/web/src/features/identity/PrivacyPage.tsx:273`
- `apps/web/src/features/identity/SettingsLayout.tsx:23`
- `apps/web/src/features/profile/CinemaPage.tsx:265`
- `apps/web/src/features/profile/CinemaTabs.tsx:58`
- `apps/web/src/features/profile/CinemaPage.tsx:255`
- `apps/web/src/features/profile/ListPage.tsx:189`
- `apps/web/src/features/profile/ProfilePhoto.tsx:1`
- `apps/web/src/features/chat/CreateRoomPage.tsx:68`
- `apps/web/src/features/chat/Timeline.tsx:446`
- `apps/web/src/features/recommender/TwinsPage.tsx:107`
- `apps/web/src/features/recommender/TwinsPage.tsx:169`

Pass 2: SearchBox uses `placeholder:text-neutral-500` on `bg-neutral-900` (SearchBox.tsx:131).

- `apps/web/src/features/catalog/SearchBox.tsx:131`

### Fix

- (code-identity-31) Use min-h-11 with inline-flex items-center on links and labels on coarse pointers (`pointer-coarse:` variant or a shared class). The phone shell (code-identity-01) removes most header cases.

- (code-profile-16) Add min-h-11 to the selects and icon buttons. Use neutral-400 (or token text.tertiary #9A8B84) for captions. Add arrow, Home and End handling plus `tabIndex={selected ? 0 : -1}` to the tabs. Overlay a camera icon labelled 'Change photo' on the own avatar.

- (code-social-32) Add min-h-10 and px to these controls (or a shared touch-target class under pointer:coarse). Use radio cards. Implement roving tabindex with arrow keys, or use NavLinks for the ?tab= tabs.

Pass 2: use neutral-400 (or token text.tertiary) for placeholders and captions, and give the header search a visible search icon.

Co-owners to involve: eemreyazc, akifdundar, cigdemahmet27, Ysk18, tahacali.

---

<a id="ui-108"></a>

## UI-108 · low · html/body have no dark background or color-scheme: white strip on overflow/overscroll, light native selects and pickers

- **Area:** discovery · **Owner:** `cigdemahmet27` · **Platform:** web · **Kind:** visual · **Verdict:** PLAUSIBLE
- **Screens:** W-SYSTEM-05
- **Viewports:** n/a (code review)
- **Sources:** walks -; code code-identity-39

### Observed

The dark colour is only on Layout's div (bg-neutral-950 min-h-screen). html and body are white, which is visible right of the page on phones, on iOS overscroll, and around SuspendedPage. Without `color-scheme: dark`, native controls (select dropdown, scrollbars, date inputs) render light.

### Expected

A consistent dark surface (tokens).

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

![UI-108 evidence 1: w01-phone-own-cinema.png](img/UI-108-1.webp)

### Cause

apps/web/src/index.css:1 has no base layer, and index.html has no theme-color.

- `apps/web/src/index.css:1`
- `apps/web/index.html:6`

### Fix

In index.css add `@layer base { html { background: var(--color-surface); color-scheme: dark; } }` and add `<meta name="theme-color">` to index.html.

---

<a id="ui-109"></a>

## UI-109 · low · Every web page has the document title 'Solaris' and route changes are not announced

- **Area:** discovery · **Owner:** `cigdemahmet27` · **Platform:** web · **Kind:** a11y · **Verdict:** PLAUSIBLE
- **Screens:** W-SYSTEM-05, W-AUTH-02, W-ACCOUNT-01
- **Viewports:** n/a (code review)
- **Sources:** walks -; code code-identity-40

### Observed

Only Bell.tsx sets document.title (for the unread counter). No page sets its own title, and nothing moves focus or announces a client-side navigation.

### Expected

WCAG 2.4.2 Page Titled: 'Log in · Solaris', 'Privacy · Settings · Solaris'. Screen readers learn about the new page.

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

- (walker/reviewer note) code reading: grep for document.title finds only Bell.tsx

### Cause

No title mechanism. Bell.tsx:58-67 owns document.title.

- `apps/web/src/features/notification/Bell.tsx:63`
- `apps/web/src/app/Layout.tsx:58`

### Fix

Use React 19 `<title>` in each page (it hoists to head), with Bell prefixing '(n)'. After navigation, focus the page h1 (tabIndex -1) or announce it from Layout.

---

<a id="ui-110"></a>

## UI-110 · low · Design: the drawn shell has no entry for Coming soon or Film twins; building it as drawn removes today's only stable links

- **Area:** discovery · **Owner:** `cigdemahmet27` (with Ysk18) · **Platform:** web · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** W-SYSTEM-05, W-SOON-01, W-TWINS-01, W-TWINS-02
- **Viewports:** desktop 1440, phone 390
- **Sources:** walks web-discovery-25, web-social-22; code code-identity-36

### Observed

W-SYSTEM-05 sidebar and bottom bar list Home, Search, Rooms and Profile only. W-SOON-01 'Reached from: —'.

Seen by walkers:

- web-discovery-25 (web; desktop 1440, phone 390): Design: Coming Soon and Film twins have no navigation entry (sidebar and bottom bar have Home, Search, Rooms, Profile only)
- web-social-22 (web; desktop 1440): Withdrawing a request is hidden behind the 'Request sent' label; no entry point to Film twins in the design

### Expected

A stable entry for every top-level page (for example Coming soon under Search, Film twins under Profile or Rooms).

### Steps

- web-discovery-25: Look at W-SYSTEM-05.desktop-shell-home and .phone-360, and at W-SOON-01's 'Reached from' in screen-map.md.
- web-social-22: As cem: send a request, then try to find how to cancel it.

### Evidence

![UI-110 evidence 1: flow1-sent-desktop.png](img/UI-110-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

design/web/shell.dc.html A1/A6.

- `design/screen-map.md:551`

### Fix

Amend the shell design (ADR 0029) before the code-identity-01 and code-identity-03 rebuild.

Co-owners to involve: Ysk18.

---

<a id="ui-111"></a>

## UI-111 · low · Home shelf polish: arrows never disable at the ends; no-poster tile repeats the title above the caption

- **Area:** discovery · **Owner:** `cigdemahmet27` (with Ysk18) · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-HOME-01, W-FILM-01
- **Viewports:** desktop 1440, laptop 1280
- **Sources:** walks web-discovery-22; code code-discovery-23

### Observed

ArrowButton has no disabled state and Shelf tracks no scroll position. recommender/parts.tsx Poster's fallback prints film.title inside the grey box and Tile prints it again as the caption.

Seen by walkers:

- web-discovery-22 (web; desktop 1440, laptop 1280): Shelf polish: 'Previous' arrow active at the start, and the poster placeholder repeats the title just above the caption

### Expected

W-FILM-01 notes: arrows disabled at the ends; patterned no-poster tile with a movie glyph.

### Steps

- web-discovery-22: Open / as ada and look at the For you shelf before scrolling.

### Evidence

![UI-111 evidence 1: ada-desktop-_.png](img/UI-111-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/recommender/Shelf.tsx:112`
- `apps/web/src/features/recommender/parts.tsx:59`

### Fix

Track scrollLeft on the ul (scroll listener + ResizeObserver) and disable each arrow at its end; in the fallback show a movie glyph instead of the title (the caption already names the film).

Co-owners to involve: Ysk18.

---

<a id="ui-112"></a>

## UI-112 · low · Person page cannot show 'You've watched N of their films' or Watched marks: the API has no watched data

- **Area:** discovery · **Owner:** `akifdundar` (with cigdemahmet27) · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-PERSON-01, M-PERSON-01
- **Viewports:** phone 390x844, phone 360, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-16, web-discovery-26; code code-discovery-16

### Observed

PersonPageDto is {acted, biography, birthday, deathday, directed, id, name, profile_path}; neither client asks the profile API for the viewer's watched films, so no row shows Watched on web or mobile.

Seen by walkers:

- mobile-discovery-social-16 (mobile; phone 390x844): Person page lacks the 'You've watched N of their films' line and the per-film 'Watched' marks
- web-discovery-26 (web; phone 360): Design: on the phone the 'Watched' badge squeezes film titles to one word per line, and the sort pill runs off the edge

Native check (Android 15 emulator): reproduced. Christopher Nolan page: no 'You've watched N' line; Interstellar and Inception (both watched by demo23) have no Watched marks.

### Expected

M-PERSON-01 (A3) and W-PERSON-01: 'You've watched 4 of her 10 films' and a Watched mark per row.

### Steps

- mobile-discovery-social-16: Search 'nol' → Christopher Nolan.
- web-discovery-26: Look at W-PERSON-01.person-phone.

### Evidence

![UI-112 evidence 1: p-person-0.png](img/UI-112-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/PersonPage.tsx:151`
- `apps/mobile/lib/features/catalog/person_screen.dart:288`

### Fix

Add a batch 'which of these films have I watched' endpoint in profile (POST/GET with ids, bounded) and call it for signed-in viewers; render a check icon (label 'Watched' for screen readers; icon-only on 360 px per the design-ux note).

Co-owners to involve: cigdemahmet27.

---

<a id="ui-113"></a>

## UI-113 · low · Empty filmography copy exposes caching ('…once one of them has been opened') and partial lists look complete

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** W-PERSON-01, M-PERSON-01
- **Viewports:** desktop 1440, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-discovery-27; code code-discovery-17

### Observed

Both clients print 'No films are listed for {name} yet. Their films appear here once one of them has been opened.' The filmography lists only stored films, so locally Nolan shows 2 of 13 films with no hint that more exist.

Seen by walkers:

- web-discovery-27 (web; desktop 1440): Empty filmography copy exposes caching: 'Their films appear here once one of them has been opened'

Native check (Android 15 emulator): partly reproduced. 'DIRECTED · 2 FILMS' for Nolan looks complete (only stored films are listed); the empty-filmography copy was not reached.

### Expected

User-facing copy; a full filmography from TMDB on demand (staging shows it) or a 'More films may be missing' note.

### Steps

- web-discovery-27: Open a person whose films are not stored yet (filmography lists only stored films; PersonPage.tsx).

### Evidence

![UI-113 evidence 1: ada-desktop-_person_525.png](img/UI-113-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/PersonPage.tsx:114`
- `apps/mobile/lib/features/catalog/person_screen.dart:239`

### Fix

Change copy to 'No films listed for {name} yet.' and have the catalog fetch the person's credits on first open (as staging does) so the list is complete.

---

<a id="ui-114"></a>

## UI-114 · low · A failed 'Load more' wipes loaded results (web and app); on web, Back loses loaded pages/scroll on Search and the List view on Coming Soon

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-SEARCH-02, W-SOON-01, M-SEARCH-02
- **Viewports:** desktop 1440
- **Sources:** walks web-discovery-19; code code-discovery-20

### Observed

Web SearchPage.loadMore and mobile _loadMore set the whole state to error when the next page fails, discarding loaded films (ComingSoon already has moreFailed). Loaded pages live in component state, and ComingSoon's Wall/List view is useState, so Back returns to page 1, scroll 0 and Wall view.

Seen by walkers:

- web-discovery-19 (web; desktop 1440): Back loses context: loaded pages and scroll on Search, the List view on Coming Soon; a failed 'Load more' wipes the loaded results

Native check (Android 15 emulator): not reproduced. Search (Drama) → Load more → open the last film → Back returned to the same list and scroll position with the loaded pages kept (persistent tab navigator). A failed Load more could not be forced (the app code still drops loaded films on it).

### Expected

A failed next page keeps loaded films with a retry at the end; Back restores list position and view (the page comment promises 'Back works').

### Steps

- web-discovery-19: Open /search (Browse films), click 'Load more' (20 to 40 films), scroll down, open the last film, press Back. Separately switch Coming Soon to List, open a film, press Back.

### Evidence

![UI-114 evidence 1: flow-filters-anon-desktop-1-browse.png](img/UI-114-1.webp)

### Cause

- `apps/web/src/features/catalog/SearchPage.tsx:85`
- `apps/mobile/lib/features/catalog/search_screen.dart:113`
- `apps/web/src/features/catalog/ComingSoonPage.tsx:58`

### Fix

Add a moreFailed flag like ComingSoonPage/coming_soon_screen. Put the view in the URL (?view=list) and keep the loaded page count in history state (or a small session cache keyed by the query) so Back restores it; React Router's ScrollRestoration then works.

---

<a id="ui-115"></a>

## UI-115 · low · Coming Soon genre chips scroll sideways with no cue; 7 chips hidden on desktop

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-SOON-01
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390
- **Sources:** walks web-discovery-18; code code-discovery-21

### Observed

GenreChips is `flex overflow-x-auto` with shrink-0 chips; at 1440 the row is 1775 px wide in a 1120 px box, chips past Mystery are hidden, and on a phone the last visible chip is cut ('C').

Seen by walkers:

- web-discovery-18 (web; desktop 1440, laptop 1280, tablet 820, phone 390): Seven genre chips are hidden off the right edge of a horizontally scrolling row with no arrow or fade

### Expected

W-SOON-01: chips that fit or a visible way to see more.

### Steps

- web-discovery-18: Open /coming-soon at 1440.

### Evidence

![UI-115 evidence 1: soon-desktop-viewport.png](img/UI-115-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/catalog/ComingSoonPage.tsx:397`

### Fix

Use flex-wrap at md+ and keep horizontal scroll only on phones with an edge fade; or show the top genres plus a 'More' menu. Hide genres with no upcoming films (needs counts from the API).

---

<a id="ui-116"></a>

## UI-116 · low · 'On your watchlist' becomes the same filled primary as 'Log this film'

- **Area:** discovery · **Owner:** `akifdundar` (with cigdemahmet27) · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-FILM-01
- **Viewports:** desktop 1440, tablet 820, phone 390
- **Sources:** walks web-discovery-21; code code-discovery-22

### Observed

WatchlistButton uses buttonStyles.primary when on the watchlist, so two equal red buttons sit side by side; no bookmark icon.

Seen by walkers:

- web-discovery-21 (web; desktop 1440, tablet 820, phone 390): 'On your watchlist' uses the same filled red as 'Log this film', so the page has two equal primary buttons

### Expected

W-FILM-01.desktop: Log is the only filled primary; Watchlist outlined with a bookmark icon that fills when active (aria-pressed).

### Steps

- web-discovery-21: As ada open /film/27205 (on her watchlist).

### Evidence

![UI-116 evidence 1: ada-desktop-_film_27205.png](img/UI-116-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/WatchlistButton.tsx:57`

### Fix

Always use buttonStyles.secondary; show a filled/outlined bookmark SVG (as in ComingSoonPage's Bookmark) and set aria-pressed.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-117"></a>

## UI-117 · low · Genre filter is AND ('Genres · all of') while the design says 'Genre · any of'

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-SEARCH-02, M-SEARCH-01, M-SEARCH-02
- **Viewports:** desktop 1440, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-discovery-23, mobile-discovery-social-15; code code-discovery-24

### Observed

The API filters with genre_ids @> $3 (all of); web and mobile label it 'Genres · all of'. Three genres usually give 'No films match'. Mobile 'Show films' has no live count and 'Clear all' wraps onto its own row.

Seen by walkers:

- web-discovery-23 (web; desktop 1440): Genre filter is 'Genres · all of' (AND); the design says 'Genre · any of' (OR)
- mobile-discovery-social-15 (mobile; phone 390x844): Filters say 'Genres · all of' where the design says 'Genre · any of'; no live count; 'Clear all' sits alone on a row

Native check (Android 15 emulator): reproduced. The Filters sheet is titled 'Genres · all of'.

### Expected

W-SEARCH-02.results-filter-panel-poster-hover and M-SEARCH-02.results-with-filter-chips: 'GENRE · ANY OF', 'Show {n} films'.

### Steps

- web-discovery-23: On /search select Drama, then Comedy.
- mobile-discovery-social-15: Search → Filters → pick Drama + Christopher Nolan → Show films.

### Evidence

![UI-117 evidence 1: flow-filters-anon-desktop-2-drama-comedy.png](img/UI-117-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `crates/catalog/src/store.rs:829`
- `apps/web/src/features/catalog/SearchPage.tsx:289`
- `apps/mobile/lib/features/catalog/search_filters.dart:176`
- `apps/mobile/lib/features/catalog/search_screen.dart:364`

### Fix

Decide once (catalog owner): either switch to overlap (`f.genre_ids && $3`) and relabel 'any of', or update the design (ADR 0029). Put 'Clear all' at the end of the chip row in a horizontal scroller.

---

<a id="ui-118"></a>

## UI-118 · low · App Coming Soon is always 2 columns (huge posters on tablet), lists empty genres; Home shelves repeat the same films

- **Area:** discovery · **Owner:** `akifdundar` (with Ysk18) · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-SOON-01, M-HOME-01
- **Viewports:** tablet 820x1180, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-22; code code-discovery-30

### Observed

_MonthGroup hard-codes pairs of Expanded tiles regardless of width. _GenreChips lists every genre from /api/genres. Home's two shelves are not de-duplicated (Psycho and Se7en appear in both).

Seen by walkers:

- mobile-discovery-social-22 (mobile; tablet 820x1180, phone 390x844): Coming Soon: 2-column giant posters on tablet, all 19 genres shown even when empty; Home shelves repeat the same films

Native check (Android 15 emulator): reproduced. Coming Soon is always 2 columns (huge at ≈820 dp); genre chips list every genre though only Horror/Animation/Family/Drama films exist; Home shelves repeat films (Spirited Away and Your Name. in both shelves for demo24; Coco for demo23).

### Expected

A denser grid on tablets, only useful genres, no repeated films in adjacent shelves.

### Steps

- mobile-discovery-social-22: Open Coming Soon at 820 px and at phone size; compare the two Home shelves.

### Evidence

![UI-118 evidence 1: t-soon.png](img/UI-118-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/catalog/coming_soon_screen.dart:464`
- `apps/mobile/lib/features/catalog/coming_soon_screen.dart:409`
- `apps/mobile/lib/features/home/because_you_liked_shelf.dart:45`

### Fix

Use a LayoutBuilder column count (e.g. width ~/ 180, 2..5) or SliverGrid with maxCrossAxisExtent; hide genres with no upcoming films (needs counts); drop For-you ids from the because-you-liked list (client or recommender).

Co-owners to involve: Ysk18.

---

<a id="ui-119"></a>

## UI-119 · low · App search with filters and matching people but no matching films omits 'No films match · Clear filters'

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** mobile · **Kind:** function · **Verdict:** PLAUSIBLE
- **Screens:** M-SEARCH-02
- **Viewports:** Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks -; code code-discovery-33

### Observed

The 'No films match' branch runs only when both _films and _people are empty; a query like 'nolan' + a genre with no Nolan films shows the people row and nothing else, no hint that the filters removed every film.

Native check (Android 15 emulator): reproduced. Query 'nolan' + Horror shows the Christopher Nolan person card only; no 'No films match · Clear filters' line.

### Expected

copy.md M-SEARCH-02 Empty: 'With filters: No films match · Clear filters' (the web shows it under the people row).

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

![UI-119 evidence 1: 127-search-people-nofilms.png](img/UI-119-1.webp)

### Cause

- `apps/mobile/lib/features/catalog/search_screen.dart:245`

### Fix

In the results ListView, when _films is empty and filters are active, render the 'No films match' message with Clear filters below the people row (as SearchPage.tsx does).

---

<a id="ui-186"></a>

## UI-186 · medium · Filters sheet: Director and Actor suggestions open below the field, behind the soft keyboard

- **Area:** discovery · **Owner:** `akifdundar` · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-SEARCH-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-03

### Observed

Typing 'nol' in 'Search directors' adds the suggestion rows below the field, but the sheet does not scroll them into view: 'Christopher Nolan' sits behind the keyboard (one pixel row visible at y≈1517). The user has to close the keyboard to see and pick it; the Actor field lower down is worse.

Code: _PersonPicker (search_filters.dart:316-360) appends up to 6 ListTiles under the TextField inside the sheet's shrink-wrapped ListView (151). Flutter scrolls only the focused EditableText into view, not rows added under it.

Seen by walkers:

- native2-03 (native; Pixel 7 Android 15): Filters sheet: Director and Actor suggestions open under the soft keyboard

### Expected

Suggestions stay visible while typing (M-SEARCH-01).

### Steps

- native2-03: Search tab → Filters → tap 'Search directors' → type 'nol'.

### Evidence

![UI-186 evidence 1: 108-director-suggest.png](img/UI-186-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Suggestions are inline rows below the focused field with no ensureVisible.

- `apps/mobile/lib/features/catalog/search_filters.dart:316`
- `apps/mobile/lib/features/catalog/search_filters.dart:151`

### Fix

Use RawAutocomplete with optionsViewOpenDirection.up (or an overlay above the field), or after setting _found call Scrollable.ensureVisible on the last suggestion (alignment 1.0). Together with UI-054 (sheet on the root navigator, pinned 'Show films').

---
