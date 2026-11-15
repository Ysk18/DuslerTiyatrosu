# Open questions

Screen IDs link to the frames (paths relative to `design/`). `*` means every screen in that area.

Each item: the question, the screen IDs it affects, and what the design does now (the default until the team decides).

1. **Requirement IDs.** The team will fill in the FR-xx.x column of `screen-map.md` in the repository. Affects: all screens. Default: empty.
2. _(Resolved: each diary entry shows the rating given in that log; the film page shows the current rating.)_
3. **Film Event in private conversations.** Allowed? Affects: M-NIGHT-_, W-NIGHT-_ (the "New…" menu). Default: no. Conversations offer only New Movie Night.
4. **Match % display.** Should we show a percentage at all, and how do we round it? Negative or very low similarity is never shown. Affects: M-TWINS-_, W-TWINS-_, profiles, member lists. Default: whole percent, 1–100, top 20 only; no negative scores anywhere.
5. **"Add to calendar" and "Open in maps".** Ship them? Affects: Movie Night result (M-NIGHT, W-NIGHT), Film Event detail (M-EVENT, W-EVENT). Default: optional. Add to calendar downloads an .ics file; Open in maps opens the map provider in a new tab or the maps app.
6. **Stats page login from the mobile app.** The app opens the web statistics page in the browser, which may have no session. Affects: [M-PROFILE-02](mobile/cinema.dc.html#M-PROFILE-02) (Year in film entry), [W-STATS-01.opened-from-the-app-log-in-first](web/diary-stats.dc.html#W-STATS-01.opened-from-the-app-log-in-first). Default: the web page asks to log in, then returns to the statistics. No token is passed in the URL.
7. **Guest browsing in the mobile app.** Can logged-out users browse public cinemas, films and search in the app, as on the web? Affects: [M-AUTH-01](mobile/auth.dc.html#M-AUTH-01), M-SEARCH-*, W-SEARCH (guest frames). Default: web only. The app starts at Welcome.
8. **Web navigation.** Desktop uses a left sidebar plus a top bar. Is a top-only navigation preferred? Affects: all W-* desktop. Default: sidebar, collapsed to icons at 1024–1279.
9. **Report reason list.** Confirmed as Spam, Harassment, Hate speech, Sexual content, Spoiler, Other. Does "Other" require the comment? Affects: every report entry point (M-SAFETY, W-SAFETY, W-MOD). Default: the comment stays optional for every reason.
10. **Invite code sharing until deep links exist.** How do people share an invite? Affects: M-CHAT and W-CHAT invite code frames. Default: share text with the 8-character code and the instruction "Rooms → Join with code". No link yet.
11. **Accent fill contrast in dark mode.** `accent.fill` (#B3202B) on `surface.0` is 2.97:1, just under the 3:1 non-text guideline. It is never the only signal, but should it become #C0242F (3.3:1)? Affects: all primary buttons and badges. Default: unchanged.
12. **Movie Night suggestions.** Up to 5 on creation. On join or leave, suggestions nobody has voted on are refreshed; voted and added films stay. Confirm the refresh also happens on leave. Affects: M-NIGHT-_, W-NIGHT-_. Default: refresh on join and leave.
13. **Moderator suspensions.** Moderators can suspend for 1, 7 or 30 days only. Is a custom length (up to 30 days) needed? Affects: W-MOD (Suspend author). Default: three fixed options.
14. **Dismiss in moderation.** Dismiss has no confirmation (content stays) but offers Undo. OK? Affects: W-MOD-*. Default: no confirmation, Undo toast.
15. **Moderation shortcuts.** J/K move, X reveal, D/R/S for Dismiss, Remove and Suspend, Esc close. Confirm with the moderators. Affects: W-MOD-*. Default: as listed.
16. **E-mail sender.** The mails come from a plain Gmail address until Solaris has its own domain. Which address and display name? Affects: E-01 to E-04. Default: display name "Solaris"; the address is a placeholder.
17. **`{{support_text}}`.** What goes in the support line of every e-mail (contact form, address)? Affects: E-01 to E-04. Default: one line provided by the backend.
18. _(Resolved: six sections — Profile, Diary (entries, watched shelves, individual ratings), Reviews, Lists, Watchlist, Statistics.)_
19. **Screens drawn in several design files.** Some screens appear in more than one file (for example [M-HOME-01](web/home-notifications.dc.html#M-HOME-01) is shown at the end of the sign-up flows and in the Home file). Those frames carry the same ID as flow steps. When the screens are rebuilt in code, use the frame without a suffix, or the latest file, as the reference. Default: the newest file wins.
