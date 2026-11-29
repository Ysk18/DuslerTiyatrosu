# Software Engineering — Requirements Analysis

> **Template instructions:** Replace all text in `[square brackets]` with your project's information. Add or remove rows and repeatable subsections as needed. Keep task (`T-##`), deliverable (`D-##`), and work-breakdown (`WBS-#.#`) IDs consistent with your **Project Plan**; assign unique functional requirement (`FR-##`), non-functional requirement (`NFR-##`), user type (`UT-##`), persona (`P-##`), scenario (`SC-##`), user story (`US-##`), and use case (`UC-##`) IDs in this document. **Cover every planned feature/task with at least one corresponding requirement and use case.** The diagram and table entries below are placeholders, not completed project content.
>
> **Course guideline note:** The supplied outline refers to requirements-writing rules in lecture notes, but those notes were not provided. Check the final wording and level of detail against your instructor's lecture guidelines before submission.

<!--
Team workflow (not rendered):
- Create your own branch from docs/requirements-analysis (docs/requirements-analysis--<part>) and open a PR into docs/requirements-analysis.
- Edit only the blocks marked "Owner: <your name>". Every feature has its own subsection, so merges do not conflict.
- Sections 1-3 continue the Requirements Specification (docs/RequirementsSpec.md, v1.0 plus the review PRs):
  copy your blocks from there and update them to what was decided since (design hand-off #56, review PRs, built features).
- Keep the IDs of the Requirements Specification: FR-07.1, FR-07.2 ... for T-07; SC-07.1; US-07.1; UC-07.1; NFR-##, UT-## and P-## are shared.
  A removed requirement keeps its ID, marked "Removed in 2.0", so links from other documents stay valid.
- Change Log: list your changes (ID + what + why) in your PR description; the Change Log owner adds them as rows after the merge.
- Section 4: each owner writes their own screen subsection (proposed screens below). Screen images go to
  docs/images/requirements-analysis/ and come from the design hand-off (design/, #56).
- Tables that collect everyone's IDs (coverage matrix, screen mapping, Change Log) are filled by their owner after the feature blocks are merged.
-->

## Cover Page

Only one person from each group should submit this report. Under each heading or subheading, explain every item shown in its tables, charts, and diagrams.

| Field | Details |
|---|---|
| **Course** | BLG 411E Software Engineering |
| **Report name** | Requirements Analysis |
| **Project title** | Solaris |
| **Group name / number** | Düşler Tiyatrosu |
| **Group members** | Yavuz Selim Kara — 150220032, Ahmet Enes Çiğdem — 150220079, Ali Eren Çiftçi — 150220022, Emre Yazıcı — 150220063, Taha Çali — 150220050, Mehmet Akif Dündar — 150220015 |
| **Instructor** | Prof. Dr. Tolga Ovatman, Assoc. Prof. Dr. Ayşe Tosun Kühn |
| **Submission date** | 2026-11-29 |
| **Document version** | 2.0 |

---

## Change Log
<!-- Owner: Emre Yazıcı (filled from the PR descriptions after the feature blocks are merged) -->
Record which parts were added, removed, or updated in each revision. Use the lecture-slide example if the course specifies a format.

| Version | Date | Author(s) | Section(s) affected | Change type | Description of change |
|---|---|---|---|---|---|
| [Version] | [YYYY-MM-DD] | [Name(s)] | [Section number and title] | [Added / Removed / Updated] | [What changed and why] |

---

## 1. Introduction
<!-- Owner: Emre Yazıcı -->
Introduce the project briefly, explain the purpose of this document, provide information about the following sections.

---

## 2. System Requirements

### 2.1 Functional Requirements

Link each requirement to the matching task(s); use multiple requirements for one task when necessary. Connect it to a deliverable.

#### 2.1.1 T-01 — Authentication

<!-- Owner: Emre Yazıcı -->

[Start from Section 2.1.1 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-01.1 | T-01 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.2 T-02 — Authorization & Security

<!-- Owner: Emre Yazıcı -->

[Start from Section 2.1.2 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-02.1 | T-02 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.3 T-03 — Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

[Start from Section 2.1.3 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-03.1 | T-03 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.4 T-04 — Admin Panel

<!-- Owner: Emre Yazıcı -->

[Start from Section 2.1.4 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-04.1 | T-04 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.5 T-05 — Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

[Start from Section 2.1.5 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-05.1 | T-05 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.6 T-06 — Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

[Start from Section 2.1.6 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-06.1 | T-06 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.7 T-07 — Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

[Start from Section 2.1.7 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-07.1 | T-07 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.8 T-08 — Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

[Start from Section 2.1.8 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-08.1 | T-08 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.9 T-09 — Taste Matching

<!-- Owner: Yavuz Selim Kara -->

[Start from Section 2.1.9 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-09.1 | T-09 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.10 T-10 — Recommendations

<!-- Owner: Yavuz Selim Kara -->

[Start from Section 2.1.10 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-10.1 | T-10 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.11 T-11 — Chat Rooms & Private Messages

<!-- Owner: Taha Çali -->

[Start from Section 2.1.11 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-11.1 | T-11 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.12 T-12 — Notifications

<!-- Owner: Taha Çali -->

[Start from Section 2.1.12 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-12.1 | T-12 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.13 T-13 — Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

A Movie Night is an online film night planned inside a chat room (T-11) or a private conversation with a match: the group votes on candidate films, the system chooses the winner, and the participants start the film on their own platforms at the same time and talk about it in the room. The table carries FR-13.1–FR-13.15 over from the Requirements Specification, updated to the decisions made since, and adds FR-13.16 and FR-13.17.

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-13.1 | T-13 | D-01, D-02, D-03 | The system shall let a member of a chat room (T-11) create a Movie Night in that room with a start date and time in the future and at most 180 days ahead, a voting deadline in the future and before the start, and an optional title of at most 80 characters. The title passes the content filter (FR-15.1) before it is stored. The creator becomes its first participant. | Must | Use-case tests: a room member creates a night; a non-member, a start time in the past, a start more than 180 days ahead, a voting deadline after the start, a title of 81 characters and a title the filter blocks are refused. |
| FR-13.2 | T-13 | D-01, D-02, D-03 | The system shall let a user create a Movie Night from a private conversation with a match (T-09, T-11); both users of the conversation become its participants, and the night is visible only to them. | Must | Use-case test: a night created in a private conversation lists both users as participants and is visible to nobody else. |
| FR-13.3 | T-13 | D-01, D-02, D-03 | The system shall let room members join a Movie Night as participants and leave it until the voting deadline; leaving removes the participant's votes. Only participants can add films and vote. When the last participant leaves, the night is cancelled. The creator may leave like anyone else and keeps the creator's rights (FR-13.7, FR-13.10) while they are a member of the room. | Must | Use-case tests: join and leave before the deadline; joining twice changes nothing; a leaver's votes are gone; joining after the deadline and voting as a non-participant are refused; the last participant leaving cancels the night. |
| FR-13.4 | T-13 | D-01, D-02, D-03 | When a Movie Night is created, the system shall add up to 5 candidates from group film suggestions for its participants (T-10, UC-10.2), falling back to popular films (NFR-22). When a participant joins or leaves, the suggested candidates that nobody has voted on yet are replaced with suggestions for the new group, so that the night again holds up to 5 suggested candidates in all, those with votes included; candidates with votes and films added by participants stay. Participants can add films from the film database (T-05) until the voting deadline. A night has at most 10 candidates, and a film appears only once. If the recommendation engine cannot answer, the night is still created and the join or leave still happens, without new suggestions. | Must | Use-case tests: a new night has at most 5 suggested candidates; after a participant joins or leaves, unvoted suggestions are replaced, voted ones stay, and the night still has at most 5 suggested candidates; a participant adds a film; the 11th candidate and a duplicate film are refused; with no ratings, popular films are suggested; with a failing engine the night is created. |
| FR-13.5 | T-13 | D-01, D-02, D-03 | The system shall show each participant the candidates as cards (poster, title, year, runtime, and whether the film was suggested or added by a participant, with their name) and record a "yes" (swipe right) or "no" (swipe left) for each card. A participant has one vote per candidate and can change it until voting closes. | Must | Unit tests of the vote rules; API test: a second vote on the same candidate replaces the first, and every candidate returns the card fields. |
| FR-13.6 | T-13 | D-01, D-02, D-03 | Voting shall close at the voting deadline, and not earlier, because participants can join and add films until then (FR-13.3, FR-13.4). While voting is open, every viewer sees how many participants have voted on each candidate, but nobody sees the votes of others; each participant sees their own votes. | Must | Use-case tests: voting closes at the deadline; it stays open when every participant has already voted; the tally is not returned while voting is open; a participant gets their own votes back. |
| FR-13.7 | T-13 | D-01, D-02, D-03 | When voting closes, the system shall choose the candidate with the most "yes" votes. A tie is broken by the higher group score of the tied candidates for the final participants, computed when voting closes (T-10); the score decides only when every tied candidate has one. If the scores are equal, a tied candidate has no score or the recommendation engine is unavailable, the candidate added first wins. If no candidate has a "yes" vote, the creator chooses the film from the candidates; when the creator has left the room, a room moderator (T-11) may choose it. If nobody chooses before the start, the night is cancelled. | Must | Table-driven unit test of the winner rule, including a tie broken by the group score, equal scores, a tied candidate without a score, an unavailable engine and the no-"yes" case. Use-case tests: the creator's choice must be a candidate; a room moderator chooses after the creator left, but not while the creator is in the room; a night with no choice by the start is cancelled. |
| FR-13.8 | T-13 | D-01, D-02, D-03 | After the winner is chosen, the system shall show the participants the winning film, the start time, a countdown to the start and the film's "Where to watch" links (T-05). Films are watched on the users' own platforms; Solaris does not play them. | Must | API test: a decided night returns the winner, the start time and the platform links; E2E check of the countdown. |
| FR-13.9 | T-13 | D-01, D-02, D-03 | At the start time the system shall mark the Movie Night as live, notify the participants (T-12) and keep it live for the film's runtime (120 minutes when the runtime is not known), while the room chat (T-11) is used for the live chat. After that the night ends and stays in the room's history. A live or ended night is never cancelled. | Must | Job test with a controlled clock: a night becomes live at its start time, a notification is created, and the night ends after the runtime (after 120 minutes for a film without one); running the job twice applies each step once. |
| FR-13.10 | T-13 | D-01, D-02, D-03 | The creator and the room's moderators (T-11) shall be able to change the start time (within the limits of FR-13.1) or cancel a Movie Night before it is live; participants are notified (T-12) of the change. The voting deadline can be changed only while voting is open; after it has closed, only the start time changes. | Should | Use-case tests: a change by the creator or a room moderator is accepted, by another member refused; a deadline change after voting closed and any change to a live night are refused; participants receive a notification. |
| FR-13.11 | T-13 | D-01, D-02, D-03 | A Movie Night shall be visible only to the members of its room (or the two users of its private conversation); for anyone else it does not exist ("not found", FR-02.5). Block and suspension rules (FR-02.6, FR-02.10) apply to its suggestions and participants: blocked and suspended users are left out of the names a viewer sees, but the counts (participants, "6 of 7 voted") count everyone, so every viewer sees the same numbers. Names carry the blue tick of verified users (FR-03.4). | Must | Use-case tests: a non-member and a removed member get "not found"; a blocked user's suggestion and participation are hidden from the user who blocked them while the counts stay the same; a verified participant is returned with the blue tick. |
| FR-13.12 | T-13 | D-01, D-02, D-03 | The system shall send these notifications (T-12, FR-12.1): when a Movie Night is created, to the other members of its room (or the other user of the private conversation); one hour before the voting deadline, to each participant who has not voted on every candidate; when the winner is chosen, or when nobody voted "yes" and the film must be picked (FR-13.7), to the participants; when the night is cancelled for any reason (FR-13.3, FR-13.10, FR-13.16, FR-15.6), to the participants. | Should | Use-case tests: each event creates the expected notification for the expected users only; the creator gets no creation notice; a participant who voted on every candidate gets no reminder. |
| FR-13.13 | T-13 | D-01, D-02 | The web and mobile apps shall provide the Movie Night screens: creating a night in a room or a private conversation, the candidate list with adding a film, the swipe voting cards (with buttons as an alternative to swiping), the result with the countdown, and the night card in the room. | Must | E2E tests on the web (Playwright) and on mobile (Flutter integration tests): create, vote, see the winner. |
| FR-13.14 | T-13, T-11 | D-01, D-02, D-03 | The creator of a Movie Night in a room shall be able to switch on "participants only" for its live chat; it is off by default. While a night with this setting is live (FR-13.9), only its participants, the room owner and the room moderators can send messages in the room; the other members can still read it and receive its live updates. If two such nights are live in the same room, the participants of either can write. When the night ends, every member can write again. In a private conversation the setting is not offered, since both users always write. | Could | Use-case tests: the setting is off for a new night and every member can write during it; with the setting on, during the live night a non-participant's message is refused and a participant's, the owner's and a room moderator's are accepted; after the night ends the non-participant can write again. |
| FR-13.15 | T-13 | D-01, D-02, D-03 | The system shall give every participant of a live Movie Night a personal film clock that they can start, pause, resume and correct to a position (for example 52:10). The clock shows the participant's position in the film, never goes beyond the film's runtime and stops when the night ends. The system keeps the clock, so all of the participant's devices show the same position. | Could | Unit tests of the position with a controlled clock: start, pause, resume, correct and the runtime limit; API test: a second device of the same participant receives the same position live. |
| FR-13.16 | T-13, T-11 | D-01, D-02, D-03 | When a member leaves a room or is removed from it (FR-11.5), the system shall remove them from the room's Movie Nights that are not live or over. Before the voting deadline this is a normal leave (FR-13.3); after it, only the participant list changes and the result stays. When a room is closed (FR-11.7), its nights that are not live or over are cancelled and their participants notified. | Must | Use-case tests: a member who leaves the room leaves its open nights and their suggestions are refreshed; a removed member too; the last participant leaving the room cancels the night; after the deadline the winner stays; a live night keeps its participants; a closed room cancels its open nights; handling the same room event twice changes nothing. |
| FR-13.17 | T-13, T-11 | D-01, D-02, D-03 | After every change to a Movie Night (created, joined, left, film added, vote, time changed, film picked, cancelled, live, ended), the system shall tell the room's open screens over the real-time connection (FR-11.13), so that the night card and the night's screens update without a reload. The update names only the night; each client reloads it with its own view, so no viewer receives another participant's votes or names hidden from them. | Should | Use-case tests: each change sends one update with the night's id to the room; the update carries no votes or names; a change to a night in another room sends nothing to this room. |

#### 2.1.14 T-14 — Film Events

<!-- Owner: Ali Eren Çiftçi -->

A Film Event is an in-person screening (a cinema or a festival) that a member plans for their room: the room sees who is going, participants keep a ticket card, and Solaris links to the external festival and ticket pages. The table carries FR-14.1–FR-14.8 over from the Requirements Specification, updated to the decisions made since, and adds FR-14.9 and FR-14.10.

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-14.1 | T-14 | D-01, D-02, D-03 | The system shall let a member of a chat room (T-11) create a Film Event in that room: a film from the film database (T-05), a date and time in the future and at most 365 days ahead, a venue name (at most 100 characters) and address (at most 200 characters), and optionally a festival link, a ticket link and a short note (at most 500 characters). Film Events are created in rooms only, not in a private conversation. The venue and the note pass the content filter (FR-15.1); links must use HTTPS and pass the link check (FR-15.3). The creator is the first participant. Solaris does not sell tickets; links open the external site. | Must | Use-case tests: a member creates an event and is its first participant; a date in the past, a date more than 365 days ahead, a missing venue, a text over its limit, a film outside the catalogue, an `http://` link, a blocked domain, a text the filter blocks and an event in a private conversation are refused. |
| FR-14.2 | T-14 | D-01, D-02, D-03 | The system shall show the event as a card in the room with the film poster and title, date, time, venue, links and the number and names of participants; names carry the blue tick of verified users (FR-03.4). | Must | API test: the room's event list returns all card fields, with the verified status of each participant; E2E check of the card. |
| FR-14.3 | T-14 | D-01, D-02, D-03 | The system shall let room members join an event ("Going") and leave it until it starts; leaving also removes the participant's ticket mark (FR-14.4). | Must | Use-case tests: join and leave before the start; joining twice changes nothing; leaving removes the ticket card; joining after the start is refused. |
| FR-14.4 | T-14 | D-01, D-02, D-03 | The system shall let a participant mark that they have a ticket and undo it. For each such event the participant's home screen shows a ticket card (poster, title, date, time, venue, ticket link), ordered by date, until the end of the event's day in the participant's own time zone. | Must | Use-case tests: marking a ticket adds the card to the participant's home data, undoing removes it, and a cancelled event's card is gone; the server returns the card until 36 hours after the start, and the clients hide it after the end of the event's day; the card is shown only to that participant. |
| FR-14.5 | T-14 | D-01, D-02, D-03 | The system shall send each participant a reminder (T-12) 24 hours before the event starts, once. | Should | Job test with a controlled clock: participants get one reminder 24 hours before the start, also when the job runs twice; others and the participants of a cancelled event get none. |
| FR-14.6 | T-14 | D-01, D-02, D-03 | The creator and the room's moderators (T-11) shall be able to change the date, time, venue, links or note (within the limits of FR-14.1, also removing a link), or cancel the event before it starts; participants are notified (T-12) and ticket cards are updated or removed. A started or cancelled event cannot be changed. | Should | Use-case tests: a change by the creator or a room moderator is accepted, by another member refused; a link can be removed; a change to a started or cancelled event is refused; ticket cards show the new data; a cancelled event's cards are removed. |
| FR-14.7 | T-14 | D-01, D-02, D-03 | A Film Event shall be visible only to the members of its room; for anyone else it does not exist ("not found", FR-02.5). Block and suspension rules (FR-02.6, FR-02.10) apply to its participant list: blocked and suspended users are left out of the names a viewer sees, while the number of participants counts everyone. | Must | Use-case tests: a non-member and a removed member get "not found"; a blocked user is hidden from the participant list of the user who blocked them while the count stays the same. |
| FR-14.8 | T-14 | D-01, D-02 | The web and mobile apps shall provide the Film Event screens: creating an event in a room, the event card, joining and leaving, marking a ticket, and the ticket cards on the home screen. | Must | E2E tests on the web and on mobile: create an event, join it, mark a ticket and see the card on the home screen. |
| FR-14.9 | T-14, T-11 | D-01, D-02, D-03 | When a member leaves a room or is removed from it (FR-11.5), the system shall remove them, with their ticket mark, from the room's events that have not started. When a room is closed (FR-11.7), its events that have not started are cancelled and their participants notified. | Must | Use-case tests: a member who leaves the room is no longer going and has no ticket card; an event that has started keeps its participants; a closed room cancels its upcoming events; handling the same room event twice changes nothing. |
| FR-14.10 | T-14, T-11 | D-01, D-02, D-03 | After every change to a Film Event (created, changed, cancelled, joined, left), the system shall tell the room's open screens over the real-time connection (FR-11.13), so that the event card updates without a reload. The update names only the event. A ticket mark sends no update, because only its owner sees it. | Should | Use-case tests: each change sends one update with the event's id to the room; marking a ticket sends none. |

#### 2.1.15 T-15 — Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

Content Moderation keeps user text and links clean before they are stored, and gives the platform's Moderators and Admins one queue for the users' reports and the filter's flags. The table carries FR-15.1–FR-15.12 over from the Requirements Specification, updated to the decisions made since.

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-15.1 | T-15 | D-03 | Before user text is stored (chat and private messages, reviews, room names and descriptions, Movie Night and Film Event texts, profile and list texts), the system shall check it against Turkish and English profanity and spam word lists and spam patterns (such as the same text sent repeatedly). Words match as whole words, ignoring case; an upper-case letter matches both its Turkish and its English lower-case form (`I` → `ı` or `i`). The result is **allow**, **flag** (stored, and added to the moderator queue) or **block** (refused with the reason; nothing is stored). The reason names the rule ("contains a blocked word") and never repeats the matched word. | Must | Unit tests against a labelled set of Turkish and English examples (R-04), including the Turkish case forms; API tests: blocked text is refused with a reason that does not contain the word, flagged text is stored and appears in the queue. |
| FR-15.2 | T-15 | D-01, D-03 | An Admin shall be able to switch the filter to flag-only mode, in which nothing is blocked and every match is flagged instead (R-04 contingency). | Should | Use-case test: in flag-only mode text that was blocked is stored and queued. |
| FR-15.3 | T-15 | D-03 | The system shall accept links in shared content only with HTTPS and shall block content with a link to a domain on the blocked-domain list or one of its subdomains. A link counts also when it is joined to a word (`Trailer:https://…`), written as `www.…` or as a Markdown link; the domain is compared as a browser would open it. | Must | Unit tests: `http://`, `javascript:`, `data:` and other schemes, a blocked domain and its subdomain are refused, also inside a word or a Markdown link; an `https://` link to another domain is allowed; `metadata:` is not a link. |
| FR-15.4 | T-15 | D-03 | When a domain is added to the blocked-domain list, the system shall find already stored content with links to it and add that content to the moderator queue within 5 minutes. | Should | Job test: after a domain is blocked, the next run queues every stored item that links to it. |
| FR-15.5 | T-15 | D-01, D-03 | The system shall show Moderators and Admins a review queue of open items from filter flags (FR-15.1, FR-15.4) and user reports (FR-02.8). Reports and flags on the same target form one item that shows the content, its author, the reasons, the number of reports and flags and the time; the oldest item comes first, the queue is shown in pages of 50 items and it can be filtered by content type. Each report and flag keeps a copy of the content as it was, so an author who edits a reported text cannot change what staff review. A second report by the same user on the same item counts once. | Must | API tests: a flag and two reports on one review form one item with a report count of 2; a repeated report by the same user leaves the count unchanged; after the author edits the text, the report still shows the old copy; the order, the pages and the filter work. |
| FR-15.6 | T-15 | D-01, D-03 | A Moderator or Admin shall be able to close a queue item by dismissing it (the content stays) or by removing the content with a reason. Removed content is hidden from everyone except Moderators and Admins; a removed Movie Night or Film Event that has not started is cancelled, and a live Movie Night is only hidden (FR-13.9). The author is notified with the reason (T-12). | Must | Use-case tests: after removal the content returns "not found" for users and stays visible to staff; a removed upcoming night is cancelled and a removed live night stays live; the author gets a notification; a dismissed item leaves the content unchanged; removing twice changes nothing. |
| FR-15.7 | T-15 | D-01, D-03 | From a queue item, a Moderator shall be able to suspend the author with a reason for at most 30 days; a longer or indefinite suspension is done by an Admin (FR-04.4). A Moderator cannot suspend a Moderator or an Admin. The effects are those of FR-02.10, and the suspension is stored by identity. | Must | Use-case tests: a moderator's 7-day suspension applies from the author's next request; 31 days, indefinite and suspending staff are refused. |
| FR-15.8 | T-15 | D-01, D-03 | The system shall record every decision with the Moderator or Admin who made it, the time and the reason, and shall show the decision history of a user and of a content item to Moderators and Admins. The reporter sees that their report was reviewed, but not the decision details. When an account is deleted, its reports, queue items and decisions stay with the name it had, shown as deleted (FR-01.19). | Should | API test: after a removal and a suspension, the history lists both with the staff member and the time; the reporter's view shows only "reviewed"; after the author deletes their account, the item shows the author's name as deleted. |
| FR-15.9 | T-15 | D-01, D-03 | Moderators and Admins shall be able to add and remove words in the word lists and domains in the blocked-domain list; changes apply to new content immediately. | Should | Use-case test: after adding a word, new text containing it is flagged or blocked. |
| FR-15.10 | T-15 | D-01, D-03 | Only Moderators and Admins shall be able to use the moderation API and screens; any other caller is refused. The moderation screens exist only in the web application. | Must | Role-matrix test: every moderation route is refused for a guest and a User and allowed for a Moderator and an Admin. |
| FR-15.11 | T-15 | D-01 | The web application shall provide a moderator queue screen with dismiss, remove and suspend actions, a decision history view, and screens to manage the word lists and the blocked-domain list. | Must | E2E test on the web: a moderator removes a reported review and suspends its author. |
| FR-15.12 | T-15, T-11 | D-01, D-03 | The system shall count the spoiler marks of each user (FR-11.17). A mark counts only if no mark already counted for that user comes from the same room moderator on the same day, so that one room moderator cannot push a user into the queue alone in a minute. When a user has three counted marks within 30 days, in any rooms, the system shall add the user to the moderator review queue (FR-15.5) as one item with the marked messages, who marked each one and when; further counted marks are added to the open item. The item keeps showing a marked message after it is deleted. The Moderator dismisses the item or suspends the user (FR-15.7). When the item is closed, its marks stay on the messages but no longer count, so the user reaches the queue again only with three new counted marks. The system never suspends a user automatically. The threshold of three marks in 30 days is provisional and may change after testing. | Should | Use-case tests with a controlled clock: three marks by one room moderator on one day count once; marks by two room moderators on one day count twice; a third counted mark within 30 days creates one item that shows who marked each message; three counted marks spread over 31 days create none; a fourth counted mark joins the open item; after a dismissed item, one new mark creates no item and three new counted marks create a new one; a marked message deleted afterwards is still shown in the item; a removed mark is not counted. |

**Functional requirement notes:**
[State relevant business rules, input/output expectations, or dependencies that clarify the requirements. Give each additional behavior its own requirement ID if it needs independent verification.]

### 2.2 Non-functional Requirements

<!-- Owner: Emre Yazıcı (collects the NFRs; each member sends the NFRs of their own features in their PR) -->

Describe the **quality attributes** and system-wide constraints relevant to the project. Where possible, state measurable conditions and how they will be evaluated; do not invent thresholds that the team has not agreed upon.

| Requirement ID | Quality attribute | Non-functional requirement (natural language) | Applies to | Verification / measurement |
|---|---|---|---|---|
| NFR-01 | Security | The system shall [enforce a specific access or data-protection rule]. | [Whole system / FR-##] | [Security check or test] |

**Non-functional requirement notes / assumptions:**
[Define ambiguous terms, supported environments, external constraints, and any conditions under which requirements must hold.]

---

## 3. Use Cases

### 3.1 User Types

<!-- Owner: Yavuz Selim Kara -->

List every relevant **user profile or external actor** of the software.

[Start from Section 3.1 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| User type ID | User type / actor | Description and responsibilities | Goals / typical actions | Related requirement ID(s) |
|---|---|---|---|---|
| UT-01 | [User type 1] | [Who this user is and their role] | [Actions/goals] | FR-01.1, [FR-##] |

**Access or role distinctions:**
[Explain differences in permissions, knowledge, frequency of use, or other role-specific needs, if relevant.]

### 3.2 User Scenarios

#### Personas

<!-- Owner: Yavuz Selim Kara -->

Create personas for the user types in Section 3.1. Describe each persona’s goals, context, and needs that affect how they interact with the system.

[Start from the Personas table of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.] The columns are new: split the short description into goals and context, and needs or constraints.

| Persona ID | Persona name | User type ID | Goals and context | Relevant needs or constraints |
|---|---|---|---|---|
| P-01 | [Persona name] | UT-01 | [What they need to accomplish and in what setting] | [What affects how they use the system] |

#### Scenario Narratives

Write a **short narrative for each scenario**. Describe the persona's situation, intention, actions, the system's response, and the resulting outcome. These are readable stories; the formal, step-by-step specifications belong in Section 3.4.

#### SC-01.1 — [Scenario title] (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-01.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-02.1 — [Scenario title] (T-02 Authorization & Security)

<!-- Owner: Emre Yazıcı -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-02.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-03.1 — [Scenario title] (T-03 Verified Accounts)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-03.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-04.1 — [Scenario title] (T-04 Admin Panel)

<!-- Owner: Emre Yazıcı -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-04.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-05.1 — [Scenario title] (T-05 Film Database & Where to Watch)

<!-- Owner: Mehmet Akif Dündar -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-05.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-06.1 — [Scenario title] (T-06 Upcoming Releases)

<!-- Owner: Mehmet Akif Dündar -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-06.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-07.1 — [Scenario title] (T-07 Cinema Profile)

<!-- Owner: Ahmet Enes Çiğdem -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-07.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-08.1 — [Scenario title] (T-08 Watch Diary & Reviews)

<!-- Owner: Ahmet Enes Çiğdem -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-08.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-09.1 — [Scenario title] (T-09 Taste Matching)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-09.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-10.1 — [Scenario title] (T-10 Recommendations)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-10.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-11.1 — [Scenario title] (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-11.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-12.1 — [Scenario title] (T-12 Notifications)

<!-- Owner: Taha Çali -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-12.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-13.1 — Ada's film club picks a film for Friday night (T-13 Movie Nights)

<!-- Owner: Ali Eren Çiftçi -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-13.1, FR-13.3, FR-13.4, FR-13.5, FR-13.6, FR-13.7, FR-13.8, FR-13.9, FR-13.12, FR-13.13, FR-13.17

Ada is in a private room called "Friday Film Club" with eight classmates. On Tuesday she wants to plan a film for Friday at 21:00, but the group always argues about what to watch. In the room she chooses **New Movie Night**, sets the start to Friday 21:00 and the voting deadline to Thursday 23:00, and calls it "Friday sci-fi". The system posts a Movie Night card in the room, notifies the members and fills the candidate list with films the group is likely to enjoy together. Five classmates join, and the suggestions are updated for the group; one of them adds a Turkish film that is not in the list, and the card shows "Added by" with her name. On her phone Ada swipes through the cards: right for the two films she wants, left for the rest. On Thursday evening the card, which updates while she looks at it, shows that six of seven participants have voted; an hour before the deadline the last one gets a reminder and votes. At 23:00 voting closes, the system picks the film with the most "yes" votes, and the card now shows the film, a countdown to Friday 21:00 and the platforms where it can be watched. On Friday at 21:00 everyone gets a "starting now" notification, starts the film on their own platform and chats in the room while watching. The scenario ends when the film is over and the night moves to the room's history.

#### SC-14.1 — Ada and her friends go to a festival screening (T-14 Film Events)

<!-- Owner: Ali Eren Çiftçi -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-14.1, FR-14.2, FR-14.3, FR-14.4, FR-14.5, FR-14.8, FR-14.10, FR-15.3

A film festival in İstanbul announces a screening of a film Ada has been waiting for. She wants to go with people from her "Friday Film Club" room. In the room she chooses **New Film Event**, picks the film from the film database and enters the date, the time, the cinema's name and address, the festival page and the ticket page. She first pastes the ticket page with `http://`; the system asks for a secure (HTTPS) link and keeps the rest of the form, so she copies the right address. The room now shows an event card with the poster, the details and the links, and Ada is its first participant. Three friends tap **Going**, and the card's list of names grows while the room is open. Ada buys her ticket on the festival site and marks **I have a ticket** in Solaris; a ticket card appears at the top of her home screen. A day before the screening every participant gets a reminder. On the day, Ada opens the app on the way, sees the time and the address on the ticket card and opens the ticket page from it. The scenario ends when the screening day is over and the ticket card disappears from her home screen.

#### SC-15.1 — Cem clears the moderator queue (T-15 Content Moderation)

<!-- Owner: Ali Eren Çiftçi -->

**Persona:** P-03 — Cem Demir
**Related requirements:** FR-02.8, FR-15.1, FR-15.3, FR-15.4, FR-15.5, FR-15.6, FR-15.7, FR-15.8, FR-15.9, FR-15.11

Cem became a moderator last week (SC-04.1). On Sunday evening he opens the moderator queue on his laptop. At the top is the betting-site "review" that Ada and two other users reported (SC-02.2); the item shows the text as the reporters saw it, the author, the three reports and the reasons. Cem removes the review with the reason "spam". The author's account has no history, so Cem suspends it for seven days from the same item; from its next request the account is refused, and its other content is hidden. The next item was flagged by the filter: a message in a room contains a word from the Turkish list, but in this sentence it is used harmlessly, so Cem dismisses the item and the message stays. Cem then notices that several flagged messages link to the same phishing domain; he adds the domain to the blocked-domain list, and within a few minutes the older messages with that link are in the queue as well. Every decision appears in the decision history with his name and the time, and Ada sees that her report was reviewed. The scenario ends when the queue is empty.

#### User Stories Linked to the Project Plan

The **Project Plan Section 2** notes that user stories for WBS subtasks belong in the separate requirements document. Write a user story for each relevant user-facing WBS activity (or explain if an activity is purely internal/technical), and keep the original `WBS-#.#` IDs.

##### T-01 — Authentication

<!-- Owner: Emre Yazıcı -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-01.1 | SC-01.1 | WBS-1.1 | As a [user type], [I want to ... so that ...]. | [FR-01.#] |

##### T-02 — Authorization & Security

<!-- Owner: Emre Yazıcı -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-02.1 | SC-02.1 | WBS-2.1 | As a [user type], [I want to ... so that ...]. | [FR-02.#] |

##### T-03 — Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-03.1 | SC-03.1 | WBS-3.1 | As a [user type], [I want to ... so that ...]. | [FR-03.#] |

##### T-04 — Admin Panel

<!-- Owner: Emre Yazıcı -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-04.1 | SC-04.1 | WBS-4.1 | As a [user type], [I want to ... so that ...]. | [FR-04.#] |

##### T-05 — Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-05.1 | SC-05.1 | WBS-5.1 | As a [user type], [I want to ... so that ...]. | [FR-05.#] |

##### T-06 — Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-06.1 | SC-06.1 | WBS-6.1 | As a [user type], [I want to ... so that ...]. | [FR-06.#] |

##### T-07 — Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-07.1 | SC-07.1 | WBS-7.1 | As a [user type], [I want to ... so that ...]. | [FR-07.#] |

##### T-08 — Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-08.1 | SC-08.1 | WBS-8.1 | As a [user type], [I want to ... so that ...]. | [FR-08.#] |

##### T-09 — Taste Matching

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-09.1 | SC-09.1 | WBS-9.1 | As a [user type], [I want to ... so that ...]. | [FR-09.#] |

##### T-10 — Recommendations

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-10.1 | SC-10.1 | WBS-10.1 | As a [user type], [I want to ... so that ...]. | [FR-10.#] |

##### T-11 — Chat Rooms & Private Messages

<!-- Owner: Taha Çali -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-11.1 | SC-11.1 | WBS-11.1 | As a [user type], [I want to ... so that ...]. | [FR-11.#] |

##### T-12 — Notifications

<!-- Owner: Taha Çali -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-12.1 | SC-12.1 | WBS-12.1 | As a [user type], [I want to ... so that ...]. | [FR-12.#] |

##### T-13 — Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-13.1 | SC-13.1 | WBS-13.1 | As a room member, I want to plan a Movie Night in the room with a start time and a voting deadline, so that my friends and I can watch a film together online. | FR-13.1, FR-13.3, FR-13.10, FR-13.11, FR-13.16 |
| US-13.2 | — | WBS-13.1 | As a user, I want to plan a Movie Night with a match from our private conversation, so that the two of us can watch a film together. | FR-13.2, FR-13.11 |
| US-13.3 | SC-13.1 | WBS-13.1 | As a participant, I want film suggestions that suit the whole group and the option to add my own, so that we do not start from an empty list. | FR-13.4 |
| US-13.4 | SC-13.1 | WBS-13.1 | As a participant, I want to vote yes or no on each candidate and get a winner by a clear rule, so that the group decides fairly and quickly. | FR-13.5, FR-13.6, FR-13.7, FR-13.12 |
| US-13.5 | SC-13.1 | WBS-13.1 | As a participant, I want a countdown, a "starting now" notification and the platforms where the film is available, so that we all start the film at the same time. | FR-13.8, FR-13.9, FR-13.12 |
| US-13.6 | SC-13.1 | WBS-13.2 | As a web user, I want candidate cards I can swipe or click, a countdown and a night card in the room that updates by itself, so that I can take part from my browser. | FR-13.13, FR-13.17 |
| US-13.7 | SC-13.1 | WBS-13.3 | As a mobile user, I want the same Movie Night flow with swipe gestures in the app, so that I can vote and join from my phone. | FR-13.13, FR-13.17 |
| US-13.8 | SC-13.1 | WBS-13.1 | As the creator of a Movie Night, I want to let only the participants write while the film plays, so that the live chat follows the film while the other members can read along. | FR-13.14 |
| US-13.9 | SC-13.1 | WBS-13.1 | As a participant, I want a film clock that I start and pause with the film, so that the chat knows where I am in the film. | FR-13.15 |

##### T-14 — Film Events

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-14.1 | SC-14.1 | WBS-14.1 | As a room member, I want to create a Film Event for a screening with its date, time, venue and festival and ticket links, so that people in my room can join me at the cinema. | FR-14.1, FR-14.2, FR-14.6, FR-14.7, FR-14.9 |
| US-14.2 | SC-14.1 | WBS-14.1 | As a room member, I want to say that I am going and that I have a ticket, so that the group knows who is coming. | FR-14.3, FR-14.4 |
| US-14.3 | SC-14.1 | WBS-14.1 | As a participant, I want a ticket card on my home screen and a reminder a day before, so that I do not forget the screening and find its details quickly. | FR-14.4, FR-14.5 |
| US-14.4 | SC-14.1 | WBS-14.2 | As a web user, I want the event card in the room and the ticket cards on my home page, so that I can plan and check events in my browser. | FR-14.8, FR-14.10 |
| US-14.5 | SC-14.1 | WBS-14.3 | As a mobile user, I want the same event and ticket cards in the app, so that I have the details with me on the way to the cinema. | FR-14.8, FR-14.10 |

##### T-15 — Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-15.1 | SC-15.1 | WBS-15.1 | As a user, I want profanity, spam and harmful links to be stopped before they reach me, so that rooms and reviews stay pleasant and safe. | FR-15.1, FR-15.3 |
| US-15.2 | SC-15.1 | WBS-15.1 | As a moderator, I want one queue with the reports and the filter's flags, grouped by content, so that I can handle each case once and the oldest first. | FR-15.4, FR-15.5, FR-15.10 |
| US-15.3 | SC-15.1 | WBS-15.1 | As a moderator, I want to remove content, dismiss false alarms and suspend authors for a limited time, with every decision recorded, so that I can act quickly and the team can check my decisions. | FR-15.6, FR-15.7, FR-15.8 |
| US-15.4 | SC-15.1 | WBS-15.1 | As a moderator or admin, I want to edit the word lists and blocked domains and to switch the filter to flag-only mode, so that we can correct it when it misjudges Turkish text. | FR-15.2, FR-15.9 |
| US-15.5 | SC-15.1 | WBS-15.2 | As a moderator, I want web screens for the queue, the decision history and the lists, so that I can moderate from my browser. | FR-15.11 |
| US-15.6 | SC-15.1 | WBS-15.1 | As a moderator, I want users with repeated spoiler marks to reach my queue with their history, so that a person decides about a suspension instead of the system. | FR-15.12 |

##### T-16 — Setup, Infrastructure & Release

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-16.1 | SC-16.1 | WBS-16.1 | As a [user type], [I want to ... so that ...]. | [FR-16.#] |

##### T-17 — Testing & Integration

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-17.1 | SC-17.1 | WBS-17.1 | As a [user type], [I want to ... so that ...]. | [FR-17.#] |

##### T-18 — Project Management & Documentation

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-18.1 | SC-18.1 | WBS-18.1 | As a [user type], [I want to ... so that ...]. | [FR-18.#] |

### 3.3 Use Case Diagrams

Include **one diagram for the entire system** and **additional diagrams for each major software functionality**. Show actors, system boundaries, and use cases; ensure naming agrees with Sections 2 and 3.4.

The diagrams use Mermaid flowcharts in UML use case notation: actors outside the system boundary, use cases as rounded nodes, «include» and «extend» as dashed arrows.

#### 3.3.1 Whole-System Use Case Diagram

<!-- Owner: Yavuz Selim Kara (each member sends the use cases of their own features) -->

```mermaid
flowchart LR
    Actor1["User type 1"]
    Actor2["User type 2"]

    subgraph System["Solaris / system boundary"]
        UC011(["UC-01.1: Feature 1"])
        UC021(["UC-02.1: Feature 2"])
    end

    Actor1 --> UC011
    Actor2 --> UC021
```

**Whole-system diagram notes:**
[Explain the actors, major use cases, and any include/extend relationships, if they exist. Verify that every planned feature is represented.]

#### 3.3.2 Functionality-Specific Use Case Diagram — T-01 Authentication

<!-- Owner: Emre Yazıcı -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Authentication / system boundary"]
        UC1(["UC-01.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-01 / FR-01.1 / UC-01.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.3 Functionality-Specific Use Case Diagram — T-02 Authorization & Security

<!-- Owner: Emre Yazıcı -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Authorization & Security / system boundary"]
        UC1(["UC-02.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-02 / FR-02.1 / UC-02.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.4 Functionality-Specific Use Case Diagram — T-03 Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Verified Accounts / system boundary"]
        UC1(["UC-03.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-03 / FR-03.1 / UC-03.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.5 Functionality-Specific Use Case Diagram — T-04 Admin Panel

<!-- Owner: Emre Yazıcı -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Admin Panel / system boundary"]
        UC1(["UC-04.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-04 / FR-04.1 / UC-04.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.6 Functionality-Specific Use Case Diagram — T-05 Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Film Database & Where to Watch / system boundary"]
        UC1(["UC-05.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-05 / FR-05.1 / UC-05.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.7 Functionality-Specific Use Case Diagram — T-06 Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Upcoming Releases / system boundary"]
        UC1(["UC-06.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-06 / FR-06.1 / UC-06.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.8 Functionality-Specific Use Case Diagram — T-07 Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Cinema Profile / system boundary"]
        UC1(["UC-07.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-07 / FR-07.1 / UC-07.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.9 Functionality-Specific Use Case Diagram — T-08 Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Watch Diary & Reviews / system boundary"]
        UC1(["UC-08.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-08 / FR-08.1 / UC-08.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.10 Functionality-Specific Use Case Diagram — T-09 Taste Matching

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Taste Matching / system boundary"]
        UC1(["UC-09.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-09 / FR-09.1 / UC-09.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.11 Functionality-Specific Use Case Diagram — T-10 Recommendations

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Recommendations / system boundary"]
        UC1(["UC-10.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-10 / FR-10.1 / UC-10.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.12 Functionality-Specific Use Case Diagram — T-11 Chat Rooms & Private Messages

<!-- Owner: Taha Çali -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Chat Rooms & Private Messages / system boundary"]
        UC1(["UC-11.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-11 / FR-11.1 / UC-11.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.13 Functionality-Specific Use Case Diagram — T-12 Notifications

<!-- Owner: Taha Çali -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Notifications / system boundary"]
        UC1(["UC-12.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-12 / FR-12.1 / UC-12.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.14 Functionality-Specific Use Case Diagram — T-13 Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    User["UT-02 Registered user<br/>(room member or match)"]

    subgraph System["Movie Nights / system boundary"]
        UC131(["UC-13.1: Plan a Movie Night"])
        UC132(["UC-13.2: Vote on candidates"])
        UC133(["UC-13.3: Watch together"])
        Suggest(["Get group suggestions"])
        Change(["Change or cancel the night"])
        Pick(["Pick the film when nobody voted yes"])
        Only(["Let only participants write<br/>(optional)"])
        Clock(["Follow the film with a clock<br/>(optional)"])
    end

    Recs(["Group recommendations<br/>(T-10 Recommendations)"])
    Chat(["Room chat<br/>(T-11 Chat Rooms)"])

    User --> UC131
    User --> UC132
    User --> UC133

    UC131 -.->|«include»| Suggest
    Suggest -.->|«include»| Recs
    Change -.->|«extend»| UC131
    Pick -.->|«extend»| UC132
    UC133 -.->|«include»| Chat
    Only -.->|«extend»| UC133
    Clock -.->|«extend»| UC133
```

**Functionality covered:** T-13 / FR-13.1–FR-13.17 / UC-13.1–UC-13.3
**Diagram notes:** Any registered user can take part, but only inside a chat room they belong to or a private conversation with a match (FR-13.1, FR-13.2, FR-13.11). Planning a night, and joining or leaving it, always updates the suggested candidates from group recommendations (T-10, outside this boundary). The creator, or a room moderator, can change the start time or cancel the night («extend» of UC-13.1, FR-13.10). When nobody voted "yes", the creator picks the film from the candidates, or a room moderator once the creator has left the room («extend» of UC-13.2, FR-13.7). Several steps are not «include» relationships because the system does them later, without the user: at the voting deadline it closes the vote and chooses the winner by the rule of FR-13.7; it cancels a night whose film was not picked by the start; at the start time it marks the night live and notifies the participants (T-12, FR-13.9); and when a member leaves the room or the room is closed, it updates or cancels the room's nights (FR-13.16). After each change the open screens of the room are updated in real time (FR-13.17). Watching together uses the existing room chat (T-11), which is specified with that task. Two optional extensions of watching together are Could items: the creator can let only the participants write while the night is live (FR-13.14), and each participant can follow the film with a personal clock, so that a spoiler written further in the film waits until the reader reaches it (FR-13.15, FR-11.18).

#### 3.3.15 Functionality-Specific Use Case Diagram — T-14 Film Events

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    User["UT-02 Registered user<br/>(room member)"]

    subgraph System["Film Events / system boundary"]
        UC141(["UC-14.1: Organize a Film Event"])
        UC142(["UC-14.2: Join an event and keep a ticket card"])
        Film(["Choose a film"])
        Links(["Check the texts and links"])
        Change(["Change or cancel the event"])
    end

    Catalog(["Film database<br/>(T-05 Film Database)"])

    User --> UC141
    User --> UC142

    UC141 -.->|«include»| Film
    Film -.->|«include»| Catalog
    UC141 -.->|«include»| Links
    Change -.->|«extend»| UC141
```

**Functionality covered:** T-14 / FR-14.1–FR-14.10 / UC-14.1–UC-14.2
**Diagram notes:** Events exist only inside chat rooms, not in private conversations, and are visible only to the room's members (FR-14.1, FR-14.7). Every event is for a film from the film database (T-05); its venue and note pass the content filter, and its festival and ticket links always go through the link check of Content Moderation (FR-15.1, FR-15.3). The creator, or a room moderator, can change or cancel the event before it starts («extend» of UC-14.1, FR-14.6). Three steps are not «include» relationships, because the system does them later, without the user: 24 hours before the event it sends each participant a reminder through Notifications (T-12, FR-14.5); after the event's day it hides the ticket card; and when a member leaves the room or the room is closed, it updates or cancels the room's upcoming events (FR-14.9). The open screens of the room are updated in real time after each change (FR-14.10).

#### 3.3.16 Functionality-Specific Use Case Diagram — T-15 Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    User["UT-02 Registered user"]
    Mod["UT-04 Moderator"]
    Admin["UT-05 Admin"]

    subgraph System["Content Moderation (screens web only) / system boundary"]
        UC151(["UC-15.1: Check content when it is posted"])
        UC152(["UC-15.2: Review the moderator queue"])
        UC153(["UC-15.3: Manage the filter lists"])
        Record(["Record the decision"])
    end

    Report(["Report a user or content<br/>(UC-02.4, T-02)"])
    Suspend(["Suspend the author<br/>(identity, FR-02.10)"])

    User --> UC151
    User --> Report
    Mod --> UC152
    Mod --> UC153
    Admin --> UC152
    Admin --> UC153

    UC152 -.->|«include»| Record
    Suspend -.->|«extend»| UC152
```

**Functionality covered:** T-15 / FR-15.1–FR-15.12 / UC-15.1–UC-15.3
**Diagram notes:** Every registered user meets the filter when they post text or links (UC-15.1). Its flags and the users' reports (UC-02.4, specified with T-02) both end up in the moderator queue. Only Moderators and Admins reach the queue and the lists, and only in the web application (FR-15.10). Every queue decision is recorded (FR-15.8). Suspending the author is an optional extension of reviewing an item, so its «extend» arrow points from the extension to UC-15.2; the suspension itself is stored and enforced by identity (FR-02.10). Users whose messages room moderators marked as spoilers repeatedly also reach the queue, as one item per user (FR-15.12); they are not reported by anyone. Finding stored content that links to a newly blocked domain (FR-15.4) is done by the system within 5 minutes, without the actor, so it is described in UC-15.3 and not drawn as an «include».

### 3.4 Use Cases

Write **at least one detailed use case for each feature/functional requirement from the Project Plan**, including **alternative flows**. One use case may reference multiple requirements if they form a single user goal, but no planned feature should be left undocumented. Use matching IDs across tables, diagrams, and use case descriptions.

#### 3.4.1 Use Case Coverage Matrix

<!-- Owner: Ahmet Enes Çiğdem (filled after all feature sections are merged) -->

| Project Plan task ID | Functional requirement ID(s) | Use case ID(s) | Scenario ID(s) |
|---|---|---|---|
| T-01 | FR-01.1, [FR-##] | UC-01.1 | SC-01.1 |
| T-02 | FR-02.1, [FR-##] | UC-02.1 | SC-02.1 |
| T-03 | FR-03.1, [FR-##] | UC-03.1 | SC-03.1 |
| T-04 | FR-04.1, [FR-##] | UC-04.1 | SC-04.1 |
| T-05 | FR-05.1, [FR-##] | UC-05.1 | SC-05.1 |
| T-06 | FR-06.1, [FR-##] | UC-06.1 | SC-06.1 |
| T-07 | FR-07.1, [FR-##] | UC-07.1 | SC-07.1 |
| T-08 | FR-08.1, [FR-##] | UC-08.1 | SC-08.1 |
| T-09 | FR-09.1, [FR-##] | UC-09.1 | SC-09.1 |
| T-10 | FR-10.1, [FR-##] | UC-10.1 | SC-10.1 |
| T-11 | FR-11.1, [FR-##] | UC-11.1 | SC-11.1 |
| T-12 | FR-12.1, [FR-##] | UC-12.1 | SC-12.1 |
| T-13 | FR-13.1, [FR-##] | UC-13.1 | SC-13.1 |
| T-14 | FR-14.1, [FR-##] | UC-14.1 | SC-14.1 |
| T-15 | FR-15.1, [FR-##] | UC-15.1 | SC-15.1 |
| T-16, T-17, T-18 | — | — | — |

[Add rows until every feature/task from Project Plan Section 1.3 is covered. Document optional features only if they are included in the agreed project scope.]

#### 3.4.2 UC-01.1 — [Use Case Name] (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-01.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-01 |
| **Related functional requirement(s)** | FR-01.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.3 UC-02.1 — [Use Case Name] (T-02 Authorization & Security)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-02.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-02 |
| **Related functional requirement(s)** | FR-02.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.4 UC-03.1 — [Use Case Name] (T-03 Verified Accounts)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-03.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-03 |
| **Related functional requirement(s)** | FR-03.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.5 UC-04.1 — [Use Case Name] (T-04 Admin Panel)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-04.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-04 |
| **Related functional requirement(s)** | FR-04.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.6 UC-05.1 — [Use Case Name] (T-05 Film Database & Where to Watch)

<!-- Owner: Mehmet Akif Dündar -->

| Field | Description |
|---|---|
| **Use case ID** | UC-05.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-05 |
| **Related functional requirement(s)** | FR-05.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.7 UC-06.1 — [Use Case Name] (T-06 Upcoming Releases)

<!-- Owner: Mehmet Akif Dündar -->

| Field | Description |
|---|---|
| **Use case ID** | UC-06.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-06 |
| **Related functional requirement(s)** | FR-06.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.8 UC-07.1 — [Use Case Name] (T-07 Cinema Profile)

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-07.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-07 |
| **Related functional requirement(s)** | FR-07.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.9 UC-08.1 — [Use Case Name] (T-08 Watch Diary & Reviews)

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-08.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-08 |
| **Related functional requirement(s)** | FR-08.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.10 UC-09.1 — [Use Case Name] (T-09 Taste Matching)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-09.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-09 |
| **Related functional requirement(s)** | FR-09.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.11 UC-10.1 — [Use Case Name] (T-10 Recommendations)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-10.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-10 |
| **Related functional requirement(s)** | FR-10.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.12 UC-11.1 — [Use Case Name] (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-11.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-11 |
| **Related functional requirement(s)** | FR-11.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.13 UC-12.1 — [Use Case Name] (T-12 Notifications)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-12.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-12 |
| **Related functional requirement(s)** | FR-12.1, [FR-##] |

**Pre-condition(s):**
[Describe the conditions that must hold before the use case starts.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [State whether the flow returns to main step [N] or ends with a different outcome.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]

#### 3.4.14 UC-13.1 — Plan a Movie Night (T-13 Movie Nights)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-13.1 |
| **Use case name** | Plan a Movie Night |
| **Goal / Purpose** | A user sets up an online film night with a group, so that they can agree on a film and a time. |
| **Actor(s)** | UT-02 — Registered user (room member or match) |
| **Related Project Plan task(s)** | T-13; uses T-10 (group suggestions), T-11 (rooms), T-12 (notifications), T-15 (content filter) |
| **Related functional requirement(s)** | FR-13.1, FR-13.2, FR-13.3, FR-13.4, FR-13.10, FR-13.11, FR-13.12, FR-13.16, FR-13.17 |

**Pre-condition(s):**
The user is logged in and is a member of the chat room, or has a private conversation with a match.

**Main success flow:**

1. **Actor:** Chooses "New Movie Night" in a room.
2. **System:** Shows a form for the start date and time, the voting deadline and an optional title, with the user's time zone under the date fields.
3. **Actor:** Fills in the form and confirms.
4. **System:** Checks that the start is in the future and at most 180 days ahead, that the deadline is in the future and before the start, and that the title has at most 80 characters and passes the content filter. It creates the night with the user as the first participant and adds up to 5 group suggestions to the candidate list (UC-10.2).
5. **System:** Posts the night card in the room and notifies the other room members.
6. **Actor:** Other members join or leave the night, and participants add films from the film database.
7. **System:** Adds each new candidate. Each time a participant joins or leaves, it replaces the suggestions that nobody has voted on yet with suggestions for the new group (UC-10.2), and updates the night card on every open screen of the room.

**Alternative flows:**

- **A1 — From a private conversation (branches from step 1):**
  1. The user chooses "New Movie Night" in a private conversation with a match.
  2. The flow continues at step 2; the night is visible only to the two users, and both are participants.
- **A2 — Change or cancel (branches from step 7):**
  1. The creator or a room moderator changes the start time (and, while voting is open, the deadline) or cancels the night before it is live.
  2. The system saves the change, notifies the participants and the use case ends.
- **A3 — The last participant leaves (branches from step 6):**
  1. The only remaining participant chooses "Leave".
  2. The system asks for confirmation, because the night will be cancelled; after it, the system cancels the night, shows it as cancelled in the room and the use case ends.
- **A4 — A participant leaves the room (branches from step 6):**
  1. A participant leaves the room or is removed from it (FR-13.16).
  2. The system removes them from the night as in step 7. If the room is closed, the night is cancelled and the use case ends.

**Exception / error flows (if applicable):**

- **E1 — Invalid times (occurs at step 4):** The start is in the past or more than 180 days ahead, or the deadline is not before the start. The system names the field, creates nothing and returns to step 3.
- **E2 — Candidate limit or duplicate film (occurs at step 7):** The night already has 10 candidates or the film is already in the list. The system refuses the addition and the list stays as it was.
- **E3 — Not a member (occurs at step 4 or 7):** The user is not a member of the room (or was removed). The system answers "not found" and changes nothing.
- **E4 — Title refused (occurs at step 4):** The title is longer than 80 characters or the content filter blocks it. The system names the reason, keeps the form filled in, creates nothing and returns to step 3.
- **E5 — Suggestions unavailable (occurs at step 4 or 7):** The recommendation engine cannot answer. The system still creates the night, or still adds or removes the participant, without new suggestions; the next join or leave tries again.

**Post-condition(s):**
A Movie Night with participants and up to 10 candidates exists in the room; only the room members can see it.


#### UC-13.2 — Vote on candidates (T-13 Movie Nights)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-13.2 |
| **Use case name** | Vote on candidates |
| **Goal / Purpose** | A participant says which candidate films they want to watch, so that the group gets a winner it agrees on. |
| **Actor(s)** | UT-02 — Registered user (participant; for A2, the creator or a room moderator) |
| **Related Project Plan task(s)** | T-13; uses T-10 (group scores for a tie) |
| **Related functional requirement(s)** | FR-13.5, FR-13.6, FR-13.7, FR-13.12, FR-13.13, FR-13.17 |

**Pre-condition(s):**
The user is a participant of a Movie Night whose voting is open.

**Main success flow:**

1. **Actor:** Opens the voting from the night card.
2. **System:** Shows the candidates one by one as cards with poster, title, year, runtime and who suggested or added the film.
3. **Actor:** Swipes right ("yes") or left ("no") on each card, or uses the buttons.
4. **System:** Stores each vote and shows how many participants have voted, without showing the votes.
5. **System:** When the voting deadline passes, closes the voting and chooses the winner by the rule of FR-13.7: the most "yes" votes, a tie broken by the group score, otherwise the candidate added first.
6. **System:** Shows the winning film, the countdown to the start and the "Where to watch" links, and notifies the participants.

**Alternative flows:**

- **A1 — Change a vote (branches from step 4):**
  1. The participant goes back to a card and changes the vote while voting is open.
  2. The new vote replaces the old one; the flow returns to step 4.
- **A2 — No "yes" votes (branches from step 5):**
  1. No candidate received a "yes" vote. The system notifies the participants that the film must be picked.
  2. The creator picks a film from the candidates; if the creator is no longer in the room, a room moderator may pick it. The flow continues at step 6.
- **A3 — Nobody picks (branches from A2 step 2):**
  1. The start time passes without a pick.
  2. The system cancels the night, notifies the participants and the use case ends.

**Exception / error flows (if applicable):**

- **E1 — Voting already closed (occurs at step 4):** The vote arrives after the voting closed. The system refuses it and shows the result.
- **E2 — Not a participant (occurs at step 4):** The system refuses the vote; the user can still see the night card.
- **E3 — Pick not allowed (occurs at A2 step 2):** The film is not a candidate, the night is not waiting for a pick, or the user is not allowed to pick (a room moderator while the creator is still in the room). The system refuses the pick and nothing changes.

**Post-condition(s):**
The Movie Night has one winning film and a start time, and the participants see the countdown; or, in A3, the night is cancelled.


#### UC-13.3 — Watch together (T-13 Movie Nights)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-13.3 |
| **Use case name** | Watch together |
| **Goal / Purpose** | The participants start the chosen film at the same time and talk about it while they watch. |
| **Actor(s)** | UT-02 — Registered user (participant) |
| **Related Project Plan task(s)** | T-13; uses T-05 (platform links), T-11 (room chat), T-12 (notifications) |
| **Related functional requirement(s)** | FR-13.8, FR-13.9, FR-13.14, FR-13.15, FR-11.18 |

**Pre-condition(s):**
The Movie Night has a winning film and its start time has not passed.

**Main success flow:**

1. **System:** Shows the participants the countdown to the start.
2. **System:** At the start time, marks the night as live and sends a "starting now" notification.
3. **Actor:** Opens the room from the notification and starts the film on their own platform from the "Where to watch" links.
4. **Actor:** Chats with the others in the room during the film.
5. **System:** After the film's runtime (120 minutes when it is not known), marks the night as ended and keeps it in the room's history.

**Alternative flows:**

- **A1 — Late participant (branches from step 3):**
  1. A participant opens the room after the start.
  2. The night card shows "now playing" and the chat; the flow continues at step 4.
- **A2 — Participants only (optional, branches from step 4):**
  1. The creator switched on "participants only" for the night (FR-13.14).
  2. Room members who are not participants read the chat but cannot write in it until the night ends; the room owner and the room moderators can still write. The flow continues at step 4.
- **A3 — Film clock (optional, branches from step 3):**
  1. The participant starts their film clock when they start the film, and pauses, resumes or corrects it while watching (FR-13.15).
  2. The system shows the same position on all of the participant's devices, and spoilers written further in the film wait until the clock reaches them (FR-11.18). The flow continues at step 4.

**Exception / error flows (if applicable):**

- **E1 — Night cancelled (occurs before step 2):** The creator or a room moderator cancelled the night, or the room was closed. No "starting now" notification is sent and the card shows that it was cancelled.
- **E2 — Removed by moderation (occurs at any step):** A Moderator removed the night (FR-15.6). It is hidden from the members; a night that was not live yet is also cancelled.

**Post-condition(s):**
The night is in the room's history with its film; the chat messages remain in the room.

#### 3.4.15 UC-14.1 — Organize a Film Event (T-14 Film Events)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-14.1 |
| **Use case name** | Organize a Film Event |
| **Goal / Purpose** | A room member invites the room to an in-person screening, so that they can go to the cinema or a festival together. |
| **Actor(s)** | UT-02 — Registered user (room member) |
| **Related Project Plan task(s)** | T-14; uses T-05 (film database), T-15 (content filter and link check) |
| **Related functional requirement(s)** | FR-14.1, FR-14.2, FR-14.6, FR-14.7, FR-14.9, FR-14.10 |

**Pre-condition(s):**
The user is logged in and is a member of the chat room (not a private conversation).

**Main success flow:**

1. **Actor:** Chooses "New Film Event" in a room.
2. **System:** Shows a form for the film, the date, the time, the venue name and address and the optional festival link, ticket link and note.
3. **Actor:** Picks the film from the film database, fills in the details and confirms.
4. **System:** Checks that the date is in the future and at most 365 days ahead, that the venue is given and every text is within its limit and passes the content filter, and that every link uses HTTPS and passes the link check. It then creates the event with the user as its first participant.
5. **System:** Shows the event card in the room.

**Alternative flows:**

- **A1 — Change or cancel (branches from step 5):**
  1. The creator or a room moderator changes the details (a link can also be removed) or cancels the event before it starts.
  2. The system checks the new details as in step 4, saves the change, notifies the participants, updates or removes their ticket cards and the use case ends.
- **A2 — The room is closed (branches from step 5):**
  1. The room's owner closes the room before the event starts (FR-11.7).
  2. The system cancels the event, notifies its participants and the use case ends.

**Exception / error flows (if applicable):**

- **E1 — Invalid details (occurs at step 4):** The date is in the past or more than 365 days ahead, the venue is missing or a text is too long. The system names the field and returns to step 3.
- **E2 — Link refused (occurs at step 4):** A link does not use HTTPS or points to a blocked domain. The system names the link, keeps the form filled in and returns to step 3.
- **E3 — Text refused (occurs at step 4):** The content filter blocks the venue or the note. The system names the reason, keeps the form and returns to step 3.
- **E4 — Too late to change (occurs at A1 step 2):** The event has started or was cancelled. The system refuses the change and shows the event as it is.

**Post-condition(s):**
The event card is in the room; only the room members can see it.


#### UC-14.2 — Join an event and keep a ticket card (T-14 Film Events)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-14.2 |
| **Use case name** | Join an event and keep a ticket card |
| **Goal / Purpose** | A room member joins a screening and keeps its details at hand until the day. |
| **Actor(s)** | UT-02 — Registered user (room member) |
| **Related Project Plan task(s)** | T-14; uses T-12 (reminder) |
| **Related functional requirement(s)** | FR-14.3, FR-14.4, FR-14.5, FR-14.8, FR-14.9, FR-14.10 |

**Pre-condition(s):**
The user is a member of the room and the event has not started.

**Main success flow:**

1. **Actor:** Taps "Going" on the event card.
2. **System:** Adds the user to the participants and updates the card on every open screen of the room.
3. **Actor:** After buying a ticket on the external site, marks "I have a ticket".
4. **System:** Shows a ticket card with the poster, title, date, time, venue and ticket link on the user's home screen.
5. **System:** Sends a reminder 24 hours before the event starts.
6. **System:** Removes the ticket card after the end of the event's day in the user's time zone.

**Alternative flows:**

- **A1 — Leave the event (branches from step 2):**
  1. The user taps "Not going" before the event starts.
  2. The system removes them from the participants and removes their ticket mark and card; the use case ends.
- **A2 — Undo the ticket (branches from step 4):**
  1. The user removes the "I have a ticket" mark.
  2. The ticket card disappears; the user stays a participant.
- **A3 — Leave the room (branches from step 2):**
  1. Before the event starts, the user leaves the room or is removed from it.
  2. The system removes them from the event with their ticket mark (FR-14.9); the use case ends.

**Exception / error flows (if applicable):**

- **E1 — Event already started (occurs at step 2):** The system refuses to add the user and shows that the event has started.
- **E2 — Event cancelled (occurs at any step):** The system notifies the participant and removes the ticket card.

**Post-condition(s):**
The user is a participant; if they marked a ticket, the ticket card is on their home screen until the end of the event's day.

#### 3.4.16 UC-15.1 — Check content when it is posted (T-15 Content Moderation)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-15.1 |
| **Use case name** | Check content when it is posted |
| **Goal / Purpose** | Profanity, spam and harmful links are stopped or sent to moderators before other users are exposed to them. |
| **Actor(s)** | UT-02 — Registered user (author) |
| **Related Project Plan task(s)** | T-15; runs inside the posting flows of T-07, T-08, T-11, T-13 and T-14 |
| **Related functional requirement(s)** | FR-15.1, FR-15.2, FR-15.3 |

**Pre-condition(s):**
The user is logged in and is allowed to post the text where they are posting it.

**Main success flow:**

1. **Actor:** Sends a message, a review or another text.
2. **System:** Checks the text against the Turkish and English word lists (whole words, ignoring case) and the spam patterns, and checks every link in it.
3. **System:** Finds nothing and lets the posting flow store the text.

**Alternative flows:**

- **A1 — Flagged (branches from step 3):**
  1. The text matches a list entry that needs a human decision.
  2. The text is stored and shown as usual, and an item with a copy of the text is added to the moderator queue (UC-15.2).
- **A2 — Flag-only mode (branches from step 3):**
  1. An Admin has switched the filter to flag-only mode.
  2. Text that would be blocked is stored and flagged as in A1.

**Exception / error flows (if applicable):**

- **E1 — Blocked (occurs at step 3):** The text contains clear profanity or spam, a link without HTTPS or a link to a blocked domain or its subdomain. The system refuses it with the reason, without repeating the matched word; nothing is stored, the text stays in the input box, and the user can edit it and send it again.

**Post-condition(s):**
Only allowed or flagged text is stored; every flagged text has an item in the moderator queue.


#### UC-15.2 — Review the moderator queue (T-15 Content Moderation)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-15.2 |
| **Use case name** | Review the moderator queue |
| **Goal / Purpose** | A moderator decides on reported and flagged content, so that rule-breaking content is removed and abusive users are stopped. |
| **Actor(s)** | UT-04 — Moderator; UT-05 — Admin |
| **Related Project Plan task(s)** | T-15; receives reports from T-02 (UC-02.4) |
| **Related functional requirement(s)** | FR-15.4, FR-15.5, FR-15.6, FR-15.7, FR-15.8, FR-15.10, FR-15.11, FR-15.12 |

**Pre-condition(s):**
The user is logged in with the Moderator or Admin role and uses the web application.

**Main success flow:**

1. **Actor:** Opens the moderator queue.
2. **System:** Lists the open items, oldest first and 50 to a page, each with the content type, the content as the reporters saw it, the author, the reasons and the number of reports and flags.
3. **Actor:** Opens an item and chooses "Remove" with a reason.
4. **System:** Hides the content from everyone except staff (cancelling a Movie Night or Film Event that has not started), records the decision, closes the item and notifies the author with the reason.
5. **System:** Marks the reports of the item as reviewed for their reporters.

**Alternative flows:**

- **A1 — Dismiss (branches from step 3):**
  1. The moderator finds that the content does not break the rules and dismisses the item.
  2. The content stays, the decision is recorded and the flow continues at step 5.
- **A2 — Suspend the author (branches from step 4):**
  1. The moderator also suspends the author with a reason and an end date of at most 30 days.
  2. Identity stores the suspension; from the author's next request it applies (FR-02.10). The decision is recorded.
- **A3 — Repeated spoiler marks (branches from step 2):**
  1. The moderator opens an item of a user whose messages room moderators marked as spoilers repeatedly (FR-15.12).
  2. The system shows the marked messages, also those deleted since, with who marked each one and when, so that the moderator also sees whether one room moderator marks unfairly.
  3. The moderator dismisses the item (A1) or suspends the user (A2). The messages stay marked, but these marks no longer count for the user (FR-15.12). The flow continues at step 5.
- **A4 — Filter the queue (branches from step 2):**
  1. The moderator chooses a content type (for example Film Event).
  2. The system lists only the open items of that type; the flow continues at step 3.

**Exception / error flows (if applicable):**

- **E1 — Not allowed (occurs at step 1):** The user is not a Moderator or Admin. The system refuses the request.
- **E2 — Suspension not allowed (occurs at A2 step 1):** The end date is more than 30 days away or missing, or the author is a Moderator or Admin. The system refuses the suspension and suggests asking an Admin (FR-04.4); the removal stays.
- **E3 — Already decided (occurs at step 4):** Another moderator closed the item a moment earlier. The system shows that decision and changes nothing.

**Post-condition(s):**
The item is closed with a recorded decision; removed content is hidden from users; a suspended author is refused from their next request.


#### UC-15.3 — Manage the filter lists (T-15 Content Moderation)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-15.3 |
| **Use case name** | Manage the filter lists |
| **Goal / Purpose** | Staff keep the word lists and the blocked-domain list up to date, so that the filter catches new abuse and stops misjudging harmless text. |
| **Actor(s)** | UT-04 — Moderator; UT-05 — Admin |
| **Related Project Plan task(s)** | T-15 |
| **Related functional requirement(s)** | FR-15.2, FR-15.4, FR-15.9, FR-15.11 |

**Pre-condition(s):**
The user is logged in with the Moderator or Admin role and uses the web application.

**Main success flow:**

1. **Actor:** Opens the filter lists.
2. **System:** Shows the Turkish and English word lists and the blocked-domain list.
3. **Actor:** Adds a domain to the blocked-domain list.
4. **System:** Saves it; new content with links to the domain or its subdomains is blocked from now on.
5. **System:** Within 5 minutes, adds already stored content with links to that domain to the moderator queue.

**Alternative flows:**

- **A1 — Change a word list (branches from step 3):**
  1. The actor adds or removes a word and chooses whether it flags or blocks.
  2. The system saves it and applies it to new content; the use case ends.
- **A2 — Flag-only mode (branches from step 3, Admin only):**
  1. The filter misjudges too much text, so an Admin switches it to flag-only mode.
  2. From now on nothing is blocked by the word lists; matches are flagged (UC-15.1 A2).

**Exception / error flows (if applicable):**

- **E1 — Invalid entry (occurs at step 4):** The domain is malformed or the entry already exists. The system names the problem and saves nothing.

**Post-condition(s):**
The lists contain the change and the filter uses it for new content.

---

## 4. User Interface Model

Choose **7 to 10 distinct screens** that demonstrate the most important user workflows. Use one representative screen when layouts and interactions are similar. Prepare mock-ups with a tool of your choice and map each screen to its user stories and Project Plan components.

<!-- Owner: Emre Yazıcı (mapping table; filled after the screen subsections are merged) -->

<!--
Proposed screens (one subsection per screen below; change the screen of your own subsection if another one shows your workflow better):
UI-01 Log in (M-AUTH-04) - Emre Yazıcı - T-01
UI-02 Privacy settings (W-PRIVACY-01) - Emre Yazıcı - T-02
UI-03 Admin user page (W-ADMIN-03) - Emre Yazıcı - T-04
UI-04 Film page (M-FILM-01) - Mehmet Akif Dündar - T-05, T-06
UI-05 My cinema (W-PROFILE-05) - Ahmet Enes Çiğdem - T-07
UI-06 Log sheet (M-DIARY-01) - Ahmet Enes Çiğdem - T-08
UI-07 Film twins (M-TWINS-02) - Yavuz Selim Kara - T-09, T-10, T-03
UI-08 Chat room (M-CHAT-10) - Taha Çali - T-11, T-12
UI-09 Swipe voting (M-NIGHT-04) - Ali Eren Çiftçi - T-13, T-14
UI-10 Moderator queue (W-MOD-01) - Ali Eren Çiftçi - T-15
-->

| Screen ID | Screen name | User story ID(s) | Project Plan component(s) | Related requirement or use case ID(s) |
|---|---|---|---|---|
| UI-01 | [Screen name] | US-01.1, [US-##] | [Component name and plan ID, if assigned] | FR-01.1, UC-01.1 |

### 4.1 UI-01 — Log in

<!-- Owner: Emre Yazıcı -->

[Embed the screen mock-up here: design frame `M-AUTH-04` (T-01), saved as `images/requirements-analysis/ui-01-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.2 UI-02 — Privacy settings

<!-- Owner: Emre Yazıcı -->

[Embed the screen mock-up here: design frame `W-PRIVACY-01` (T-02), saved as `images/requirements-analysis/ui-02-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.3 UI-03 — Admin user page

<!-- Owner: Emre Yazıcı -->

[Embed the screen mock-up here: design frame `W-ADMIN-03` (T-04), saved as `images/requirements-analysis/ui-03-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.4 UI-04 — Film page

<!-- Owner: Mehmet Akif Dündar -->

[Embed the screen mock-up here: design frame `M-FILM-01` (T-05, T-06), saved as `images/requirements-analysis/ui-04-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.5 UI-05 — My cinema

<!-- Owner: Ahmet Enes Çiğdem -->

[Embed the screen mock-up here: design frame `W-PROFILE-05` (T-07), saved as `images/requirements-analysis/ui-05-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.6 UI-06 — Log sheet

<!-- Owner: Ahmet Enes Çiğdem -->

[Embed the screen mock-up here: design frame `M-DIARY-01` (T-08), saved as `images/requirements-analysis/ui-06-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.7 UI-07 — Film twins

<!-- Owner: Yavuz Selim Kara -->

[Embed the screen mock-up here: design frame `M-TWINS-02` (T-09, T-10, T-03), saved as `images/requirements-analysis/ui-07-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.8 UI-08 — Chat room

<!-- Owner: Taha Çali -->

[Embed the screen mock-up here: design frame `M-CHAT-10` (T-11, T-12), saved as `images/requirements-analysis/ui-08-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.9 UI-09 — Swipe voting

<!-- Owner: Ali Eren Çiftçi -->

![Mobile swipe voting of a Movie Night in "Slow Cinema Club": "Candidate 3 of 5" with five progress dots, the card of Winter Sleep (2014, 196 min, Nuri Bilge Ceylan) with "Added by @ecewatches", the No and Yes buttons under the card, and the live line "5 of 7 voted · nobody sees who voted what"](images/requirements-analysis/ui-09-swipe-voting.png)

**Who uses it:** a participant of a Movie Night (UT-02) in the mobile app (`M-NIGHT-04`); on the web, participants vote with buttons on the night's detail page (`W-NIGHT-04`). The participant reaches it from "Vote" on the night card in the room (`M-NIGHT-08`) or from the night's detail screen (`M-NIGHT-03`). The close button in the top bar goes back to the room.

**Elements and interactions:**

- **Top bar:** "Movie Night" with the room and the start time ("Slow Cinema Club · Fri 21:00"), so the voter knows which night they vote in.
- **Progress:** "Candidate 3 of 5" and one dot per candidate; voted dots are filled (FR-13.5).
- **Candidate card:** the poster, title, year and runtime (the design also names the director), and where the film came from: suggested for the group (T-10) or "Added by" a participant (FR-13.4, FR-13.5). Swiping right is "yes" and swiping left is "no"; while the card moves right, a "YES" stamp shows the vote it will be.
- **No and Yes buttons:** always visible under the card, so voting works without the swipe gesture, with a screen reader ("Vote no", "Vote yes") and with reduced motion (FR-13.13, NFR-35).
- **Live line:** "5 of 7 voted · nobody sees who voted what". It shows only how many participants voted and updates while the screen is open (FR-13.6, FR-13.17).

**Feedback and states:** after the last card, `M-NIGHT-04.voted-on-every-film` shows "All 5 voted", a small row of the posters with the participant's own yes or no on each, and "Voting closes Thu 23:00. You can change a vote until then": votes can be changed from the candidate list until the deadline, and voting does not close early when everyone has voted (FR-13.6). When the deadline passes, the participant is taken to the result (`M-NIGHT-05`) with the winner and "Where to watch" (FR-13.7, FR-13.8); if nobody said yes, the result shows "Nobody said yes. {creator} picks the film." (`M-NIGHT-05.no-yes-creator-picks`). A vote sent after the deadline is refused and the result is shown (UC-13.2 E1).

**Linked stories and components:** the mobile part of T-13 (WBS-13.3) on the screenings backend (WBS-13.1), with the group suggestions of T-10. It serves US-13.4 (vote yes or no and get a winner by a clear rule) and US-13.7 (the Movie Night flow with swipe gestures in the app), and it is the main screen of UC-13.2.

### 4.10 UI-10 — Moderator queue

<!-- Owner: Ali Eren Çiftçi -->

![Web moderator queue in the staff area: the Type, Source and Reason filters with "8 open · oldest first", the list area, the keyboard shortcuts, and the first item, a message in "Horror Thursdays", open in the side panel with its context and the reported message hidden as "Offensive language", the author with earlier decisions, three reports and one filter flag marked "staff only", and the Dismiss, Remove and Suspend author buttons](images/requirements-analysis/ui-10-moderator-queue.png)

**Who uses it:** a Moderator (UT-04) or an Admin (UT-05) on the web (`W-MOD-01`); moderation has no mobile screens (FR-15.10). They reach it from "Moderation" in the staff group of the sidebar; any other user is refused.

**Elements and interactions:**

- **Title and filters:** "Queue · Reports and filter flags on the same content are one item." Filters by content type (user profile, review, list, message, room, Movie Night, Film Event), by source (reports or filter) and by reason, with the number of open items (FR-15.5).
- **Queue table:** one row per item, oldest first (the exported design frame does not draw the rows, so the list area is empty in the image): the content type and where it is (for example "Horror Thursdays · room"), the text, the author, the reason chips (report reasons such as Harassment or Spoiler, filter reasons such as Flagged word or Blocked domain), the counts ("3 reports · 1 flag") and the age (FR-15.5). Offensive text and spoilers are hidden in the list by default; X reveals only the focused item.
- **Item panel:** opens next to the list with the content in its context, the author with their earlier decisions, and the reports and flags with each reporter's reason and comment, labelled "staff only" (FR-02.8, FR-15.5). Each report shows the content as that reporter saw it, and a filter flag names the list and the masked word it matched.
- **Actions:** Dismiss (keeps the content and closes the item, with an Undo toast), Remove (opens a dialog that needs a reason, `W-MOD-02`) and Suspend author (`W-MOD-03`, at most 30 days for a Moderator) (FR-15.6, FR-15.7). Destructive actions are always confirmed, and every decision is recorded (FR-15.8).
- **Keyboard:** J and K move between items, Enter opens, X reveals, D, R and S dismiss, remove and suspend, Esc closes the panel, so a moderator can clear the queue without the mouse.

**Feedback and states** (state frames of `W-MOD-01`): an empty queue ("Nothing to review"); "Already closed by another moderator · {name} removed this message at {time}. Nothing was changed by you." when two moderators decide at once (UC-15.2 E3); Suspend author disabled with "Moderators and Admins can't be suspended from the queue. Ask an Admin." (`.author-is-a-moderator`); a banner while flag-only mode is on (FR-15.2); and after a removal the toast "Message removed. The author and {n} reporters were told."

**Linked stories and components:** the web part of T-15 (WBS-15.2) on the moderation backend (WBS-15.1), fed by the reports of T-02 and the filter of UC-15.1. It serves US-15.2 (one queue with reports and flags, oldest first), US-15.3 (remove, dismiss and suspend, with every decision recorded) and US-15.5 (moderating from the browser), and it is the main screen of UC-15.2.

---

## 5. Flow Diagrams

### 5.1 General Data Model

<!-- Owner: Emre Yazıcı -->

[Insert an entity–relationship diagram for the data stored in the project database.]

[Explain each entity and its purpose, significant attributes, primary and foreign keys, and each relationship’s cardinality and optionality. Describe any business rules that affect these relationships.]

### 5.2 Important Data Considerations

<!-- Owner: Emre Yazıcı -->

Describe any applicable data formats and exchange mechanisms. Examples include JSON or XML payloads and asynchronous requests using Ajax.

| Interface or data exchange | Format or mechanism | Reason for choice | Validation or compatibility constraints |
|---|---|---|---|
| [Where data is exchanged or imported/exported] | [Format and/or mechanism] | [Why it fits this exchange] | [Schema, encoding, or relevant rules] |

[Explain how each choice affects the systems or components using it. If no special data considerations apply, briefly explain why.]

### 5.3 Data Flow Diagrams

<!-- Owner: Emre Yazıcı -->

Provide diagrams for **Levels 0, 1, and 2**. Explain all external entities, processes, data stores, and named data flows shown at each level. Use consistent names and check that the inputs and outputs of each decomposed process match its parent diagram.

#### 5.3.1 Level 0

[Insert the context diagram. Show the system as a single process and explain the data it exchanges with each external entity.]

#### 5.3.2 Level 1

[Insert the Level 1 diagram. Explain the system’s main processes, the data stores they use, and how data moves among processes, stores, and external entities.]

#### 5.3.3 Level 2

[Insert a Level 2 diagram for a Level 1 process. Identify the parent process, explain each subprocess and its data flows, and show how the parent’s inputs and outputs are accounted for. Repeat for additional processes where more detail is needed.]
