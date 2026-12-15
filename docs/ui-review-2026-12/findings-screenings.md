# UI/UX review 2026-12: screenings findings (26)

Back to the [summary](README.md).

<a id="ui-021"></a>

## UI-021 · high · Movie Night and Film Event cards in a room are generic stubs ('Movie Night · Open'): no title, film, time, state or action

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` (with tahacali) · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-01, W-EVENT-03, M-NIGHT-08, M-EVENT-03, W-CHAT-07, M-CHAT-10
- **Viewports:** desktop, laptop, tablet, phone, smallphone, phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-screenings-01, mobile-screenings-nav-01; code code-screenings-02, code-social-09

### Observed

- (code-screenings-02) Web Timeline renders a card as a link with the label 'Movie Night'/'Film Event' and 'Open' (apps/web/src/features/chat/Timeline.tsx:488-503; seen in d-21-room-with-cards.png). Mobile renders a ListTile with 'Movie Night' and the message's creation time (apps/mobile/lib/features/chat/room_screen.dart:1200-1225). The RoomCard DTO carries only {id, type}, so neither client knows the night's title, start, state or winner without fetching it. As a result, the room never shows 'Voting closes in…', 'x of y voted', 'Time changed', 'Cancelled by {name}', 'Voting has closed.' or 'This event has started.' (copy.md 197-198, 204), and two cards for different nights cannot be told apart.

- (code-social-09) The message's card carries only {id, type} (contract RoomCard). Web Timeline.tsx:485-506 renders a Link 'Movie Night · Open'. Mobile room_screen.dart:1200-1218 renders ListTile('Movie Night', post time). Cancelled, removed, voting and live plans all look the same, and removed ones still link to an unavailable page.

Seen by walkers:

- web-screenings-01 (web; desktop, laptop, tablet, phone, smallphone): Movie Night and Film Event cards in the room are a bare 'Movie Night · Open' button: no title, date, state, film or action
- mobile-screenings-nav-01 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): Movie Night and Film Event cards in a room are bare 'Movie Night 02:03' tiles: no title, film, time, state, vote count or Join/Details

Native check (Android 15 emulator): reproduced. The room card reads 'Movie Night · 06:06' (time posted): no film, start time (07:15), state or action.

### Expected

screen-map W-NIGHT-01 states .movie-night-states/.movie-night-states-continued/.in-a-live-timeline/.phone-timeline, W-EVENT-03 .states/.cancelled-past, M-NIGHT-08 .card-in-the-room-voting/.6-of-7-voted/.time-changed/.cancelled/.too-late-to-join, M-EVENT-03 .event-changed/.event-cancelled/.already-started (FR-13.6, FR-13.10, FR-13.11, FR-14.2, FR-11.15).

C-NIGHT-CARD and C-EVENT-CARD (components.md), W-NIGHT-01 and W-EVENT-03 states, and M-NIGHT-08 and M-EVENT-03: state badge, title, date, participants, counters, Vote/Join/Going and Details.

### Steps

- web-screenings-01: demo07 creates room 'Screening Review Club', 5 Movie Nights (voting, nobody-said-yes, decided/live, cancelled x2) and 2 Film Events (one changed+cancelled, one later removed by a moderator). Open /rooms/<id> as demo07 or demo08.
- mobile-screenings-nav-01: demo16: Rooms > Create private room 'Night Walk Club' > New… > New Movie Night > Create; New… > New Film Event > Create; create a second night and cancel it. Re-open the room (demo16, demo17, demo19).

### Evidence

![UI-021 evidence 1: mod-desktop-26-demo08-room.png](img/UI-021-1.webp)

![UI-021 evidence 2: p-night08-room-card.png](img/UI-021-2.webp)

![UI-021 evidence 3: design-W-NIGHT-01-0.png](img/UI-021-3.webp)

_11 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) apps/web/src/features/chat/Timeline.tsx:486-506

### Cause

(code-screenings-02) The card was wired as a bare link while the screenings cards were never built. Their data (MovieNight/FilmEvent) is not part of RoomCard.

(code-social-09) chat (layer 4) cannot read screenings (layer 5), so the card slot was filled with a placeholder, and no screenings-owned card component exists.

- `apps/web/src/features/chat/Timeline.tsx:488`
- `apps/mobile/lib/features/chat/room_screen.dart:1200`
- `contracts/openapi.json`
- `apps/web/src/features/chat/Timeline.tsx:485`

### Fix

- (code-screenings-02) Add a screenings-owned card component (web `NightCard`/`EventCard` in features/screenings, mobile `NightCard`/`EventCard` in features/screenings) that loads `/api/movie-nights/:id` or `/api/film-events/:id`. Better: let the room timeline API embed a small summary (title, starts_at, state, finished_voters/participant_count, winner, cancelled, changed) to avoid N requests. Render the design states, and reload on 'screenings.night_updated'/'event_updated'. Chat (tahacali) only mounts the component.

- (code-social-09) Have screenings export NightCard and EventCard widgets and components that take the id, fetch GET /api/movie-nights/{id} or /api/film-events/{id} (bounded by the 50-message history page), and render the C-NIGHT-CARD and C-EVENT-CARD states, including cancelled and removed. Chat renders them in the card slot. Owner review: `itu-itis23-ciftcia22` and `tahacali`.

Co-owners to involve: tahacali.

---

<a id="ui-022"></a>

## UI-022 · high · Film posters, titles and usernames on every screenings screen are plain text: no link to the film page or the user's cinema

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-04, W-NIGHT-05, W-EVENT-02, W-EVENT-01, W-NIGHT-02, W-HOME-01, M-NIGHT-03, M-NIGHT-04, M-NIGHT-05, M-EVENT-02, W-MOD-01
- **Viewports:** desktop, laptop, tablet, phone, smallphone, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-screenings-02; code code-screenings-01

### Observed

Web: the shared parts are plain elements. UserName is a <span> (parts.tsx:19-30) and Poster is an <img>/<div> (parts.tsx:33-53). The film title in CandidateRow (MovieNightPage.tsx:184), Result (MovieNightPage.tsx:300), the FilmEventPage header (FilmEventPage.tsx:82), the Pick radios (MovieNightPage.tsx:257), the FilmSearch results (parts.tsx:180-184) and the Plans rows (RoomPlansPage.tsx:196-199) are text. The People and Going chips (MovieNightPage.tsx:360-364, FilmEventPage.tsx:110-114) are <li><UserName/></li>. The TicketCards poster (TicketCards.tsx:51) has no link either; only its title links to the event. The queue shows '@{author_name}' as text (QueuePage.tsx:172, ItemPanel.tsx:84). Mobile has the same gap: _CandidateTile is a ListTile with no onTap (movie_night_screen.dart:402-423), _Result's Poster and title are not tappable (movie_night_screen.dart:466-482), the FilmEventScreen header row is not tappable (film_event_screen.dart:131-164), and UserChip is a Chip with no onPressed (screenings_parts.dart:79-105).

Seen by walkers:

- web-screenings-02 (web; desktop, laptop, tablet, phone, smallphone): Films and people on screenings pages are not clickable (candidates, winner, event film, participants, going list, search results)

Native check (Android 15 emulator): reproduced. The winner poster and the participant chip on the night do nothing when tapped; the event's film poster and 'going' chip are not links either.

### Expected

Every film opens W-FILM-01 / M-FILM-01, and every user opens W-PROFILE / M-PROFILE (/u/:username). screen-map lists 'Goes to M-FILM-01' for M-EVENT-02 and M-NIGHT-03 → M-EVENT-02/M-FILM-01. Note: the routes are '/film/:id' on both clients (apps/web/src/features/catalog/routes.tsx:9, apps/mobile/lib/app/routes.dart:55-56), not '/films/:id' as the walk suggested.

### Steps

- web-screenings-02: Open /movie-nights/<id> (voting): click a candidate poster or title. Open a decided night: click the winner poster or title. Open /film-events/<id>: click the film poster or title. Click a participant or going chip. On /moderation, click '`demo07`' on a queue item.

### Evidence

![UI-022 evidence 1: d-12-night-voted-yes.png](img/UI-022-1.webp)

![UI-022 evidence 2: 82-night-picked.png](img/UI-022-2.webp)

![UI-022 evidence 3: r1-desktop-n3.png](img/UI-022-3.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) apps/web/src/features/screenings/parts.tsx:19-54

- (walker/reviewer note) apps/web/src/features/screenings/MovieNightPage.tsx:170-185,318-330

### Cause

The shared Poster and UserName (web) and Poster and UserChip (mobile) were written as display-only parts, and no screen wraps them.

- `apps/web/src/features/screenings/parts.tsx:19`
- `apps/web/src/features/screenings/parts.tsx:33`
- `apps/web/src/features/screenings/MovieNightPage.tsx:184`
- `apps/web/src/features/screenings/MovieNightPage.tsx:300`
- `apps/web/src/features/screenings/FilmEventPage.tsx:82`
- `apps/web/src/features/screenings/RoomPlansPage.tsx:196`
- `apps/web/src/features/screenings/TicketCards.tsx:51`
- `apps/web/src/features/moderation/QueuePage.tsx:172`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:402`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:466`
- `apps/mobile/lib/features/screenings/film_event_screen.dart:131`
- `apps/mobile/lib/features/screenings/screenings_parts.dart:79`

### Fix

Web: add an optional `filmId` to Poster and make a FilmLink (`<Link to={`/film/${id}`}>`) used for the poster and title in CandidateRow, Result, FilmEventPage, Pick and TicketCards. Make UserName render `<Link to={`/u/${encodeURIComponent(username)}`}>`. Keep the FilmSearch results' poster/title linking in a new tab or not at all, since they are a picker. Mobile: give _CandidateTile `onTap: () => context.push(Routes.filmOf(film.id))`, wrap the _Result and event header Poster/title in InkWell with the same route, and make UserChip an ActionChip that pushes '/u/${user.username}'. Moderation: link '`author`' to pages.userHistory(author_id).

---

<a id="ui-023"></a>

## UI-023 · high · Join/Leave and the voting status sit at the bottom of the night page, after all candidates

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-04
- **Viewports:** desktop, phone
- **Sources:** walks web-screenings-03; code code-screenings-03

### Observed

MovieNightPage renders Header → Voting (counter + candidates + add film) → People (participants, Join/Leave) → Manage (MovieNightPage.tsx:57-72). Join lives in People (MovieNightPage.tsx:367-376), so with 6-10 candidates it is below the fold. Voting hides the vote buttons when !me.participant (mayVote, MovieNightPage.tsx:110 and 190) and gives no hint. The join hint 'Joining refreshes the suggestions nobody has voted on.' is not in the code.

Seen by walkers:

- web-screenings-03 (web; desktop, phone): Non-participants cannot see 'Join' without scrolling: it sits below the whole candidate list

### Expected

W-NIGHT-04.detail-in-the-right-pane / W-NIGHT-01: the header holds '{n} going · {x} of {y} voted · Closes …' with Join (or Vote) and the hint.

### Steps

- web-screenings-03: As demo08 (room member, not in the night) open /movie-nights/<n1> at 1440x900. Repeat as demo09 at 390x844.

### Evidence

![UI-023 evidence 1: d-31-demo08-night-not-joined.png](img/UI-023-1.webp)

![UI-023 evidence 2: design-W-NIGHT-01-0.png](img/UI-023-2.webp)

![UI-023 evidence 3: v-phone-demo09-night-first-view.png](img/UI-023-3.webp)

### Cause

Participation was built as part of the People section, which renders after the candidates.

- `apps/web/src/features/screenings/MovieNightPage.tsx:57`
- `apps/web/src/features/screenings/MovieNightPage.tsx:367`

### Fix

Move the Join/Leave button and the counter into Header (or a status bar right under it), and show the join hint when `open && !night.me.participant`. Keep the People chips where they are.

---

<a id="ui-024"></a>

## UI-024 · high · No voting stage on web: inline No/Yes per row, no card stage, keyboard voting, all-voted state or per-person marks

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-04
- **Viewports:** desktop, laptop, tablet, phone
- **Sources:** walks web-screenings-04; code code-screenings-04

### Observed

Voting is only CandidateRow's two buttons (MovieNightPage.tsx:190-213). The code has no voting-stage component, no key handlers (← → Backspace Esc, NFR-35), no 'You voted on every film' state, no 'CANDIDATES · n / 10' header, and no participant voted ticks (participants are plain chips, MovieNightPage.tsx:359-365). The night is a separate route, not the room's right pane.

Seen by walkers:

- web-screenings-04 (web; desktop, laptop, tablet, phone): Voting is an inline list of ✕ No / ✓ Yes buttons: no swipe/card voting stage, no 'voted on every film' state, no per-person voted marks

### Expected

W-NIGHT-04 .voting-stage, .vote-cast, .all-voted, .voting-phone, .detail-in-the-right-pane (FR-13.5, NFR-35).

### Steps

- web-screenings-04: As demo08 join /movie-nights/<n1> and vote on each candidate. Compare with design C1–C7.

### Evidence

![UI-024 evidence 1: d-33-demo08-night-all-voted.png](img/UI-024-1.webp)

![UI-024 evidence 2: design-W-NIGHT-04-0.png](img/UI-024-2.webp)

![UI-024 evidence 3: design-W-NIGHT-04-2.png](img/UI-024-3.webp)

_2 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The web screen was built as a minimal list. The stage and its states were not implemented.

- `apps/web/src/features/screenings/MovieNightPage.tsx:106`
- `apps/web/src/features/screenings/MovieNightPage.tsx:159`

### Fix

Add a VotingStage component, opened by 'Vote' from the header: one card at a time, 'n OF m' progress, large No/Yes buttons, ArrowLeft/ArrowRight/Backspace/Escape handlers, and an all-voted panel with 'Review my votes / Back to the room'. Show the candidate count and 'Not voted / Yes / No' pills in the list.

---

<a id="ui-025"></a>

## UI-025 · high · Candidate row vote buttons shrink and wrap on phones (no shrink-0 / min-w-0)

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-04
- **Viewports:** phone, smallphone
- **Sources:** walks web-screenings-05; code code-screenings-05

### Observed

In CandidateRow the text column is `flex flex-1 flex-col` with no min-w-0 or truncation (MovieNightPage.tsx:183). The button group is `flex gap-2` with no shrink-0 (MovieNightPage.tsx:191), and the buttons' base style has no whitespace-nowrap (ui.ts button class). At 390/360 a long title ('Lost in Translation') takes the space, and the flex algorithm shrinks the buttons until '✕ No' breaks into two lines (phone-night.png).

Seen by walkers:

- web-screenings-05 (web; phone, smallphone): On phones the No/Yes buttons wrap and change width row by row, so buttons are misaligned

### Expected

Fixed-size vote buttons that never wrap, and a title that clamps to 2 lines (W-NIGHT-04.voting-phone).

### Steps

- web-screenings-05: demo07 opens /movie-nights/<n1> at 390x844 and 360x740.

### Evidence

![UI-025 evidence 1: phone-night.png](img/UI-025-1.webp)

![UI-025 evidence 2: design-W-NIGHT-04-5.png](img/UI-025-2.webp)

![UI-025 evidence 3: smallphone-night.png](img/UI-025-3.webp)

### Cause

Missing flex constraints (min-w-0, shrink-0, whitespace-nowrap).

- `apps/web/src/features/screenings/MovieNightPage.tsx:183`
- `apps/web/src/features/screenings/MovieNightPage.tsx:191`
- `apps/web/src/features/screenings/ui.ts:7`

### Fix

Use `<div className="flex min-w-0 flex-1 flex-col">` with `line-clamp-2` on the title, `<div className="flex shrink-0 gap-2">` on the button group, and add `whitespace-nowrap` to the shared button class. Below sm, consider stacking the buttons under the text as full-width pills.

---

<a id="ui-026"></a>

## UI-026 · high · Result, countdown and live night are a small inline block; the mobile clock never ticks, so 'Starts in' and Join go stale

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** both · **Kind:** missing-feature · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-05, M-NIGHT-05, M-NIGHT-06, M-NIGHT-07, M-NIGHT-03
- **Viewports:** desktop, phone, phone 390x844, smallphone 360x740, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-screenings-11, mobile-screenings-nav-05; code code-screenings-11

### Observed

Web Result (MovieNightPage.tsx:281-334) shows an eyebrow, the title, 'Starts in {left}' and 'Now playing'. It has no 'n of m said yes', 'Add to calendar (.ics)', 'Live until hh:mm', or link to the room chat (Back to the room is only in the header). The pick list uses bare native radios with no posters (MovieNightPage.tsx:249-256). Mobile _Result computes `timeLeft(night.startsAt, screeningsClock())` in build (movie_night_screen.dart:460), and MovieNightScreen has no Timer, so nothing rebuilds it. The same frozen clock drives `_voting` (movie_night_screen.dart:180) and `_people` (286-288): after the deadline passes on an open screen, 'voting closes in 1 min', Vote, Add a film and Join stay visible until something reloads, and the server then refuses. The state moves to live only on a reload or live frame; the live frame is not delivered in the review's web build of Flutter, but it works on devices. There are no M-NIGHT-06 or M-NIGHT-07 screens and no ScreenIds for them (apps/mobile/lib/app/screen_ids.dart:47-53). Web has a useNow(30 s) tick (ui.ts:59-66), so its countdown does update.

Seen by walkers:

- web-screenings-11 (web; desktop, phone): Result, countdown and live states are minimal, and the copy is wrong after a creator pick
- mobile-screenings-nav-05 (mobile; phone 390x844, smallphone 360x740): No Countdown (M-NIGHT-06) or Live night (M-NIGHT-07) screen; the result's 'Starts in' is frozen and a live night has no way into the watch party

Native check (Android 15 emulator): reproduced. The result is a small inline block. The clock never ticks: 'voting closes in 3 min' stayed past the 06:15 deadline; 'Starts in 58 min' still showed at 06:18:44. The decided state did arrive live at about 06:16.

### Expected

W-NIGHT-05 .winner-and-countdown/.last-minute/.live/.result-phone. M-NIGHT-05 hero with 'Add to calendar' and 'Countdown'. M-NIGHT-06.film-leader with a ticking countdown. M-NIGHT-07.live with elapsed timer and 'Join the night' to the room. M-NIGHT-08.too-late-to-join for non-participants.

### Steps

- web-screenings-11: Night n2: deadline passed with all No votes → creator picks via radio list. Night n3: Yes vote → countdown → live at start.
- mobile-screenings-nav-05: demo16: change the night's time to vote close 02:20 and start 02:35 (today). demo16+17 vote. Open the night at 02:21 and again at 02:22:30, then at 02:36 (demo17, and demo19 who joined the room after the vote).

### Evidence

![UI-026 evidence 1: r1-desktop-n2.png](img/UI-026-1.webp)

![UI-026 evidence 2: p-night05-result.png](img/UI-026-2.webp)

![UI-026 evidence 3: design-W-NIGHT-05-0.png](img/UI-026-3.webp)

_13 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Only the minimal result was built. The mobile screen reads the clock in build without a periodic rebuild.

- `apps/web/src/features/screenings/MovieNightPage.tsx:281`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:460`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:180`
- `apps/mobile/lib/app/screen_ids.dart:47`

### Fix

Mobile: add a `Timer.periodic` (1 s in the last minute, 30 s otherwise) in _MovieNightScreenState that calls setState, and reload the night when voting_deadline or starts_at passes. Build M-NIGHT-06 (countdown route /movie-nights/:id/countdown) and a live state with an elapsed timer and a 'Join the night' button that opens /rooms/:room. Both: add an .ics download built client-side from starts_at/ends_at, a 'said yes' count if the API exposes it, and a 'Too late to join' line for non-participants once voting has closed.

---

<a id="ui-027"></a>

## UI-027 · high · Mobile night/event details are plain ListViews: Join is last, buttons stretch full width on tablets, Leave touches the chips

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** M-NIGHT-03, M-EVENT-02
- **Viewports:** phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-06; code code-screenings-23

### Observed

MovieNightScreen's body is a ListView: header, voting (counter, candidates, Vote/Add) and then _people with Join/Leave (movie_night_screen.dart:138-157, 300-327). Join comes after every candidate. ListView stretches its children, so the FilledButton/OutlinedButton fill the width (788px at 820 tablet). There is no maxWidth constraint. The participants Wrap has no runSpacing, and there is no SizedBox between it and Join/Leave (movie_night_screen.dart:296-307), so they touch. The app bar title is the constant 'Movie Night' (line 122), with the title in the body. FilmEventScreen has the same structure (film_event_screen.dart:128-262) and no hero.

Seen by walkers:

- mobile-screenings-nav-06 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): Movie Night and Film Event detail screens are plain lists, far from their design, and the main action sits low on the screen

Native check (Android 15 emulator): partly reproduced. Plain ListView; the full-width Leave sits right under the participant chip. On a decided night a non-participant sees no Join at all (now UI-193), so 'Join is last' was not seen; tablet width not opened.

### Expected

A4 M-NIGHT-03 (title and room in the app bar with ⋯, PROGRAMME block with the countdown, avatar row with Join at the top, CANDIDATES n OF 10 with vote chips). C4 M-EVENT-02.event-detail-ticket-on.

### Steps

- mobile-screenings-nav-06: demo17 (non-participant) opens the night from the room card. demo16 opens the Film Event and turns 'I have a ticket' on. Repeat at tablet 820.

### Evidence

![UI-027 evidence 1: p17-night03-nonparticipant.png](img/UI-027-1.webp)

![UI-027 evidence 2: night-events-fr10.png](img/UI-027-2.webp)

![UI-027 evidence 3: p-night08-card.png](img/UI-027-3.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The screens were built as a linear list without the designed sections or width constraints.

- `apps/mobile/lib/features/screenings/movie_night_screen.dart:138`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:296`
- `apps/mobile/lib/features/screenings/film_event_screen.dart:128`

### Fix

Restructure: put the night title in the AppBar, then a programme/status card with Join/Leave (or Vote) at the top, participants, and the candidates. Wrap the body in `Center(child: ConstrainedBox(maxWidth: 600))`. Put buttons in `Align(alignment: Alignment.centerLeft)` or a Row so they keep their intrinsic width. Add `runSpacing: SolarisSpacing.s2` and a `SizedBox(height: s3)` between groups.

---

<a id="ui-077"></a>

## UI-077 · medium · After a vote the counter stays '0 of 1 voted' and the chosen button only gets a coloured border

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-04
- **Viewports:** desktop
- **Sources:** walks web-screenings-06; code code-screenings-06

### Observed

The counter shows finished_voters, i.e. people who voted on every candidate (MovieNightPage.tsx:126; domain::finished_voters in crates/screenings/src/domain.rs:266). One vote leaves it unchanged, and there is no personal count. The selected state only adds `border-emerald-400 text-emerald-300` or orange to an outline button (MovieNightPage.tsx:197, 207), with no fill, so it depends on colour alone. aria-pressed is set, which is good.

Seen by walkers:

- web-screenings-06 (web; desktop): After voting, the counter still says '0 of 1 voted' and the chosen vote is hard to see

### Expected

W-NIGHT-04.vote-cast: filled 'Yes'/'No' pills and 'Not voted' for the rest, plus a personal progress line such as 'You voted on 1 of 6 films'.

### Steps

- web-screenings-06: demo07 creates a night with 6 candidates and votes Yes on one film.

### Evidence

![UI-077 evidence 1: d-12-night-voted-yes.png](img/UI-077-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The group-level counter is the only feedback, and the selected style is a tint.

- `apps/web/src/features/screenings/MovieNightPage.tsx:126`
- `apps/web/src/features/screenings/MovieNightPage.tsx:197`

### Fix

Compute `mine = night.candidates.filter(c => c.my_vote !== null).length` and show 'You voted on {mine} of {n} films · {finished} of {participants} finished'. Use a filled selected style (e.g. `bg-emerald-700 text-white border-transparent`) plus the ✓/✕ glyph.

---

<a id="ui-078"></a>

## UI-078 · medium · Add a film does not know the current candidates: duplicates look addable, refusals show far away, a full list still offers search

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** both · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-04, M-NIGHT-03
- **Viewports:** desktop, phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-screenings-07, mobile-screenings-nav-09; code code-screenings-07

### Observed

Web: FilmSearch has no notion of the current candidates (parts.tsx:114-202), and every result keeps its 'Add' button (parts.tsx:186-194). The add call's error goes to Voting's ErrorLine above the candidate list (MovieNightPage.tsx:130, 150-152). FilmSearch is shown whenever mayVote, even with 10 candidates (MovieNightPage.tsx:145), and the query is not cleared after a successful add. Mobile: pickFilm returns any film and closes the sheet (screenings_parts.dart:203-208, 299). addCandidate then fails and ErrorText appears at the top of the night (movie_night_screen.dart:146, 210-221). The 'Add a film' button is also offered when the list is full. Neither client shows 'The list is full (10 films). Votes decide from here.' (copy.md:205).

Seen by walkers:

- web-screenings-07 (web; desktop): Add a film: the duplicate error appears at the top of the page, off-screen, and already-added results still say 'Add'
- mobile-screenings-nav-09 (mobile; phone 390x844): 'Add a film' lets you pick a film that is already a candidate, then shows an error on the page behind

Native check (Android 15 emulator): reproduced. 'Spirited' search offers Spirited Away (already a candidate) as addable; 'This film is already a candidate.' appears at the top of the night after the sheet closes.

### Expected

W-NIGHT-04.add-a-film-full-or-duplicate and M-NIGHT-03.film-already-a-candidate / .candidate-list-full: results already in the list are marked 'Already a candidate' with a disabled 'Added' button, the count 'Candidates: 9 / 10' is shown, the refusal sits next to the search, and when the list is full the search is replaced by the info line.

### Steps

- web-screenings-07: In the voting night, search 'Whiplash' and press Add. Press Search and Add again.
- mobile-screenings-nav-09: demo16 night detail > Add a film > type 'Stalker' > Enter > tap the result.

### Evidence

![UI-078 evidence 1: d-11-night-film-duplicate.png](img/UI-078-1.webp)

_6 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The film picker is generic (also used for the event film) and is not given the night's candidates. Refusals are routed to the page-level error.

- `apps/web/src/features/screenings/parts.tsx:186`
- `apps/web/src/features/screenings/MovieNightPage.tsx:145`
- `apps/mobile/lib/features/screenings/screenings_parts.dart:203`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:192`

### Fix

Pass `taken: Set<number>` (candidate film ids) to FilmSearch/pickFilm, render 'Added' disabled for those, and show '{n} / 10'. Run the add inside the search component and show its error there (web), or keep the sheet open and show ErrorText in the sheet (mobile). Hide the search and show copy.md:205 when `candidates.length >= 10`. Clear the query after a successful add.

---

<a id="ui-079"></a>

## UI-079 · medium · The poster placeholder prints the full film title in a 32-40 px box: text spills or stretches rows

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-04, W-NIGHT-02, W-EVENT-01, W-HOME-01
- **Viewports:** desktop, phone
- **Sources:** walks web-screenings-07, web-screenings-13; code code-screenings-08

### Observed

Poster's fallback renders `{film.title}` with text-xs and p-1 in whatever width the caller gives (parts.tsx:46-51). In FilmSearch it is w-8 (parts.tsx:181), so 'Whiplash' overflows onto the title. In the Plans list it is w-10 (RoomPlansPage.tsx:196, 228), where 'In the Mood for Love' wraps to 5 lines and makes the row taller than its 2:3 box. TicketCards uses w-12. There is no overflow-hidden. This is visible wherever TMDB has no poster, locally and for films without posters in production.

Seen by walkers:

- web-screenings-07 (web; desktop): Add a film: the duplicate error appears at the top of the page, off-screen, and already-added results still say 'Add'
- web-screenings-13 (web; desktop, phone): The Plans list puts newest-created first (cancelled on top), has no room name, and rows are misaligned

### Expected

A fixed 2:3 block that never grows. Tiny sizes show an icon or initials, not the title.

### Steps

- web-screenings-07: In the voting night, search 'Whiplash' and press Add. Press Search and Add again.
- web-screenings-13: Open /rooms/<id>/plans after creating 5 nights and 2 events, 2 of them cancelled.

### Evidence

![UI-079 evidence 1: d-11-night-film-duplicate.png](img/UI-079-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The fallback has no overflow handling and is the same for every size.

- `apps/web/src/features/screenings/parts.tsx:46`
- `apps/web/src/features/screenings/parts.tsx:181`
- `apps/web/src/features/screenings/RoomPlansPage.tsx:196`

### Fix

Add `overflow-hidden shrink-0` to the fallback and `line-clamp-3 break-words` on the text. When size is 'w92' (thumbnails), render a film icon or initials instead of the title.

---

<a id="ui-080"></a>

## UI-080 · medium · 'New…' is a separate Plans page behind a quiet text link; create forms are full pages without room context or Cancel

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-02, W-NIGHT-03, W-EVENT-01
- **Viewports:** desktop, laptop, tablet, phone
- **Sources:** walks web-screenings-08; code code-screenings-09

### Observed

The room header only has a 'Nights and events' quiet link (apps/web/src/features/chat/RoomPane.tsx:87-96) to RoomPlansPage, which carries the W-NIGHT-02 test id (RoomPlansPage.tsx:162-184). The create forms are routes (routes.tsx) using PageFrame with 'Back to the room' (CreateMovieNightPage.tsx:63-65, CreateFilmEventPage.tsx:68-70 in file). They have no room name or Cancel button and no character counters. Title maxLength is 80 (CreateMovieNightPage.tsx:74, design 60) and note maxLength is 500 (EventFields.tsx:64, design 300). Festival link comes before Ticket link (EventFields.tsx:62-63).

Seen by walkers:

- web-screenings-08 (web; desktop, laptop, tablet, phone): The New… menu is a separate 'Plans' page, and the create forms are full pages that lose the room context

### Expected

W-NIGHT-02 'New…' dialog from '+' in the room header/composer with the two explanations. W-NIGHT-03/W-EVENT-01 as dialogs over the room with a room eyebrow, counters and Cancel + Create.

### Steps

- web-screenings-08: In a room click 'Nights and events' → 'New Movie Night' / 'New Film Event'.

### Evidence

![UI-080 evidence 1: d-04-plans-empty.png](img/UI-080-1.webp)

_5 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The flows were built as pages, and the design's dialog layer was not used.

- `apps/web/src/features/chat/RoomPane.tsx:87`
- `apps/web/src/features/screenings/RoomPlansPage.tsx:162`
- `apps/web/src/features/screenings/CreateMovieNightPage.tsx:74`
- `apps/web/src/features/screenings/EventFields.tsx:62`

### Fix

Add a '+' (New…) button in the room header that opens a C-DIALOG (features/identity/Dialog.tsx) with the two choices. Render the create forms in a Dialog over the room (they can keep their routes for deep links). Fetch room details for the eyebrow, add counters, and align the limits with the design and API: check the server limits before changing 80/500. Move Ticket link above Festival link.

---

<a id="ui-081"></a>

## UI-081 · medium · Web night/event form errors are one line above submit, not tied to the field; misleading empty-form message

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-03, W-EVENT-01, W-EVENT-02, W-NIGHT-04
- **Viewports:** desktop, phone
- **Sources:** walks web-screenings-09; code code-screenings-10

### Observed

CreateMovieNightPage starts with empty times and no defaults (CreateMovieNightPage.tsx:19-20). An empty start falls into the same branch as a past time and reads 'Pick a time in the future.' (CreateMovieNightPage.tsx:33-36). draftProblem returns one string (eventDraft.ts:11-24), which is shown in a single ErrorLine above Create (CreateFilmEventPage.tsx:79). No field gets aria-invalid, aria-describedby or a red border, so 'Use a secure https:// link' does not say which link. The Manage change-time form (MovieNightPage.tsx:454-491) has no 'Your time zone' line, although Create and EventFields do. fieldStyle (ui.ts:15-16) has no `color-scheme: dark` (`[color-scheme:dark]`), so the native date/time picker icon draws dark on the dark field.

Seen by walkers:

- web-screenings-09 (web; desktop, phone): Form errors are one line at the bottom, not tied to the field, and the empty-form message is misleading

### Expected

C-TEXT-FIELD 'error (text under field)'. W-EVENT-01.http-link: the ticket field is outlined red with the message under it. W-NIGHT-03.deadline-after-start: the error is under the deadline. copy.md:192 'Your time zone: {zone}' under every date field. Mobile already pre-fills defaults (create_rules.dart defaultNightTimes).

### Steps

- web-screenings-09: New Movie Night: press Create with all fields empty. New Film Event: enter 'http://tickets.example/kadikoy' as ticket link and press Create.

### Evidence

![UI-081 evidence 1: d-06-create-night-submit-empty.png](img/UI-081-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Validation returns one message for the whole form, and the fields have no error slot.

- `apps/web/src/features/screenings/CreateMovieNightPage.tsx:33`
- `apps/web/src/features/screenings/eventDraft.ts:11`
- `apps/web/src/features/screenings/MovieNightPage.tsx:454`
- `apps/web/src/features/screenings/ui.ts:15`

### Fix

Return `{field, message}` from the checks, and render the message under that field with `aria-invalid` and `aria-describedby` plus a red border variant of fieldStyle. Split empty from past ('Pick a start time.'). Pre-fill the night times like mobile's defaultNightTimes. Add the zone line to the change-time form. Add `[color-scheme:dark]` to fieldStyle.

---

<a id="ui-082"></a>

## UI-082 · medium · Film Event detail: a cancelled event still lists who is going; no map/calendar actions; 13 px ticket checkbox; 'Changed' without what

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** both · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** W-EVENT-02, M-EVENT-02
- **Viewports:** desktop, tablet, phone, smallphone, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks web-screenings-12; code code-screenings-12

### Observed

The Going list renders regardless of cancellation (FilmEventPage.tsx:107-115; film_event_screen.dart:198-202), so after Cancel the page still says '1 going · demo07'. The venue address is plain text (FilmEventPage.tsx:95; film_event_screen.dart:159), with no 'Venue on map' and no 'Add to calendar'. On web, 'I have a ticket' is a native checkbox (FilmEventPage.tsx:129-139). Mobile uses a SwitchListTile with no snackbar after a change (film_event_screen.dart:212-224). 'Changed' is a bare chip (FilmEventPage.tsx:88-92; film_event_screen.dart:152-156), because FilmEvent only has a `changed` boolean (openapi FilmEvent) and no old/new value. The change form's cancel button says 'Back' (FilmEventPage.tsx:245). The cancelled text has no '{name} cancelled it. Your ticket card was removed from Home.'

Seen by walkers:

- web-screenings-12 (web; desktop, tablet, phone, smallphone): Film Event detail is missing 'Venue on map', 'Add to calendar' and the ticket-card hint, and has a 13px ticket checkbox

Native check (Android 15 emulator): reproduced. Native walker 1: The Film Event detail updates live ('2 going' when demo22 joined) and the festival link opens Chrome; Back restores the event page. Still no map or calendar action. Native walker 2: The cancelled event still shows '1 going' with the demo23 chip and an active Tickets link; no map or calendar actions.

### Expected

W-EVENT-02 .event-in-the-right-pane (ticket toggle pill, Venue on map, Add to calendar, '13 going · ticket card on your Home'), .changed-while-open (copy.md:208 'Time changed to {time} · Venue changed just now'), .cancelled-while-open (copy.md:209). M-EVENT-02.event-detail-ticket-on with the 'Ticket card added to Home' snackbar.

### Steps

- web-screenings-12: demo07 creates a Film Event (Cinema Paradiso, Kadıköy Sineması) and ticks 'I have a ticket'. Change venue/time, then cancel the event.

### Evidence

![UI-082 evidence 1: d-19-event-ticket-on.png](img/UI-082-1.webp)

_7 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The detail was built without the design's action row. The API exposes only a `changed` flag.

- `apps/web/src/features/screenings/FilmEventPage.tsx:107`
- `apps/web/src/features/screenings/FilmEventPage.tsx:129`
- `apps/mobile/lib/features/screenings/film_event_screen.dart:198`
- `apps/mobile/lib/features/screenings/film_event_screen.dart:212`

### Fix

Hide or grey the Going list and actions when `event.cancelled` and show copy.md:209 with created_by. Add a maps link (`https://www.openstreetmap.org/search?query=` + address, or a geo: URI on mobile) and an .ics download. Replace the checkbox with a toggle button (`aria-pressed`, at least 44px). Show a snackbar on mobile after the ticket toggles. Rename 'Back' to 'Cancel'. To show what changed, extend FilmEvent with `changed_fields`/`previous_starts_at`; this is a contract change and needs owner review.

---

<a id="ui-083"></a>

## UI-083 · medium · The Plans list is ordered by creation time (cancelled first), has no room name, rows are misaligned

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-02
- **Viewports:** desktop, phone
- **Sources:** walks web-screenings-13; code code-screenings-13

### Observed

The API orders nights by `created_at DESC` (crates/screenings/src/store/nights.rs:89) and events by `starts_at DESC` (store/events.rs:105). The page renders them in that order (RoomPlansPage.tsx:189, 221) without grouping. The heading is the fixed text 'Plans' (RoomPlansPage.tsx:166), although RoomDetails is already fetched (line 132) and only its `kind` is used. Night rows render the poster only when a winner exists (RoomPlansPage.tsx:196), so text start positions differ. Rows show only a state chip, with no 'Voting closes in…'/'Starts in…'.

Seen by walkers:

- web-screenings-13 (web; desktop, phone): The Plans list puts newest-created first (cancelled on top), has no room name, and rows are misaligned

### Expected

Active/upcoming first, by soonest start; ended/cancelled after them or collapsed. The room name in the header, aligned rows, and the countdown hints of the W-NIGHT-01 card.

### Steps

- web-screenings-13: Open /rooms/<id>/plans after creating 5 nights and 2 events, 2 of them cancelled.

### Evidence

![UI-083 evidence 1: p-12-plans-all-states.png](img/UI-083-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The list uses the storage order and a minimal row.

- `crates/screenings/src/store/nights.rs:89`
- `apps/web/src/features/screenings/RoomPlansPage.tsx:166`
- `apps/web/src/features/screenings/RoomPlansPage.tsx:196`

### Fix

Order in SQL by `(state in ('ended','cancelled')), starts_at` (ascending for open ones), or sort client-side per page. Show `details.name` in the heading ('Plans in {room}'). Always render a fixed-width poster slot (placeholder when no winner). Add timeLeft() hints.

---

<a id="ui-084"></a>

## UI-084 · medium · Screenings, moderation and profile dialogs do not trap or restore focus or lock the page

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` (with cigdemahmet27) · **Platform:** web · **Kind:** a11y · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-04, W-EVENT-02, W-MOD-02, W-MOD-03, W-MOD-06, W-MOD-07, W-MOD-08, W-DIARY-01, W-PROFILE-05, W-LISTS-04, W-PROFILE-03, W-PROFILE-02
- **Viewports:** desktop, desktop 1440
- **Sources:** walks web-screenings-14, gap-cov-04; code code-screenings-14

### Observed

ConfirmDialog (parts.tsx:56-106) focuses 'Keep it' and handles Escape, but has no Tab wrap, no focus return to the opener and no scroll lock. The walk measured focus leaving it on the second Tab. Moderation's own RemoveDialog (moderation/RemoveDialog.tsx:43-50), SuspendDialog (moderation/SuspendDialog.tsx:~55-61) and Confirm (moderation/parts.tsx:~106-170) use the same pattern, with only a window keydown for Escape. The walk saw them hold focus, probably because they contain many fields, but the code has no trap. A shared trapped dialog exists in apps/web/src/features/identity/Dialog.tsx (C-DIALOG; admin SuspendDialog uses it).

Pass 2 (gap-cov-04): the profile area's shared Dialog has the same gap. On /film/27205 'Log this film' opens W-DIARY-01 (role=dialog, aria-modal) and focuses 'Change'; Tab then runs through the dialog and on to 'Add to watchlist', the cast links and the 'also liked' shelf behind the backdrop. With focus there, Escape does nothing (the handler is on the dialog box), and the page behind still scrolls. Escape inside does close it and returns focus.

Seen by walkers:

- web-screenings-14 (web; desktop): Screenings confirmation dialogs do not keep focus inside or lock the page behind
- gap-cov-04 (pass 2; web; desktop 1440): Profile-area dialogs (Log a film, Name and bio, list, favorites, crop) do not keep keyboard focus; Escape stops working once focus leaves

### Expected

aria-modal dialogs keep focus inside, return it on close and make the background inert (WCAG 2.4.3, C-DIALOG).

### Steps

- web-screenings-14: On a night you manage press 'Cancel night', then press Tab 5 times.
- gap-cov-04: demo21: /film/27205 → Tab to 'Log this film' → Enter → Tab 9 times → Escape.

### Evidence

![UI-084 evidence 1: p-04-n4-cancel-dialog.png](img/UI-084-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

- (walker/reviewer note) walk/web-screenings/walk11.mjs (output: cancel dialog tab order)

- (walker/reviewer note) apps/web/src/features/screenings/parts.tsx:57-111

### Cause

Each area hand-rolled its dialog instead of using the C-DIALOG primitive.

- `apps/web/src/features/screenings/parts.tsx:56`
- `apps/web/src/features/moderation/RemoveDialog.tsx:43`
- `apps/web/src/features/moderation/parts.tsx:106`
- `apps/web/src/features/identity/Dialog.tsx:1`

Pass 2: apps/web/src/features/profile/parts.tsx:162-205 (Dialog used by Log a film, Name and bio, lists, favorites and crop) only moves focus in and back; no Tab wrap, Escape only on the box, no scroll lock. chat/Dialog.tsx:30-56 and identity/Dialog.tsx already trap Tab with a document-level handler.

- `apps/web/src/features/profile/parts.tsx:162`

### Fix

Rebuild ConfirmDialog, moderation Confirm, RemoveDialog and SuspendDialog on features/identity/Dialog.tsx (which traps Tab and restores focus). Add `inert` to the main content and `overflow:hidden` on body while open, or use the native <dialog>.showModal().

Pass 2: one shared C-DIALOG for all areas (identity's or chat's trapped dialog moved to src/design/), with inert background and scroll lock; replace profile/parts.tsx Dialog with it.

Co-owners to involve: cigdemahmet27.

---

<a id="ui-085"></a>

## UI-085 · medium · The swipe card is as narrow as the poster (centred Column + fixed-width Poster); no YES/NO stamp or progress

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-NIGHT-04
- **Viewports:** phone 390x844, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-07; code code-screenings-24

### Observed

_card returns a Column with the default crossAxisAlignment.center (swipe_voting_screen.dart:132). The Card's inner Column holds `Expanded(child: Poster(width: SolarisSize.posterLWidth))` (lines 146-151), and Poster is a SizedBox of that fixed width (screenings_parts.dart:135-137). The Card therefore shrinks to the poster width and grows only in height, making a 180px pillar on 390 and the same strip on tablets. Dismissible has no background (no YES/NO stamp), and there are no progress dashes or next-card peek. The vote buttons are 48px IconButtons.

Seen by walkers:

- mobile-screenings-nav-07 (mobile; phone 390x844, tablet 820x1180): The swipe card is a narrow 180 px pillar instead of a full-width poster card; no progress bar or card stack

Native check (Android 15 emulator): reproduced. Worse natively: the card is a 452×1666 px strip in the middle of a 1080 px screen (not poster ratio); no YES/NO stamp or progress; the counter bar touches the vote buttons.

### Expected

A5 M-NIGHT-04.swipe-3-of-5: a near-full-width poster card with an overlaid title, a YES/NO stamp while dragging, progress dashes, a next card behind, and large ✕/✓ buttons.

### Steps

- mobile-screenings-nav-07: Any participant: night detail > Vote.

### Evidence

![UI-085 evidence 1: p-night04-swipe-1.png](img/UI-085-1.webp)

_3 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Fixed-width Poster inside a centre-aligned Column.

- `apps/mobile/lib/features/screenings/swipe_voting_screen.dart:132`
- `apps/mobile/lib/features/screenings/swipe_voting_screen.dart:146`
- `apps/mobile/lib/features/screenings/screenings_parts.dart:135`

### Fix

Set `crossAxisAlignment: CrossAxisAlignment.stretch` on the outer Column. Render the poster as a cover image filling the card (`Positioned.fill(Image.network(..., fit: BoxFit.cover))` with a gradient and the title on top) instead of the fixed-width Poster. Add Dismissible `background`/`secondaryBackground` with YES/NO stamps, a LinearProgressIndicator or dashes, and 64px buttons.

---

<a id="ui-086"></a>

## UI-086 · medium · Swipe voting always restarts at candidate 1, ignores earlier votes, never refreshes the counter; no single-vote change

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-NIGHT-04, M-NIGHT-03
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-08; code code-screenings-25

### Observed

_index starts at 0 (swipe_voting_screen.dart:27) and is never moved to the first unvoted candidate. The card does not show candidate.myVote. After the last swipe the summary uses the night loaded at open (footer line 100-102), and _vote does not reload, so the footer still says '0 of 1 voted'. _CandidateTile has no onTap or vote toggle (movie_night_screen.dart:402-423), so 'You can change a vote until then' (swipe_voting_screen.dart:206) means re-swiping everything.

Seen by walkers:

- mobile-screenings-nav-08 (mobile; phone 390x844): Changing one vote or voting on a newly added film means re-swiping every candidate; the summary counter is stale

Native check (Android 15 emulator): reproduced. The counter stayed '0 of 1 voted' after voting; after adding Inception, Vote restarted at 'CANDIDATE 1 OF 6'.

### Expected

Design A6: change a vote from the candidate list. Voting resumes at the first film without a vote.

### Steps

- mobile-screenings-nav-08: demo16: Vote through 5 films > Back to the night > Add a film 'Inception' > Vote.

### Evidence

![UI-086 evidence 1: p-night04-done.png](img/UI-086-1.webp)

_4 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

The swipe screen is stateless about earlier votes, and the list has no vote action.

- `apps/mobile/lib/features/screenings/swipe_voting_screen.dart:27`
- `apps/mobile/lib/features/screenings/swipe_voting_screen.dart:100`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:414`

### Fix

In _load, set `_index = night.candidates.indexWhere((c) => c.myVote == null)` (or total when there is none) and offer 'Review my votes' to start from 0. Call _load() after the last vote (or when done becomes true). Make the trailing vote icon in _CandidateTile a toggle (two small Yes/No chips) that calls api.vote.

---

<a id="ui-087"></a>

## UI-087 · medium · Mobile create forms: fields touch, time buttons misaligned, deadline does not follow start, errors at the bottom, no time zone

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** design-gap · **Verdict:** CONFIRMED
- **Screens:** M-NIGHT-02, M-EVENT-01
- **Viewports:** phone 390x844, smallphone 360x740, tablet 820x1180, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-10; code code-screenings-26

### Observed

CreateEvent _field (create_event_screen.dart:99-115) adds no spacing. Only fields with maxLength get the counter's bottom gap, so Festival link, Ticket link and Note (lines 166-184) touch and the floating label overlaps the border above. DateTimeField's time button has an intrinsic width (date_time_field.dart:78-85), so '21:00' and '23:00' rows differ by a few px. Changing the start only sets _start (create_night_screen.dart:104), so the deadline stays put and the help reads 'Set to 70 hours…'. The help uses `inHours` with no singular form (line 111-113; see code-screenings-27). The error is a single ErrorText above Create (create_night_screen.dart:124; create_event_screen.dart:185). DateTimeField has no 'Your time zone: {zone}' line (copy.md:192). The film choice is a button labelled with the film, with no 'Change' (create_event_screen.dart:134-150). The note allows 500 characters (line 182; design 300). Create is inline, not pinned, and the AppBar uses a back arrow instead of ✕.

Seen by walkers:

- mobile-screenings-nav-10 (mobile; phone 390x844, smallphone 360x740, tablet 820x1180): Create Movie Night and Create Film Event forms: missing time zone and programme summary, errors far from their field, link fields stacked with no gap

Native check (Android 15 emulator): reproduced. Native walker 1: New Film Event: the link and note fields touch with no gap. Native walker 2: Night: date and time buttons have different widths; after moving the start to 15 Dec the deadline stayed 16 Dec 23:00; no time zone. Event: link and note fields touch, and 'Use a secure https:// link' shows above Create, far from the field.

### Expected

A2 M-NIGHT-02 and C1 M-EVENT-01.link-refused (field outlined red with the message under it, notes 0 / 300, film card with Change, pinned Create, ✕ close, time-zone hints). components.md C-TEXT-FIELD 'error (text under field)'.

### Steps

- mobile-screenings-nav-10: Room > New… > New Movie Night: change the start date, set the deadline after the start, Create. New… > New Film Event: choose Stalker, fill venue, ticket 'http://kadikoy.example/tickets', Create.

### Evidence

![UI-087 evidence 1: p-night02-create.png](img/UI-087-1.webp)

_11 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Missing spacing tokens and per-field error plumbing. The deadline is stored as an absolute time rather than relative to the start.

- `apps/mobile/lib/features/screenings/create_event_screen.dart:99`
- `apps/mobile/lib/features/screenings/date_time_field.dart:78`
- `apps/mobile/lib/features/screenings/create_night_screen.dart:104`
- `apps/mobile/lib/features/screenings/create_night_screen.dart:124`

### Fix

Put a `SizedBox(height: SolarisSpacing.s3)` between fields (or a Column with spacing). Give the time button a fixed width (`SizedBox(width: 112)`). Store the deadline as an offset, so changing the start moves the deadline unless the user changed it. Return `(field, message)` from eventProblem/nightTimesProblem and set `InputDecoration.errorText` on that field (DateTimeField gets an `error` param). Add the time-zone line in DateTimeField from `DateTime.now().timeZoneName` or flutter_timezone. Use `bottomNavigationBar: SafeArea(child: FilledButton(...))` for the pinned Create, and `leading: CloseButton()`.

---

<a id="ui-088"></a>

## UI-088 · medium · On mobile a Film Event's time, venue or links cannot be changed: only Cancel exists

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** missing-feature · **Verdict:** PLAUSIBLE
- **Screens:** M-EVENT-02
- **Viewports:** Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks -; code code-screenings-29

### Observed

FilmEventScreen's manager section has only 'Cancel event' (film_event_screen.dart:233-261). Web offers 'Change event' with the full EventFields form (FilmEventPage.tsx:184-285), and the Movie Night mobile screen has 'Change time' (movie_night_screen.dart:341-355). screen-map lists FR-14.6 for M-EVENT-02, and its .changed-while-looking state assumes changes happen. The mobile design does not draw the edit flow either, which is a design-ux gap.

Native check (Android 15 emulator): reproduced. The creator's Film Event screen has 'I have a ticket', 'Not going' and 'Cancel event'; nothing to change time, venue or links.

### Expected

Parity with web: a 'Change event' sheet for managers, reusing the create form fields.

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

![UI-088 evidence 1: 102-event-created.png](img/UI-088-1.webp)

### Cause

The mobile event screen was built without the change path.

- `apps/mobile/lib/features/screenings/film_event_screen.dart:233`
- `apps/web/src/features/screenings/FilmEventPage.tsx:184`

### Fix

Add a '_ChangeEventSheet' like _ChangeTimeSheet that uses DateTimeField plus the venue, link and note fields from CreateEventScreen (extract them into a shared widget) and calls api.screenings.changeEvent (PATCH /api/film-events/:id). Add the frame to design/mobile/night-events.dc.html.

---

<a id="ui-144"></a>

## UI-144 · low · Create pages render the form for a room the user cannot see and fail only on submit

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** function · **Verdict:** CONFIRMED
- **Screens:** W-NIGHT-03, W-EVENT-01
- **Viewports:** desktop
- **Sources:** walks web-screenings-15; code code-screenings-15

### Observed

CreateMovieNightPage and CreateFilmEventPage only check `session.status === 'anonymous'` (CreateMovieNightPage.tsx:24-26; CreateFilmEventPage.tsx:31-33 in file) and never load the room. The server correctly refuses on POST.

Seen by walkers:

- web-screenings-15 (web; desktop): A non-member can open the 'New Movie Night' form of a room they cannot see

### Expected

Load `/api/rooms/:id` first and show W-SYSTEM-01 'This room is not available.' for 404, as RoomPlansPage does (RoomPlansPage.tsx:156-158). A direct-conversation room should also not offer the Film Event form.

### Steps

- web-screenings-15: As demo10 (not a member) open /rooms/<room>/movie-nights/new.

### Evidence

![UI-144 evidence 1: d-40-demo10-newnight.png](img/UI-144-1.webp)

### Cause

There is no room fetch on the create pages.

- `apps/web/src/features/screenings/CreateMovieNightPage.tsx:24`
- `apps/web/src/features/screenings/CreateFilmEventPage.tsx:31`

### Fix

Use `useLoad<RoomDetails>(`/api/rooms/${roomId}`)`. Render NotFound on missing and a 'Film Events can be created in rooms.' notice for kind 'direct'. Use the room name as the eyebrow (also needed for code-screenings-09).

---

<a id="ui-145"></a>

## UI-145 · low · '1 hours', 'THE VOTES ARE IN' after a creator pick, and the creator told '{own name} picks the film'

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** M-NIGHT-02, M-NIGHT-05, W-NIGHT-05
- **Viewports:** phone 390x844, Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks mobile-screenings-nav-15; code code-screenings-27

### Observed

The help text is `'Set to $hours hours before the start…'` with `hours = inHours` (create_night_screen.dart:82, 111-113). It is not pluralised, and 70 min becomes '1 hours'. The eyebrow is 'THE VOTES ARE IN' for every non-ended state (movie_night_screen.dart:476-479; web MovieNightPage.tsx:297-299), even when the winner was picked by the creator. The night has no 'picked' flag to tell them apart. The pick copy uses the creator's name for everyone (movie_night_screen.dart:237; MovieNightPage.tsx:241), including the creator.

Seen by walkers:

- mobile-screenings-nav-15 (mobile; phone 390x844): Copy slips: '1 hours', 'THE VOTES ARE IN' after a creator pick, and the creator told '{own name} picks the film'

Native check (Android 15 emulator): reproduced. The form says 'Set to 1 hours before the start.'; the creator demo24 is told 'Nobody said yes. demo24 picks the film.'; after the creator's pick the result reads 'THE VOTES ARE IN'.

### Expected

Correct plural, or minutes under 1 h. Design M-NIGHT-05.no-yes-creator-picks: 'No film got a yes. As the creator, you pick tonight's film. Everyone gets notified.' (design-ux: copy.md:200 lacks this variant). A different eyebrow such as 'PICKED BY {creator}' after a pick.

### Steps

- mobile-screenings-nav-15: demo16: create a night with the deadline 1 h before the start, vote no on all, wait for the deadline, pick Stalker.

### Evidence

![UI-145 evidence 1: p-night2-form.png](img/UI-145-1.webp)

_6 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

Single hard-coded strings.

- `apps/mobile/lib/features/screenings/create_night_screen.dart:111`
- `apps/mobile/lib/features/screenings/movie_night_screen.dart:476`
- `apps/web/src/features/screenings/MovieNightPage.tsx:241`
- `design/copy.md:200`

### Fix

Use `hours == 1 ? 'hour' : 'hours'` (and minutes below 1 h). Branch the pick text on `night.me.can_pick`. Add the creator variant to copy.md. To label a pick, expose `winner_source: 'votes' | 'pick'` on MovieNight (contract change) and choose the eyebrow from it.

---

<a id="ui-146"></a>

## UI-146 · low · Change-time and change-event forms keep their first values and show stale data after a live update or reopen

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** web · **Kind:** function · **Verdict:** PLAUSIBLE
- **Screens:** W-NIGHT-04, W-EVENT-02
- **Viewports:** n/a (code review)
- **Sources:** walks -; code code-screenings-30

### Observed

Manage seeds its fields with `useState(toLocalInput(night.starts_at))` and deadline once at mount (MovieNightPage.tsx:409-410). FilmEvent Manage does the same for its draft (FilmEventPage.tsx:188-195). When another moderator changes the time (live reload) or the user types, presses Back, and opens the form again, the form shows the old or abandoned values. Saving then would overwrite the other change.

### Expected

Opening the form starts from the current night/event.

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

### Cause

useState initial values are not re-derived.

- `apps/web/src/features/screenings/MovieNightPage.tsx:409`
- `apps/web/src/features/screenings/FilmEventPage.tsx:188`

### Fix

Reset the draft from props when opening the form (inside the 'Change time'/'Change event' onClick), or key the form on `night.starts_at + night.voting_deadline` / event fields.

---

<a id="ui-147"></a>

## UI-147 · low · Mobile has no list of a room's Movie Nights and Film Events: older plans only by scrolling the chat

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` (with tahacali) · **Platform:** mobile · **Kind:** design-ux · **Verdict:** PLAUSIBLE
- **Screens:** M-CHAT-10, M-NIGHT-03, M-EVENT-02
- **Viewports:** Pixel 7 1080x2400 (Android 15 emulator)
- **Sources:** walks -; code code-screenings-31

### Observed

Web has RoomPlansPage (/rooms/:id/plans). Mobile has only the room timeline cards (room_screen.dart:1200-1225), which are stubs (code-screenings-02), and the New… sheet (room_screen.dart:794-857). The mobile design also has no 'plans' list for a room.

Native check (Android 15 emulator): reproduced. Room info has Members, Invite codes, Removed users, Leave and Report only; nights and events appear only as chat cards.

### Expected

A way to see upcoming plans from the room header (e.g. a pinned 'Next: Movie Night Fri 21:00' strip or a Plans entry in the room info), consistent with web.

### Steps

Found in code review; not reproduced in a walk (see Cause).

### Evidence

![UI-147 evidence 1: 94-room-info.png](img/UI-147-1.webp)

### Cause

The design has no room-level plans list on mobile.

- `apps/mobile/lib/features/chat/room_screen.dart:794`

### Fix

Draw and build a pinned 'upcoming plan' strip in M-CHAT-10 (from GET /api/rooms/:id/movie-nights and /film-events, page 1), or a 'Nights and events' item in the room info sheet that reuses the web list's ordering.

Co-owners to involve: tahacali.

---

<a id="ui-174"></a>

## UI-174 · low · A night created with under an hour of voting at once tells everyone, the creator included, 'Voting … closes in an hour'

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` (with tahacali) · **Platform:** both · **Kind:** copy · **Verdict:** CONFIRMED
- **Screens:** W-NOTIF-02, M-NOTIF-01
- **Viewports:** 1024x768
- **Sources:** walks gap-cov-15

### Observed

demo21 created a night with voting closing 3 minutes later (03:25). In the same minute demo21's own notifications got 'Voting for the Movie Night closes in an hour', then 'The film … was chosen' at 03:25.

Seen by walkers:

- gap-cov-15 (pass 2; both; 1024x768): A night created with under an hour of voting at once tells everyone, the creator included, 'Voting … closes in an hour'

Native check (Android 15 emulator): could not be checked. A night with 9 minutes of voting sent demo24 no 'closes in an hour' notice, but the reminder goes only to participants who have not voted (due.rs not_fully_voted) and demo24 voted at once: inconclusive.

### Expected

Skip the 1-hour reminder when the voting window opened inside that hour (and ideally for people who already voted), or state the real time left. copy.md: 'Voting closes in 1 hour'.

### Steps

- gap-cov-15: Create a Movie Night with a voting deadline a few minutes ahead, then open /notifications.

### Evidence

![UI-174 evidence 1: in-w1024-_notifications.png](img/UI-174-1.webp)

### Cause

`vote_reminder_due` (crates/screenings/src/domain.rs:414-423) fires whenever `now >= deadline - VOTE_REMINDER_BEFORE` and voting is open, without looking at when the night was created; the text is fixed (crates/notification/src/domain.rs:178).

- `crates/screenings/src/domain.rs:414`
- `crates/notification/src/domain.rs:178`

### Fix

Pass the night's creation time and require `created_at < deadline - VOTE_REMINDER_BEFORE` (or mark the reminder as sent at creation when the window is shorter). Add a domain unit test.

Co-owners to involve: tahacali.

---

<a id="ui-190"></a>

## UI-190 · low · The date picker is US-formatted (Sunday-first week, 'Thu, Dec 17') while the form shows 'Thu 17 Dec' and 24-hour times

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** visual · **Verdict:** CONFIRMED
- **Screens:** M-NIGHT-02, M-EVENT-01
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native1-11

### Observed

New Movie Night → the date button 'Thu 17 Dec' opens a Material date picker with Sunday-first weeks and the title 'Thu, Dec 17' (en_US); the time picker is 24-hour.

Code: date_time_field.dart:29 calls showDatePicker without a locale, and MaterialApp.router (app.dart:34-44) sets no locale, supportedLocales or localizationsDelegates (flutter_localizations is not a dependency), so Material falls back to en_US. Only the time picker forces alwaysUse24HourFormat (45).

Seen by walkers:

- native1-11 (native; Pixel 7 Android 15): The date picker is US-formatted (Sunday-first week, 'Thu, Dec 17') while the form shows 'Thu 17 Dec' and 24-hour times

### Expected

One date style throughout, matching the app's own '17 Dec' formatting and Monday-first weeks (the default region is Turkey).

### Steps

- native1-11: New Movie Night → tap the 'Thu 17 Dec' date button.

### Evidence

![UI-190 evidence 1: 59-date-picker.png](img/UI-190-1.webp)

_1 more screenshot(s) kept locally with the review files, not in the repository._

### Cause

No app locale; Material uses en_US.

- `apps/mobile/lib/features/screenings/date_time_field.dart:29`
- `apps/mobile/lib/app/app.dart:34`

### Fix

Add flutter_localizations, set locale: Locale('en', 'GB'), supportedLocales [en_GB] and GlobalMaterialLocalizations delegates in MaterialApp.router (UI stays English, dates become '17 Dec', Monday-first). Check the web picker for the same.

---

<a id="ui-193"></a>

## UI-193 · low · A room member who opens a decided Movie Night they did not join gets no Join and no explanation

- **Area:** screenings · **Owner:** `itu-itis23-ciftcia22` · **Platform:** mobile · **Kind:** ux · **Verdict:** CONFIRMED
- **Screens:** M-NIGHT-03, M-NIGHT-08
- **Viewports:** Pixel 7 1080x2400 portrait (Android 15 emulator)
- **Sources:** walks native2-05

### Observed

demo23 joined the room after the vote and opened the decided night: winner, '1 participant' and nothing else. No Join, and no line saying joining closed with the vote, so the user cannot tell whether they can watch along.

Code: movie_night_screen.dart _people (285-307) shows Join only while state == voting and the deadline is ahead; in every later state a non-participant gets no control and no text.

Seen by walkers:

- native2-05 (native; Pixel 7 Android 15): A room member who opens a decided Movie Night they are not part of gets no Join and no explanation

### Expected

An explicit state, such as the design's disabled 'Voting has closed.' (copy.md, M-NIGHT-08), plus what they can still do.

### Steps

- native2-05: demo24 creates a night with a short vote and picks a film. demo23 joins the room with the invite code and opens the night card.

### Evidence

![UI-193 evidence 1: 93-night-nonparticipant.png](img/UI-193-1.webp)

### Cause

No branch for a non-participant after voting.

- `apps/mobile/lib/features/screenings/movie_night_screen.dart:300`
- `design/copy.md:197`

### Fix

When !night.me.participant and the state is past voting, show a disabled Join with 'Voting has closed.' (and, if the product allows, 'You can still watch with the room'). Decide in the design whether late joiners may join a scheduled night.

---
