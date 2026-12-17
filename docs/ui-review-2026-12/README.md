# Solaris UI/UX review, December 2026: consolidated findings

> Reviewed code: `develop` 7c3dcd3d, which is the same application code as `main` 160fb382 (the two differ only in documents and `.prettierignore`). The review ran on a local stack with the seed data (web production build, the Flutter app built for the web, and the debug APK on an Android 15 emulator); staging was used anonymously. Screenshots: up to three per critical or high finding and one per other finding are in `img/`; the rest stay with the local review files. Findings by area: [admin](findings-admin.md), [discovery](findings-discovery.md), [identity](findings-identity.md), [mobile-shell](findings-mobile-shell.md), [profile](findings-profile.md), [screenings](findings-screenings.md), [social](findings-social.md).

Read-only review of the web app (`http://localhost:56580`, production build of develop 7c3dcd3d), the Flutter app (web build, `http://localhost:56581`) and, anonymously, staging. 8 walkers (web and mobile by area) and 5 code reviewers (identity, discovery, profile, social, screenings). Every walk finding was checked by a code reviewer; repeats of one cause are merged here. Machine-readable list: `ui-findings.json`.

**197 findings** after merging 199 walk findings and 172 code-review findings (pass 1: 155), then 34 findings of two pass-2 gap walkers (scenarios across accounts, and coverage gaps): 21 new (UI-156 to UI-176), 13 merged into 13 pass-1 findings, none dropped whole (7 sub-claims dropped, see Dropped).

**Native pass (2026-12-15):** two walkers drove the real debug APK on an Android 15 emulator (Pixel 7, 1080x2400, 420 dpi) against the same local API. Their 26 new findings were checked against the code: 22 became new entries (UI-177 to UI-198: 2 high, 9 medium, 11 low), 2 were merged into existing entries (UI-054, UI-148), none were dropped whole; 3 of their sub-claims (the debug cold-start time, Google's add-account flow, a WCAG 2.5.8 claim) and one not-covered note were dropped (see Dropped). They also gave 107 verdicts on 95 existing entries (67 reproduced, 13 partly, 1 not reproduced, 14 could not be checked), recorded in each entry (field `native`, and a 'Native check' line). UI-068 turned out to be a Flutter-web artefact and moved to Dropped; UI-065, UI-090, UI-114 and UI-134 were narrowed. No severity was changed: every reproduced entry kept the impact it was rated for (UI-085 looks worse natively but voting still works). Pass-2 files are kept as `ui-findings.pass2.json` and `ui-review-report.pass2.md`.

## Summary counts

| severity | count |
| -------- | ----- |
| critical | 4     |
| high     | 34    |
| medium   | 82    |
| low      | 77    |

| area         | critical | high | medium | low | total |
| ------------ | -------- | ---- | ------ | --- | ----- |
| admin        | 0        | 2    | 4      | 6   | 12    |
| discovery    | 2        | 7    | 17     | 13  | 39    |
| identity     | 1        | 3    | 15     | 19  | 38    |
| mobile-shell | 0        | 1    | 3      | 4   | 8     |
| profile      | 1        | 4    | 10     | 13  | 28    |
| screenings   | 0        | 7    | 12     | 7   | 26    |
| social       | 0        | 10   | 21     | 15  | 46    |

| platform | count |
| -------- | ----- |
| both     | 64    |
| mobile   | 53    |
| web      | 80    |

| kind            | count |
| --------------- | ----- |
| a11y            | 10    |
| copy            | 15    |
| design-gap      | 39    |
| design-ux       | 11    |
| error           | 5     |
| function        | 32    |
| missing-feature | 14    |
| ux              | 44    |
| visual          | 27    |

| owner (primary)      | count |
| -------------------- | ----- |
| Ysk18                | 16    |
| akifdundar           | 25    |
| cigdemahmet27        | 42    |
| eemreyazc            | 44    |
| itu-itis23-ciftcia22 | 40    |
| tahacali             | 30    |

Verdict: CONFIRMED = seen in a walk and confirmed in code, or a code defect proven by reading; PLAUSIBLE = found in code only and not reproduced.

CONFIRMED 186, PLAUSIBLE 11.

Pass 2 alone: 21 new findings (6 medium, 15 low), all CONFIRMED (seen by a gap walker and the cause found in code).

Native pass alone: 22 new findings (2 high, 9 medium, 11 low), all CONFIRMED (seen on the emulator and the cause found in code). Native verdicts on existing entries: 67 reproduced, 13 partly, 1 not reproduced (UI-114, its Back part is web-only), 14 could not be checked.

## Top 15 problems in plain words

1. **UI-001**: On phones (390/360 px) the web app's header does not fit, so every page scrolls sideways and the account menu, bell, search and Log in are off-screen; dialogs open cut off. The web is effectively unusable on a phone.
2. **UI-002**: Clicking or tapping a film on Home does nothing on web or mobile (For you, Popular, 'People who liked X').
3. **UI-004**: Clicking a film anywhere on a profile (cinema, diary, reviews, lists, watchlist, stats, favourites) does nothing on web or mobile.
4. **UI-022**: Films and people on Movie Night / Film Event screens are not links either; UI-029/UI-030 are the same gap in twins, chat and notifications. One shared poster-link and user-link component fixes all of them.
5. **UI-003**: In the mobile app you cannot block or report someone from their cinema, a review or a list; the screens exist but nothing opens them.
6. **UI-008**: The web does not use the design system at all: no design fonts, approximate colours copied per area, emoji icons. Every web screen looks generic and differs from design/ and from the app.
7. **UI-007**: The web navigation is a temporary top bar: no Home/Profile items, no active page, no sidebar; Profile is hidden in the `username` menu and moderators have no way to reach Moderation (UI-005).
8. **UI-009**: Home greets every user with a developer status line 'API: ok (database: ok)' and is missing most designed sections (greeting, Movie Nights, match requests, twins, Coming Soon; UI-010).
9. **UI-021**: Movie Night and Film Event cards inside a room are blank 'Movie Night · Open' tiles: no title, film, time or state, so plans are invisible in the chat.
10. **UI-028**: In the app, the first 'Message' to a new match always fails (the client rejects the server's 201 answer). Reproduced on the real Android app by both native walkers.
11. **UI-178**: In the app, a dropped connection goes unnoticed: no offline or 'Reconnecting…' line, and messages sent meanwhile are silently missing from the open chat until the app is reopened.
12. **UI-031**: In the app, Movie Night and Film Event notifications open nothing and match notifications open the wrong tab.
13. **UI-011**: The Region setting does nothing: film pages always show Turkey's streaming services.
14. **UI-017**: A visited cinema shows no match score and has no 'Send match request' or 'Message' button; UI-019: your own cinema is a plain header + tabs instead of the designed lobby.
15. **UI-177**: The Android app still launches as the Flutter template: white screen with the Flutter logo, the Flutter launcher icon (also in Google's account chooser), then a bare 'SOLARIS' text screen. It is the first thing the demo audience sees.

The single biggest UX theme: **nothing is linked**. Films and people are shown as pictures and text across Home, profiles, social, screenings and notifications on both platforms (UI-002, UI-004, UI-022, UI-029, UI-030, UI-031, UI-021). Fixing it once with shared `FilmPosterLink`/`UserLink` (web) and `FilmPosterButton`/`UserChip` (app) components removes most dead ends.

**Pass 2 and the Top 15:** no pass-2 finding outranks these 15 (pass 2 found no new critical or high). Two medium ones matter for the final demo: **UI-159** (on a shared campus or classroom network, about 30 page loads a minute from one address make the web app silently show everyone as logged out) and **UI-156/UI-157** (after a decline, the Requests tab and the bell keep stale match requests, even after the pair matches). Pass 2 also confirmed UI-001 on the report dialog and UI-014 with a real 1-day suspension.

**Native pass and the Top 15:** UI-178 (chat silently missing messages after a network drop) and UI-177 (the app launches as the Flutter template) enter at 11 and 15; UI-032 (shared links dead-end for signed-out visitors) and UI-014 (suspended users get no reason or end date; reproduced natively) move just below the list, unchanged in severity. Two native mediums matter for the demo: **UI-179** (one Android Back on the Search, Rooms or Profile tab closes the app) and **UI-180** (the keyboard squeezes Log in and Create account; in landscape the forms overflow). The native walkers reproduced every critical and high entry they could reach (UI-002, UI-011, UI-027 only partly), so none of the Top 15 was a Flutter-web artefact.

## Screens not built (per platform)

- web: W-SYSTEM-03 (Offline) - no offline state or banner anywhere in apps/web _(source: identity)_
- web: W-ACCOUNT-03 (Passkeys) - not built by decision (ADR 0032) _(source: identity)_
- mobile: none missing in identity groups (M-AUTH-05 is Google's own account picker; M-PRIVACY-02 exists but is a placeholder, see code-identity-07) _(source: identity)_
- web: W-LISTS-01 (Add to list dialog) _(source: profile)_
- web and mobile: W-PROFILE-06 (themed lobby motion spec, no motion in CinemaPage or the app; now UI-161) _(source: profile, pass 2)_
- web: W-PROFILE-04 as its own page (only a tab) _(source: profile)_
- web: W-STATS-01 as its own page (only a cinema tab) _(source: profile)_
- mobile: M-LISTS-01 (Add to list sheet) _(source: profile)_
- mobile: M-DIARY-05 (Watchlist screen) _(source: profile)_
- mobile: M-DIARY-03 .entry-detail (only the edit form exists) _(source: profile)_
- M-VERIFIED-05 (mobile: blue tick sheet; not in app/screen_ids.dart, no widget) _(source: social)_
- mobile: M-NIGHT-06 (Countdown) - not built, no ScreenId _(source: screenings)_
- mobile: M-NIGHT-07 (Live night) - not built, no ScreenId _(source: screenings)_
- mobile: M-NIGHT-08 (Movie Night card) - only a generic stub ListTile in chat/room_screen.dart, no screenings card _(source: screenings)_
- mobile: M-EVENT-03 (Film Event card) - only a generic stub ListTile in chat/room_screen.dart _(source: screenings)_
- web: W-NIGHT-01 (Movie Night cards) - only a stub 'Movie Night · Open' link in chat/Timeline.tsx _(source: screenings)_
- web: W-EVENT-03 (Film Event cards) - only a stub 'Film Event · Open' link in chat/Timeline.tsx _(source: screenings)_
- web: W-NIGHT-02 (New… menu) - built as a full 'Plans' page instead of the dialog, so the screen exists in a different form _(source: screenings)_
- web: W-SYSTEM-05 designed shell (sidebar, phone top bar + bottom tab bar) - only an interim top bar exists (UI-001, UI-007) _(source: consolidated)_
- web: W-NIGHT-04 voting stage - voting is inline per row (UI-024) _(source: consolidated)_
- mobile: M-SAFETY-01 / M-SAFETY-02 block and report sheets exist but are not reachable from a cinema, review or list _(source: consolidated)_
- mobile: M-PRIVACY-02 exists only as a placeholder _(source: consolidated)_
- mobile: M-SETTINGS-01 has no About section (Terms, Privacy, TMDB attribution) _(source: consolidated)_
- admin and moderation screens are web-only by design (no M-ADMIN / M-MOD IDs) _(source: consolidated)_
- mobile: M-SYSTEM-02 .splash only as a Flutter text screen; no native splash and no app icon from design/ (Flutter template, UI-177) _(source: native pass)_
- mobile: M-CHAT-10 .offline state not built (only .reconnecting and .back-online, UI-178) _(source: native pass)_

## Coverage and what could not be tested

### web-identity

**Covered:**

- W-AUTH-01 (landing, guest): desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360
- W-AUTH-02 (log in + states wrong e-mail/password, e-mail not verified + resend, too many attempts, empty submit, keyboard order): desktop, laptop, tablet, phone, smallphone
- W-AUTH-03 (create account + field errors, taken username, weak password, success): desktop, laptop, tablet, phone, smallphone
- W-AUTH-04 (check inbox verify + .reset, resend countdown): desktop, phone
- W-AUTH-05 (forgot password, empty/invalid, sent): desktop, laptop, tablet, phone, smallphone
- W-AUTH-06 (welcome/username, reached directly as demo01): desktop, laptop, tablet, phone, smallphone
- W-AUTH-07 (verify-email: verified, used/expired, no token, send-new-link form): desktop, phone
- W-AUTH-08 (reset-password: form, short error, done, reused link before and after submit): desktop, phone
- W-AUTH-09 (suspended, gizem read-only): desktop, phone
- W-ACCOUNT-01 (account page, change username incl. taken, log out, log out everywhere, delete with wrong and right password on own test account, user menu): desktop, laptop, tablet, phone, smallphone
- W-ACCOUNT-02 (change password: wrong current, success on own test account): desktop, phone
- W-PRIVACY-01 (levels, limited-by-profile, keyboard arrows, toast; reverted): desktop, laptop, tablet, phone, smallphone
- W-SAFETY-01 (empty, list, unblock dialog, toast): desktop, laptop, tablet, phone, smallphone
- W-SAFETY-02 (block dialog from report thanks on /u/demo02): desktop
- W-SAFETY-03 (report user: no reason error, sent, thanks + also block): desktop
- W-SETTINGS-01 (region change + toast; reverted): desktop, laptop, tablet, phone, smallphone
- W-SYSTEM-01 (404 guest and logged in, /admin as non-admin): desktop, laptop, tablet, phone, smallphone
- W-SYSTEM-02/03 (offline behaviour of settings and home): desktop
- W-SYSTEM-05 (shell, guest and logged in, header nav, user menu keyboard): all five viewports
- Main flows: Sign up with e-mail (web: register → check inbox → mail → verify → log in → home), Forgot password (log in → forgot → mail → reset → log in), Unblock (settings → blocked users), Block/report from a cinema (W-PROFILE-01 → W-SAFETY-03 → W-SAFETY-02)
- Session flows: logout in another tab, log out everywhere, password change ending another device, account deletion (own test account)
- Staging (anonymous, one visit): /login desktop

**Not covered (and why):**

- W-ACCOUNT-03 passkeys: not built (ADR 0032)
- W-AUTH-02.google-failed, W-AUTH-06 after a real Google sign-up, Google connect/disconnect in W-ACCOUNT-01, W-ACCOUNT-01.google-only-no-passkeys: Google sign-in cannot be completed locally (and it is broken on staging, see web-identity-04)
- W-AUTH-02.loading: too short to capture reliably
- W-SYSTEM-04 admin gate: needs an Admin account, which is not assigned to me (W-SYSTEM-04 not walked); non-admin /admin checked
- W-SAFETY-02.block-from-the-pane and W-SAFETY-03.report-review/report-message/report-phone: they open from chat, review and phone surfaces owned by other walkers; only report user + block from a cinema walked
- W-AUTH-09.while-using-the-app-phone: needs suspending an account mid-session; suspending is not allowed for my accounts
- W-SYSTEM-02 generic error page: could not trigger a route render error without changing code (only checked in source)
- EMAIL (E-01..E-05): only the verify and reset mail texts were read in Mailpit as a reference, not reviewed against design/email

### web-discovery

**Covered:**

- W-HOME-01 (ada, demo03) at desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360; logged-out landing W-AUTH-01 at all five sizes
- W-SEARCH-01 search dropdown (ada at desktop: empty focus, typing, results, keyboard highlight, no results, Enter to results; phone 390: reachability)
- W-SEARCH-02 search results and browse (ada and logged-out at all five sizes; filters: genre, years valid, reversed and out of range, director/actor picker, Clear filters, Load more, Back)
- W-FILM-01 film page: Inception 27205 (ada, demo03, logged-out at all five sizes), In the Mood for Love 843 (ada at laptop, logged film), upcoming 9100001 and 9100003 (logged-out and demo03, Log dialog opened and saved), not found /film/99999999 and /film/abc
- W-PERSON-01 person page: Christopher Nolan 525 (ada and logged-out at all five sizes), /person/99999999 not found
- W-SOON-01 Coming Soon (ada, demo03, logged-out at all five sizes): wall, list view, bookmark toggle (demo03) and guest bookmark, empty genre (Western), card to film page
- W-SETTINGS-01 region (demo03 at desktop: set DE, checked the film page, reset to TR)
- Main flow 'Search -> person -> film -> where to watch -> region (web)' end to end at desktop; at phone it stops at step 1
- Staging, anonymous, 3 pages at laptop: /film/27205, /person/525, /coming-soon (to separate local data gaps from app bugs)
- Design artboards captured: W-HOME-01 (6), W-SEARCH-01 (4), W-SEARCH-02 (5), W-FILM-01 (5), W-PERSON-01 (3), W-SOON-01 (5), W-SETTINGS-01 (3), W-SYSTEM-05 (6) in walk/web-discovery/design/

**Not covered (and why):**

- W-HOME-01 ticket cards and .day-of-the-event: none of my accounts (ada, demo03) holds a Film Event ticket, and joining an event as another account is outside my assignment. I read the code only: ticket cards link to /film-events/:id.
- Main flow 'Film Event (web)' up to its last step W-HOME-01: it needs a room and an event owned by another account, so I did not walk it.
- W-FILM-01 reviews list, report-review and spoiler states: the seed has no written reviews, so every film shows 'No reviews yet'.
- W-FILM-01 backdrops, posters, cast photos, overviews and platforms: missing locally because there is no TMDB token. I checked them on staging anonymously instead.
- W-SOON-01 .loading-more: locally there are only 3 upcoming films (no second page). The Load more button was seen on staging only.
- W-SEARCH-02 .error from a real network failure: I could not stop the API (not allowed). The error state was reached through a 422 instead (finding 08).
- Data I changed: demo03 now has a diary entry for 'Harbour of Echoes' (9100003) dated 2026-12-15 (evidence for finding 11). I left it so it can be checked. demo03's region was set to DE and then back to TR. The Paper Comets watchlist bookmark was added and then removed.

### mobile-identity-profile

**Covered:**

- M-AUTH-01 (phone 390, smallphone 360, tablet 820)
- M-AUTH-02 incl. .errors, taken, weak password (phone, smallphone, tablet)
- M-AUTH-03 (phone) and .reset (phone)
- M-AUTH-04 incl. empty submit, .wrong-e-mail-or-password, .e-mail-not-verified (phone)
- M-AUTH-07 forgot password → M-AUTH-03.reset (phone)
- M-AUTH-08 suspended (gizem, phone)
- Main flow Sign up with e-mail end to end: register → Mailpit verify (web page) → log in → M-HOME-01 first time (phone)
- M-HOME-01 first time and For you (phone, smallphone, tablet), poster taps
- M-PROFILE-02 my cinema: first time, populated, all four tabs, edit name/bio incl. discard, photo sheet (wrong format and PNG), year in film handoff (phone; smallphone and tablet for the main view)
- M-PROFILE-05 favourites picker: add 2, save, tap favourite (phone)
- M-PROFILE-01 visited cinema: ada (link), demo12 (from a review author), hidden diary, watchlist, lists (phone)
- M-DIARY-04 diary: month picker, delete dialog, delete, end of list (phone, smallphone, tablet)
- M-DIARY-01 log sheet: empty save, film search, date picker, save; log from M-FILM-01 (phone)
- M-DIARY-02 review editor: discard dialog, save (phone)
- M-DIARY-03 edit entry (phone)
- M-LISTS-02/03/04: new list, add film, edit, delete, owner link, visited list as another user (phone)
- M-SETTINGS-01 (phone, smallphone, tablet)
- M-ACCOUNT-01 (phone, smallphone, tablet), M-ACCOUNT-02 taken and saved, M-ACCOUNT-03 wrong current, weak and success, delete-account sheet (opened, not confirmed), log out of all devices (confirmed) (phone)
- M-SETTINGS-02 region (phone)
- M-PRIVACY-01 incl. saving and diary private (phone, smallphone, tablet), M-PRIVACY-02 visitor and match preview (phone)
- M-SAFETY-03 blocked users: list, unblock confirmation, unblocked, empty (phone)
- M-SYSTEM-01 not found for an unknown user and an unknown list (phone)
- Tap target check with flutterNodes on M-PROFILE-02, M-DIARY-04, M-PRIVACY-01: no target under 44 px apart from rows clipped at the viewport edge

**Not covered (and why):**

- M-AUTH-05, M-AUTH-06, M-ACCOUNT-04, M-AUTH-01 Google states, Connected accounts row: Google sign-in cannot work in this web build
- M-SAFETY-01 block sheet and M-SAFETY-02 report sheet: not reachable from my area's screens (see findings 02 and 03); the blocked user used for the unblock walk was created through the API
- M-AUTH-04 .too-many-attempts, .network-error, .session-expired; M-PROFILE-03 .too-large and .upload-failed; M-PROFILE-04 .filter-refusal and .save-failed; M-DIARY-02 content-filter and near-limit; M-PRIVACY-01 .save-failed: these need fault injection or abusive input and were not forced
- Delete account was opened but not confirmed (kept mip.walker1 for re-runs)
- M-SYSTEM-02 launch screen: the Flutter web build shows a white page while loading, which is not representative of the native splash, so not judged
- M-VERIFIED-01 and later: only the entry row on Account was seen (another owner's area)
- Live updates and WebSocket badges: not testable in this build
- Staging: not used; the local gaps (no posters, film details 'can't be loaded') are environment-only per README and not reported
- EMAIL screens: reference only (one verification mail was opened through Mailpit)

### mobile-discovery-social

**Covered:**

- M-HOME-01 (phone 390, smallphone 360, tablet 820; demo14 and demo15)
- M-SEARCH-02 on-open / results / people / no results / network error / filter chips (phone; results at 360 and 820)
- M-SEARCH-01 filters + director picker (phone, smallphone, tablet)
- M-PERSON-01 (phone, smallphone)
- M-FILM-01 basic / upcoming / no details (phone, smallphone, tablet)
- M-SOON-01 wall / bookmark toggle / empty genre / film tap (phone, smallphone, tablet)
- M-TWINS-02 twins / requests / matches / matched moment (phone, smallphone, tablet)
- M-TWINS-01 twin detail sheet (phone)
- M-NOTIF-01 list / tap / mark all read (phone, smallphone)
- M-VERIFIED-02, M-VERIFIED-03 (empty, invalid link, valid send), M-VERIFIED-04 pending, account entry row (phone)
- M-CHAT-01 rooms / messages / empty states (phone, smallphone)
- M-CHAT-02 discover, M-CHAT-03 preview (phone)
- M-CHAT-04 create private, public refusal, empty name (phone)
- M-CHAT-05 invite codes, M-CHAT-06 invalid and valid code (phone)
- M-CHAT-07 room info, M-CHAT-08 members + action sheet (phone)
- M-CHAT-10 room: send, spoiler tag, long-press own and other's message (phone, smallphone)
- M-CHAT-09 private conversation + More menu (phone)
- Main flow 'Film twin → message' end to end (failure at step 3/4, see -03/-04/-05)
- Main flow 'Get verified' end to end
- Main flow 'Search → person → film' (mobile variant) end to end
- Brief: M-PROFILE-01 visited cinema, M-PROFILE-02 shelf tap

**Not covered (and why):**

- M-NOTIF-02 in-app banner: live updates (WebSocket via dart:io) don't work in this web build, so it can't be tested
- M-CHAT-10 .offline/.reconnecting/.back-online and live message arrival: needs live updates (not testable); I checked messages by reopening the room
- M-VERIFIED-04 approved / not-approved / tick-removed and M-NOTIF-01.notification-approved: need an admin decision on a non-assigned account; not done
- M-VERIFIED-05 blue tick sheet: not built (no screen ID or code), so not walked
- M-CHAT-03.room-full, M-CHAT-07 owner-leaving / last-member-leaving, M-CHAT-08 remove confirmation / removed users with entries: not done, to keep data changes small (I didn't remove or leave)
- M-TWINS-02 decline / withdraw confirmations: the only request was accepted; I didn't send requests to accounts other than mine (other twins are other users)
- M-SEARCH-02.typing-loading: the local API answers too fast to capture
- M-FILM-01 where-to-watch / region / reviews with content: no TMDB data and no seed reviews locally
- Staging: the mobile app isn't deployed there; I didn't use staging

### web-profile

**Covered:**

- W-PROFILE-05 own cinema (baran): desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360
- W-PROFILE-04 Watched shelf: desktop, laptop, tablet, phone, smallphone
- W-DIARY-03 Diary tab + edit/delete dialogs: desktop, phone
- W-DIARY-04 Watchlist tab: desktop, phone
- W-DIARY-01 Log dialog (no film, no results, results, filled, saved): desktop
- W-DIARY-02 Review editor (open, Escape, spoiler, save): desktop
- W-PROFILE-03 Favorites picker (empty, picking, all four full): desktop, phone (open)
- W-PROFILE-02 Profile photo: crop dialog opened with a PNG (desktop)
- W-PROFILE-05 Name and bio dialog + discard confirmation: desktop, phone
- W-LISTS-02 Lists tab (empty, new list dialog, list cards): desktop, phone
- W-LISTS-03 List detail own (empty, 3 films, reorder, remove controls) and visited (demo04): desktop, tablet, phone, smallphone
- W-LISTS-04 Edit list / Delete list dialogs, Add films dialog: desktop
- W-STATS-01 Stats tab (2026, empty 2019, invalid year): desktop, phone, smallphone
- W-PROFILE-01 Visited cinema (demo04 with long name/bio, ada; diary matches-only, stats private): desktop, tablet, phone, smallphone; ⋯ menu Share/Report/Block opened (not submitted)
- W-PROFILE-01 as guest: desktop (local) + staging anonymous /u/ada desktop
- W-SYSTEM-01 not found: unknown cinema, private cinema (demo05), unknown/garbage list: desktop, phone
- W-SAFETY-03 Report list dialog opened from visited list: desktop, phone (cancelled)
- W-SYSTEM-05 shell/header + user menu + keyboard order: desktop, laptop, tablet, phone, smallphone
- W-FILM-01 profile parts (Log this film, Add to watchlist, reviews link to cinema): desktop
- W-HOME-01 (brief, beyond area): desktop, phone
- Design artboards captured: W-PROFILE-01..06, W-DIARY-01..04, W-LISTS-01..04 (via W-LISTS-02 anchor), W-STATS-01, W-SYSTEM-05

**Not covered (and why):**

- W-PROFILE-02 upload completion, too-large, unsupported-format, upload-failed and drag-over states: did not save a photo (the 'Use photo' button had no test id; the run stopped at the crop dialog) and did not build oversized files
- W-PROFILE-06 themed lobby motion spec: no motion exists in the build, so nothing to walk (covered as a design gap in web-profile-04)
- Block and Report submission from a visited cinema: menus opened and cancelled only, so no other account was affected
- W-STATS-01 opened-from-the-app (/stats#code=) hand-off: needs a code from the mobile app
- W-PROFILE-01 'visited-matched' state: no matched pair among my accounts (baran, demo04, demo05)
- Laptop 1280 was walked for the own cinema and home only. Visited cinema, lists and stats at 1280 were not walked separately (the layout is the same max-w-6xl as 1440)
- Live updates / WebSocket: not relevant to these screens
- Share cinema copy: in headless Chrome the clipboard write fails ('Couldn't copy the link.'), so whether 'Link copied' works in a real browser is not verified

### web-social

**Covered:**

- W-TWINS-02 (twins, requests, matches tabs; send, withdraw dialog, decline dialog, accept and matched moment): desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360
- W-TWINS-01 (relation button states send / request sent / accept-decline / message; twin detail panel): desktop, laptop, tablet, phone, smallphone
- W-CHAT-01 create room (unverified cem, verified deniz, empty-name error, public refused): desktop, laptop, tablet, phone, smallphone
- W-CHAT-02 discover (list, no-results): desktop, laptop, tablet, phone, smallphone
- W-CHAT-03 join with code (invalid code, valid lowercase code): desktop, laptop, tablet, phone, smallphone
- W-CHAT-04 invite codes (new, copy, revoke dialog): desktop
- W-CHAT-05 members (owner view, remove dialog, owner leaving dialog, member view, leave dialog): desktop, laptop
- W-CHAT-06 private conversation (open from matched moment, send, receive live, info pane, block dialog): desktop, tablet, phone
- W-CHAT-07 rooms page (lists, rooms and messages tabs, timeline, composer: send, https refusal, spoiler with film, too long, delete dialog; info toggle; not-found room; live delivery and toast): desktop, laptop, tablet, phone, smallphone
- W-CHAT-08 room preview dialog (join): desktop
- W-NOTIF-01 bell dropdown (match request row, mark read on open, live toast): desktop, phone
- W-NOTIF-02 notifications page (empty, all, unread filter): desktop, laptop, tablet, phone, smallphone
- W-VERIFIED-01 intro (cem): desktop
- W-VERIFIED-02 form and form errors (cem, not submitted): desktop
- W-VERIFIED-03 pending (ece): phone; approved (deniz): desktop
- W-VERIFIED-04 blue tick placements: desktop
- Guest access to all social routes: desktop
- Main flow 'Film twin → message' walked end to end: cem → demo06 (desktop) and ece → demo06 (accepted on phone)

**Not covered (and why):**

- W-TWINS-02.not-enough-ratings: none of my accounts (cem, deniz, ece, demo06) has too few ratings
- W-VERIFIED-03.not-approved and .blue-tick-removed, W-VERIFIED-02.reapply-after-rejection: need an admin decision on an account not assigned to me
- W-CHAT-08.full: no full room in the seed data
- W-CHAT-07 .reconnecting / .back-online / .failed-retry: need a WebSocket or API outage, and servers must not be stopped. .loading-older-messages: no room with enough history. .removed-while-inside: would need removing a member, which I avoided
- Movie Night or Film Event cards inside chat: none in my accounts' rooms (screenings walker's area)
- Staging: not used. Twins, rooms and notifications need login, and staging may be used only anonymously. Missing posters locally are the known no-TMDB gap and are not reported
- Verification form valid submit (cem): not sent, so cem stays unverified for the create-room checks

### web-screenings

**Covered:**

- W-NIGHT-01 (timeline cards) desktop 1440, laptop 1280, tablet 820, phone 390, smallphone 360
- W-NIGHT-02 (Plans page / New…) desktop, laptop, tablet, phone, smallphone
- W-NIGHT-03 create Movie Night: empty, deadline-after-start, valid, desktop/laptop/tablet/phone/smallphone
- W-NIGHT-04 voting: creator, non-participant, join, vote, add film, duplicate, change time, cancel dialog, leave-as-last dialog, desktop/laptop/tablet/phone/smallphone
- W-NIGHT-05 nobody-said-yes pick, picked, countdown, live, cancelled, desktop + phone
- W-EVENT-01 create Film Event: empty, http link, valid, desktop/laptop/tablet/phone/smallphone
- W-EVENT-02 detail: creator, going, ticket, change, changed, cancel dialog, cancelled, removed-by-moderator, non-member, anonymous, all viewports
- W-EVENT-03 / C-TICKET-CARD on Home (desktop, laptop, tablet, phone, smallphone)
- W-SYSTEM-01 equivalents for hidden night/event/room (demo10) and anonymous
- W-SAFETY-03 report Movie Night and Film Event (demo08) desktop
- W-MOD-01 queue + item panel desktop, laptop, phone
- W-MOD-02 remove dialog: reason missing, reason chosen, removed (desktop)
- W-MOD-03 suspend author dialog opened and cancelled (desktop)
- W-MOD-04 user history (empty and with decision) desktop/laptop/phone
- W-MOD-05 content history (open and removed) desktop/laptop/phone
- W-MOD-06 word lists, W-MOD-07 domains incl. invalid domain, W-MOD-08 settings (moderator read-only, admin view) desktop/laptop/phone
- W-ADMIN-01 statistics desktop/laptop + gate on tablet/phone/smallphone
- W-ADMIN-02 users list, no-results search, desktop/laptop
- W-ADMIN-03 user page demo20, own page (admin)
- W-ADMIN-04 change role dialog (opened, Escape, focus check)
- W-ADMIN-05 suspend dialog: reason missing, 7 days, suspended (demo20)
- W-ADMIN-06 lift suspension: reason missing, lifted (demo20 restored to Active)
- W-ADMIN-08 verification requests list + application open (no decision taken)
- Main flows walked end to end: Film Event (web) W-NIGHT-02 → W-EVENT-01 → W-EVENT-02 → W-HOME-01; Moderation (web) W-MOD-01 → W-MOD-02 → W-MOD-05; Admin suspension (web) W-ADMIN-02 → W-ADMIN-03 → W-ADMIN-05 (and lift)

**Not covered (and why):**

- W-NIGHT-03.movie-night-for-two: no direct conversation between my accounts (direct rooms open only between matches), so I could not test a Movie Night for two
- W-NIGHT-04.joining-too-late and W-NIGHT-05.last-minute: not reached exactly. A non-participant on a decided night sees no Join and no explanation (noted in passing)
- W-NIGHT-05 'Watch on' platforms: Parasite has no provider data locally and there is no TMDB locally. Staging not used because night pages need login
- Live updates (night_updated/event_updated frames) between two open browsers: not tested (one browser at a time)
- W-MOD-08 turn-on confirmation / on-banner: not toggled, because flag-only mode is global and would affect other walkers
- W-MOD-01.already-closed-by-another-moderator and .author-is-a-moderator: would need a second moderator account / staff-authored content
- W-ADMIN-07 revoke blue tick and W-ADMIN-08 approve/reject: no verified or pending account among my assigned accounts (deniz/ece/demo14/demo16 are not mine)
- W-ADMIN-02 1600 filtered / loading states: only 1280 and 1440 walked
- Env notes: local stack up (web 56580 + API). Rooms, nights and events were created only with demo07/demo08/demo09. demo10 was used for hidden checks. demo20 was suspended and then lifted (Active again). The moderator removed demo07's Film Event and the night report item is still open

### mobile-screenings-nav

**Covered:**

- M-NIGHT-01 .room-menu (phone 390, smallphone 360, tablet 820)
- M-NIGHT-02 create incl. date/time pickers, deadline-after-start error (phone, smallphone, tablet)
- M-NIGHT-03 voting detail as creator, participant, non-participant; Join, Leave, Leave-as-last-participant dialog, Add a film (+ already-a-candidate), Change time sheet, Cancel night dialog, report menu (phone, smallphone, tablet)
- M-NIGHT-04 swipe voting: swipe gesture, buttons, voted-on-every-film, re-vote (phone, tablet)
- M-NIGHT-05 result (votes), no-yes-creator-picks + pick, frozen countdown, live 'Now playing', non-participant after close (phone, smallphone)
- M-NIGHT-08 room card (generic tile) (phone, smallphone, tablet)
- M-EVENT-01 create incl. link-refused (phone, smallphone)
- M-EVENT-02 detail as creator and member: Going, I have a ticket, Tickets link, Cancel event dialog, cancelled state (phone)
- M-EVENT-03 room card (generic tile)
- M-HOME-01 ticket cards and stale ticket after cancel; film shelves dead taps (phone, tablet)
- M-NOTIF-01 night notifications (dead ends)
- Deep links /movie-nights/<hidden id> and /film-events/<bad id>
- App-wide navigation: tab bar, search > film > cast > person > film > back chain, Profile Watched shelf taps, Home shelf taps
- Main flow 'Movie Night (mobile)' end to end: room > New… > create > card > detail > swipe > result > (countdown missing) > live

**Not covered (and why):**

- MOD and ADMIN screen IDs: there are none for mobile (admin and moderation are web-only, FR-04.8/FR-15.10; apps/mobile/CLAUDE.md)
- M-NIGHT-01.private-conversation-menu and M-NIGHT-02.for-two: they need a private conversation, which needs a film-twin match between two of my accounts (twins area); not set up
- M-NIGHT-07.ended-in-history: night 1 ends at about 05:03 local, after the walk
- M-NIGHT-08 / M-EVENT-03 states (.time-changed, .cancelled, .too-late-to-join, .event-changed, .already-started) and M-EVENT-02.changed-while-looking: the card widgets do not exist and live updates do not work in this web build
- Live updates (WebSocket) and Google sign-in: not testable in this build (README); stale screens that depend on live frames are flagged with that caveat
- Android hardware back / system back: not testable in the web build (pushed screens do not change the hash URL)
- Posters: missing locally (no TMDB token); not reported. Staging was not opened because the mobile build is local-only and posters are a known local gap
- Film Event 'Festival page' link and the opened ticket site: links open externally and were not followed

### Cross-cutting limits

- Staging was visited only anonymously and sparingly (web); the mobile app is not deployed there, so every mobile result comes from the local Flutter web build at 390x844, 360x740 and 820x1180.
- The Flutter web build cannot run Google sign-in, passkeys or dart:io WebSockets, so live updates, in-app banners and reconnect states on mobile were not testable; Android hardware Back was not tested.
- No TMDB token locally: posters, backdrops, runtimes and biographies are missing; such gaps were not reported.
- Actions on accounts not assigned to walkers (admin verification decisions, blue-tick removal, global word-list toggle) were not performed.
- Fault states that need injection (upload failures, network errors mid-action, reconnecting) were mostly read from code only.

### Pass 2 (gap walkers, 2026-12-15)

Pass 2 walked what pass 1 could not: flows that need two or more accounts acting on each other, staff actions on test accounts, and the coverage gaps (widths, keyboard, contrast, offline, e-mails). Its 34 findings were verified against the code (file:line) and deduplicated against pass 1: 21 new (UI-156 to UI-176), 13 merged into pass-1 findings (UI-001, UI-006, UI-014, UI-038, UI-042, UI-075, UI-084, UI-090, UI-098, UI-103, UI-107, UI-151, UI-153), 0 dropped whole, 7 sub-claims dropped (see Dropped).

**gap-scenarios walked** (5 new accounts gsc_ayla, gsc_bora, gsc_ceren, gsc_doga, gsc_emir plus demo20, demo24, admin, moderator; web desktop 1440 and phone 390, app at 390):

- Film twins end to end on web and app: twin list, send, pending on both sides and in the bell, withdraw, decline, re-request after a decline, accept and the matched moment, Matches tab, visited cinema of a match, Message into the private conversation, Movie Night for two (W-NIGHT-03 / M-NIGHT-02), the partner's bell and conversation.
- Review moderation: writing reviews with and without spoilers (W-DIARY-02, app log), film page reviews at desktop and phone, W-SAFETY-03 report (phone included), moderator queue, W-MOD-02 Remove, Dismiss, author and reporter notifications on web and app.
- Verified accounts: W-VERIFIED-01/02/03, W-ADMIN-08 reject with note, app reapply (M-VERIFIED-03), approve, tick on the cinema, W-ADMIN-03, W-ADMIN-07 revoke (empty reason and success), tick-removed status on both platforms, web Apply again.
- Suspension: W-ADMIN-05 suspend while the user is logged in on web desktop, web phone and app; W-AUTH-09, app suspended screen, reload and login while suspended, W-ADMIN-06 lift, state after lift, W-SYSTEM-04 gate.
- Rooms: private room, invite code, joins on web and app (M-CHAT-06), Film Event (W-EVENT-01) and Movie Night in a room, owner removes members on web (live removed view, rejoin attempt) and app (M-CHAT-08), M-CHAT-07 owner info, owner leaving and last member leaving, lists afterwards.
- Moderation settings: insecure link refused, W-MOD-08 turn-on confirmation, banner for admin and moderator, moderator read-only settings, a flagged message in flag-only mode, turned back off (flag_only=false checked via the API).

**gap-coverage walked** (demo21-23, gapcov_two, admin read-only):

- App (Flutter web, 390 and 360): M-LISTS-03/04 (new list, add, duplicate add, reorder, remove, deep link), watchlist tab, M-PROFILE-03 photo (library, remove, large, corrupt and GIF files), M-PROFILE-04 sheet, M-SAFETY-02/01 from a message, Room info and a night, M-VERIFIED-01 entry, M-NIGHT-05/06/07 with a short night, M-SYSTEM-02 start and deep links.
- Web: W-SYSTEM-01/02 with invalid deep links on 20 routes and odd query values, W-SYSTEM-03 offline on 8 pages, W-PROFILE-06, W-ADMIN-02 at 1600 (loading, filters in the URL, no results).
- Width sweep with audit() and screenshots: 11 routes logged out and 23 logged in, each at 1600x1000, 1024x768 and 360x740, compared with the drawn 1600 states (W-HOME-01, W-CHAT-07, W-ADMIN-02). At 360 everything was already in UI-001/UI-063; no new break at 1024.
- Keyboard and accessibility: Tab walks with focus rings on /login, /register, /film/27205, the W-DIARY-01 dialog, the chat composer and the admin users table; skip link; focus after route change; accessible names on 14 pages (none missing); contrast from computed styles on 17 pages.
- E-mails through Mailpit: E-01, E-02, E-03, E-04 at 640 and 360 against design/email, every link followed.

**Still not tested after pass 2:**

- W-CHAT-08.full / M-CHAT-03.room-full: the limit is 100 members; not reachable with the test accounts.
- M-SAFETY-02 from a review in the app: no entry point (UI-003).
- Live updates in the Flutter web build (WebSocket via dart:io). In the app the creator's new Movie Night card was missing from the room after Back, twice; this may be the missing socket or the reload gap of UI-090 and needs the native walker.
- Content-filter refusals (block words) and M-PROFILE-04.filter-refusal: the running API loaded the word lists before the seed wrote them, so 'bet now' was accepted (environment; restart the API after `yarn db:reset`).
- M-NIGHT-07.ended-in-history live, and voting/result/live states of the new nights (deadlines days away; pass 1 covered them).
- M-PROFILE-03 .too-large / .unsupported-format and camera/permission states: the Flutter web image_picker re-encodes files.
- E-05 (Google linked): Google sign-in does not work locally; there is no change-email feature, so no such mail.
- W-SYSTEM-02 generic render error: no route could be made to throw; only ErrorPage.tsx was read.
- Visited cinema 'visited-matched' in the app was not walked separately (web side is UI-017).
- Staging was not used in pass 2: nothing depended on TMDB.

### Native pass (Android 15 emulator, 2026-12-15)

Two walkers used the real debug APK (package app.solaris.solaris) on an Android 15 emulator (Pixel 7, 1080x2400, 420 dpi, Play image without a Google account) through adb, against the same local API and seed. Walker 1 used demo21 and demo22 (demo22 driven through the API for live events); walker 2 used demo23, demo24 and, read-only, the suspended gizem. Their 26 findings were checked against the code (file:line) and deduplicated: 22 new (UI-177 to UI-198), 2 merged (native1-13 into UI-054, native2-06 into UI-148). Every walker finding maps as follows: native1-01 → UI-177, native1-02 → UI-178, native1-03 → UI-180, native1-04 → UI-188, native1-05 → UI-179, native1-06 → UI-181, native1-07 → UI-182, native1-08 → UI-183, native1-09 → UI-184, native1-10 → UI-189, native1-11 → UI-190, native1-12 → UI-191, native1-13 → UI-054, native1-14 → UI-192, native2-01 → UI-179, native2-02 → UI-185, native2-03 → UI-186, native2-04 → UI-187, native2-05 → UI-193, native2-06 → UI-148, native2-07 → UI-194, native2-08 → UI-195, native2-09 → UI-196, native2-10 → UI-197, native2-11 → UI-180, native2-12 → UI-198.

**Checked natively:**

- Launch and identity: timed cold start, splash, launcher icon, Welcome; status-bar and gesture-bar insets in portrait on Home, Search, Rooms, My cinema, Film, Room, Conversation, Settings and forms (all fine in portrait).
- Android system Back: tab roots, Search with a query, pushed film page, Film twins, conversation, notifications → conversation → back, sheets (match sheet, filters, name and bio), date picker, the Log in / Create account / Forgot password stacks, Welcome after log out, Chrome → back to the app.
- Soft keyboard: Log in, Create account, Forgot password, Search, chat composer, Log a film review, New Film Event, New room, New Movie Night, Name and bio sheet, film picker, Filters director/actor search.
- Live updates (dart:io WebSocket, not testable in pass 1–2): room and conversation messages, the M-NOTIF-02 banner and its tap target, bell count, live notification list, Film Event participation, the decided Movie Night, Profile watchlist; Film twins (not live, UI-182); countdown text (frozen, UI-026).
- M-CHAT-10 offline: Wi-Fi and data off for about 3 min, send while offline (Retry works), back online, background/resume resync (UI-178).
- Google sign-in without a device account (chooser, add-account flow, cancel).
- Landscape (Home, Search, Filters, My cinema, Rooms, Room, Log in, with and without keyboard); font scale 1.3 (Home, My cinema, Settings, Privacy, Film twins, Rooms, New Film Event); tablet width simulated with wm density 210 (≈820 dp) for Profile and Coming Soon; all settings reset afterwards.
- External hand-offs: Year in film (opens Chrome), a Film Event's festival link (Chrome, Back restores), invite Share (system share sheet) and Copy; AndroidManifest has no deep links (as documented).
- Verdicts on 95 existing entries (all 20 critical/high mobile-relevant entries got one): 67 reproduced, 13 partly, 1 not reproduced, 14 could not be checked, each with its reason in the entry.

**Still not tested after the native pass:**

- Release build performance: only a debug (JIT) build on a slow emulator; the 7.0 s cold start and any jank are not representative. Posters are missing locally, so image loading could not be judged.
- Where to watch and the Region effect (UI-011): no TMDB token locally, film details never load. UI-052/UI-053 are staging-only.
- Movie Night live changes driven by another member (vote, pick, time change); only messages, match requests, Film Event participation and the decided state were seen live.
- Dark system theme (values-night splash), predictive back animation (Android 15), TalkBack announcements (only uiautomator semantics dumps), 360 px small phones, tablet width for night/event and Twins screens, font scale 200 %.
- UI-122 (six failed logins would lock every walker out through the per-IP limit), UI-140/UI-172 (no images on the emulator), UI-156/UI-157 (needed fresh unmatched account pairs), UI-070 (no native path to another user's cinema, UI-029), UI-043/UI-104/UI-130/UI-171 (need deep links or server faults), UI-155 (needs a 00:00–03:00 Istanbul window), UI-174 (inconclusive: the creator had already voted), UI-176 (e-mail).
- iOS: no simulator was available; every native result is Android only.
- The two walkers shared one emulator in sequence; walker 1 noticed auto-rotate switched back on mid-session (left at portrait, font scale 1.0, Wi-Fi and data on).

## Dropped (environment-only or not a bug)

| walk finding                                            | claim                                                                                               | reason                                                                                                                                                                                                                 |
| ------------------------------------------------------- | --------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| web-identity-13 (sub-claim)                             | 'AB' rejected instead of lowercased                                                                 | not a bug: the web lowercases before validating; 'ab' is too short (identity reviewer). The rest of web-identity-13 is kept in UI-058.                                                                                 |
| web-screenings-23 (sub-claim)                           | No toast after suspending a user                                                                    | not a bug: UserPage.tsx:253-258 shows the W-ADMIN-05 toast for 6 s; the capture missed it. Badge/gate part kept in UI-106.                                                                                             |
| web-screenings-25, web-social-23 (sub-claim)            | Bell renders as an empty box                                                                        | environment-only: the headless browser has no emoji font. Using an emoji as the icon is kept in UI-008.                                                                                                                |
| mobile-identity-profile-13 (sub-claim)                  | Welcome has no Google button                                                                        | environment-only: Google sign-in is not available in the Flutter web build. Poster wall / Terms kept in UI-066.                                                                                                        |
| mobile-identity-profile-27, web-profile-15 (sub-claims) | Stats say 'at least N h' / runtimes unknown                                                         | environment-only: no TMDB runtimes locally.                                                                                                                                                                            |
| mobile-screenings-nav-12 (sub-claim)                    | Pull-to-refresh on Rooms did nothing                                                                | environment-only: Flutter-web mouse drag; the list is already AlwaysScrollable. The real reload bug is kept in UI-090.                                                                                                 |
| mobile-screenings-nav-05 (sub-claim)                    | Live frames never arrive in the app                                                                 | environment-only: WebSocket via dart:io does not work in the Flutter web build. The frozen clock is kept in UI-026.                                                                                                    |
| mobile-discovery-social-16 (sub-claim)                  | Person page has empty bio and dates                                                                 | environment-only: no TMDB data locally. Watched data gap kept in UI-112.                                                                                                                                               |
| mobile-discovery-social-09 (sub-claim)                  | Film page backdrop area empty                                                                       | partly environment (no backdrops locally); the fixed 200 px header without a backdrop is kept in UI-056.                                                                                                               |
| all walkers (not reported)                              | Missing posters, 'recommender unavailable' right after start-up, CJK glyph boxes, hover-only states | environment-only: no TMDB token, recommender warm-up, fonts in headless Chrome, no hover on touch emulation.                                                                                                           |
| mobile-screenings-nav-17                                | 'Back Back' label and user chips announced as checkboxes                                            | kept as PLAUSIBLE in UI-134: the social reviewer judged 'Back Back' likely Flutter-web semantics merging tooltip and label, and the checkbox role depends on the Flutter SDK version (not verifiable without the SDK). |

| gap-cov-12 (sub-claim) | An animated GIF pick does nothing in the app | environment-only: image_picker in the Flutter web build re-encodes/resizes the pick and returned nothing; photoProblem() would show 'Use a JPEG, PNG or WebP image.' for GIF bytes. Re-check on the native build. The damaged-JPEG text is kept as UI-172. |
| gap-cov-12 (sub-claim) | M-PROFILE-03 .too-large unreachable | not a bug: the picker resizes large files before upload, so a 6.7 MB PNG is saved; the missing crop step is UI-140. |
| gap-cov-08 (sub-claim) | Admin pager '‹' at 3.78:1 | not a bug: the control was disabled (page 1); WCAG 1.4.3 exempts inactive controls. The rest is merged into UI-107. |
| gap-cov-02 (sub-claim) | design/ has no landing artboard | not right: the landing is drawn in design/web/shell.dc.html (C1 desktop, C2 phone), with the same placeholders; only screen-map.md links W-AUTH-01 to the wrong file. Kept in UI-160. |
| gap-scen-07 (sub-claim) | Author's removal text should be 'Your review of {film} was removed.' | not a code bug: copy.md row 292 lists that wording as a frame difference to fix, and the server text follows copy.md. Kept as a design point in UI-103. |
| gap-scen not_covered / gap-cov not_covered | Block word 'bet now' accepted in chat and bio | environment-only: the running API loaded the word lists before the seed wrote them; restart the API after `yarn db:reset`. |
| gap-scen not_covered | Creator's new Movie Night card missing from the room after Back (app) | not reported: may be the absent WebSocket in the Flutter web build or the reload gap of UI-090; needs the native walker. |
| UI-068 (whole; mobile-identity-profile-11) | Film, person, cinema and Coming Soon opened by link have no back button and no bottom nav | environment-only (Flutter web build): the stuck state needs a URL entry, and the native app has no deep links (AndroidManifest has no intent filters; apps/mobile/CLAUDE.md: deep links wait for the domain). Natively every pushed film, person and cinema screen has Back, and hiding the bottom nav matches the design (visited cinema F1 has no nav). Re-check router.dart:198-257 when deep links are added. |
| UI-134 (sub-claim; mobile-discovery-social-20, mobile-screenings-nav-17) | Genre and user chips announced as checkboxes | environment-only: Flutter-web semantics. In the native semantics tree the film page's genre chips are plain Views and the Rooms/Messages segments expose a selected state. The director's missing button role is kept in UI-134. |
| UI-090 (sub-claim; gap-scen-09) | Rooms list still shows a room after leaving or closing it | environment-only (Flutter web build has no live socket): natively leaving updated the list at once, because rooms_screen.dart:51-62 reloads on chat.* frames. The create/join reload gap is kept in UI-090. |
| native1-01 (sub-claim) | Cold start takes 7.0 s | environment-only: a debug (JIT) build on an emulator; measure on a release build. The template splash and icon are kept in UI-177. |
| native1-14 (sub-claim) | Google sign-in jumps into Android's add-account setup | environment-only: the emulator image has no Google account, so Credential Manager offers only 'Add another account'. The snackbar over 'Create account' is kept in UI-192. |
| native1 not_covered | Year in film hand-off lands on web Log in | environment-only: the local API's site-origin check refuses Origin http://10.0.2.2:56580 (the emulator's host alias); with Origin `http://localhost:56580` the redeem answers 200. |
| native2-07 (sub-claim) | Half-star targets fail WCAG 2.5.8 | not right: 24 × 48 dp meets the 2.5.8 minimum of 24 × 24. The deviation from the C-RATING-INPUT design (slider semantics, size variants) is kept in UI-194. |

_26 evidence items are text notes (audit output, script logs, code references) rather than files; they are kept under Evidence as notes._

## Findings

| id                                        | sev      | area         | owner                | platform | kind            | title                                                                                                                                                                               |
| ----------------------------------------- | -------- | ------------ | -------------------- | -------- | --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [UI-001](findings-discovery.md#ui-001)    | critical | discovery    | cigdemahmet27        | web      | visual          | Web header has no phone layout: every page scrolls sideways; search, bell, account menu, Log in and dialog buttons end up off-screen                                                |
| [UI-002](findings-discovery.md#ui-002)    | critical | discovery    | cigdemahmet27        | both     | function        | Home posters (For you, Popular on Solaris, 'People who liked X also liked') do not open the film page on web or mobile                                                              |
| [UI-003](findings-identity.md#ui-003)     | critical | identity     | eemreyazc            | mobile   | missing-feature | Mobile: block and report are built but unreachable from a cinema, a review or a list (main flows 'Block from a cinema', 'Report a review' blocked)                                  |
| [UI-004](findings-profile.md#ui-004)      | critical | profile      | cigdemahmet27        | both     | function        | No film in the profile area opens its film page: cinema, diary, reviews, lists, watchlist, stats and favourites on web and mobile                                                   |
| [UI-005](findings-admin.md#ui-005)        | high     | admin        | eemreyazc            | web      | missing-feature | Moderators have no entry to /moderation, and Admin and Moderation use two different staff shells                                                                                    |
| [UI-006](findings-admin.md#ui-006)        | high     | admin        | eemreyazc            | web      | visual          | Admin users table collapses the USER and E-MAIL columns to a few characters (max-w-0 cells in auto layout)                                                                          |
| [UI-007](findings-discovery.md#ui-007)    | high     | discovery    | cigdemahmet27        | web      | design-gap      | Web shell is an interim top bar: no sidebar, no Home/Profile/Search items, no active state, member-only links shown to guests                                                       |
| [UI-008](findings-discovery.md#ui-008)    | high     | discovery    | cigdemahmet27        | web      | design-gap      | Web ignores design/tokens: design fonts not loaded, per-area copies of Tailwind rose/neutral classes, emoji/glyph icons (🔔, ⊘)                                                     |
| [UI-009](findings-discovery.md#ui-009)    | high     | discovery    | cigdemahmet27        | web      | visual          | Home starts with a developer health check ('Solaris / API: ok (database: ok)') fetched with raw fetch()                                                                             |
| [UI-010](findings-discovery.md#ui-010)    | high     | discovery    | cigdemahmet27        | both     | design-gap      | Home on web and mobile is only tickets + one or two shelves: no greeting, Movie Nights, match requests, Film twins, Coming Soon or first-time block                                 |
| [UI-011](findings-discovery.md#ui-011)    | high     | discovery    | akifdundar           | both     | function        | The Region setting has no effect: neither client sends ?country=, 'Turkey' is hard-coded, no Change link (main flow step broken)                                                    |
| [UI-012](findings-discovery.md#ui-012)    | high     | discovery    | akifdundar           | web      | missing-feature | Web film page has only Log and Watchlist: no Rate, no Add to list, no 'my logs'; empty reviews copy ignores the viewer's logs                                                       |
| [UI-013](findings-discovery.md#ui-013)    | high     | discovery    | akifdundar           | web      | design-gap      | Search results below 1024 px: the whole filter panel stacks above the results; no Filters drawer, active chips, sort, count or grid/list                                            |
| [UI-014](findings-identity.md#ui-014)     | high     | identity     | eemreyazc            | both     | missing-feature | Suspended screen shows no reason, end date or support contact (the API never sends them), though staff dialogs promise the reason                                                   |
| [UI-015](findings-identity.md#ui-015)     | high     | identity     | eemreyazc            | both     | missing-feature | 'Preview my cinema as' is a placeholder on mobile and missing on web: users cannot check what their privacy levels expose                                                           |
| [UI-016](findings-identity.md#ui-016)     | high     | identity     | eemreyazc            | web      | error           | Staging: Google sign-in is refused (origin not authorised, CSP blocks GSI styles), leaving a blank band and unstyled Turkish text on Log in                                         |
| [UI-017](findings-profile.md#ui-017)      | high     | profile      | cigdemahmet27        | both     | missing-feature | A visited cinema has no match score, relation button or Message (web and mobile)                                                                                                    |
| [UI-018](findings-profile.md#ui-018)      | high     | profile      | cigdemahmet27        | web      | function        | Cinema ⋯ menu opens off-screen when the header wraps: Report and Block cannot be reached                                                                                            |
| [UI-019](findings-profile.md#ui-019)      | high     | profile      | cigdemahmet27        | both     | design-gap      | Cinema lobby is a plain header + 4 boxes + tabs, not the designed lobby (shelves, first-time CTA, Edit cinema, Share)                                                               |
| [UI-020](findings-profile.md#ui-020)      | high     | profile      | cigdemahmet27        | both     | missing-feature | No 'Add to list' anywhere outside the list page (W-LISTS-01 / M-LISTS-01 not built)                                                                                                 |
| [UI-021](findings-screenings.md#ui-021)   | high     | screenings   | itu-itis23-ciftcia22 | both     | design-gap      | Movie Night and Film Event cards in a room are generic stubs ('Movie Night · Open'): no title, film, time, state or action                                                          |
| [UI-022](findings-screenings.md#ui-022)   | high     | screenings   | itu-itis23-ciftcia22 | both     | ux              | Film posters, titles and usernames on every screenings screen are plain text: no link to the film page or the user's cinema                                                         |
| [UI-023](findings-screenings.md#ui-023)   | high     | screenings   | itu-itis23-ciftcia22 | web      | ux              | Join/Leave and the voting status sit at the bottom of the night page, after all candidates                                                                                          |
| [UI-024](findings-screenings.md#ui-024)   | high     | screenings   | itu-itis23-ciftcia22 | web      | design-gap      | No voting stage on web: inline No/Yes per row, no card stage, keyboard voting, all-voted state or per-person marks                                                                  |
| [UI-025](findings-screenings.md#ui-025)   | high     | screenings   | itu-itis23-ciftcia22 | web      | visual          | Candidate row vote buttons shrink and wrap on phones (no shrink-0 / min-w-0)                                                                                                        |
| [UI-026](findings-screenings.md#ui-026)   | high     | screenings   | itu-itis23-ciftcia22 | both     | missing-feature | Result, countdown and live night are a small inline block; the mobile clock never ticks, so 'Starts in' and Join go stale                                                           |
| [UI-027](findings-screenings.md#ui-027)   | high     | screenings   | itu-itis23-ciftcia22 | mobile   | design-gap      | Mobile night/event details are plain ListViews: Join is last, buttons stretch full width on tablets, Leave touches the chips                                                        |
| [UI-028](findings-social.md#ui-028)       | high     | social       | tahacali             | mobile   | function        | First 'Message' after a match always fails in the app: the generated Dart client accepts only 200, POST /api/conversations answers 201                                              |
| [UI-029](findings-social.md#ui-029)       | high     | social       | Ysk18                | both     | ux              | No person in the social area links to their cinema (twins, requests, members, messages, notifications)                                                                              |
| [UI-030](findings-social.md#ui-030)       | high     | social       | Ysk18                | both     | ux              | Films in the social area never open the film page (twin posters, shared favourites, loved-unseen, spoiler titles)                                                                   |
| [UI-031](findings-social.md#ui-031)       | high     | social       | tahacali             | mobile   | function        | App notifications for Movie Nights and Film Events open nothing, and match notifications open the wrong tab                                                                         |
| [UI-032](findings-social.md#ui-032)       | high     | social       | tahacali             | web      | ux              | Signed-out visitors to social pages get one sentence and no Log in link, so shared room and invite links dead-end                                                                   |
| [UI-033](findings-social.md#ui-033)       | high     | social       | tahacali             | both     | design-gap      | Create room lets unverified users pick Public and refuses only after submit, with no 'Get verified →' path                                                                          |
| [UI-034](findings-social.md#ui-034)       | high     | social       | Ysk18                | web      | function        | Below 1024 px the twin detail is appended under the whole list, so selecting a twin seems to do nothing                                                                             |
| [UI-035](findings-social.md#ui-035)       | high     | social       | tahacali             | web      | function        | Below 1280 px the Room info overlay covers its own toggle and cannot be closed                                                                                                      |
| [UI-036](findings-social.md#ui-036)       | high     | social       | tahacali             | both     | design-gap      | Room/conversation lists show no last message, time or icon; the Rooms nav item has no unread badge (web and app)                                                                    |
| [UI-037](findings-admin.md#ui-037)        | medium   | admin        | itu-itis23-ciftcia22 | web      | function        | /moderation renders the staff area for regular users and calls staff APIs (/admin correctly answers Not found)                                                                      |
| [UI-038](findings-admin.md#ui-038)        | medium   | admin        | itu-itis23-ciftcia22 | web      | ux              | Moderation queue item lacks decision context (film/date, room/time, author card), filters, count and keys                                                                           |
| [UI-039](findings-admin.md#ui-039)        | medium   | admin        | itu-itis23-ciftcia22 | web      | function        | User history rows do not link to the content; the page title takes the username from the first decision                                                                             |
| [UI-040](findings-admin.md#ui-040)        | medium   | admin        | itu-itis23-ciftcia22 | web      | ux              | Moderation is not desktop-gated like Admin; on phones 'Open' renders the panel below the whole list, off-screen                                                                     |
| [UI-041](findings-discovery.md#ui-041)    | medium   | discovery    | cigdemahmet27        | mobile   | ux              | Mobile Home has no loading or empty state and never reloads (stale shelves, a cancelled event's ticket stays)                                                                       |
| [UI-042](findings-discovery.md#ui-042)    | medium   | discovery    | cigdemahmet27        | web      | missing-feature | No offline state on the web (W-SYSTEM-03 not built): offline Home shows 'API: unreachable' with no retry                                                                            |
| [UI-043](findings-discovery.md#ui-043)    | medium   | discovery    | cigdemahmet27        | both     | copy            | Not-found / not-available / error states are written many different ways: wrong copy ('This screening does not exist'), dead ends, no Try again                                     |
| [UI-044](findings-discovery.md#ui-044)    | medium   | discovery    | akifdundar           | both     | function        | Unreleased films show no release date and can be logged and rated before release                                                                                                    |
| [UI-045](findings-discovery.md#ui-045)    | medium   | discovery    | akifdundar           | web      | ux              | Guests get no actions and no log-in prompt on the film page, but are told to 'Log the film'                                                                                         |
| [UI-046](findings-discovery.md#ui-046)    | medium   | discovery    | akifdundar           | both     | error           | A reversed or out-of-range year range is sent unchecked; the 422 is shown as a connection error with no Clear filters                                                               |
| [UI-047](findings-discovery.md#ui-047)    | medium   | discovery    | akifdundar           | both     | function        | Director/Actor pickers suggest any person, are not keyboard-operable on web, and never close                                                                                        |
| [UI-048](findings-discovery.md#ui-048)    | medium   | discovery    | akifdundar           | web      | function        | Search controls drift from the URL: stale year inputs after Clear filters/Back; header search empty on /search?q=…                                                                  |
| [UI-049](findings-discovery.md#ui-049)    | medium   | discovery    | akifdundar           | web      | design-gap      | Search dropdown lacks the designed empty state, thumbnails, director, match highlight, key hints and '/' shortcut                                                                   |
| [UI-050](findings-discovery.md#ui-050)    | medium   | discovery    | akifdundar           | web      | design-gap      | On tablet/phone 'Where to watch' falls below cast and reviews; no Stream/Rent/Buy grouping                                                                                          |
| [UI-051](findings-discovery.md#ui-051)    | medium   | discovery    | akifdundar           | web      | visual          | Person page: long name overflows into the filmography, 288 px empty photo box on phones, only the title text is a link                                                              |
| [UI-052](findings-discovery.md#ui-052)    | medium   | discovery    | akifdundar           | both     | copy            | Catalogue is fetched in Turkish (tr-TR) inside the English UI: titles, genres, overviews, biographies                                                                               |
| [UI-053](findings-discovery.md#ui-053)    | medium   | discovery    | akifdundar           | both     | design-ux       | Coming Soon on real data is mostly worldwide-date foreign releases, burying Turkish releases; web lacks the subtitle                                                                |
| [UI-054](findings-discovery.md#ui-054)    | medium   | discovery    | akifdundar           | mobile   | visual          | App sheets opened inside a tab (Filters, Name and bio) open under the bottom nav: 'Show films' is covered and a tap can switch tabs and lose the edit                               |
| [UI-055](findings-discovery.md#ui-055)    | medium   | discovery    | akifdundar           | mobile   | design-gap      | App Search: field not focused, one-sentence idle state, Coming Soon behind an unlabelled icon, no clear button or count                                                             |
| [UI-056](findings-discovery.md#ui-056)    | medium   | discovery    | akifdundar           | mobile   | visual          | App film page: fixed 200 px header without a backdrop, Log below the fold on small phones, far from the compact action row                                                          |
| [UI-057](findings-identity.md#ui-057)     | medium   | identity     | eemreyazc            | web      | function        | 'Logged out in another tab' / 'You've been logged out' banners never appear (WebSocket 4001 signs out without a reason first)                                                       |
| [UI-058](findings-identity.md#ui-058)     | medium   | identity     | eemreyazc            | both     | design-gap      | Username availability and password strength known only after submit, one error per round trip; duplicated (web) and stale (app) hints                                               |
| [UI-059](findings-identity.md#ui-059)     | medium   | identity     | eemreyazc            | web      | design-gap      | Verify/reset link pages render inside the app shell, lack 'Open the Solaris app', and a reused verify link only offers 'Send a new link'                                            |
| [UI-060](findings-identity.md#ui-060)     | medium   | identity     | eemreyazc            | web      | ux              | A used reset link shows the password form and says 'expired' only after the user types a new password                                                                               |
| [UI-061](findings-identity.md#ui-061)     | medium   | identity     | eemreyazc            | web      | a11y            | Submit buttons use `disabled` while sending, so focus drops to <body> (outside the dialog) and errors are not focused                                                               |
| [UI-062](findings-identity.md#ui-062)     | medium   | identity     | eemreyazc            | web      | a11y            | Region select saves on every change and disables itself: one arrow key sends a PATCH and drops keyboard focus                                                                       |
| [UI-063](findings-identity.md#ui-063)     | medium   | identity     | eemreyazc            | web      | ux              | On phones Settings sections are a clipped sideways strip (Region off-screen), with no list → detail and no Log out                                                                  |
| [UI-064](findings-identity.md#ui-064)     | medium   | identity     | eemreyazc            | mobile   | visual          | App privacy controls truncate 'Matches only' to 'Matche...' on every row on phones                                                                                                  |
| [UI-065](findings-identity.md#ui-065)     | medium   | identity     | eemreyazc            | both     | missing-feature | No Terms, Privacy Policy, Community rules or About section anywhere (TMDB credit only on catalogue pages); sign-up has no consent line on either platform                           |
| [UI-066](findings-identity.md#ui-066)     | medium   | identity     | eemreyazc            | mobile   | design-gap      | App Welcome screen has no poster wall or Terms line: an almost empty first screen, left-aligned on tablets                                                                          |
| [UI-067](findings-mobile-shell.md#ui-067) | medium   | mobile-shell | itu-itis23-ciftcia22 | mobile   | visual          | Mobile app stretches edge to edge on tablets: no content width cap anywhere                                                                                                         |
| [UI-069](findings-profile.md#ui-069)      | medium   | profile      | cigdemahmet27        | both     | ux              | Empty favourite frames are inert and shown to visitors; the picker has no slots, no swap when full, stale search                                                                    |
| [UI-070](findings-profile.md#ui-070)      | medium   | profile      | cigdemahmet27        | both     | ux              | Private sections still render their tab, filters and 'Open diary' around 'X keeps this section private.'                                                                            |
| [UI-071](findings-profile.md#ui-071)      | medium   | profile      | cigdemahmet27        | both     | design-gap      | Diary is a flat list with three always-visible text actions; deleting an entry or removing a watchlist film has no Undo                                                             |
| [UI-072](findings-profile.md#ui-072)      | medium   | profile      | cigdemahmet27        | mobile   | missing-feature | M-DIARY-05 Watchlist screen and 'log from watchlist' are not built in the app                                                                                                       |
| [UI-073](findings-profile.md#ui-073)      | medium   | profile      | cigdemahmet27        | both     | ux              | Log flow: stale error, search without loading/empty/keyboard, no review step on web; app log from film page returns with no confirmation                                            |
| [UI-074](findings-profile.md#ui-074)      | medium   | profile      | cigdemahmet27        | both     | function        | Web dialogs drop typed input on Escape/backdrop click; 'Delete review' deletes without asking; the author's own spoiler review is hidden                                            |
| [UI-075](findings-profile.md#ui-075)      | medium   | profile      | cigdemahmet27        | both     | ux              | Lists: one film per dialog, reorder saves on every step, list pages far from the design                                                                                             |
| [UI-076](findings-profile.md#ui-076)      | medium   | profile      | cigdemahmet27        | web      | design-gap      | Year in film is a tab without Share, visibility line, highlights or an action on empty years; time card wraps on phone                                                              |
| [UI-077](findings-screenings.md#ui-077)   | medium   | screenings   | itu-itis23-ciftcia22 | web      | ux              | After a vote the counter stays '0 of 1 voted' and the chosen button only gets a coloured border                                                                                     |
| [UI-078](findings-screenings.md#ui-078)   | medium   | screenings   | itu-itis23-ciftcia22 | both     | ux              | Add a film does not know the current candidates: duplicates look addable, refusals show far away, a full list still offers search                                                   |
| [UI-079](findings-screenings.md#ui-079)   | medium   | screenings   | itu-itis23-ciftcia22 | web      | visual          | The poster placeholder prints the full film title in a 32-40 px box: text spills or stretches rows                                                                                  |
| [UI-080](findings-screenings.md#ui-080)   | medium   | screenings   | itu-itis23-ciftcia22 | web      | design-gap      | 'New…' is a separate Plans page behind a quiet text link; create forms are full pages without room context or Cancel                                                                |
| [UI-081](findings-screenings.md#ui-081)   | medium   | screenings   | itu-itis23-ciftcia22 | web      | ux              | Web night/event form errors are one line above submit, not tied to the field; misleading empty-form message                                                                         |
| [UI-082](findings-screenings.md#ui-082)   | medium   | screenings   | itu-itis23-ciftcia22 | both     | design-gap      | Film Event detail: a cancelled event still lists who is going; no map/calendar actions; 13 px ticket checkbox; 'Changed' without what                                               |
| [UI-083](findings-screenings.md#ui-083)   | medium   | screenings   | itu-itis23-ciftcia22 | web      | ux              | The Plans list is ordered by creation time (cancelled first), has no room name, rows are misaligned                                                                                 |
| [UI-084](findings-screenings.md#ui-084)   | medium   | screenings   | itu-itis23-ciftcia22 | web      | a11y            | Screenings, moderation and profile dialogs do not trap or restore focus or lock the page                                                                                            |
| [UI-085](findings-screenings.md#ui-085)   | medium   | screenings   | itu-itis23-ciftcia22 | mobile   | visual          | The swipe card is as narrow as the poster (centred Column + fixed-width Poster); no YES/NO stamp or progress                                                                        |
| [UI-086](findings-screenings.md#ui-086)   | medium   | screenings   | itu-itis23-ciftcia22 | mobile   | ux              | Swipe voting always restarts at candidate 1, ignores earlier votes, never refreshes the counter; no single-vote change                                                              |
| [UI-087](findings-screenings.md#ui-087)   | medium   | screenings   | itu-itis23-ciftcia22 | mobile   | design-gap      | Mobile create forms: fields touch, time buttons misaligned, deadline does not follow start, errors at the bottom, no time zone                                                      |
| [UI-088](findings-screenings.md#ui-088)   | medium   | screenings   | itu-itis23-ciftcia22 | mobile   | missing-feature | On mobile a Film Event's time, venue or links cannot be changed: only Cancel exists                                                                                                 |
| [UI-089](findings-social.md#ui-089)       | medium   | social       | tahacali             | web      | visual          | Room names are clipped without an ellipsis; on phones the title is squeezed to a few letters                                                                                        |
| [UI-090](findings-social.md#ui-090)       | medium   | social       | tahacali             | mobile   | function        | The app's Rooms list never reloads after creating or joining a room (pushReplacement drops the awaited route)                                                                       |
| [UI-091](findings-social.md#ui-091)       | medium   | social       | tahacali             | both     | function        | Reading a conversation leaves its 'new message' notification unread, so the bell keeps counting                                                                                     |
| [UI-092](findings-social.md#ui-092)       | medium   | social       | Ysk18                | mobile   | visual          | App Twins screen: badge over 'Requests', stacked Accept/Decline with no gap, wrapping buttons at 360 px, plain-text detail                                                          |
| [UI-093](findings-social.md#ui-093)       | medium   | social       | Ysk18                | both     | design-gap      | Twin cards, detail and request rows differ from the design (badge, poster count, empty column, missing lines, dates)                                                                |
| [UI-094](findings-social.md#ui-094)       | medium   | social       | tahacali             | web      | visual          | Member and invite-code actions wrap onto their own line, away from the row they act on                                                                                              |
| [UI-095](findings-social.md#ui-095)       | medium   | social       | tahacali             | web      | design-gap      | Web timeline has no day separators, 'New messages' line or avatars, and shows 12-hour times (app: 24-hour)                                                                          |
| [UI-096](findings-social.md#ui-096)       | medium   | social       | tahacali             | both     | function        | https links in messages are plain text on both platforms                                                                                                                            |
| [UI-097](findings-social.md#ui-097)       | medium   | social       | tahacali             | both     | design-gap      | Private conversation has no mini cinema, match % or 'Matched' date; Block styled far louder than Report                                                                             |
| [UI-098](findings-social.md#ui-098)       | medium   | social       | tahacali             | web      | ux              | Report and Block are on every incoming message, and message actions are tiny inline text buttons                                                                                    |
| [UI-099](findings-social.md#ui-099)       | medium   | social       | tahacali             | both     | design-gap      | Notification rows show clock times and bold the whole sentence; web rows have no avatar/icon and no target panel                                                                    |
| [UI-100](findings-social.md#ui-100)       | medium   | social       | Ysk18                | web      | design-gap      | The blue tick has five separate implementations, no tooltip, one with no accessible name                                                                                            |
| [UI-101](findings-social.md#ui-101)       | medium   | social       | tahacali             | web      | design-gap      | Discover replaces the Rooms page, half-width list where only 'View' opens a room, no join confirmation                                                                              |
| [UI-102](findings-social.md#ui-102)       | medium   | social       | tahacali             | web      | missing-feature | Web chat has no reconnecting/back-online banners, no composer placeholder or hint; film search button wraps                                                                         |
| [UI-103](findings-social.md#ui-103)       | medium   | social       | tahacali             | both     | copy            | Server notification texts name no room, night, film or event                                                                                                                        |
| [UI-104](findings-social.md#ui-104)       | medium   | social       | Ysk18                | both     | ux              | Twins dead ends: the 'Rate N more films' gate has no way to rate, load failures have no Try again                                                                                   |
| [UI-105](findings-admin.md#ui-105)        | low      | admin        | itu-itis23-ciftcia22 | web      | error           | Moderation pages call the API before the startup session refresh: one 401 per call on every direct load                                                                             |
| [UI-106](findings-admin.md#ui-106)        | low      | admin        | eemreyazc            | web      | design-gap      | Admin has no pending-verification count badge; the desktop gate names a hard-coded 'solaris.app/admin'                                                                              |
| [UI-107](findings-discovery.md#ui-107)    | low      | discovery    | cigdemahmet27        | web      | a11y            | Web tap targets under 44 px on touch screens, tablists without arrow-key navigation, and muted text below 4.5:1                                                                     |
| [UI-108](findings-discovery.md#ui-108)    | low      | discovery    | cigdemahmet27        | web      | visual          | html/body have no dark background or color-scheme: white strip on overflow/overscroll, light native selects and pickers                                                             |
| [UI-109](findings-discovery.md#ui-109)    | low      | discovery    | cigdemahmet27        | web      | a11y            | Every web page has the document title 'Solaris' and route changes are not announced                                                                                                 |
| [UI-110](findings-discovery.md#ui-110)    | low      | discovery    | cigdemahmet27        | web      | design-ux       | Design: the drawn shell has no entry for Coming soon or Film twins; building it as drawn removes today's only stable links                                                          |
| [UI-111](findings-discovery.md#ui-111)    | low      | discovery    | cigdemahmet27        | web      | visual          | Home shelf polish: arrows never disable at the ends; no-poster tile repeats the title above the caption                                                                             |
| [UI-112](findings-discovery.md#ui-112)    | low      | discovery    | akifdundar           | both     | design-gap      | Person page cannot show 'You've watched N of their films' or Watched marks: the API has no watched data                                                                             |
| [UI-113](findings-discovery.md#ui-113)    | low      | discovery    | akifdundar           | both     | copy            | Empty filmography copy exposes caching ('…once one of them has been opened') and partial lists look complete                                                                        |
| [UI-114](findings-discovery.md#ui-114)    | low      | discovery    | akifdundar           | both     | ux              | A failed 'Load more' wipes loaded results (web and app); on web, Back loses loaded pages/scroll on Search and the List view on Coming Soon                                          |
| [UI-115](findings-discovery.md#ui-115)    | low      | discovery    | akifdundar           | web      | ux              | Coming Soon genre chips scroll sideways with no cue; 7 chips hidden on desktop                                                                                                      |
| [UI-116](findings-discovery.md#ui-116)    | low      | discovery    | akifdundar           | web      | visual          | 'On your watchlist' becomes the same filled primary as 'Log this film'                                                                                                              |
| [UI-117](findings-discovery.md#ui-117)    | low      | discovery    | akifdundar           | both     | design-gap      | Genre filter is AND ('Genres · all of') while the design says 'Genre · any of'                                                                                                      |
| [UI-118](findings-discovery.md#ui-118)    | low      | discovery    | akifdundar           | mobile   | ux              | App Coming Soon is always 2 columns (huge posters on tablet), lists empty genres; Home shelves repeat the same films                                                                |
| [UI-119](findings-discovery.md#ui-119)    | low      | discovery    | akifdundar           | mobile   | function        | App search with filters and matching people but no matching films omits 'No films match · Clear filters'                                                                            |
| [UI-120](findings-identity.md#ui-120)     | low      | identity     | eemreyazc            | web      | ux              | Google button renders in Turkish on the English UI and appears late with no reserved space                                                                                          |
| [UI-121](findings-identity.md#ui-121)     | low      | identity     | eemreyazc            | web      | ux              | Log in uses native validation bubbles, the e-mail is not carried between auth steps, no field autofocuses                                                                           |
| [UI-122](findings-identity.md#ui-122)     | low      | identity     | eemreyazc            | both     | copy            | 'Logging in is paused for a moment' shown next to a 15-minute countdown (web and app, from copy.md)                                                                                 |
| [UI-123](findings-identity.md#ui-123)     | low      | identity     | eemreyazc            | web      | function        | After deleting the account the URL becomes '/?index'                                                                                                                                |
| [UI-124](findings-identity.md#ui-124)     | low      | identity     | eemreyazc            | web      | design-gap      | Region is a native select instead of the designed searchable country picker                                                                                                         |
| [UI-125](findings-identity.md#ui-125)     | low      | identity     | eemreyazc            | web      | ux              | /welcome/username (first Google sign-up) opens for any signed-in user                                                                                                               |
| [UI-126](findings-identity.md#ui-126)     | low      | identity     | eemreyazc            | web      | ux              | Landing's 'App Store' / 'Google Play' boxes look like buttons but do nothing                                                                                                        |
| [UI-127](findings-identity.md#ui-127)     | low      | identity     | eemreyazc            | web      | visual          | Conflicting Tailwind size classes make dialog footer buttons unequal (Send report 48 px vs Cancel 40 px)                                                                            |
| [UI-128](findings-identity.md#ui-128)     | low      | identity     | eemreyazc            | web      | design-ux       | Design: with My cinema Private, every section still shows '✓ Public' as its main state                                                                                              |
| [UI-129](findings-identity.md#ui-129)     | low      | identity     | eemreyazc            | web      | design-ux       | Design: the phone Account frame (W-ACCOUNT-01.phone, D2) is itself broken                                                                                                           |
| [UI-130](findings-identity.md#ui-130)     | low      | identity     | eemreyazc            | mobile   | error           | App shows unexpected server errors (500, 403…) as a field error under Password or Username                                                                                          |
| [UI-131](findings-identity.md#ui-131)     | low      | identity     | eemreyazc            | web      | function        | Forgot password ignores 429: a rate-limited send says 'Couldn't load this' instead of a wait                                                                                        |
| [UI-132](findings-identity.md#ui-132)     | low      | identity     | eemreyazc            | web      | ux              | A privacy change made while another is saving is silently dropped                                                                                                                   |
| [UI-133](findings-identity.md#ui-133)     | low      | identity     | eemreyazc            | both     | design-ux       | Design: no way to find a specific user by username, so a known friend cannot be reached                                                                                             |
| [UI-134](findings-mobile-shell.md#ui-134) | low      | mobile-shell | itu-itis23-ciftcia22 | mobile   | a11y            | App semantics: the director name is a tappable text with no button role ('Back Back' labels not seen natively)                                                                      |
| [UI-135](findings-mobile-shell.md#ui-135) | low      | mobile-shell | itu-itis23-ciftcia22 | mobile   | visual          | Destructive confirmations are styled differently outside identity                                                                                                                   |
| [UI-136](findings-profile.md#ui-136)      | low      | profile      | cigdemahmet27        | both     | copy            | Profile empty states ignore who is looking: visitors get owner instructions, owners get no action button                                                                            |
| [UI-137](findings-profile.md#ui-137)      | low      | profile      | cigdemahmet27        | web      | visual          | No-poster fallback splits titles mid-word                                                                                                                                           |
| [UI-138](findings-profile.md#ui-138)      | low      | profile      | cigdemahmet27        | mobile   | visual          | App cinema TabBar scrolls away inside the ListView                                                                                                                                  |
| [UI-139](findings-profile.md#ui-139)      | low      | profile      | cigdemahmet27        | mobile   | ux              | 'A list by you' on your own list pushes a second My cinema                                                                                                                          |
| [UI-140](findings-profile.md#ui-140)      | low      | profile      | cigdemahmet27        | mobile   | design-gap      | Profile photo uploads straight after picking, with no crop or confirm                                                                                                               |
| [UI-141](findings-profile.md#ui-141)      | low      | profile      | cigdemahmet27        | web      | ux              | After blocking, the blocker sees 'Cinema not found … owner keeps it private' with no Unblock path                                                                                   |
| [UI-142](findings-profile.md#ui-142)      | low      | profile      | cigdemahmet27        | both     | design-ux       | copy.md contradicts itself and the server on what deleting a diary entry removes                                                                                                    |
| [UI-143](findings-profile.md#ui-143)      | low      | profile      | cigdemahmet27        | web      | design-ux       | Design: stats open in a new tab, row actions are hover-only, disabled reasons are tooltip-only                                                                                      |
| [UI-144](findings-screenings.md#ui-144)   | low      | screenings   | itu-itis23-ciftcia22 | web      | function        | Create pages render the form for a room the user cannot see and fail only on submit                                                                                                 |
| [UI-145](findings-screenings.md#ui-145)   | low      | screenings   | itu-itis23-ciftcia22 | both     | copy            | '1 hours', 'THE VOTES ARE IN' after a creator pick, and the creator told '{own name} picks the film'                                                                                |
| [UI-146](findings-screenings.md#ui-146)   | low      | screenings   | itu-itis23-ciftcia22 | web      | function        | Change-time and change-event forms keep their first values and show stale data after a live update or reopen                                                                        |
| [UI-147](findings-screenings.md#ui-147)   | low      | screenings   | itu-itis23-ciftcia22 | mobile   | design-ux       | Mobile has no list of a room's Movie Nights and Film Events: older plans only by scrolling the chat                                                                                 |
| [UI-148](findings-social.md#ui-148)       | low      | social       | tahacali             | both     | ux              | A user with only conversations lands on an empty Rooms tab (web and app)                                                                                                            |
| [UI-149](findings-social.md#ui-149)       | low      | social       | Ysk18                | both     | design-ux       | Withdraw is hidden behind a 'Request sent' status pill (design and code)                                                                                                            |
| [UI-150](findings-social.md#ui-150)       | low      | social       | Ysk18                | web      | design-gap      | The matched moment is the generic text Dialog                                                                                                                                       |
| [UI-151](findings-social.md#ui-151)       | low      | social       | Ysk18                | both     | design-gap      | Verified flow is plainer than designed; the link field rejects 'example.com'; description limits disagree                                                                           |
| [UI-152](findings-social.md#ui-152)       | low      | social       | tahacali             | both     | copy            | A new invite code says 'Valid for 6 more days' in the app and a numeric US date on web                                                                                              |
| [UI-153](findings-social.md#ui-153)       | low      | social       | tahacali             | both     | copy            | 1:1 conversations reuse room wording and label every incoming bubble with the sender                                                                                                |
| [UI-154](findings-social.md#ui-154)       | low      | social       | tahacali             | mobile   | design-gap      | New… opens from the app bar, not the composer '+', and its sheet has no bottom padding                                                                                              |
| [UI-155](findings-social.md#ui-155)       | low      | social       | Ysk18                | mobile   | function        | Verification 'Sent' dates are formatted in UTC, a day early for Istanbul evenings                                                                                                   |
| [UI-156](findings-social.md#ui-156)       | medium   | social       | Ysk18                | both     | function        | A declined match request stays 'Request sent' after the pair matches, and the same person shows under both Received and Sent                                                        |
| [UI-157](findings-social.md#ui-157)       | medium   | social       | tahacali             | both     | function        | Accepting or declining a match request leaves its 'Match request from X' notification unread, so the bell keeps counting                                                            |
| [UI-158](findings-social.md#ui-158)       | medium   | social       | Ysk18                | both     | design-gap      | The verified intro promises 'Your account type on your cinema, like "Film club"', but no cinema shows it (not in the design, the API or either app)                                 |
| [UI-159](findings-identity.md#ui-159)     | medium   | identity     | eemreyazc            | web      | function        | After about 30 page loads a minute from one IP, the web app signs the user out with no message (a 429 on the startup refresh is treated as 'no session')                            |
| [UI-160](findings-identity.md#ui-160)     | medium   | identity     | eemreyazc            | web      | design-gap      | Landing page ships three dashed placeholder boxes reading 'APP SCREENSHOT · CINEMA PROFILE / FILM TWINS / MOVIE NIGHT RESULT'                                                       |
| [UI-161](findings-profile.md#ui-161)      | medium   | profile      | cigdemahmet27        | both     | missing-feature | Themed lobby motion (W-PROFILE-06) is not built: no 'house lights' entry, no shelf motion, no 'Coming soon' label on unreleased watchlist films                                     |
| [UI-162](findings-identity.md#ui-162)     | low      | identity     | eemreyazc            | mobile   | function        | Restarting the app while suspended shows Welcome (as if logged out) instead of the suspended screen                                                                                 |
| [UI-163](findings-social.md#ui-163)       | low      | social       | tahacali             | both     | design-ux       | The member who inherits a room when the owner leaves is never told                                                                                                                  |
| [UI-164](findings-social.md#ui-164)       | low      | social       | tahacali             | web      | ux              | A user removed while in the room keeps a stale info pane (themselves listed, '4 members', Leave room, Report room), and the text differs from copy.md                               |
| [UI-165](findings-social.md#ui-165)       | low      | social       | Ysk18                | web      | design-gap      | On web, 'Apply again' drops the Not approved / Tick removed card, so the reason disappears while the user rewrites the form                                                         |
| [UI-166](findings-admin.md#ui-166)        | low      | admin        | eemreyazc            | web      | ux              | The Suspend dialog's reason chip writes 'Spam: ' and the dialog accepts that prefix as the whole reason                                                                             |
| [UI-167](findings-admin.md#ui-167)        | low      | admin        | itu-itis23-ciftcia22 | web      | copy            | Flag-only confirmation promises 'moderators see a banner on every page', but the banner appears only inside /moderation                                                             |
| [UI-168](findings-social.md#ui-168)       | low      | social       | Ysk18                | both     | design-ux       | Users with a 1–4% match are listed as film twins with the same prominent 'Send request'                                                                                             |
| [UI-169](findings-admin.md#ui-169)        | low      | admin        | eemreyazc            | web      | a11y            | Admin Users search: two clear '×' buttons, weak focus, and an empty state that offers only 'Clear search' when filters also apply                                                   |
| [UI-170](findings-admin.md#ui-170)        | low      | admin        | eemreyazc            | web      | a11y            | Admin Users table: every row is two tab stops (the focusable <tr> and its `username` link)                                                                                          |
| [UI-171](findings-identity.md#ui-171)     | low      | identity     | eemreyazc            | mobile   | ux              | App: logging in again after the session ended always goes to Home, not back to the screen the user opened                                                                           |
| [UI-172](findings-profile.md#ui-172)      | low      | profile      | cigdemahmet27        | mobile   | error           | App profile photo: a damaged JPEG is refused with 'Use a JPEG, PNG or WebP image.'                                                                                                  |
| [UI-173](findings-profile.md#ui-173)      | low      | profile      | cigdemahmet27        | both     | ux              | 'Name and bio' pre-fills the username as display name, so a bio-only edit stores it (and it goes stale after a username change); the app editor is a short sheet                    |
| [UI-174](findings-screenings.md#ui-174)   | low      | screenings   | itu-itis23-ciftcia22 | both     | copy            | A night created with under an hour of voting at once tells everyone, the creator included, 'Voting … closes in an hour'                                                             |
| [UI-175](findings-social.md#ui-175)       | low      | social       | tahacali             | mobile   | copy            | App report sheet for a message names only the room, not whose message is reported                                                                                                   |
| [UI-176](findings-identity.md#ui-176)     | low      | identity     | eemreyazc            | both     | visual          | E-02 heading breaks 'e-mail' at the hyphen ('…with your e-' / 'mail'), in the design and the sent mail                                                                              |
| [UI-177](findings-mobile-shell.md#ui-177) | high     | mobile-shell | itu-itis23-ciftcia22 | mobile   | design-gap      | The app launches as the Flutter template: white window with the Flutter logo, the Flutter launcher icon, then a bare 'SOLARIS' text screen with dark status-bar icons               |
| [UI-178](findings-social.md#ui-178)       | high     | social       | tahacali             | mobile   | function        | App chat has no offline state, and a dropped connection is not noticed: no 'Reconnecting…', and messages sent meanwhile stay missing until the app is reopened                      |
| [UI-179](findings-mobile-shell.md#ui-179) | medium   | mobile-shell | itu-itis23-ciftcia22 | mobile   | ux              | Android Back on the Search, Rooms or Profile tab closes the app instead of returning to Home, and reopening starts over on Home                                                     |
| [UI-180](findings-identity.md#ui-180)     | medium   | identity     | eemreyazc            | mobile   | visual          | Auth forms and the room do not make room for the keyboard: the pinned submit dock squeezes the form ('BOTTOM OVERFLOWED' in landscape, hidden field, error cut in half in portrait) |
| [UI-181](findings-identity.md#ui-181)     | medium   | identity     | eemreyazc            | mobile   | function        | Auth links replace the stack: Log in opened from Create account has no back stack, so system Back closes the app while the on-screen arrow goes to Welcome                          |
| [UI-182](findings-social.md#ui-182)       | medium   | social       | Ysk18                | mobile   | function        | Film twins never updates live: an incoming request still shows 'Send request', and a withdrawn one keeps Accept/Decline and fails with 'This person isn't available.'               |
| [UI-183](findings-social.md#ui-183)       | medium   | social       | tahacali             | mobile   | ux              | The 'New message from X' banner pops up inside the open conversation with X and covers its header (back, name, ⋯) for 5 s on every message                                          |
| [UI-184](findings-profile.md#ui-184)      | medium   | profile      | cigdemahmet27        | mobile   | ux              | System Back silently throws away half-filled forms, including a review typed in 'Log a film'                                                                                        |
| [UI-185](findings-mobile-shell.md#ui-185) | medium   | mobile-shell | itu-itis23-ciftcia22 | mobile   | a11y            | With a badge showing, the bell and the Filters buttons are labelled only with the number ('2'), so TalkBack cannot tell them apart                                                  |
| [UI-186](findings-discovery.md#ui-186)    | medium   | discovery    | akifdundar           | mobile   | ux              | Filters sheet: Director and Actor suggestions open below the field, behind the soft keyboard                                                                                        |
| [UI-187](findings-identity.md#ui-187)     | medium   | identity     | eemreyazc            | both     | copy            | Privacy says 'nobody else can see' your ratings while the Diary that shows them is Public (design, copy.md, web and app)                                                            |
| [UI-188](findings-mobile-shell.md#ui-188) | low      | mobile-shell | itu-itis23-ciftcia22 | mobile   | visual          | In landscape, screen bodies ignore the display-cutout inset while the app bar and bottom nav respect it                                                                             |
| [UI-189](findings-identity.md#ui-189)     | low      | identity     | eemreyazc            | mobile   | ux              | Keyboard Enter does not move to the next field: Create account loses focus after Username, and the create forms only close the keyboard                                             |
| [UI-190](findings-screenings.md#ui-190)   | low      | screenings   | itu-itis23-ciftcia22 | mobile   | visual          | The date picker is US-formatted (Sunday-first week, 'Thu, Dec 17') while the form shows 'Thu 17 Dec' and 24-hour times                                                              |
| [UI-191](findings-social.md#ui-191)       | low      | social       | tahacali             | mobile   | copy            | Invite 'Copy' shows two overlapping confirmations on Android 13+, and says 'Code copied' although the whole invite sentence is copied                                               |
| [UI-192](findings-identity.md#ui-192)     | low      | identity     | eemreyazc            | mobile   | ux              | 'Google sign-in was cancelled.' snackbar covers the 'Create account' button on Welcome for 4 s                                                                                      |
| [UI-193](findings-screenings.md#ui-193)   | low      | screenings   | itu-itis23-ciftcia22 | mobile   | ux              | A room member who opens a decided Movie Night they did not join gets no Join and no explanation                                                                                     |
| [UI-194](findings-profile.md#ui-194)      | low      | profile      | cigdemahmet27        | mobile   | a11y            | Rating input is ten 24 dp half-star buttons in one size everywhere, not the designed adjustable control with a large log-sheet variant                                              |
| [UI-195](findings-social.md#ui-195)       | low      | social       | tahacali             | both     | function        | Messages keep trailing line breaks: a text ending in Enter shows an empty line in the bubble                                                                                        |
| [UI-196](findings-mobile-shell.md#ui-196) | low      | mobile-shell | itu-itis23-ciftcia22 | mobile   | visual          | Avatar initials and colours differ between screens for the same user ('D' and 'DE')                                                                                                 |
| [UI-197](findings-profile.md#ui-197)      | low      | profile      | cigdemahmet27        | mobile   | copy            | Film page says 'The rating above is your current one. Each diary entry keeps the rating you gave that time.' even under 'Not rated' with no entries                                 |
| [UI-198](findings-profile.md#ui-198)      | low      | profile      | cigdemahmet27        | mobile   | visual          | Film page Reviews section is inset twice as far as the rest of the page                                                                                                             |

---
