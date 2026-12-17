# UI/UX review 2026-12: profile findings (28)

Back to the [summary](README.md).

<a id="ui-004"></a>

## UI-004 · critical · No film in the profile area opens its film page: cinema, diary, reviews, lists, watchlist, stats and favourites on web and mobile

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-05, W-PROFILE-01, W-PROFILE-04, W-DIARY-03, W-DIARY-04, W-LISTS-02, W-LISTS-03, W-STATS-01, M-PROFILE-02, M-PROFILE-01, M-DIARY-04, M-LISTS-04, M-DIARY-05
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-discovery-social-24, mobile-identity-profile-17; code code-profile-02

### Observed

Web: `Poster` is a bare <img> or a role=img <div> and `FilmCaption` is a <p>. None of the places that use them wraps a film in a Link to /film/:id: favorites, the Watched grid, Diary rows (the title is a plain <p>), the Watchlist, list previews and the list detail grid. Stats director names are not links either. Mobile: `ProfilePoster` is a Semantics(image) with no onTap. The same holds for the Watched shelf, Diary tab rows, Watchlist tiles, favorites, list `_FilmRow` and the diary screen rows. There is no `Routes.filmOf` call anywhere in features/profile or features/diary. This is the team's 'clicking a film on the profile does nothing' report.

Seen by walkers:

- mobile-discovery-social-24 (mobile; phone 390x844): My cinema shelf posters don't open the film
- mobile-identity-profile-17 (mobile; phone 390x844): The Watchlist screen (M-DIARY-05) and 'log from watchlist' do not exist

Native check (Android 15 emulator): reproduced. Tapping films on the Watched shelf, Diary tab rows, 'My diary' rows, Watchlist tiles and list rows never opens the film page.

### Expected

C-POSTER-CARD (components.md) is a film link. Screen-map M-PROFILE-02 'Reached from/Goes to' M-FILM-01, M-DIARY-03 .entry-detail has a 'Film page' link, and W-STATS-01 Top directors have chevrons to the person page.

### Steps

- mobile-discovery-social-24: demo14 → Profile tab → tap the Interstellar poster on the Watched shelf.
- mobile-identity-profile-17: demo11 → Profile → Watchlist tab; Open diary, then look for a watchlist entry point.

### Evidence

![UI-004 evidence 1: p14-profile-shelf-tap.png](img/UI-004-1.webp)

![UI-004 evidence 2: m-M-DIARY-05-9.png](img/UI-004-2.webp)

![UI-004 evidence 3: p-31-tab-watchlist.png](img/UI-004-3.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/parts.tsx:6`
- `apps/web/src/features/profile/CinemaPage.tsx:246`
- `apps/web/src/features/profile/CinemaTabs.tsx:96`
- `apps/web/src/features/profile/CinemaTabs.tsx:252`
- `apps/web/src/features/profile/CinemaTabs.tsx:360`
- `apps/web/src/features/profile/ListPage.tsx:187`
- `apps/web/src/features/profile/StatsTab.tsx:213`
- `apps/mobile/lib/features/profile/profile_parts.dart:330`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:103`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:190`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:327`
- `apps/mobile/lib/features/profile/list_screen.dart:389`
- `apps/mobile/lib/features/diary/diary_screen.dart:520`

### Fix

Web: add a `FilmLink` (or a `to` prop on Poster) that wraps the poster and caption in `<Link to={`/film/${film.id}`} aria-label="Title, year">` with a focus ring. Use it in every grid and on Diary and list rows, and link directors to /person/:id. Keep the owner buttons outside the link. Mobile: give ProfilePoster/FilmCaption an `onTap` (InkWell with button semantics) that defaults to `context.push(Routes.filmOf(film.id))`, and use it in all the tiles and rows above. Add a widget/Vitest test per surface that a tap navigates.

---

<a id="ui-017"></a>

## UI-017 · high · A visited cinema has no match score, relation button or Message (web and mobile)

- **Area:** profile · **Owner:** `cigdemahmet27` (with Ysk18, tahacali) · **Platform:** both · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-01, M-PROFILE-01, M-SAFETY-01, M-LISTS-04, W-TWINS-01
- **Viewports:** desktop 1440, phone 390, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-profile-07, mobile-discovery-social-05; code code-profile-03

### Observed

Web CinemaPage renders only SafetyMenu for a signed-in visitor. It never imports `recommender/RelationButton.tsx`, and `LobbyDto` (id, username, display_name, bio, favorites, photo_version, verified) has no match score or relation, so the page has nothing to show. Mobile CinemaView's AppBar takes `widget.actions`, which are empty for /u/:username. `SafetyMenuButton` is used only in room, movie night and film event screens. So on mobile a user cannot report or block someone from their cinema (FR-02.6, FR-02.8), and cannot send a match request or a message from a cinema on either platform. The mobile list page (list_screen.dart AppBar) also has no ⋯/Report list, which the web has.

Seen by walkers:

- web-profile-07 (web; desktop 1440, phone 390): Visited cinema has no match badge, Request match or Message button
- mobile-discovery-social-05 (mobile; phone 390x844): Visited cinema has no Send request / Message button and no ⋯ Report/Block menu

Native check (Android 15 emulator): reproduced. demo12's cinema: no match score, no relation button, no Message.

### Expected

W-PROFILE-01.visited-matched / .not-matched: '87% MATCH', Message (disabled with reason before a match), Request match, ⋯. M-PROFILE-01 .denizs-cinema-menu → M-SAFETY-01. M-LISTS-04 `.list-menu-report`. Main flows 'Film twin → message' and 'Block from a cinema'.

### Steps

- web-profile-07: As baran open /u/demo04 or /u/ada.
- mobile-discovery-social-05: As demo14 open demo15's cinema (/u/demo15, the same screen 'Visit cinema' opens).

### Evidence

![UI-017 evidence 1: w07-desktop-baran-menu.png](img/UI-017-1.webp)

![UI-017 evidence 2: p14-cinema-demo15.png](img/UI-017-2.webp)

![UI-017 evidence 3: design-W-PROFILE-01-0.png](img/UI-017-3.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/CinemaPage.tsx:165`
- `apps/mobile/lib/features/profile/cinema_screen.dart:129`
- `apps/mobile/lib/features/profile/list_screen.dart:220`
- `apps/web/src/features/recommender/RelationButton.tsx:43`

### Fix

Read the visitor's relation and score (either add `relation`/`match_percent` to LobbyDto for signed-in viewers, which is a contract change needing recommender owner review, or call `/api/matches/twins/{user_id}` from the page). Render RelationButton plus the match badge next to the ⋯ on web. On mobile, add the same relation button, a Message action and `SafetyMenuButton(report user, block)` to the CinemaView app bar when `!_own`, and a SafetyMenuButton with 'Report list' on a visited list.

Co-owners to involve: Ysk18, tahacali.

---

<a id="ui-018"></a>

## UI-018 · high · Cinema ⋯ menu opens off-screen when the header wraps: Report and Block cannot be reached

- **Area:** profile · **Owner:** `cigdemahmet27` (with eemreyazc) · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-01
- **Viewports:** tablet 820, phone 390, smallphone 360
- **Sources:** walks web-profile-03; code code-profile-04

### Observed

CinemaPage's header is `flex flex-wrap items-end justify-between`. With a long name or bio, the SafetyMenu wraps onto its own line at the left edge. SafetyMenu's popover is `absolute right-0 w-60`, so it extends 240 px to the left of a 44 px button at x≈16 and lands at x −180..60. Share, Report and Block become unusable at 820, 390 and 360 px.

Seen by walkers:

- web-profile-03 (web; tablet 820, phone 390, smallphone 360): Share/Report/Block menu opens off-screen to the left when the cinema header wraps

### Expected

The menu stays inside the viewport. On phones it is a sheet (W-PROFILE-01.visited-phone, .long-name-and-bio).

### Steps

- web-profile-03: As baran open a cinema with a longer name or bio (demo04 with a 50-char name and a 2-line bio) at 820, 390 or 360 px, then tap ⋯.

### Evidence

![UI-018 evidence 1: w07-phone-baran-menu.png](img/UI-018-1.webp)

![UI-018 evidence 2: design-W-PROFILE-01-4.png](img/UI-018-2.webp)

![UI-018 evidence 3: w11-tablet-menu-demo04.png](img/UI-018-3.webp)

- (walker/reviewer note) menu items Share cinema@x-180..60 ; Report `demo04`@x-180..60 ; Block `demo04`@x-180..60 (vw 820 and 360)

### Cause

- `apps/web/src/features/profile/CinemaPage.tsx:114`
- `apps/web/src/features/identity/SafetyMenu.tsx:124`

### Fix

CinemaPage: keep the actions in a fixed top-right slot (e.g. a grid with the identity block in `1fr` and the actions `self-start`) so they never wrap to the left. SafetyMenu: measure the trigger on open and use `left-0` when it sits in the left half (or clamp with `max-w-[calc(100vw-2rem)]`). Below `sm`, render the items as a bottom sheet. SafetyMenu belongs to identity (owner review).

Co-owners to involve: eemreyazc.

---

<a id="ui-019"></a>

## UI-019 · high · Cinema lobby is a plain header + 4 boxes + tabs, not the designed lobby (shelves, first-time CTA, Edit cinema, Share)

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-05, W-PROFILE-01, W-PROFILE-04, M-PROFILE-02, M-PROFILE-01
- **Viewports:** desktop 1440, laptop 1280, tablet 820, phone 390, phone 390x844, smallphone 360x740, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-profile-06, mobile-identity-profile-04; code code-profile-05

### Observed

Web: CinemaPage renders a left-aligned header, the favorites row and a 5-tab tablist (Watched/Diary/Watchlist/Lists/Stats), so only one section shows at a time, under the whole lobby. There are no shelves with 'See all', no Lists row with a New list card, and no Diary/Year cards. The owner has no Share and no 'Edit cinema' mode: two separate quiet buttons, 'Edit name and bio' and 'Edit favorites', do that job. There is no first-time 'Set up your cinema' state. Mobile: the same structure in a ListView: avatar Row, a 'NOW SHOWING · FAVORITES' Wrap, four `_EmptyFrame`s, the YearInFilmCard, then a TabBar. There is no curtain/spotlight header, no centred name, no NOW SHOWING card, no 'Set up my cinema' button and no 'Edit cinema' in the app bar. Visitors get the same layout with no Diary strip, Reviews or Lists sections.

Seen by walkers:

- web-profile-06 (web; desktop 1440, laptop 1280, tablet 820, phone 390): Cinema is built as tabs, unlike the designed lobby of stacked shelves; owner has no Share or Edit cinema
- mobile-identity-profile-04 (mobile; phone 390x844, smallphone 360x740, tablet 820): My cinema and visited cinema look nothing like the design: no curtain header, no NOW SHOWING card, no setup call to action, dead 'Empty frame' boxes

Native check (Android 15 emulator): reproduced. Own lobby: header, four 'Empty frame' boxes, 'Your year in film' card, tabs; visited lobby the same without the card. No shelves, Edit cinema or Share.

### Expected

design/web/cinema.dc.html W-PROFILE-05 .desktop/.tablet/.phone/.first-time-empty-lobby/.edit-mode. design/mobile/cinema.dc.html M-PROFILE-02 .my-own-cinema/.first-time/.edit-mode. M-PROFILE-01 sections.

### Steps

- web-profile-06: Open /u/baran as baran and /u/demo04 as a visitor. Compare with design W-PROFILE-05.desktop and W-PROFILE-01.visited-matched.
- mobile-identity-profile-04: Register (or log in as demo11) → Profile. Then open another user's cinema.

### Evidence

![UI-019 evidence 1: w01-desktop-own-cinema.png](img/UI-019-1.webp)

![UI-019 evidence 2: p-19-mycinema-first.png](img/UI-019-2.webp)

![UI-019 evidence 3: design-W-PROFILE-05-0.png](img/UI-019-3.webp)

_13 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/CinemaPage.tsx:16`
- `apps/web/src/features/profile/CinemaPage.tsx:113`
- `apps/web/src/features/profile/CinemaPage.tsx:264`
- `apps/mobile/lib/features/profile/cinema_screen.dart:142`
- `apps/mobile/lib/features/profile/cinema_screen.dart:306`

### Fix

Rebuild the lobby from the cinema.dc.html frames: a centred photo and name with Share and 'Edit cinema' (one edit mode that holds name, bio, photo and favorites), the NOW SHOWING card, then stacked shelves (Watchlist, Watched, Lists, Diary/Year cards), each paged horizontally with 'See all' to its own route (W-PROFILE-04, W-DIARY-03/04, W-LISTS-02, W-STATS-01). Show the first-time CTA when favorites, diary and lists are all empty for the owner. Use the same section model on mobile.

---

<a id="ui-020"></a>

## UI-020 · high · No 'Add to list' anywhere outside the list page (W-LISTS-01 / M-LISTS-01 not built)

- **Area:** profile · **Owner:** `cigdemahmet27` (with akifdundar) · **Platform:** both · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-LISTS-01, M-LISTS-01, W-FILM-01, M-FILM-01, W-LISTS-03
- **Viewports:** desktop 1440, phone 390, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-profile-08; code code-profile-23

### Observed

Neither app has an 'Add to list' entry (grep finds no W-LISTS-01/M-LISTS-01 or 'Add to list' in apps/web/src or apps/mobile/lib). A film can join a list only by opening the list and searching for it, never from the film page or a poster, which is where users decide.

Seen by walkers:

- web-profile-08 (web; desktop 1440, phone 390): No 'Add to list' anywhere; a visitor's list has no Add to my watchlist or Share

Native check (Android 15 emulator): reproduced. The film page has rating, 'Add to watchlist' and 'Log this film' only; a film can be added to a list only from inside the list (Add films).

### Expected

Screen-map: W-LISTS-01 Add to list dialog (.add-to-list-from-a-poster), M-LISTS-01 Add to list sheet (.new-list-inline) reached from M-FILM-01 (FR-07.7).

### Steps

- web-profile-08: As baran open /film/376867 (Moonlight) and look for a way to put it on a list. Open demo04's list /lists/01a276cb-… as baran.

### Evidence

![UI-020 evidence 1: w08-desktop-film-moonlight.png](img/UI-020-1.webp)

![UI-020 evidence 2: 30-film-moonlight.png](img/UI-020-2.webp)

![UI-020 evidence 3: design-W-LISTS-02-9.png](img/UI-020-3.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) script: 'add-to-list control present: false'

### Cause

- `apps/web/src/features/catalog/FilmPage.tsx:25`
- `apps/mobile/lib/features/diary/film_diary.dart:56`

### Fix

Add an 'Add to list' action on the film page (next to Log and Watchlist) that lists the user's lists with checkboxes plus 'New list' inline, using POST/DELETE /api/lists/{id}/films. The film-page owner (catalog) and the profile owner coordinate.

Co-owners to involve: akifdundar.

---

<a id="ui-069"></a>

## UI-069 · medium · Empty favourite frames are inert and shown to visitors; the picker has no slots, no swap when full, stale search

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-03, W-PROFILE-05, M-PROFILE-05, M-PROFILE-02, M-PROFILE-01, W-PROFILE-01
- **Viewports:** desktop 1440, phone 390, phone 390x844, smallphone 360x740, tablet 820, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-profile-13, mobile-identity-profile-16, mobile-identity-profile-04; code code-profile-06

### Observed

Web: an empty frame is an <li> with the text 'Empty frame' (no button), rendered for owners and visitors alike. FavoritesDialog is a list with ↑/↓/✕ quiet buttons. When full it hides the search behind 'Your four are full. Remove one to add another.' FilmSearch keeps its query and results after a pick, and picking an already chosen film does nothing silently. Mobile: `_EmptyFrame` is a Container with no onTap, built for visitors too. FavoritesScreen is the same ↑/↓/✕ list, and its add sheet (owner_sheets.dart) needs the search button pressed before any result appears.

Seen by walkers:

- web-profile-13 (web; desktop 1440, phone 390): Favorites: empty frames do nothing, picker keeps stale results, no swap when full
- mobile-identity-profile-16 (mobile; phone 390x844): Favourites picker is a reorder list with a bare search field that needs a submit, not the four-frame picker
- mobile-identity-profile-04 (mobile; phone 390x844, smallphone 360x740, tablet 820): My cinema and visited cinema look nothing like the design: no curtain header, no NOW SHOWING card, no setup call to action, dead 'Empty frame' boxes

Native check (Android 15 emulator): reproduced. Own empty frames are inert when tapped; visitors see four 'Empty frame' boxes on demo12's cinema.

### Expected

W-PROFILE-05.first-time-empty-lobby: frames read 'Add a favorite' and open the picker at that slot. W-PROFILE-03 .dragging-a-film-into-slot-3 and .all-four-full-replace, plus copy.md line 137 'Your four are full. Pick a frame to swap for {film}.' M-PROFILE-05: four numbered frames, 'PICK FAVORITE 3', live search grid. Visitors don't see empty sections.

### Steps

- web-profile-13: As baran (no favorites) click an 'Empty frame'. Click 'Edit favorites', search and pick 'Interstellar', then search again. As demo04, pick 4 films.
- mobile-identity-profile-16: demo11 → Profile → Edit favorites → Add a favorite.
- mobile-identity-profile-04: Register (or log in as demo11) → Profile. Then open another user's cinema.

### Evidence

![UI-069 evidence 1: w04-desktop-fav-picked.png](img/UI-069-1.webp)

_17 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/CinemaPage.tsx:252`
- `apps/web/src/features/profile/ListDialogs.tsx:259`
- `apps/web/src/features/profile/ListDialogs.tsx:265`
- `apps/mobile/lib/features/profile/cinema_screen.dart:357`
- `apps/mobile/lib/features/profile/favorites_screen.dart:182`
- `apps/mobile/lib/features/profile/owner_sheets.dart:60`

### Fix

For the owner, render empty frames as buttons ('Add a favorite, frame 3') that open the picker with that slot selected. Skip empty frames (or the whole favorites card when there are none) for visitors. Picker: four slots, a live search with debounce on mobile (as web FilmSearch does), clear the query after a pick, flag an already-picked film, and when full let the user pick a frame to swap with the copy.md text.

---

<a id="ui-070"></a>

## UI-070 · medium · Private sections still render their tab, filters and 'Open diary' around 'X keeps this section private.'

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-01, M-PROFILE-01
- **Viewports:** desktop 1440, tablet 820, phone 390, phone 390x844
- **Sources:** walks web-profile-14, mobile-identity-profile-09; code code-profile-07

### Observed

Tabs are static arrays (web TABS, mobile `_tabs`), and the filter controls are rendered before the paged read: web ShelvesTab sort/year, DiaryFilter, StatsTab year picker; mobile ShelvesTab dropdowns and DiaryTab 'Open diary'. Only the inner LoadState/PagedSection learns of the 404 and swaps in `privateText`. So a visitor lands by default on Watched with its filters above a dead-end line. The line uses `username`, not the display name. LobbyDto carries no section visibility, so the page can't know in advance.

Seen by walkers:

- web-profile-14 (web; desktop 1440, tablet 820, phone 390): Private sections stay as tabs: a visitor can land on a 'keeps this section private' dead end
- mobile-identity-profile-09 (mobile; phone 390x844): Hidden sections on a visited cinema still show their tab, sort/year dropdowns and 'Open diary' around a 'keeps this section private' line

Native check (Android 15 emulator): could not be checked. demo24's Diary was set to Private (restored afterwards), but demo23 had no path to demo24's cinema: Matches and Twins rows are inert, and the twin sheet only says 'demo24 keeps their diary private, so their films aren't shown.'

### Expected

W-PROFILE-01.not-matched-diary-and-lists-hidden / M-PROFILE-01.diary-and-stats-hidden: hidden sections are simply not rendered, with no lock or placeholder.

### Steps

- web-profile-14: Set demo04's Diary to Matches only and Statistics to Private (as demo04), then open /u/demo04 as baran or as a guest.
- mobile-identity-profile-09: Set demo12 Diary = Private → log in as demo11 → open /#/u/demo12 → Watched and Diary tabs.

### Evidence

![UI-070 evidence 1: w07-desktop-baran-menu.png](img/UI-070-1.webp)

_8 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/CinemaPage.tsx:16`
- `apps/web/src/features/profile/CinemaTabs.tsx:31`
- `apps/web/src/features/profile/CinemaTabs.tsx:51`
- `apps/web/src/features/profile/StatsTab.tsx:84`
- `apps/mobile/lib/features/profile/cinema_screen.dart:78`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:50`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:157`

### Fix

Add the sections the viewer may see to LobbyDto (e.g. `visible_sections: ["diary","lists",...]`, computed with AccessPolicy server-side; still 404 on the section routes). This is a contract change. Build the tabs/shelves from it and default to the first visible one. Until then: lift the 404 out of PagedSection/LoadState and hide the filters and the tab when a section answers 404.

---

<a id="ui-071"></a>

## UI-071 · medium · Diary is a flat list with three always-visible text actions; deleting an entry or removing a watchlist film has no Undo

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-DIARY-03, W-DIARY-04, M-DIARY-04, M-DIARY-03
- **Viewports:** desktop 1440, phone 390, phone 390x844, smallphone 360x740, tablet 820, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-profile-12, mobile-identity-profile-05; code code-profile-09

### Observed

Web DiaryEntries: an <ol> of rows with no month grouping or day column. 'Write review · Edit · Delete' quiet buttons sit under every row. Month chips appear only after a year is chosen, the year list stops at 16 years, and the toast is 'Entry deleted'. Watchlist 'Remove' under each poster deletes at once (CinemaTabs.tsx:364-380) with the toast 'Removed from your watchlist'. Mobile diary_screen rows have no poster and three TextButtons, the toast is 'Entry deleted', and there is no entry-detail screen (`ScreenIds.diaryEntry` M-DIARY-03 is only the edit form). Watchlist Remove is likewise immediate.

Seen by walkers:

- web-profile-12 (web; desktop 1440, phone 390): Diary and Watchlist miss the designed structure, Undo, and safe removal
- mobile-identity-profile-05 (mobile; phone 390x844, smallphone 360x740, tablet 820): Diary is a text list with three link buttons per row: no posters, no date column, no month chips, no entry detail, no Undo

Native check (Android 15 emulator): reproduced. Flat list with 'Write review / Edit / Delete' on every row; Delete confirms, then 'Entry deleted' with no Undo.

### Expected

W-DIARY-03 table (day, poster, film, rating, rewatch, review; month list with counts; actions on a ⋯), M-DIARY-04.filtered-november rows, M-DIARY-03.entry-detail. copy.md lines 133-134: 'Entry deleted · Undo', 'Removed from your watchlist · Undo' (M-DIARY-04.deleted-undo: Undo for 6 s).

### Steps

- web-profile-12: Open /u/baran?tab=diary and ?tab=watchlist as baran. Delete an entry and remove a watchlist film.
- mobile-identity-profile-05: demo11 → Profile → Diary tab → Open diary → tap an entry → Delete one entry.

### Evidence

![UI-071 evidence 1: w02-desktop-own-diary.png](img/UI-071-1.webp)

_13 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) script: 'toast after delete: Entry deleted'

### Cause

- `apps/web/src/features/profile/CinemaTabs.tsx:245`
- `apps/web/src/features/profile/CinemaTabs.tsx:323`
- `apps/web/src/features/profile/CinemaTabs.tsx:364`
- `apps/web/src/features/profile/CinemaTabs.tsx:37`
- `apps/mobile/lib/features/diary/diary_screen.dart:271`
- `apps/mobile/lib/features/diary/diary_screen.dart:582`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:298`

### Fix

Watchlist Undo: re-add with `PUT /api/watchlist/{film_id}` from the toast action. Diary Undo: there is no restore route (DELETE cascades the review, store.rs:262 plus the reviews FK), so either delay the DELETE for 6 s on the client while the row is hidden, or add a soft delete/restore endpoint (profile crate). Group rows by month with a day column and move the actions into a ⋯ menu. Add M-DIARY-03 entry detail with a 'Film page' link. Derive the year list from the user's first entry, not from 16 fixed years.

---

<a id="ui-072"></a>

## UI-072 · medium · M-DIARY-05 Watchlist screen and 'log from watchlist' are not built in the app

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** mobile · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** M-DIARY-05, M-DIARY-01, M-DIARY-04
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-17; code code-profile-10

### Observed

The watchlist exists only as `WatchlistTab` inside the cinema: tiles with a red 'Remove' TextButton, no tap action and no Log action. DiaryScreen has no entry point to a watchlist screen, and no route for it exists in app/routes.dart.

Seen by walkers:

- mobile-identity-profile-17 (mobile; phone 390x844): The Watchlist screen (M-DIARY-05) and 'log from watchlist' do not exist

Native check (Android 15 emulator): reproduced. The Watchlist tab is an inert poster grid; no watchlist screen, remove action or 'log from watchlist'.

### Expected

M-DIARY-05 (reached from M-DIARY-04) → M-DIARY-01 `.log-from-watchlist`, then `.removed-automatically` ('Removed from your watchlist').

### Steps

- mobile-identity-profile-17: demo11 → Profile → Watchlist tab; Open diary, then look for a watchlist entry point.

### Evidence

![UI-072 evidence 1: p-31-tab-watchlist.png](img/UI-072-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/profile/cinema_tabs.dart:273`
- `apps/mobile/lib/app/routes.dart:52`

### Fix

Add a /watchlist route with a poster grid where a tap opens the film, plus a Log action that pushes Routes.logFilm with the film as `extra`. Link it from the diary app bar and from the Watchlist tab's 'See all'.

---

<a id="ui-073"></a>

## UI-073 · medium · Log flow: stale error, search without loading/empty/keyboard, no review step on web; app log from film page returns with no confirmation

- **Area:** profile · **Owner:** `cigdemahmet27` (with akifdundar) · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-DIARY-01, M-DIARY-01, M-DIARY-04, M-FILM-01, W-DIARY-02
- **Viewports:** desktop 1440, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-profile-10, mobile-identity-profile-06; code code-profile-11, code-discovery-32

### Observed

- (code-profile-11) Web LogDialog: `FilmSearch onPick={setFilm}` does not clear `error`, so 'Choose the film you watched.' stays after a pick. FilmSearch renders results only when there are some: no 'Searching…', no 'No films found', no ↑/↓/Enter handling, and results show no poster or director. The dialog has no review field, while mobile LogFilmScreen has one. CinemaPage then toasts 'Logged.'. LogDialog already loads FilmStateDto (which has `on_watchlist`) but never uses it for the copy.md toast. Mobile diary_screen.dart toasts 'Logged' with no 'View in diary'.

- (code-discovery-32) FilmDiaryActions pushes Routes.logFilm (a full-screen root route) and on success only calls scope.reload(); there is no toast, 'View in diary' action or 'You watched this N times' block. (Diary owner's code.)

Seen by walkers:

- web-profile-10 (web; desktop 1440): Log dialog: no route to a review, stale error, silent watchlist removal, no empty search state
- mobile-identity-profile-06 (mobile; phone 390x844): Log sheet is a bare full-screen form and gives no 'Logged' confirmation

Native check (Android 15 emulator): reproduced. Log a film from the Inception page (rate 4, Save) returns to the film page with no snackbar or confirmation.

### Expected

copy.md line 128: 'Logged. Removed from your watchlist. · View in diary'. W-DIARY-01.rated-with-the-keyboard 'Add a review' row. W-DIARY-01.log-a-film-from-the-top-bar results with poster, year, director and ↑↓/Enter.

M-DIARY-01 bottom sheet over the film; .saved: toast 'Logged.' with 'View in diary'; the film page shows the watch history.

### Steps

- web-profile-10: As baran on /u/baran click 'Log a film', press Save with no film, type 'zzzzqqq', then search 'Moonlight' (it was on the watchlist), pick it, rate 4 and Save.
- mobile-identity-profile-06: demo12 → /#/film/376867 → Log this film → rate 4.5 → type a review → Save.

### Evidence

![UI-073 evidence 1: w03-desktop-log-filled.png](img/UI-073-1.webp)

_11 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) script: 'toast after log: Logged.'; 'watchlist after log: Portrait of a Lady on Fire' (Moonlight gone)

### Cause

- `apps/web/src/features/profile/OwnerDialogs.tsx:227`
- `apps/web/src/features/profile/OwnerDialogs.tsx:176`
- `apps/web/src/features/profile/FilmSearch.tsx:59`
- `apps/web/src/features/profile/CinemaPage.tsx:210`
- `apps/mobile/lib/features/diary/diary_screen.dart:209`
- `apps/mobile/lib/features/diary/film_diary.dart:68`
- `apps/mobile/lib/features/diary/film_diary.dart:78`
- `apps/mobile/lib/app/router.dart:185`

### Fix

- (code-profile-11) onPick: `setFilm(f); setError(null)`. Keep `state.on_watchlist` in LogDialog and pass it to onLogged to build the full toast with a 'View in diary' action (?tab=diary). Give FilmSearch loading and empty rows plus combobox/listbox keyboard handling (as catalog SearchBox does). Add the optional review textarea and spoiler checkbox, saved as a second call after the log, as mobile does.

- (code-discovery-32) Open the log UI with showModalBottomSheet(useRootNavigator: true) and, when it returns true, show a SnackBar 'Logged.' with a 'View in diary' action; add a 'my logs' block to the film page.

Co-owners to involve: akifdundar.

---

<a id="ui-074"></a>

## UI-074 · medium · Web dialogs drop typed input on Escape/backdrop click; 'Delete review' deletes without asking; the author's own spoiler review is hidden

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-DIARY-02, W-DIARY-01, W-DIARY-03, M-DIARY-02
- **Viewports:** desktop 1440
- **Sources:** walks web-profile-11; code code-profile-12

### Observed

The shared `Dialog` calls onClose on Escape and on a backdrop mousedown with no dirty check, so ReviewDialog and LogDialog lose text, film and rating at once. AboutDialog has its own discard prompt; mobile ReviewEditorScreen has one too ('Discard this review?'). 'Delete review' (web OwnerDialogs.tsx:433-443, mobile review_editor_screen.dart:84) deletes on one tap. In the owner's Diary tab, `ReviewText` starts hidden for spoiler reviews (`useState(!review.spoiler)`), so authors must press 'Show spoiler' to read their own review.

Seen by walkers:

- web-profile-11 (web; desktop 1440): Escape or a backdrop click throws away a typed review with no 'Discard this review?' prompt

Native check (Android 15 emulator): could not be checked. Mainly web (Escape/backdrop); the M-DIARY-02 editor's own spoiler review was not tested.

### Expected

copy.md line 131: 'Discard this review? · Keep writing / Discard'. Destructive actions confirm or offer Undo (components C-BUTTON destructive-confirm). The author sees their own text.

### Steps

- web-profile-11: Diary tab → 'Write review' on an entry → type a sentence → press Escape (or click the backdrop).

### Evidence

![UI-074 evidence 1: w03-desktop-review-open.png](img/UI-074-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/parts.tsx:186`
- `apps/web/src/features/profile/parts.tsx:197`
- `apps/web/src/features/profile/OwnerDialogs.tsx:433`
- `apps/web/src/features/profile/parts.tsx:54`
- `apps/web/src/features/profile/CinemaTabs.tsx:274`
- `apps/mobile/lib/features/diary/review_editor_screen.dart:84`

### Fix

Give Dialog an optional `dirty`/`confirmClose` prop: when set, Escape, backdrop and Cancel open the copy.md confirmation. Use it in ReviewDialog, LogDialog, EntryDialog and ListTextsDialog. Confirm before deleting a review on both platforms. Pass `revealed={own}` to ReviewText in DiaryEntries.

---

<a id="ui-075"></a>

## UI-075 · medium · Lists: one film per dialog, reorder saves on every step, list pages far from the design

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-LISTS-03, W-LISTS-04, M-LISTS-03, M-LISTS-04, W-LISTS-02
- **Viewports:** desktop 1440, phone 390, smallphone 360, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-profile-09, mobile-identity-profile-15, gap-cov-11; code code-profile-13

### Observed

Web AddFilmsDialog → onAdded → ListPage.changed() → setOpen(null), so the dialog closes and the list reloads after each film. `move()` PUTs the whole order on every ↑/↓ press and is disabled until every page is loaded. Rapid clicks compute from the not-yet-reloaded `films`. Remove (✕) deletes at once with no Undo. Mobile `_addFilm` uses `pickFilm` (one pick, then the sheet closes, and the search needs a submit). New list is a small sheet with no 'Add films' step. The visited list has no grid, owner chip or bookmarks.

Pass 2 (gap-cov-11): in the app, Add films → 'matrix' on a list that has The Matrix shows it as a normal row; tapping closes the sheet and shows 'This film is already on the list.' at the top of the list page until the next action. M-LISTS-03.add-films-multi-select draws a check on films already added.

Seen by walkers:

- web-profile-09 (web; desktop 1440, phone 390, smallphone 360): List editing is slow: 'Add films' closes after every film, reorder is one saved click per step
- mobile-identity-profile-15 (mobile; phone 390x844): Lists: adding films is one search and one film per sheet, and list pages are plain rows far from the design
- gap-cov-11 (pass 2; mobile; phone 390): App list 'Add films' offers films already on the list and refuses only after the tap

Native check (Android 15 emulator): reproduced. New list → Add films: the sheet closes after one pick ('Added to …'); each ↑/↓ saves at once ('Order saved'); the list page has numbered text rows only.

### Expected

W-LISTS-04.edit-list-drag-and-add (multi-select 'Add 2 films', drag with keyboard support, ⋯ Move to position, one 'Save list' with an 'Unsaved changes' bar, '← Ece's cinema'). M-LISTS-03 .new-list/.add-films-multi-select. M-LISTS-04 .mine/.visited-list.

### Steps

- web-profile-09: As baran create 'Walker comfort films', click 'Add films', pick Amélie, then try to add Moonlight. Use ↑/↓ to reorder.
- mobile-identity-profile-15: demo11 → Profile → Lists → New list → Save → Add films → search 'Parasite' → pick.
- gap-cov-11: demo21: Profile → Lists → New list → Add films → The Matrix; then Add films → 'matrix' → The Matrix again.

### Evidence

![UI-075 evidence 1: w05-desktop-list-3films.png](img/UI-075-1.webp)

_15 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) script: 'after adding Moonlight: dialog= NO DIALOG toast= Added to Walker comfort films'

### Cause

- `apps/web/src/features/profile/ListPage.tsx:84`
- `apps/web/src/features/profile/ListPage.tsx:100`
- `apps/web/src/features/profile/ListPage.tsx:241`
- `apps/web/src/features/profile/ListDialogs.tsx:97`
- `apps/mobile/lib/features/profile/list_screen.dart:138`
- `apps/mobile/lib/features/profile/list_screen.dart:199`

Pass 2: the app's pick sheet gets no list of film ids already on the list.

### Fix

Keep the Add dialog/sheet open with checkboxes and add the picked films in one batch (or sequential POSTs) with an 'Add N films' button. Edit the order locally (drag plus a keyboard Move menu) and save once with PUT /order. Add a '← {owner}'s cinema' back link. Build the poster grid/list toggle from the design.

Pass 2: pass the list's film ids to the sheet, show a check and disable those rows.

---

<a id="ui-076"></a>

## UI-076 · medium · Year in film is a tab without Share, visibility line, highlights or an action on empty years; time card wraps on phone

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-STATS-01
- **Viewports:** desktop 1440, phone 390, smallphone 360
- **Sources:** walks web-profile-15; code code-profile-14

### Observed

StatsTab renders inside CinemaPage (route /u/:name?tab=stats). It has a heading, a quiet ‹ › year picker, three Figures in `grid-cols-3`, month and rating columns, and genre and director rankings. It has no Share, no 'Visible to: … · Change', no 'Highest rated this year', no busiest-month or most-often summaries and no 'View as table'. Director rows are plain text, and the empty year has no Log button. On phone the 'at least 8 h 6 min' value sits in a 1/3-width card and wraps to four lines ('at least' only appears locally because there is no TMDB runtime).

Seen by walkers:

- web-profile-15 (web; desktop 1440, phone 390, smallphone 360): Year in film is a tab under the lobby, with no Share, visibility line or highlights

### Expected

W-STATS-01 .desktop/.phone-vertical-recap/.no-films-that-year/.link-copied ('Link copied. Your matches can open it.').

### Steps

- web-profile-15: Open /u/baran?tab=stats (and /stats, the app hand-off) as baran. Choose 2019.

### Evidence

![UI-076 evidence 1: w02-desktop-own-stats.png](img/UI-076-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/StatsTab.tsx:82`
- `apps/web/src/features/profile/StatsTab.tsx:152`
- `apps/web/src/features/profile/StatsTab.tsx:133`
- `apps/web/src/features/profile/StatsTab.tsx:211`

### Fix

Give W-STATS-01 its own route (e.g. /u/:username/year/:year) with Share (clipboard plus copy.md toast) and the visibility line (owner only, linking to /settings/privacy). Add the highlights, link the directors to /person/:id, and put a Log a film button on the empty state. On phone, use `grid-cols-1 sm:grid-cols-3` or put 'at least' in a caption instead of the value.

---

<a id="ui-136"></a>

## UI-136 · low · Profile empty states ignore who is looking: visitors get owner instructions, owners get no action button

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-01, W-PROFILE-05, W-LISTS-02, W-DIARY-04, M-PROFILE-01, M-LISTS-02, W-PROFILE-04
- **Viewports:** desktop 1440, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-profile-18, mobile-identity-profile-10; code code-profile-08

### Observed

`EmptyState` (web parts.tsx, mobile profile_parts.dart) takes only title and text. The tabs pass fixed owner copy: 'Log a film and it lands on this shelf.', 'Add films you want to watch', 'No lists yet · Make lists for any mood, theme or friend.'. These show on any visited cinema. For the owner none of them has a button (Log a film / Browse films / New list).

Seen by walkers:

- web-profile-18 (web; desktop 1440): Visitors see empty-state copy written for the owner, and empty states have no actions
- mobile-identity-profile-10 (mobile; phone 390x844): A visitor sees the owner's empty-state prompts ('Make lists for any mood…', 'Empty frame')

Native check (Android 15 emulator): reproduced. Visiting demo12 → Lists: 'No lists yet | Make lists for any mood, theme or friend.' (owner instruction shown to a visitor).

### Expected

W-PROFILE-05.first-time-empty-lobby: each empty shelf has an action. On visited cinemas empty sections are hidden, or use visitor wording such as M-DIARY-04.visited-user-no-entries '@x has no …'.

### Steps

- web-profile-18: As baran open /u/ada?tab=lists. Look at the empty Lists, Watched and Watchlist states on your own cinema.
- mobile-identity-profile-10: demo11 → /#/u/demo12 → Lists tab.

### Evidence

![UI-136 evidence 1: w11-desktop-visit-ada.png](img/UI-136-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/parts.tsx:81`
- `apps/web/src/features/profile/CinemaTabs.tsx:89`
- `apps/web/src/features/profile/CinemaTabs.tsx:356`
- `apps/web/src/features/profile/CinemaTabs.tsx:438`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:94`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:322`
- `apps/mobile/lib/features/profile/cinema_tabs.dart:423`

### Fix

Give EmptyState an `action` slot and choose the copy by `own`: owner copy with a button (Log a film opens LogDialog/LogFilmScreen, Browse films goes to /search, New list), visitor copy '`name` has no lists yet' or no section at all.

---

<a id="ui-137"></a>

## UI-137 · low · No-poster fallback splits titles mid-word

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-DIARY-03, W-PROFILE-04, W-LISTS-03
- **Viewports:** desktop 1440, phone 390
- **Sources:** walks web-profile-20; code code-profile-17

### Observed

Poster's fallback div uses `[overflow-wrap:anywhere]` with text-xs inside 64 px thumbnails, which gives 'Interst/ellar' and 'Parasit/e'. Locally every film is posterless (no TMDB). On staging, loaded posters are fine.

Seen by walkers:

- web-profile-20 (web; desktop 1440, phone 390): Posterless fallback breaks titles mid-word ('Interst ellar', 'Parasit e')

### Expected

C-POSTER-CARD 'no poster (striped placeholder + title)'.

### Steps

- web-profile-20: Open /u/baran?tab=diary locally (no TMDB posters).

### Evidence

![UI-137 evidence 1: w02-phone-own-diary.png](img/UI-137-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/web/src/features/profile/parts.tsx:15`

### Fix

Use `break-words hyphens-auto line-clamp-3` with the striped tinted placeholder. Under 72 px, show only the placeholder and keep the title for aria-label.

---

<a id="ui-138"></a>

## UI-138 · low · App cinema TabBar scrolls away inside the ListView

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-PROFILE-02, M-PROFILE-01
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-24; code code-profile-19

### Observed

`_cinema` returns a single ListView whose children include `_tabBar(id)`, a DefaultTabController rebuilt inline, and `_panel`. Nothing is pinned, so the tab row scrolls under the app bar and you must scroll back up to switch tabs.

Seen by walkers:

- mobile-identity-profile-24 (mobile; phone 390x844): Cinema tabs scroll away under the app bar, leaving the red tab indicator peeking out

Native check (Android 15 emulator): reproduced. Scrolling the Watched grid scrolls the tab bar and filters off screen.

### Expected

Pinned section navigation (or the designed stacked shelves, which make tabs unnecessary).

### Steps

- mobile-identity-profile-24: demo11 → Profile → scroll the Watched shelf.

### Evidence

![UI-138 evidence 1: p-24-demo11-cinema-2.png](img/UI-138-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/profile/cinema_screen.dart:145`
- `apps/mobile/lib/features/profile/cinema_screen.dart:306`

### Fix

Use a CustomScrollView or NestedScrollView with the lobby as slivers and the TabBar in a pinned SliverPersistentHeader, or drop the tabs when the shelves in code-profile-05 are built.

---

<a id="ui-139"></a>

## UI-139 · low · 'A list by you' on your own list pushes a second My cinema

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-LISTS-04, M-PROFILE-02
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-25; code code-profile-20

### Observed

The owner link always calls `context.push(Routes.cinema(list.username))`, even when `_own`, so a duplicate cinema lands on the stack (reset to Watched). After a list delete, `context.go(Routes.cinema(..))` (when the screen can't pop) also leaves the Profile tab's own route. Neither path shows a 'List deleted' toast.

Seen by walkers:

- mobile-identity-profile-25 (mobile; phone 390x844): On your own list, 'A list by you' opens a second copy of My cinema on top of the stack

Native check (Android 15 emulator): reproduced. 'A list by demo23' on my own list pushes a second 'My cinema' with a Back arrow.

### Expected

Owner: pop back to the cinema or show 'A list by you' without a link. Confirm deletion with a toast.

### Steps

- mobile-identity-profile-25: demo11 → Profile → Lists → open own list → tap 'A list by demo11'.

### Evidence

![UI-139 evidence 1: p-61-list-owner-tapped.png](img/UI-139-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/profile/list_screen.dart:250`
- `apps/mobile/lib/features/profile/list_screen.dart:185`

### Fix

If `_own` and `context.canPop()`, pop. Otherwise `context.go(Routes.profile)`. Have ListsTab._open read the pop result and toast 'List deleted'.

---

<a id="ui-140"></a>

## UI-140 · low · Profile photo uploads straight after picking, with no crop or confirm

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** mobile · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** M-PROFILE-03
- **Viewports:** phone 390x844
- **Sources:** walks mobile-identity-profile-20; code code-profile-21

### Observed

PhotoEditor `_open` picks with ImagePicker, checks the type and uploads at once. There is no crop step, while the web has CropDialog.tsx.

Seen by walkers:

- mobile-identity-profile-20 (mobile; phone 390x844): Profile photo uploads right after picking, with no crop or preview step

Native check (Android 15 emulator): could not be checked. The photo picker opened, but the emulator has no photos and none were pushed.

### Expected

M-PROFILE-03.crop: circular crop plus confirm.

### Steps

- mobile-identity-profile-20: demo11 → Profile → tap photo → Choose from library → pick a PNG.

### Evidence

![UI-140 evidence 1: p-79-change-photo.png](img/UI-140-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `apps/mobile/lib/features/profile/photo_editor.dart:106`

### Fix

Add a crop screen (e.g. a pan/zoom InteractiveViewer with a circular mask, exported to bytes) before the upload, mirroring the web CropDialog.

---

<a id="ui-141"></a>

## UI-141 · low · After blocking, the blocker sees 'Cinema not found … owner keeps it private' with no Unblock path

- **Area:** profile · **Owner:** `cigdemahmet27` (with eemreyazc) · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-SAFETY-02, W-PROFILE-01
- **Viewports:** desktop 1440
- **Sources:** walks web-identity-20; code code-identity-30

### Observed

After the block, the lobby reload returns 404, and CinemaPage's 'hidden' branch shows the generic not-found text with only the toast left.

Seen by walkers:

- web-identity-20 (web; desktop 1440): After blocking, the blocker is told the cinema 'does not exist, or its owner keeps it private', with no way back

### Expected

The blocker is told the truth: 'You blocked @x · Unblock in Settings → Blocked users'.

### Steps

- web-identity-20: demo01 → /u/demo02 → ⋯ → Block `demo02` → Block.

### Evidence

![UI-141 evidence 1: safety-after-block-desktop.png](img/UI-141-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

profile/CinemaPage.tsx:38-60 cannot tell 'hidden because I blocked them' from other hidden states.

- `apps/web/src/features/profile/CinemaPage.tsx:38`
- `apps/web/src/features/profile/CinemaPage.tsx:174`

### Fix

Keep the blocked username in state from onBlocked (CinemaPage.tsx:174) and render a blocker-only state with a link to /settings/blocked. No API change is needed.

Co-owners to involve: eemreyazc.

---

<a id="ui-142"></a>

## UI-142 · low · copy.md contradicts itself and the server on what deleting a diary entry removes

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** W-DIARY-03, M-DIARY-04
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-identity-profile-23; code code-profile-25

### Observed

copy.md line 132 says 'Your rating and review for this film stay.' The server deletes the review with the entry (reviews.entry_id ON DELETE CASCADE) and keeps the rating table row. Both apps use the matching text ('…and its review will be removed… Your rating for the film stays.').

Seen by walkers:

- mobile-identity-profile-23 (mobile; phone 390x844): copy.md contradicts itself on what deleting a diary entry removes

Native check (Android 15 emulator): reproduced. The dialog says the entry 'and its review will be removed from your diary. Your rating for the film stays.' After deleting the only Ratatouille entry the film disappeared from the Watched shelf, but 'Your rating: 4' stays on the film page (and keeps counting for twins): a rated film is now nowhere in the cinema.

### Expected

One sentence in copy.md that matches the server behaviour.

### Steps

- mobile-identity-profile-23: Read design/copy.md lines 132 and 144; delete a diary entry in the app.

### Evidence

![UI-142 evidence 1: p-38-entry-delete-confirm.png](img/UI-142-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `design/copy.md:132`
- `db/migrations/20261202084354_profile_create_reviews.sql:8`
- `apps/web/src/features/profile/OwnerDialogs.tsx:328`
- `apps/mobile/lib/features/diary/diary_screen.dart:246`

### Fix

Change copy.md line 132 to the text the apps use (the review goes, the rating stays), and redraw the confirmation state in diary-stats.dc.html and diary.dc.html.

---

<a id="ui-143"></a>

## UI-143 · low · Design: stats open in a new tab, row actions are hover-only, disabled reasons are tooltip-only

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** web · **Kind:** design-ux · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-05, W-DIARY-03, W-LISTS-03, W-PROFILE-01
- **Viewports:** desktop 1280, tablet 820
- **Sources:** walks web-profile-23; code code-profile-26

### Observed

W-PROFILE-05.desktop opens 'Year in film' in a new tab. W-DIARY-03/W-LISTS-03 show actions only on hover or focus, which touch tablets at ≥1024 cannot reach. W-PROFILE-01 explains the disabled Message only in a tooltip. The current code doesn't follow these yet (it has always-visible actions and no Message button), so nothing is broken in code today, but building the design as drawn would introduce the problems.

Seen by walkers:

- web-profile-23 (web; desktop 1280, tablet 820): Design issues: stats open in a new tab, hover-only row actions, tooltip-only disabled reason

### Expected

Same-tab navigation, actions or a ⋯ always visible on pointer:coarse, a visible helper text for disabled reasons (components.md C-BUTTON 'disabled (with reason text)').

### Steps

- web-profile-23: Read design/web/cinema.dc.html W-PROFILE-05.desktop, diary-stats W-DIARY-03 and W-PROFILE-01.not-matched notes.

### Evidence

![UI-143 evidence 1: design-W-PROFILE-05-0.png](img/UI-143-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

- `design/web/cinema.dc.html`
- `design/web/diary-stats.dc.html`

### Fix

Update the design frames before implementing code-profile-05/09/14: same-tab stats route, a persistent ⋯ under `@media (pointer: coarse)`, inline helper text under the disabled Message.

---

<a id="ui-161"></a>

## UI-161 · medium · Themed lobby motion (W-PROFILE-06) is not built: no 'house lights' entry, no shelf motion, no 'Coming soon' label on unreleased watchlist films

- **Area:** profile · **Owner:** `cigdemahmet27` (with akifdundar) · **Platform:** both · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-PROFILE-06, M-PROFILE-02, W-PROFILE-05
- **Viewports:** 1600x1000, phone 390, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks gap-cov-03

### Observed

Opening a cinema runs no animation (document.getAnimations() = 0); favorites, shelves and posters appear statically. An unreleased film on the watchlist (The Lantern Keeper, 26 Dec 2026) looks exactly like a released one, with no 'SOON' / 'Coming soon, 26 Dec' label, and its tile caption is cut to 'The Lantern Keeper · 2…'. The app is the same.

Seen by walkers:

- gap-cov-03 (pass 2; both; 1600x1000, phone 390): Themed lobby motion (W-PROFILE-06) is not built: no 'house lights' entry, no shelf motion, no 'Coming soon' label on unreleased watchlist films

Native check (Android 15 emulator): reproduced. The Lantern Keeper (26 Dec 2026) on the Watchlist tab shows 'The Lantern Keeper · 2026' with no 'Coming soon' label; no entry or shelf motion.

### Expected

W-PROFILE-06 .entering-a-cinema (lights dim, the four favorites light up in ≤600 ms, once per visit), .shelves (posters slide in as a shelf scrolls into view, hover/focus lift) and .coming-soon-labels (a 'SOON' label with the date on unreleased watchlist films, read out as 'Coming soon, 12 Dec'), each with a reduced-motion variant (FR-07.9).

### Steps

- gap-cov-03: Log in as demo21, add The Lantern Keeper (Coming soon) to the watchlist, open /u/demo21?tab=watchlist at 1600. Also open any cinema and watch the favorites and shelves.

### Evidence

![UI-161 evidence 1: watchlist-1600-unreleased.png](img/UI-161-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Not built: neither apps/web/src/features/profile nor apps/mobile/lib/features/profile uses Motion, IntersectionObserver or a coming-soon label (the pass-1 report lists W-PROFILE-06 under 'Screens not built' but had no finding for it). The label also needs data the API lacks: `ProfileFilmCard` (crates/profile/src/http.rs:602) has only id, title, poster_path and release_year, no release date (same gap as UI-044 for FilmInfoDto).

- `crates/profile/src/http.rs:602`
- `apps/web/src/features/profile/CinemaPage.tsx:16`
- `apps/mobile/lib/features/profile/cinema_screen.dart:142`

### Fix

First the Coming soon label: add the release date (or an `upcoming` flag with the date) to the watchlist card from catalog (contract change, catalog owner review), and render the label on both platforms. Then add the entry and shelf motion with Motion on the web and implicit animations in Flutter, both honouring prefers-reduced-motion / MediaQuery.disableAnimations.

Co-owners to involve: akifdundar.

---

<a id="ui-172"></a>

## UI-172 · low · App profile photo: a damaged JPEG is refused with 'Use a JPEG, PNG or WebP image.'

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** mobile · **Kind:** error · **Verdict:** CONFIRMED
- **Screens:** M-PROFILE-03
- **Viewports:** phone 390
- **Sources:** walks gap-cov-12

### Observed

Picking a damaged JPEG (valid header, random body) passes the app's header check and uploads. The server answers 422 and the toast says 'Use a JPEG, PNG or WebP image.', though the file is a JPEG. The web shows 'Couldn't read this image. Use a JPEG, PNG or WebP image.' for the same case (its crop step fails first).

Seen by walkers:

- gap-cov-12 (pass 2; mobile; phone 390): App profile photo: a damaged JPEG is refused with 'Use a JPEG, PNG or WebP image.'

Native check (Android 15 emulator): could not be checked. No images on the emulator and none pushed (see UI-140).

### Expected

M-PROFILE-03 error texts tell a broken file from a wrong type, e.g. 'Couldn't read this image. Use a JPEG, PNG or WebP image.' as on the web.

### Steps

- gap-cov-12: demo21 in the app: Profile → tap the photo → Choose from library → pick a corrupt .jpg.

### Evidence

![UI-172 evidence 1: photo-broken-0.png](img/UI-172-1.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

`photoProblem` checks only the magic bytes (apps/mobile/lib/features/profile/photo_editor.dart:55-66); the server's `check_photo` refuses an undecodable file with the type message (crates/profile/src/domain/photo.rs:59), and the app shows the server text (photo_editor.dart:155-160).

- `crates/profile/src/domain/photo.rs:59`
- `apps/mobile/lib/features/profile/photo_editor.dart:155`

### Fix

Give the server a separate message for a file whose type is right but cannot be read ('Couldn't read this image. Use a JPEG, PNG or WebP image.', matching the web), add it to copy.md, and add a domain test.

---

<a id="ui-173"></a>

## UI-173 · low · 'Name and bio' pre-fills the username as display name, so a bio-only edit stores it (and it goes stale after a username change); the app editor is a short sheet

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-PROFILE-04, W-PROFILE-03
- **Viewports:** phone 390, smallphone 360, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks gap-cov-14

### Observed

For a user who never set a name, the app's Edit name and bio sheet pre-fills Display name with the username ('demo21'), and Save requires a name, so saving only a bio stores the username as the display name (demo21 and demo23 now have display_name 'demo21'/'demo23'). The web AboutDialog does the same. After a later username change the cinema would keep showing the old username as the name. The app editor is a bottom sheet with the bottom nav live under it and no '`username` – Change username in Account settings' row; 'Discard changes?' on Cancel works.

Seen by walkers:

- gap-cov-14 (pass 2; both; phone 390, smallphone 360): 'Name and bio' pre-fills the username as display name, so a bio-only edit stores it (and it goes stale after a username change); the app editor is a short sheet

Native check (Android 15 emulator): reproduced. The pencil next to the name opens a short 'Name and bio' sheet with 'demo23' (the username) already in the name field (6/50).

### Expected

M-PROFILE-04: a full-screen editor with Save in the app bar, counters and the `username` row. An unset display name stays unset (username shown only as a hint); the API should accept clearing it.

### Steps

- gap-cov-14: demo21 (no display name): Profile → pencil next to the name → change only the bio → Save. Same on web via 'Edit name and bio'.

### Evidence

![UI-173 evidence 1: edit-about.png](img/UI-173-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The callers pass `displayName ?? username` as the initial name (apps/mobile/lib/features/profile/cinema_screen.dart:292; apps/web/src/features/profile/CinemaPage.tsx:91, 195), the editors require a name of 1–50 characters (about_editor.dart:82-85), and `AboutRequest.display_name` is a required String (crates/profile/src/http.rs:502-504), so there is no way to keep it unset.

- `apps/mobile/lib/features/profile/cinema_screen.dart:292`
- `apps/web/src/features/profile/CinemaPage.tsx:91`
- `crates/profile/src/http.rs:504`

### Fix

Pass the stored display name (possibly null) to both editors and show the username as placeholder; make `display_name` optional in AboutRequest (blank = none, contract change). Build the M-PROFILE-04 full-screen editor with the username row.

---

<a id="ui-184"></a>

## UI-184 · medium · System Back silently throws away half-filled forms, including a review typed in 'Log a film'

- **Area:** profile · **Owner:** `cigdemahmet27` (with itu-itis23-ciftcia22, tahacali) · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-DIARY-01, M-EVENT-01, M-NIGHT-02, M-CHAT-04
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-09

### Observed

Log a film: type a review → Back (keyboard closes) → Back: the screen closes and the review is lost. New Film Event (venue and festival link filled), New Movie Night and New room behave the same: no confirmation. copy.md defines 'Discard this review?' (Keep writing / Discard), but only review_editor_screen.dart implements it with PopScope; log_film_screen, create_event_screen, create_night_screen and create_room_screen have none.

Seen by walkers:

- native1-09 (native; Pixel 7 Android 15): System back silently throws away half-filled forms, including a review typed in 'Log a film'

### Expected

With unsaved input, Back (system or ×) asks before discarding: at least for reviews (M-DIARY-02 copy 'Discard this review?'), preferably for the create forms. The design has no discard state for M-EVENT-01, M-NIGHT-02 or M-CHAT-04: a design gap too (web counterpart UI-074).

### Steps

- native1-09: (1) Log a film: type a review → system Back → system Back. (2) New Film Event: fill venue and festival link → Back → Back. (3) New room: type a name → Back.

### Evidence

![UI-184 evidence 1: 53-log-review-kb.png](img/UI-184-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Only the review editor guards its route with PopScope.

- `apps/mobile/lib/features/diary/log_film_screen.dart:41`
- `apps/mobile/lib/features/diary/review_editor_screen.dart:128`
- `apps/mobile/lib/features/screenings/create_event_screen.dart`
- `apps/mobile/lib/features/screenings/create_night_screen.dart`
- `apps/mobile/lib/features/chat/create_room_screen.dart`

### Fix

Extract the review editor's PopScope + confirm into a shared DiscardGuard(dirty: …) and use it in Log a film (review text or rating changed), New Film Event, New Movie Night and New room. Add the discard confirmation to the design and copy.md for the create forms. Widget tests: dirty form + handlePopRoute() → dialog.

Co-owners to involve: itu-itis23-ciftcia22, tahacali.

---

<a id="ui-194"></a>

## UI-194 · low · Rating input is ten 24 dp half-star buttons in one size everywhere, not the designed adjustable control with a large log-sheet variant

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** mobile · **Kind:** a11y · **Verdict:** CONFIRMED
- **Screens:** M-FILM-01, M-DIARY-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-07

### Observed

The rating row on the film page and in Log a film has 10 half-star buttons, each 63 px (24 dp) wide and 126 px (48 dp) tall at 420 dpi, so 3.5 and 4 sit 24 dp apart. TalkBack meets ten separate '0.5 stars' … '5 stars' buttons.

Code: StarRating (star_rating.dart:33-80) builds every star as two GestureDetectors of SolarisSize.touchMin / 2 × touchMin with one icon size for all uses. design/components.md C-RATING-INPUT asks for sizes 'inline (film page), large (log sheet), quick rate' and the semantics 'slider, "4.5 stars, adjustable"'. 24 × 48 dp meets WCAG 2.5.8's 24 px minimum, so this is a design deviation and a mis-tap risk, not a WCAG failure (the walker's 2.5.8 claim is corrected here); UI-134 had deferred the half-star size to the diary rating control.

Seen by walkers:

- native2-07 (native; Pixel 7 Android 15): Half-star rating targets are 24 dp wide

### Expected

C-RATING-INPUT: one adjustable slider in semantics ('4.5 stars, adjustable', increase/decrease by ½), a large variant in the log sheet, drag to set.

### Steps

- native2-07: Open any film (Moonlight); uiautomator dump: buttons '0.5 stars' to '5 stars' at [225..855] x [1454,1580].

### Evidence

![UI-194 evidence 1: 30-film-moonlight.png](img/UI-194-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The control was built as ten tap targets without the component's size variants or slider semantics.

- `apps/mobile/lib/features/diary/star_rating.dart:33`
- `apps/mobile/lib/features/diary/star_rating.dart:46`
- `design/components.md:24`

### Fix

Give StarRating a size parameter (inline 36 dp stars, large 48–56 dp in Log a film), handle taps and horizontal drags on the whole row (x → nearest ½), and expose one Semantics(slider: true, value: '4.5 stars', onIncrease/onDecrease). Keep the per-half TestIds on invisible children or switch the tests to the semantics actions.

---

<a id="ui-197"></a>

## UI-197 · low · Film page says 'The rating above is your current one. Each diary entry keeps the rating you gave that time.' even under 'Not rated' with no entries

- **Area:** profile · **Owner:** `cigdemahmet27` · **Platform:** mobile · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** M-FILM-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-10

### Observed

The explanation appears on every film page, including films the user never rated or logged ('Not rated') and unreleased films; there it refers to a rating and diary entries that do not exist.

Code: film_diary.dart:99-105 renders the Text unconditionally below FilmActions.

Seen by walkers:

- native2-10 (native; Pixel 7 Android 15): Film page says 'The rating above is your current one. Each diary entry keeps the rating you gave that time.' under 'Not rated'

### Expected

Show it only when the user has a rating and at least one diary entry for the film (copy.md M-FILM-01 Info row).

### Steps

- native2-10: As demo23 open Moonlight or The Lantern Keeper before rating.

### Evidence

![UI-197 evidence 1: 30-film-moonlight.png](img/UI-197-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

No condition on the line.

- `apps/mobile/lib/features/diary/film_diary.dart:99`
- `design/copy.md:126`

### Fix

Render it only when FilmActions reports a rating and the diary has ≥1 entry for the film (expose both from the actions' state or FilmDiaryScope). See also UI-056 (compact action row).

---

<a id="ui-198"></a>

## UI-198 · low · Film page Reviews section is inset twice as far as the rest of the page

- **Area:** profile · **Owner:** `cigdemahmet27` (with akifdundar) · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-FILM-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-12

### Observed

The 'Reviews' heading, the SOLARIS AVERAGE card and review rows start at x = 84 px; the poster, buttons, info card and 'People who liked this also liked' start at x = 42 px.

Code: FilmDiaryReviews is placed inside the film page's padded column (film_screen.dart:266-268, s4 sides), and FilmReviews adds its own s4 padding/margin (film_reviews.dart:143, 203, 241).

Seen by walkers:

- native2-12 (native; Pixel 7 Android 15): Film page Reviews section is inset twice as far as the rest of the page

### Expected

One page margin (space-4) for every section.

### Steps

- native2-12: Open Moonlight and scroll to Reviews.

### Evidence

![UI-198 evidence 1: 31-film-moonlight-2.png](img/UI-198-1.webp)

### Cause

Double horizontal padding.

- `apps/mobile/lib/features/diary/film_reviews.dart:143`
- `apps/mobile/lib/features/diary/film_reviews.dart:241`
- `apps/mobile/lib/features/catalog/film_screen.dart:268`

### Fix

Drop the horizontal part of FilmReviews' own paddings (it is only used inside the padded film page), or move FilmDiaryReviews out of the padded column.

Co-owners to involve: akifdundar.
