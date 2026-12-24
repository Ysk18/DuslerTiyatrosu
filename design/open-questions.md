# Open questions

Screen IDs link to the frames (paths relative to `design/`). `*` means every screen in that area.

Each item: the question, the screen IDs it affects, what the design does now (the default until the team decides) and who answers it. The design PR asks each owner their numbers; record the answer here and mark the item resolved.

1. _(Resolved: the requirement column of `screen-map.md` is filled in; server-only requirements are listed at its end.)_
2. _(Resolved: each diary entry shows the rating given in that log; the film page shows the current rating.)_
3. _(Resolved: Film Event in private conversations: no. Film Events exist only in rooms (FR-14.1); conversations offer New Movie Night only. (@itu-itis23-ciftcia22, #56))_
4. _(Resolved: Match %: whole percent 1–100, top 20 only. Scores ≤ 0 are never shown: `recommender` drops them, and clients show `round(score × 100)`. (@Ysk18, #56))_
5. _(Resolved: "Add to calendar" and "Open in maps": not in the first version (no requirement asks for them). They are still to remove from the frames (see below); they can go to the optional scope list of the Plan. (@itu-itis23-ciftcia22, #56))_
6. _(Resolved: Statistics page from the app: the app opens it already logged in. It gets a single-use code valid for 60 seconds and opens `/stats#code=…`. The code stays in the fragment, so it never reaches the server logs or the `Referer`. The web page exchanges the code for a web session and removes it from the address. A used or expired code falls back to [W-STATS-01.opened-from-the-app-log-in-first](web/diary-stats.dc.html#W-STATS-01.opened-from-the-app-log-in-first) (FR-01.20, #67). (@eemreyazc, #56))_
7. _(Resolved: Guest browsing in the app: web only. The app starts at Welcome; the Flutter router keeps room for public routes later. (@itu-itis23-ciftcia22, @eemreyazc, #56))_
8. **Web navigation.** Desktop uses a left sidebar plus a top bar. Is a top-only navigation preferred? Affects: all `W-*` desktop. Default: sidebar, collapsed to icons at 1024–1279. **Owner:** @cigdemahmet27 (web shell PR #46 uses a top navigation).
9. _(Resolved: Report comment: optional for every reason, "Other" included (FR-02.8). (@itu-itis23-ciftcia22, @eemreyazc, #56))_
10. **Invite code sharing until deep links exist.** How do people share an invite? Affects: M-CHAT and W-CHAT invite code frames. Default: share text with the 8-character code and the instruction "Rooms → Join with code". No link yet. **Owner:** @tahacali.
11. _(Resolved: Accent fill: #C0242F (3.3:1), still to change in the token file and the frames (see below). (whole team, #56))_
12. _(Resolved: FR-13.4, merged in #41, refreshes unvoted suggestions on join and on leave.)_
13. _(Resolved: Moderator suspensions: 1, 7 or 30 days, no custom length. FR-15.7 allows at most 30 days; longer suspensions are the Admin's (FR-04.4). (@itu-itis23-ciftcia22, #56))_
14. _(Resolved: Dismiss: no confirmation, with an Undo toast. The client sends the dismiss only after the toast closes, so the API needs no "reopen" route. (@itu-itis23-ciftcia22, #56))_
15. _(Resolved: Moderation shortcuts: as listed. (@itu-itis23-ciftcia22, #56))_
16. _(Resolved: E-mail sender: the display name is "Solaris Team"; the address comes from `MAIL_FROM` (the project Gmail address until the domain). (@eemreyazc, #56))_
17. _(Resolved: `{{support_text}}`: removed. The e-mails have no support line; the security mails keep their "if this wasn't you" step. The placeholder is still to remove from the e-mail pages (see below). (@eemreyazc, #56))_
18. _(Resolved: six sections — Profile, Diary (entries, watched shelves, individual ratings), Reviews, Lists, Watchlist, Statistics.)_
19. _(Resolved: Screens drawn in several files: the newest file wins. (whole team, #56))_
20. _(Resolved: Ratings needed for film twins: 10 (`MIN_RATINGS`, provisional; it may change after real data). (@Ysk18, #56))_
21. _(Resolved: Unmatching: none. Blocking ends contact. (@Ysk18, #56))_
22. _(Resolved: Blue tick: everywhere a name is shown; FR-03.4 is widened to match. `VerificationService::is_verified(&[UserId])` answers for a whole page. (@Ysk18, #56))_
23. _(Resolved: Rejection reason: an optional note of at most 500 characters, shown on the "Not approved" card when present. (@Ysk18, #56))_
24. _(Resolved: Delete account: added. Deleting is immediate and cannot be undone, confirmed with the password (or the username for Google-only accounts). An Admin must be demoted first (FR-01.19, UC-01.6, #67). The flow is still to draw in M-ACCOUNT-01 and W-ACCOUNT-01 (see below); its texts are in `copy.md`. (@eemreyazc, #56))_
25. _(Resolved: Privacy sections: six, with `Scope::Watchlist` (FR-02.3). The Privacy screen also gets the switch "Use my ratings for film twins", on by default (FR-02.12, #67). (@eemreyazc, #56))_
26. _(Resolved: `{{changed_at}}`: Europe/Istanbul, written with the zone, for example "19 Nov 2026, 14:05 (Istanbul time, UTC+3)". (@eemreyazc, #56))_
27. _(Resolved: Search scope: films and people only. People come from the films whose details are stored, so an actor who appears only in other films is found once one of their films has been opened. (@akifdundar, #56))_
28. _(Resolved: Attribution: as designed (TMDB in the film page footer and About, JustWatch next to "Where to watch"). **Changed:** a platform icon opens the platform's app or website on its **home page**, not on the film, because TMDB gives no per-film link. The frames are still to redraw (see below). (@akifdundar, #56))_
29. **Removed users and invite codes.** A removed user who tries a valid code sees "Invalid invite code", not "You were removed" (hidden-resource rule). OK, and does the API answer the same way? Affects: M-CHAT-06, W-CHAT-03. Default: same message. **Owner:** @tahacali.
30. **Notification types and placement.** The list of types (including "your report was reviewed" and "your content was removed") and the bell in the mobile app bar instead of a tab (FR-12.9). Affects: M-NOTIF-01, M-NOTIF-02, W-NOTIF-01, W-NOTIF-02, M-HOME-01. Default: as in `copy.md`. **Owner:** @tahacali.
31. **Not in chat.** Typing indicators, read receipts, reactions, editing, images and link previews are left out (not in the spec). Confirm. Affects: M-CHAT-10, W-CHAT-07. Default: none. **Owner:** @tahacali.
32. **Hidden sections.** A section hidden by privacy is simply missing, with no lock or placeholder (SC-02.1). The profile pages must follow this. Affects: M-PROFILE-01, W-PROFILE-01, M-PRIVACY-02. Default: missing. **Owner:** @cigdemahmet27.
33. **Statistics sharing.** "Share" copies the page link; who can open it follows the Statistics privacy level, and a "highest rated films of the year" row was added (not in FR-08.8). OK? Affects: [W-STATS-01](web/diary-stats.dc.html#W-STATS-01). Default: as designed. **Owner:** @cigdemahmet27.
34. **Quick logging and photos.** A "+" quick-log action and long-press on posters (not in the spec), square crop and compression before upload (NFR-16). Affects: M-DIARY-01, M-PROFILE-03, W-PROFILE-02. Default: as designed. **Owner:** @cigdemahmet27.
35. _(Resolved: States: a Movie Night stores `voting`, `awaiting_pick` (nobody said yes; the creator picks, [M-NIGHT-05.no-yes-creator-picks](mobile/night.dc.html#M-NIGHT-05.no-yes-creator-picks)), `scheduled`, `live`, `ended` and `cancelled`. A Film Event stores only whether it is cancelled; upcoming, today, started and past come from its date. "Time changed" is a flag on the card; "going" and "has ticket" are per user. (@itu-itis23-ciftcia22, #56))_
36. _(Resolved: Moderation item: blur as designed. The context is limited to a few messages before and after a reported message, read through an optional `ContentSource` method that chat implements after #60. (@itu-itis23-ciftcia22, #56))_
37. _(Resolved: Date pickers stop where the API stops: a Movie Night starts at most 180 days ahead, a Film Event at most 365 days (FR-13.1, FR-13.10, FR-14.1 through #74). The pickers on [M-NIGHT-02](mobile/night-events.dc.html#M-NIGHT-02), [W-NIGHT-03](web/night-events.dc.html#W-NIGHT-03), [M-EVENT-01](mobile/night-events.dc.html#M-EVENT-01) and [W-EVENT-01](web/night-events.dc.html#W-EVENT-01) offer no later date, so the apps never offer a time the server refuses. (@cigdemahmet27, @itu-itis23-ciftcia22, @eemreyazc, #70))_
38. _(Resolved: Passkeys: not built in this release ([ADR 0032](../docs/decisions/0032-passkeys-not-built.md); FR-01.16 is a Could). The frames stay as the drawn answer to FR-01.16 and are marked "not built" in `screen-map.md` and `copy.md`: W-AUTH-02's passkey button and `.passkey-not-recognised`, W-ACCOUNT-01's passkey row and `.google-only-no-passkeys`, and W-ACCOUNT-03. The web build leaves them out. (@eemreyazc, 2026-12-08))_
39. **Phone web shell.** The frames of [W-SYSTEM-05](web/shell.dc.html#W-SYSTEM-05) below 1024 px have no avatar, so three things have no drawn way: (a) a member's Settings and Log out, (b) Film twins and Coming soon while Home has no sections for them, (c) Search for a guest, who has no bottom bar. Built for now: the gear of My cinema (C-APP-BAR, "Profile also settings") opens the avatar menu, which also lists (b) and the staff pages, and a guest has a search icon next to Log in. Whole team.
40. **"Back to settings" on the verified status.** The pending and approved status pages dock "Back to settings" ([M-VERIFIED-04](mobile/verified.dc.html#M-VERIFIED-04)), but the page also opens from a verification notification, and Back then returns to Notifications (#455). Keep the label, or show "Back" when the page was not opened from Settings? Affects: M-VERIFIED-04. Default: "Back to settings", returning to the screen it came from. **Owner:** @Ysk18.

## Frame changes still to draw

The answers above that change frames. Since ADR 0029 the repository's copy of the design is the
source: draw each change by editing the `.dc.html` pages in `design/`, in the PR that builds it,
and move the entry to "Drawn" below.

- The slide of every C-SHELF row (below; decided by Akif, 2026-12-24): a row is shown until it scrolls into view, and its posters never wait hidden for more than 0.6 s (#505).
- Web start (decided by Akif, 2026-12-24): while the app starts, the Solaris mark is shown in the middle of the page (`apps/web/index.html`, `src/app/splash.ts`), after 200 ms and only until there is something to show. The frames have only the app's launch screen (M-SYSTEM-02).
- W-HOME-01 and the other C-SHELF rows: their posters slide in as W-PROFILE-06 `.shelves` draws it for a cinema.
- M-AUTH-01, W-AUTH-01, W-AUTH-02 to W-AUTH-06 (asked by Akif, 2026-12-24): the poster wall shows the most popular films' posters over its coloured tiles and drifts up without an end on the web too, with the TMDB credit on the page (NFR-28). The frames show coloured tiles, a still wall on the web and no credit.
- W-SEARCH-02 from 1280 px (user report, 2026-12-24, decided by Ahmet Enes Çiğdem): no filter side panel; the "Filters · n" button opens the filters in the dialog at every width, as below 1280 px. The frames still show the side panel.
- W-DIARY-03 (user report, 2026-12-24): the rating column is 124 px, not 110, so "Rating this log" in the 11 px mono token does not run into "Rewatch". The frames still show 110 px and a 10 px header.
- M-SOON-01, W-SOON-01 (user report, 2026-12-24, decided by Ahmet Enes Çiğdem): the films without a poster yet come last, in a "Posters to come" group after every month. The frames have no such group.
- W-AUTH-01 feature boxes (#488): taken out (asked by Akif and Ahmet Enes Çiğdem, 2026-12-24). The landing page is one screen: the title over the poster wall fills it. The frames still show the three boxes.
- `accent.fill` → #C0242F (11): the token file has it (frontend rebuild, 2026-12-15); frames still show the old red.
- E-01 to E-04: sender "Solaris Team", no `{{support_text}}` line (16, 17).
- M-ACCOUNT-01, W-ACCOUNT-01: the "Delete account" flow with the texts in `copy.md` (24).
- M-PRIVACY-01, W-PRIVACY-01: the "Use my ratings for film twins" switch (25).
- W-ADMIN-08, W-ADMIN-03: toasts without Undo for approving or rejecting an application, a suspension and a role change. Decisions are final in the API; a mistake is corrected with the opposite action (revoke the tick, lift the suspension, change the role back).
- M-FILM-01, W-FILM-01: platform icons open the platform's home page (28).
- Movie Night result and Film Event detail: remove "Add to calendar" and "Open in maps" (5).
- M-EVENT-02, W-EVENT-02: the edit form is not drawn. For a room moderator its venue, address, links and note are read-only, under the note in `copy.md` (#440; SR-24, decided by the screenings owner in #423).
- M-NIGHT-08, W-NIGHT-01: the state list includes `awaiting_pick` (35).
- M-NIGHT-02, W-NIGHT-03: the start date picker ends 180 days from today; M-EVENT-01, W-EVENT-01: 365 days (37).
- M-SAFETY-03, W-SAFETY-01: the unblock confirmation says "match requests", not "invitations" (Requirements Specification, #67).
- M-CHAT-05, W-CHAT-04: a room has several active invite codes (up to 10), and "New code" adds one instead of revoking the old one (frame B3 note); all three clients and the backend agree (#155).
- W-CHAT-07: "Reply" in the hover bar and the right-click menu, as in [M-CHAT-10.chat-message-long-press](mobile/privacy-safety.dc.html#M-CHAT-10.chat-message-long-press), and on both clients the quote above a reply: the author and a preview, "Spoiler", "Message deleted" or "This message is unavailable" (BG-CHAT-11).
- M-CHAT-10: the apps have no "You're offline" banner and no "{n} NEW MESSAGES" divider yet; the "Reconnecting…" / "Back online" banner and the Jump button's "{n} new" cover them for now (#157). Keep the two frames if they get built before the freeze, otherwise drop them.
- W-CHAT-07: the room header has a "Nights and events" link to the room's plans page (W-NIGHT-02, with New Movie Night and New Film Event); a Movie Night or Film Event card in the timeline opens its page. M-CHAT-10: New… (M-NIGHT-01) is an app bar button, and a card opens its screen (room links). In a private conversation (M-CHAT-09) New… and W-NIGHT-02 offer only a Movie Night, since a Film Event is refused there; once the user is removed from the room, neither New… nor the link is shown.
- W-NIGHT-04, W-NIGHT-05, W-EVENT-02: Report is the C-SAFETY-MENU ⋯ next to "Back to the room", for a member who does not manage the night or event, like M-NIGHT-04 and M-EVENT-02 in the app (FR-02.11, FR-15.5). The frames show a "Report" button only in the event pane, beside Edit and Cancel; draw the ⋯ on both detail frames and drop that button.
- M-CHAT-10, W-CHAT-07: the owner and room moderators see a blocked member's message as one collapsed line, "Message from a blocked user · Show", with the message's actions (more button on the web, long press in the app); no frame shows it yet (#269, SR-16, decided by @tahacali, ADR 0029).
- W-VERIFIED-02: "At least 20 characters." under Description while the text is shorter, and the error "Tell us a little about the account, in at least 20 characters." (#457).
- W-NOTIF-02: the error "Couldn't mark them as read. Try again." under the tabs, when Mark all as read fails (#457).
- After #59 is agreed: "Mark as spoiler" in the room moderator menu, the read-only banner for non-participants of a live night, and (if accepted) the film clock and the "spoiler at {time}" placeholder.

## Drawn

Frame changes from the list above that are now in the pages.

- W-PROFILE-01.profile-menu, the cinema ⋯ menu on the web (#186, ADR 0029): C-SAFETY-MENU closed and open in [W-PROFILE-01.safety-menu-states](web/auth-settings.dc.html#W-PROFILE-01.safety-menu-states) and in the design system's component index; the "Share cinema" toasts in [W-PROFILE-01.link-copied](web/cinema.dc.html#W-PROFILE-01.link-copied) and [W-PROFILE-01.copy-failed](web/cinema.dc.html#W-PROFILE-01.copy-failed); the report dialog for a user, without a context line, in [W-SAFETY-03.report-user](web/auth-settings.dc.html#W-SAFETY-03.report-user) and its thanks with "Also block" in [W-SAFETY-03.report-user-thanks](web/auth-settings.dc.html#W-SAFETY-03.report-user-thanks). ⋯ is now drawn only for a signed-in visitor: the visited cinema frames keep it, my own cinema frames lost it (confirmed by @eemreyazc, 2026-12-06).
- The pieces #155 took out of the chat frames are back, now that the API gives them (`docs/backend-gaps/chat.md`, BG-CHAT-04, -07, -08, -12): "Earlier codes" with "Revoked {date}" and "Expired {date}" in [W-CHAT-04.invite-codes-in-the-right-pane](web/chat.dc.html#W-CHAT-04.invite-codes-in-the-right-pane) and [M-CHAT-05](mobile/chat.dc.html#M-CHAT-05); "Since {date}" on the member rows of [W-CHAT-05.owner-view](web/chat.dc.html#W-CHAT-05.owner-view) (added) and [M-CHAT-08.on-mert](mobile/chat.dc.html#M-CHAT-08.on-mert); "Removed {date} by {name}" in [W-CHAT-05.removed-users](web/chat.dc.html#W-CHAT-05.removed-users) and [M-CHAT-08.removed-users](mobile/chat.dc.html#M-CHAT-08.removed-users), "by you" for my own removals and "{name} (deleted)" after the account is gone; "Mute counters" in the room info of the web (added, for example [W-CHAT-07.1600-all-three-panes](web/chat.dc.html#W-CHAT-07.1600-all-three-panes)) and in [M-CHAT-07.owner](mobile/chat.dc.html#M-CHAT-07.owner), and "Mute room" in [M-CHAT-10.room-header](mobile/privacy-safety.dc.html#M-CHAT-10.room-header).
