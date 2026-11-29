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

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-11.1 | T-11 | D-01, D-02, D-03 | The system shall let a registered user create a private chat room with a name (3–50 characters) and an optional description (at most 300 characters). The creator becomes the room owner and its first member. A verified user can create a public room instead (FR-03.6). The name and the description pass the content filter (FR-15.1). A user can create at most 10 rooms a day and be a member of at most 100 rooms, private conversations included. | Must | Use-case tests: a user creates a private room and is its owner; an unverified user's public-room request is refused (FR-03.6); a name of 2 or 51 characters, a name with a blocked word, the 11th room of a day and a room for a user who is already in 100 rooms are refused. |
| FR-11.2 | T-11 | D-01, D-02, D-03 | The system shall list the public rooms with their name, description, owner (with the blue tick, FR-03.4) and number of members, sorted by the number of members, in pages of 20 and searchable by name (at most 100 characters). A registered user can open a preview of a public room and join it directly. | Must | Use-case tests: a public room appears in the list and in a name search; a user joins it and becomes a member; a private room never appears in the list or in a search; a search of 101 characters is refused. |
| FR-11.3 | T-11 | D-01, D-02, D-03 | The system shall let the owner and the room moderators of a private room create an invite code that is valid for 7 days and can be revoked earlier. A code has 8 random characters from an alphabet without look-alike characters (no `0`, `O`, `1`, `I`) and is entered without regard to letter case. A room has at most 10 active codes, and a user can create at most 20 codes a day. A registered user who enters a valid code joins the room. A wrong, expired or revoked code, and a code entered by a user who was removed from the room (FR-11.5), all get the same answer, "invalid invite code". Wrong codes are limited to 10 an hour per user and all attempts to 30 an hour per network address. For non-members, a private room does not exist ("not found", FR-02.5). | Must | Use-case tests: a valid code adds the user to the room, also in lower case; an expired, revoked or wrong code and a removed user's valid code are refused with the same "invalid invite code"; the 11th active code and the 11th wrong code in an hour are refused; a non-member's request for the room returns "not found". |
| FR-11.4 | T-11 | D-03 | A room shall have at most 100 members, the owner included. A request to join a full room (FR-11.2, FR-11.3) shall be refused with "room is full", also when two users ask for the last place at the same time. | Must | API test: the 100th member joins; the 101st is refused; after a member leaves, a new member can join; two parallel requests for the last place add one member. |
| FR-11.5 | T-11 | D-01, D-02, D-03 | The system shall let a member leave a room, and shall let the owner and the room moderators remove a member. The owner cannot be removed, and a room moderator cannot remove another room moderator. A removed user cannot join the room again until the owner or a room moderator lifts the removal from the list of removed users (pages of 50). A user who leaves or is removed can no longer read or send messages in the room, and their live updates of the room stop at once (FR-11.13). | Must | Use-case tests: after leaving or removal, the user's requests for the room's messages are refused and no new messages are delivered to them; a removed user's join request is refused until the removal is lifted; a room moderator's request to remove the owner or another room moderator is refused. |
| FR-11.6 | T-11 | D-01, D-02, D-03 | The room owner shall be able to edit the room's name and description and to appoint members as room moderators or take the role back. Room moderators can delete messages in the room (FR-11.10), remove members and lift removals (FR-11.5), manage invite codes (FR-11.3), change or cancel the room's Movie Nights and Film Events (FR-13.10, FR-14.6) and choose the film of a Movie Night that got no "yes" vote when its creator has left the room (FR-13.7). Room roles apply only inside their room and are separate from the platform Moderator role (T-02). | Must | Role-matrix test: every room action is checked for the owner, a room moderator and a member; a member's request to delete another member's message or to appoint a room moderator is refused. |
| FR-11.7 | T-11 | D-01, D-02, D-03 | When the owner leaves a room, the system shall pass the ownership to the room moderator who has been a member for the longest time or, if there is no room moderator, to the member who has been a member for the longest time. When the last member leaves, the room is closed and no longer shown anywhere. Before the owner or the last member leaves, the apps say who will become the owner or that the room will be closed. | Should | Use-case tests for each case: a room with a room moderator, a room with members only, and a room whose last member leaves; screen tests of the three leave messages. |
| FR-11.8 | T-11 | D-01, D-02, D-03 | The system shall let a room member send a text message of 1 to 2,000 characters, at most 30 messages a minute. Before it is stored, the message passes the content filter (FR-15.1) and the link check (FR-15.3). An accepted message is stored first and then delivered live to the room members who are online (NFR-15, NFR-23); members who are offline find it in the history. A refused message is not stored, and the apps keep its text in the input field with the reason. | Must | API tests: an accepted message is stored and is received over a second member's real-time connection; an empty message, a 2,001-character message, a blocked message and the 31st message in a minute are refused and not stored; a non-member's message is refused. |
| FR-11.9 | T-11 | D-01, D-02, D-03 | The system shall show the room members the room's message history in pages of the 50 newest messages before a given message; the apps show the oldest at the top and load older pages on request. Messages from users that the viewer has blocked or is blocked by (FR-02.6) and messages removed by moderation (FR-15.6) are not shown. | Must | API tests: each page returns 50 messages in order and the next page continues before the last one; a blocked user's messages and a removed message are missing from the history of the other user; Moderators and Admins still see the removed message (FR-15.6). |
| FR-11.10 | T-11 | D-01, D-02, D-03 | The system shall let the author delete their own message, and the owner and the room moderators delete any message in their room, after a confirmation. A deleted message keeps its place in the timeline as "message deleted", without its text, for every member. | Should | Use-case tests: the author and a room moderator delete a message; a member's request to delete another member's message is refused; the other members get "message deleted" and no text. |
| FR-11.11 | T-11, T-05 | D-01, D-02, D-03 | The system shall let the sender tag a message as a spoiler, optionally with the film it is about, chosen from the film search (T-05). A spoiler message is shown hidden, with the film's title when it is given, until the reader chooses to reveal it; revealing it affects only that reader. | Must | API test: the spoiler tag and the film are stored and returned with the message; screen tests on the web and on mobile: the text stays hidden until the reader reveals it and stays hidden for the other members. |
| FR-11.12 | T-11, T-09 | D-01, D-02, D-03 | The system shall give two matched users (FR-09.4) one private conversation, opened the first time one of them writes. It has the two users as members, no owner and no room moderators, and is never listed or joined like a room. Its messages follow the rules of FR-11.8, FR-11.9, FR-11.10 and FR-11.11, and each message notifies the other user (FR-12.1). A private message to a user without an approved match is refused (FR-09.5). While a block exists in either direction (FR-02.6), the conversation is hidden from both users and no new message can be sent. | Must | Use-case tests: two matched users exchange messages in one conversation; a message to a user without a match is refused; after a block, the conversation returns "not found" for both users. |
| FR-11.13 | T-11, T-16 | D-01, D-02, D-03 | The system shall deliver chat messages, notifications (T-12) and Movie Night and Film Event updates (T-13, T-14, FR-14.10) over a real-time connection. The connection is opened only with a one-time ticket that a logged-in session gets and uses within 30 seconds (NFR-02). A user has at most 5 connections; a sixth closes the oldest. A connection receives the updates of a room only while the user is a member of that room. It is closed when the user is suspended (FR-02.10) or the session ends (FR-01.11), when it is silent for 75 seconds, and when the server cannot keep up with it; the close tells the app why. After a reconnection, the apps load the missed messages and notifications over the API. | Must | Integration tests with a real socket: a connection without a valid ticket or with a used ticket is refused; a non-member receives no updates of the room; a suspension and a logout close the connection with their own code; a sixth connection closes the first; messages sent while the user was offline appear after the reconnection. |
| FR-11.14 | T-11 | D-01, D-02, D-03 | The system shall show, for each room and private conversation of a user, the number of the other members' visible messages that arrived since the user last opened it (or since joining), and shall reset it when the user opens the room or conversation. | Should | API test: the counter increases with each new message from another member, not with the user's own messages, and is 0 after opening; screen tests of the counter on the web and on mobile. |
| FR-11.15 | T-11, T-13, T-14 | D-01, D-02, D-03 | The system shall show the Movie Night cards (T-13) in the message timeline of the room or private conversation they were created in, and the Film Event cards (T-14) in the timeline of their room (Film Events exist only in rooms, FR-14.1), in time order with the messages, and only to its members. A card is added once, also when its creation is repeated. | Must | Use-case tests: creating a Movie Night or a Film Event adds its card to the timeline once; a non-member does not receive the card. |
| FR-11.16 | T-11 | D-01, D-02 | The web and mobile apps shall provide the chat screens: the list of the user's rooms and private conversations with their unread counters, the public room list with search and preview, creating a room, joining with an invite code, the room screen with the message timeline, tagging and revealing spoilers, the room information with the member list, roles, room moderator actions, removed users and invite codes, and the private conversation screen. | Must | Screen tests of every web screen (Vitest); E2E tests on the web (Playwright) and on mobile (Flutter integration tests): create a room, join it with an invite code, send a spoiler message and send a private message to a match. |
| FR-11.17 | T-11, T-15 | D-01, D-02, D-03 | The system shall let the owner and the room moderators mark any message in their room as a spoiler instead of deleting it (FR-11.10). The message stays in the timeline and is shown hidden to every reader as in FR-11.11, without a film title. Only the owner or a room moderator can remove the mark, for example when it was a mistake; the author cannot. Marking notifies the author (T-12) and is recorded with who marked the message and when, as a spoiler mark of the author (FR-15.12); removing the mark also removes it from the author's count. | Should | Use-case tests: a room moderator marks a member's message and every reader gets it with the spoiler tag; a member's request to mark another member's message and the author's request to remove the mark are refused; the author gets one notification; removing the mark removes it from the author's count. |
| FR-11.18 | T-11, T-13 | D-01, D-02, D-03 | While a Movie Night is live (FR-13.9), the system shall store with every message sent in its room the sender's film position (FR-13.15), if the sender has one. A message tagged as a spoiler (FR-11.11, FR-11.17) whose film position is ahead of the reader's own film position is shown hidden with that position (for example "spoiler at 45:10") and is revealed automatically, without reloading, as soon as the reader's film position reaches it; the reader can still reveal it earlier. Messages without a spoiler tag are shown at once, and their film position is not shown. A reader without a film position sees tagged messages as in FR-11.11. | Could | Unit tests of the reveal rule (reader behind, at the same position, ahead, paused, without a position); API test: the position is stored with every message and returned only for tagged ones; E2E check: a spoiler at 45:10 is revealed when the reader's clock reaches 45:10. |

**Notes (T-11):**
- **Built or in review:** FR-11.1 to FR-11.11 and FR-11.13 to FR-11.15 in the backend (#60 on `develop`; #100 and #103 in review); the web screens of FR-11.16 (#106, #108, in review). The block rules of FR-11.9 and FR-11.12 are written as tests that are switched on when T-02's block check is in place. Still to build: opening a private conversation (FR-11.12), the spoiler mark (FR-11.17, with T-15), the mobile screens and FR-11.18.
- **Same answer for every refused code (FR-11.3):** a removed user who tries a code learns nothing about the removal, and a stranger cannot tell an expired code from a wrong one (design hand-off #56, question 29).

#### 2.1.12 T-12 — Notifications

<!-- Owner: Taha Çali -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-12.1 | T-12 | D-03 | The system shall create an in-app notification for the users concerned when one of these events happens: a match request is received or approved (T-09); a private message is received (FR-11.12); the user is appointed as a room moderator or removed from a room (FR-11.5, FR-11.6); a message of the user is marked as a spoiler by a room moderator (FR-11.17); the user's report has been reviewed (FR-15.8); the user's verification application is approved or rejected, or their blue tick is revoked (FR-03.3, FR-03.5); a Movie Night is planned, its vote closes soon, its film is chosen or must be picked, it starts, or it is changed or cancelled (FR-13.9, FR-13.10, FR-13.12); a Film Event is changed or cancelled, or starts soon (FR-14.5, FR-14.6); a release reminder is due (FR-06.7); the user's content is removed by moderation (FR-15.6). Messages in rooms do not create notifications; they only change the unread counters (FR-11.14). | Must | Use-case test for each event type: the expected users receive one notification of the right type, and no other user receives one. |
| FR-12.2 | T-12 | D-03 | Each notification shall have a type, a short text, the time of its last change, the user who caused it (if any, with the blue tick, FR-03.4), a link to its target (the user, room, conversation, Movie Night, Film Event or content item) and a read or unread state. The text is written when the list is read, so a user who changed their name is shown with the new name; a removal notice also names the reason. | Must | API test: the notifications of every type return all fields, each link opens its target, and a renamed user's notification shows the new name. |
| FR-12.3 | T-12 | D-01, D-02, D-03 | The system shall store a notification first and then deliver it live, with the new unread count, to every open connection of the user (FR-11.13). Reading a notification on one device updates the counter on the user's other devices. Notifications created while the user is offline are shown the next time the user opens the app. | Must | Integration tests: an online user receives the notification over the real-time connection; an offline user finds it in the notification list after logging in; marking it as read sends the new counter to a second connection. |
| FR-12.4 | T-12 | D-01, D-02, D-03 | The system shall show a user their notifications, newest first, in pages of 20, together with the number of unread notifications. Opening a notification marks it as read and opens its target; the user can also mark all notifications as read. | Must | API tests: order and paging of the list; opening a notification marks it as read and lowers the counter by one; "mark all as read" sets the counter to 0; a user cannot read or mark another user's notification. |
| FR-12.5 | T-12 | D-03 | The system shall not create notifications caused by a user whom the recipient has blocked or is blocked by, or by a suspended user (FR-02.6, FR-02.10), and shall leave out of the list and the unread count the existing notifications caused by a user while a block exists; they are shown again when the block is lifted. When the recipient leaves a room or is removed from it, their notifications of that room are deleted (the removal notice itself stays); when a room is closed, every notification of the room is deleted; when content is removed by moderation (FR-15.6), the notifications about it are deleted. A target deleted by its owner (a message, a Movie Night, a review) deletes no notification: its link answers "not found" (FR-02.5). | Must | Use-case tests: a match request and a private message from a blocked user create no notification; a block hides the blocked user's earlier notifications and lifting it shows them again; after the recipient leaves a room, after the room is closed and after a piece of content is removed by moderation, the notifications about them disappear from the list; the link of a notification whose target was deleted answers "not found". |
| FR-12.6 | T-12 | D-03 | The system shall create at most one unread notification per recipient for the same event, even when the event is processed more than once. | Must | Use-case test: processing the same event twice creates one notification. |
| FR-12.7 | T-12 | D-03 | New private messages from the same conversation that arrive while the previous message notification of that conversation is still unread shall be combined into that notification with a counter (for example "3 new messages from selin_er", with the sender's username), which moves to the top of the list. Only private messages are combined. | Should | Use-case test: three messages in a row from one sender create one notification with the counter 3; the same message processed twice counts once; a message after the notification was read creates a new notification. |
| FR-12.8 | T-12 | D-03 | The system shall delete notifications whose last change is more than 90 days old, with a job that runs every hour. | Could | Job test with a controlled clock: a 91-day-old notification is deleted and an 89-day-old notification is kept. Optional scope of the Project Plan (Section 1.1). |
| FR-12.9 | T-12 | D-01, D-02 | The web and mobile apps shall provide a notification bell with the unread counter in the page header (web) and in the app bar of the main tabs (mobile), updated live, and a notification list grouped into "Today", "This week" and "Earlier", with "Mark all as read". | Must | E2E tests on the web and on mobile: a new notification raises the counter without reloading the page; opening it shows its target and lowers the counter. |

**Notes (T-12):**
- **Built or in review:** the backend of FR-12.1 to FR-12.8 (#105, in review) for matches, private messages, room roles and removals, Movie Nights and Film Events. The events of the other areas (spoiler mark, reviewed report, verification decision, release reminder, content removed by moderation) are added when those areas publish them; the removed-content notice and its hiding rule are written and tested, and run once moderation publishes the removal; the screens of FR-12.9 come next (WBS-12.2, WBS-12.3).
- **No push notifications and no e-mail:** notifications are in-app only, so the apps never ask for a permission (design hand-off #56).

#### 2.1.13 T-13 — Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

[Start from Section 2.1.13 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-13.1 | T-13 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.14 T-14 — Film Events

<!-- Owner: Ali Eren Çiftçi -->

[Start from Section 2.1.14 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-14.1 | T-14 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

#### 2.1.15 T-15 — Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

[Start from Section 2.1.15 of the Requirements Specification (`docs/RequirementsSpec.md`) and update it to the current decisions. List every change in your PR description; it goes into the Change Log.]

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-15.1 | T-15 | [D-##] | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |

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

#### SC-11.1 — The Kadraj Film Club opens a public room (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

**Persona:** P-05 — Kadraj Film Club (with P-04 — Deniz)
**Related requirements:** FR-11.1, FR-11.2, FR-11.4, FR-11.6, FR-11.8, FR-11.10, FR-11.11, FR-11.13, FR-11.16

The Kadraj Film Club has just received its blue tick (SC-03.1) and wants one place where its audience can talk about the club's screenings. In the web app the club officer chooses "New room", creates a public room called "Kadraj Screenings" with a short description, and the system makes the club the room owner. The room appears among the public rooms, with the blue tick next to the club's name. Deniz (P-04) searches for "Kadraj" in the mobile app, opens the room's preview and joins it; within a week 64 of its 100 places are filled. Because the officer cannot watch the room all day, the club makes two active members room moderators from the room information. After Thursday's screening, Deniz writes about the film's ending, tags the message as a spoiler and picks the film from the search. Members who have not seen the film yet see "Spoiler: Anatomy of a Fall" instead of the text, and each of them reveals it only when they choose. Later a member posts an advertisement that has nothing to do with films; a room moderator deletes it, and the other members see "Message deleted" in its place. The scenario ends when the club announces the next screening in the room and the members who are online see the message immediately.

#### SC-11.2 — Deniz starts a private room and writes to a film twin (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

**Persona:** P-04 — Deniz
**Related requirements:** FR-11.1, FR-11.3, FR-11.9, FR-11.12, FR-11.13, FR-11.14, FR-11.16

Deniz wants a place where eight classmates can talk about films without strangers joining. On the phone Deniz creates a private room called "Friday Film Club", creates an invite code in the room information and copies it, with a short note on how to join, into the class's group outside Solaris. In two days all eight classmates join with the code, some typing it in lower case. Ten days later a stranger finds the old code and tries it, but the code has expired and the system answers "Invalid invite code"; for the stranger the room does not exist. On the way home Deniz's phone loses its connection for half an hour. When the connection comes back, the app reconnects, loads the missed messages, and the room shows 12 unread messages. In the evening Deniz chooses "Message" on the profile of Mert, a film twin whose match request Deniz approved the day before (SC-09.1); the first message opens their private conversation, and they talk about the films they both love. The scenario ends when they decide to watch a film together and Deniz plans a Movie Night in the Friday Film Club room (SC-13.1).

#### SC-12.1 — Deniz catches up on the day's notifications (T-12 Notifications)

<!-- Owner: Taha Çali -->

**Persona:** P-04 — Deniz
**Related requirements:** FR-12.1, FR-12.2, FR-12.3, FR-12.4, FR-12.5, FR-12.7, FR-12.9

Deniz does not open Solaris during a long day of lectures. Meanwhile a film twin approves Deniz's match request, Mert sends three private messages, a Movie Night is planned in the Friday Film Club room, and Deniz is made a room moderator of the Kadraj room. A user whom Deniz blocked last week also tries to send a match request, but the request is refused and no notification is created. In the evening Deniz opens the app: the bell shows 4 unread notifications under "Today", and Mert's three messages appear as one notification, "3 new messages from Mert". Deniz opens the Movie Night notification; it is marked as read, the app shows the night in the room, Deniz joins the night and votes, and the counter drops to 3. Later Deniz is on the laptop when the film of the night is chosen; the bell in the web app shows the new notification without reloading the page. The scenario ends when Deniz chooses "Mark all as read" on the laptop and the counter shows 0 on both the web app and the phone.

#### SC-13.1 — [Scenario title] (T-13 Movie Nights)

<!-- Owner: Ali Eren Çiftçi -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-13.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-14.1 — [Scenario title] (T-14 Film Events)

<!-- Owner: Ali Eren Çiftçi -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-14.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

#### SC-15.1 — [Scenario title] (T-15 Content Moderation)

<!-- Owner: Ali Eren Çiftçi -->

**Persona:** [P-##] — [Persona name]
**Related requirements:** FR-15.1, [FR-##]

[At the start of the situation, the persona is ... They want to ... They interact with the system by ... The system responds by ... The scenario ends when ...]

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
| US-11.1 | SC-11.1 | WBS-11.1 | As a verified film club, I want to open a public room that anyone can find and join, so that our audience can discuss our screenings in one place. | FR-11.1, FR-11.2, FR-11.4 |
| US-11.2 | SC-11.2 | WBS-11.1 | As a registered user, I want to create a private room and invite my friends with a code, so that only the people I choose can join. | FR-11.1, FR-11.3, FR-11.4 |
| US-11.3 | SC-11.1 | WBS-11.1 | As a room owner, I want to appoint room moderators who can delete messages, remove members and let them back, so that the room stays friendly when I am not online. | FR-11.5, FR-11.6, FR-11.7, FR-11.10 |
| US-11.4 | SC-11.1, SC-11.2 | WBS-11.1, WBS-16.6 | As a room member, I want my messages to reach the other members immediately and to find the messages I missed, so that I can follow the conversation on any device. | FR-11.8, FR-11.9, FR-11.13, FR-11.14 |
| US-11.5 | SC-11.1 | WBS-11.1 | As a room member, I want to tag spoilers with their film and to reveal other members' spoilers only when I choose, so that nobody learns the ending of a film they have not watched. | FR-11.11 |
| US-11.6 | SC-11.2 | WBS-11.1 | As a matched user, I want to send private messages to my match, so that we can get to know each other and plan a film together. | FR-11.12 |
| US-11.7 | SC-13.1 | WBS-11.1 | As a room member, I want Movie Night and Film Event cards to appear in the room's timeline, so that our plans and our chat are in the same place. | FR-11.15 |
| US-11.8 | SC-11.1 | WBS-11.2 | As a web user, I want the room list, the room screen with hidden spoilers, the room information and my private conversations in the browser, so that I can chat and manage my rooms from my computer. | FR-11.16 |
| US-11.9 | SC-11.2 | WBS-11.3 | As a mobile user, I want the same chat screens in the app, so that I can chat from my phone. | FR-11.16 |
| US-11.10 | SC-11.1 | WBS-11.1 | As a room moderator, I want to mark a message as a spoiler instead of deleting it, so that the conversation stays and the author learns the rule. | FR-11.17 |
| US-11.11 | SC-13.1 | WBS-11.1 | As a participant of a live Movie Night, I want a spoiler from someone ahead of me to stay hidden until I reach that scene, so that I can chat while watching without learning what comes next. | FR-11.18 |

##### T-12 — Notifications

<!-- Owner: Taha Çali -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-12.1 | SC-12.1 | WBS-12.1 | As a registered user, I want to be notified when something that concerns me happens (a match, a private message, a room role, a Movie Night, a release), so that I do not miss it. | FR-12.1, FR-12.2, FR-12.3, FR-12.6, FR-12.7, FR-12.8 |
| US-12.2 | SC-12.1 | WBS-12.1 | As a registered user, I want no notifications caused by users I have blocked, so that a block really keeps them away from me. | FR-12.5 |
| US-12.3 | SC-12.1 | WBS-12.2 | As a web user, I want a bell with the number of unread notifications and a notification list, so that I can open the target of each notification with one click. | FR-12.4, FR-12.9 |
| US-12.4 | SC-12.1 | WBS-12.3 | As a mobile user, I want the same notification center in the app, so that I can catch up from my phone. | FR-12.4, FR-12.9 |

##### T-13 — Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-13.1 | SC-13.1 | WBS-13.1 | As a [user type], [I want to ... so that ...]. | [FR-13.#] |

##### T-14 — Film Events

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-14.1 | SC-14.1 | WBS-14.1 | As a [user type], [I want to ... so that ...]. | [FR-14.#] |

##### T-15 — Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-15.1 | SC-15.1 | WBS-15.1 | As a [user type], [I want to ... so that ...]. | [FR-15.#] |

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
    U["UT-02 Registered user<br/>(room member or match)"]
    V["UT-03 Verified user"]
    O["UT-02 Registered user<br/>(room owner or room moderator)"]

    subgraph System["Chat Rooms & Private Messages / system boundary"]
        UC111(["UC-11.1: Chat in a room"])
        UC112(["UC-11.2: Create a chat room"])
        UC113(["UC-11.3: Join a chat room"])
        UC114(["UC-11.4: Manage room members and moderators"])
        UC115(["UC-11.5: Send a private message to a match"])
        Live(["Deliver in real time"])
        Spoiler(["Tag or reveal a spoiler"])
        Preview(["Preview a public room"])
        Code(["Enter an invite code"])
        Invites(["Manage invite codes"])
        Mark(["Mark a message as a spoiler"])
    end

    Filter(["Check the content<br/>(T-15 Content Moderation)"])
    Access(["Central access check<br/>(T-02 Authorization & Security)"])
    Match(["Check the match<br/>(T-09 Taste Matching)"])
    Notify(["Send a notification<br/>(T-12 Notifications)"])
    Report(["Report a message or room<br/>(T-02 Authorization & Security)"])

    U --> UC111
    U --> UC112
    U --> UC113
    U --> UC115
    V --> UC112
    O --> UC114

    UC111 -.->|«include»| Filter
    UC111 -.->|«include»| Live
    UC115 -.->|«include»| Filter
    UC115 -.->|«include»| Live
    UC115 -.->|«include»| Match
    UC115 -.->|«include»| Notify
    UC112 -.->|«include»| Filter
    UC113 -.->|«include»| Access
    UC114 -.->|«include»| Notify
    Spoiler -.->|«extend»| UC111
    Spoiler -.->|«extend»| UC115
    Preview -.->|«extend»| UC113
    Code -.->|«extend»| UC113
    Invites -.->|«extend»| UC114
    Mark -.->|«extend»| UC114
    Report -.->|«extend»| UC111
```

**Functionality covered:** T-11 / FR-11.1–FR-11.18 / UC-11.1–UC-11.5
**Diagram notes:** Every registered user can create a private room, join rooms, chat in them and write to their matches. A verified user is a registered user with a blue tick, so they reach every use case of a registered user; their own link to UC-11.2 stands for creating public rooms (FR-03.6). This is stated here instead of being drawn as an arrow between the two actors. The owner and the room moderators are registered users with a role inside one room; only they manage members, removals, room moderators and invite codes (UC-11.4, «extend» for the codes). Every message passes the content filter of T-15 before it is stored, and is then delivered in real time over the real-time connection (FR-11.8, FR-11.13). Joining a room always runs the central access check of T-02 (blocks, suspensions, private-room access); a public room can be previewed first, and a private room is joined with an invite code (both «extend»). A private message is possible only after the match check of T-09 and creates a notification (T-12). Tagging and revealing spoilers and reporting a message are optional steps («extend»). Showing Movie Night and Film Event cards in the timeline (FR-11.15) is part of UC-11.1; planning them belongs to T-13 and T-14. Instead of deleting a message, the owner or a room moderator can mark it as a spoiler (FR-11.17); the mark is counted for the author by T-15 (FR-15.12).

#### 3.3.13 Functionality-Specific Use Case Diagram — T-12 Notifications

<!-- Owner: Taha Çali -->

```mermaid
flowchart LR
    U["UT-02 Registered user"]

    subgraph System["Notifications / system boundary"]
        UC121(["UC-12.1: Receive a notification"])
        UC122(["UC-12.2: Read and manage notifications"])
        Live(["Deliver in real time"])
        Combine(["Combine message notifications"])
        Open(["Open the target"])
        MarkAll(["Mark all as read"])
    end

    Access(["Block and suspension check<br/>(T-02 Authorization & Security)"])

    U --> UC121
    U --> UC122

    UC121 -.->|«include»| Access
    UC121 -.->|«include»| Live
    Combine -.->|«extend»| UC121
    UC122 -.->|«include»| Open
    UC122 -.->|«include»| Live
    MarkAll -.->|«extend»| UC122
```

**Functionality covered:** T-12 / FR-12.1–FR-12.9 / UC-12.1, UC-12.2
**Diagram notes:** A notification is never started by its recipient. It is triggered by an event in another feature (a match, a private message, a room change, a Movie Night or Film Event change, a release reminder or a content removal; FR-12.1: T-06, T-09, T-11, T-13, T-14 and T-15). These features are outside this boundary, and the diagram draws no arrow from them, because that link is not a UML relationship. Before a notification is created, the block and suspension check of T-02 runs (FR-12.5); the notification is then stored and delivered in real time to every open connection of the user (FR-12.3, FR-11.13). Message notifications from the same conversation are combined while they are unread (FR-12.7, «extend»). In UC-12.2 the user reads the list; opening a notification always opens its target and marks it as read, and the new unread count is sent in real time to the user's other devices. Marking all notifications as read is optional («extend»). The 90-day clean-up (FR-12.8) is a scheduled job inside the system and is not shown.

#### 3.3.14 Functionality-Specific Use Case Diagram — T-13 Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Movie Nights / system boundary"]
        UC1(["UC-13.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-13 / FR-13.1 / UC-13.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.15 Functionality-Specific Use Case Diagram — T-14 Film Events

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Film Events / system boundary"]
        UC1(["UC-14.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-14 / FR-14.1 / UC-14.1
**Diagram notes:** [Explain what is shown.]

#### 3.3.16 Functionality-Specific Use Case Diagram — T-15 Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Content Moderation / system boundary"]
        UC1(["UC-15.1: Main user goal"])
    end

    Actor1 --> UC1
```

**Functionality covered:** T-15 / FR-15.1 / UC-15.1
**Diagram notes:** [Explain what is shown.]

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

#### 3.4.12 UC-11.1 — Chat in a room (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-11.1 |
| **Use case name** | Chat in a room |
| **Goal / Purpose** | A room member talks with the other members in real time, so that the group can discuss films and plan what to watch. |
| **Actor(s)** | UT-02 — Registered user (room member) |
| **Related Project Plan task(s)** | T-11; uses T-15 (content filter), T-02 (blocks and reports) and T-16 (WBS-16.6, real-time connection) |
| **Related functional requirement(s)** | FR-11.8, FR-11.9, FR-11.10, FR-11.11, FR-11.13, FR-11.14, FR-11.15, FR-11.18 |

**Pre-condition(s):**
The user is logged in and is a member of the room, and the app has an open real-time connection.

**Main success flow:**

1. **Actor:** Opens the room from the list of rooms.
2. **System:** Shows the newest 50 messages and the Movie Night and Film Event cards of the room, oldest at the top, without the messages of blocked users and the removed messages, resets the room's unread counter and starts the live updates of the room.
3. **Actor:** Writes a message of 1 to 2,000 characters and sends it.
4. **System:** Checks that the user is still a member and has not sent more than 30 messages in the last minute, runs the content filter and the link check, and stores the message.
5. **System:** Delivers the message live to the members who are online and shows it as sent in the sender's timeline.
6. **System:** Shows the messages of the other members as they arrive, and increases the unread counter of the members who do not have the room open.

**Alternative flows:**

- **A1 — Tag a spoiler (branches from step 3):**
  1. The user tags the message as a spoiler and optionally chooses the film it is about from the film search.
  2. The system stores the tag with the message; the other members see "Spoiler", with the film's title, instead of the text until each of them reveals it.
  3. The flow continues at step 4.
- **A2 — Load older messages (branches from step 2):**
  1. The user scrolls up past the oldest message shown, or chooses "Load older messages".
  2. The system loads the 50 messages before the oldest one shown; the flow returns to step 3.
- **A3 — Delete a message (branches from step 6):**
  1. The author deletes their own message, or the owner or a room moderator deletes any message in the room, and confirms "Delete this message?".
  2. The system shows "Message deleted" in its place to every member; the flow returns to step 6.
- **A4 — Report a message (branches from step 6):**
  1. The user reports another member's message with a reason (FR-02.8).
  2. The report is added to the moderator queue (T-15); the flow returns to step 6.
- **A5 — Connection lost (branches from step 6):**
  1. The app loses its connection, shows that it is offline or reconnecting, and reconnects with a new one-time ticket.
  2. The app loads the missed messages over the API and shows them; the flow returns to step 6. When the connection was closed because the session ended or the user was suspended, the app goes to the login screen or shows the suspension instead.
- **A6 — Spoiler further in the film (optional, branches from step 6):**
  1. During a live Movie Night, a participant who is further in the film sends a message tagged as a spoiler (FR-11.18).
  2. For a reader whose film clock is behind that point, the system shows the message hidden, with the point in the film; when the reader's clock reaches it, the message is shown without reloading. The flow returns to step 6.

**Exception / error flows (if applicable):**

- **E1 — Message refused by the content filter (occurs at step 4):** The filter result is **block**. The system refuses the message with the reason, stores nothing and keeps the text in the input field so that the user can change it (return to step 3). When the result is **flag**, the message is stored and delivered, and it is added to the moderator queue (FR-15.1).
- **E2 — Invalid length (occurs at step 3 or 4):** The message is empty or longer than 2,000 characters. The app shows the count near the limit and does not send a longer message; the system refuses it if it arrives. The flow returns to step 3.
- **E3 — No longer a member (occurs at step 4 or 6):** The user was removed from the room, or the room was closed. The system refuses the message and stops the room's live updates; the app tells the user, replaces the input field and removes the room from the list.
- **E4 — Too many messages (occurs at step 4):** The user sent 30 messages in the last minute. The system refuses the message and says how long to wait; the text stays in the input field.
- **E5 — Not sent (occurs at step 4):** The app cannot reach the server. It shows "Not sent" with "Retry" and keeps the text.

**Post-condition(s):**
The accepted message is stored in the room's history and has been delivered to the members who were online; every member sees it unless a block hides it.

#### UC-11.2 — Create a chat room (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-11.2 |
| **Use case name** | Create a chat room |
| **Goal / Purpose** | A user opens a room for a group, so that its members have one place to talk about films. |
| **Actor(s)** | UT-02 — Registered user (private rooms); UT-03 — Verified user (also public rooms) |
| **Related Project Plan task(s)** | T-11; uses T-03 (blue tick) and T-15 (content filter) |
| **Related functional requirement(s)** | FR-11.1, FR-11.2, FR-11.3, FR-11.16, FR-03.6 |

**Pre-condition(s):**
The user is logged in.

**Main success flow:**

1. **Actor:** Chooses "New room".
2. **System:** Shows a form with the name, the description and the room type (private or public).
3. **Actor:** Enters a name and a description and keeps the type "private".
4. **System:** Checks the length of the name and the description, the user's room limits and the content filter, creates the room and makes the user its owner and first member.
5. **System:** Opens the new room and offers to create an invite code.
6. **Actor:** Creates an invite code.
7. **System:** Creates a code of 8 random characters that is valid for 7 days and shows it with its expiry date; "Copy" copies it with a short note on how to join.

**Alternative flows:**

- **A1 — Public room (branches from step 3):**
  1. A verified user chooses the type "public".
  2. The system creates the room as public and lists it in the public room list (FR-11.2). Public rooms need no invite code, so the use case ends after step 5.
- **A2 — Manage the codes later (branches from step 7):**
  1. The owner or a room moderator opens the room information to create more codes or revoke one (UC-11.4 A7).

**Exception / error flows (if applicable):**

- **E1 — Invalid name or description (occurs at step 4):** The name is shorter than 3 or longer than 50 characters, the description is longer than 300 characters, or the content filter blocks a word. The system names the problem, creates nothing and returns to step 3.
- **E2 — Public room requested by an unverified user (occurs at step 4):** The system refuses the request with "Only verified accounts can create public rooms." (FR-03.6) and creates nothing.
- **E3 — Room limits (occurs at step 4):** The user already created 10 rooms today or is a member of 100 rooms. The system refuses the request and says why (wait, or leave a room first).

**Post-condition(s):**
The room exists with the user as its owner. A private room is visible only to its members; a public room appears in the public room list.

#### UC-11.3 — Join a chat room (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-11.3 |
| **Use case name** | Join a chat room |
| **Goal / Purpose** | A user becomes a member of a public room or a private room, so that they can read and send its messages. |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-11; uses T-02 (central access check) |
| **Related functional requirement(s)** | FR-11.2, FR-11.3, FR-11.4, FR-11.5, FR-11.7 |

**Pre-condition(s):**
The user is logged in and is not a member of the room.

**Main success flow:**

1. **Actor:** Opens the public room list and searches for a room by name.
2. **System:** Shows the matching public rooms with their name, description, owner (with the blue tick) and number of members, 20 at a time.
3. **Actor:** Opens a room's preview and chooses "Join".
4. **System:** Runs the central access check, checks that the user has not been removed from the room, that the room has fewer than 100 members and that the user is in fewer than 100 rooms, and adds the user as a member.
5. **System:** Opens the room (UC-11.1) and starts its live updates for the user.

**Alternative flows:**

- **A1 — Join a private room with an invite code (branches from step 1):**
  1. The user chooses "Join with code" and enters or pastes the code; the app removes spaces and ignores letter case.
  2. The system checks that the code exists, has not expired and has not been revoked, and continues at step 4.
- **A2 — Leave a room (branches from step 5):**
  1. Later, the member chooses "Leave room". The app asks for a confirmation that says who will become the owner, or that the room will be closed when the user is its last member.
  2. The system ends the membership and stops the room's live updates for the user. If the user was the owner, the ownership passes on as FR-11.7 describes. The use case ends.

**Exception / error flows (if applicable):**

- **E1 — Room is full (occurs at step 4):** The room already has 100 members. The system answers "This room is full (100 / 100)" and does not add the user.
- **E2 — Invalid invite code (occurs at A1 step 2):** The code is wrong, expired or revoked, or the user was removed from the room. The system answers "Invalid invite code" in every case and reveals nothing about the room.
- **E3 — Removed earlier (occurs at step 4):** The user was removed from this public room and the removal has not been lifted. The system refuses the request.
- **E4 — Too many wrong codes (occurs at A1 step 2):** The user entered 10 wrong codes in the last hour, or 30 codes came from the same network address. The system refuses further attempts and says how long to wait.

**Post-condition(s):**
The user is a member of the room, sees its history and receives its new messages live.

#### UC-11.4 — Manage room members and moderators (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-11.4 |
| **Use case name** | Manage room members and moderators |
| **Goal / Purpose** | The owner and the room moderators keep a room friendly, so that its members can talk without spam or abuse. |
| **Actor(s)** | UT-02 — Registered user (room owner or room moderator) |
| **Related Project Plan task(s)** | T-11; uses T-12 (notifications) and T-15 (content filter) |
| **Related functional requirement(s)** | FR-11.3, FR-11.5, FR-11.6, FR-11.7, FR-11.10, FR-11.17, FR-12.1, FR-15.12 |

**Pre-condition(s):**
The user is the owner or a room moderator of the room.

**Main success flow:**

1. **Actor:** Opens the room information with the member list.
2. **System:** Shows the members, longest-standing first, with their room roles (owner, room moderator, member) and only the actions that the user's role allows.
3. **Actor:** The owner chooses a member and "Make room moderator".
4. **System:** Stores the new role, notifies the member (T-12) and shows the role in the member list.
5. **Actor:** The owner or a room moderator chooses a member who breaks the room's rules, chooses "Remove" and confirms.
6. **System:** Ends the membership, stops the room's live updates for that user, records the removal and notifies the user (T-12).

**Alternative flows:**

- **A1 — Take the room moderator role back (branches from step 3):**
  1. The owner chooses a room moderator and takes the role back.
  2. The system changes the role to member; the flow returns to step 2.
- **A2 — Lift a removal (branches from step 5):**
  1. The owner or a room moderator opens the list of removed users (50 at a time) and chooses "Allow back".
  2. The user can join the room again (UC-11.3); the flow returns to step 2.
- **A3 — Edit the room (branches from step 1):**
  1. The owner changes the room's name or description.
  2. The system runs the same checks as UC-11.2 step 4, saves the change and returns to step 2.
- **A4 — The owner leaves (branches from any step):**
  1. The owner leaves the room.
  2. The system passes the ownership to the longest-standing room moderator or, if there is none, to the longest-standing member (FR-11.7). If no member is left, the room is closed. The use case ends.
- **A5 — Mark a message as a spoiler (branches from step 1):**
  1. The owner or a room moderator chooses a message in the room that gives away a film and "Mark as spoiler".
  2. The system shows the message hidden to every reader, records who marked it and when, notifies the author (T-12) and counts the mark for the author (FR-15.12). The flow returns to step 2.
- **A6 — Remove a spoiler mark (branches from A5):**
  1. The owner or a room moderator removes a mark, for example one made by mistake.
  2. The message is shown as before and the mark no longer counts for the author. The flow returns to step 2.
- **A7 — Manage invite codes (private rooms, branches from step 1):**
  1. The owner or a room moderator creates a code, copies it, or revokes one after a confirmation.
  2. The system shows the active codes with their expiry dates; a revoked code stops working at once. The flow returns to step 2.

**Exception / error flows (if applicable):**

- **E1 — Action not allowed (occurs at step 3 or 5):** A room moderator tries to appoint a room moderator, or to remove the owner or another room moderator. The system refuses the action, and the member list does not change.
- **E2 — Mark not allowed (occurs at A5 or A6):** A member who is neither the owner nor a room moderator tries to mark a message, or the author tries to remove the mark from their own message. The system refuses the action and the message does not change.
- **E3 — Code limits (occurs at A7):** The room already has 10 active codes, or the user created 20 codes today. The system creates no code and says why.

**Post-condition(s):**
The room's roles, members and codes are updated; a removed user can no longer read or send messages in the room.

#### UC-11.5 — Send a private message to a match (T-11 Chat Rooms & Private Messages)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-11.5 |
| **Use case name** | Send a private message to a match |
| **Goal / Purpose** | Two matched users talk one to one, so that they can get to know each other and plan films together. |
| **Actor(s)** | UT-02 — Registered user (match) |
| **Related Project Plan task(s)** | T-11; uses T-09 (match check), T-02 (blocks), T-12 (notifications) and T-15 (content filter) |
| **Related functional requirement(s)** | FR-11.8, FR-11.9, FR-11.11, FR-11.12, FR-11.14, FR-09.5, FR-12.1, FR-12.7 |

**Pre-condition(s):**
The user is logged in and has an approved match with the other user (FR-09.4), and no block exists between them.

**Main success flow:**

1. **Actor:** Chooses "Message" on the match's profile or in the film twins list, or opens the conversation from the "Messages" tab of the room list.
2. **System:** Checks the match and the blocks, and opens the conversation (it is created at the first use) with its newest 50 messages.
3. **Actor:** Writes a message of 1 to 2,000 characters and sends it.
4. **System:** Runs the content filter and the link check and stores the message.
5. **System:** Delivers the message live to the other user if they are online, and creates a notification for them (T-12), combined with an earlier unread message notification of the same conversation (FR-12.7).
6. **Actor:** The other user opens the conversation from the notification or from the list; the conversation's unread counter is reset.

**Alternative flows:**

- **A1 — Tag a spoiler (branches from step 3):**
  1. The user tags the message as a spoiler, as in UC-11.1 A1.
  2. The flow continues at step 4.
- **A2 — Plan a Movie Night from the conversation (branches from step 6):**
  1. One of the two users plans a Movie Night from the conversation (UC-13.1 A1).
  2. The night card appears in the conversation's timeline (FR-11.15). The use case ends.

**Exception / error flows (if applicable):**

- **E1 — No approved match (occurs at step 2):** The system refuses to open a conversation and shows that private messages are possible only after a match is approved (FR-09.5).
- **E2 — Block (occurs at step 2 or 4):** A block exists in either direction. The conversation answers "not found" for both users, and the message is not stored.
- **E3 — Message refused (occurs at step 4):** As UC-11.1 E1, E2 and E4.

**Post-condition(s):**
The message is stored in the conversation, and the other user has one notification for it.

#### 3.4.13 UC-12.1 — Receive a notification (T-12 Notifications)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-12.1 |
| **Use case name** | Receive a notification |
| **Goal / Purpose** | A user learns about an event that concerns them as soon as it happens, so that they do not miss a match, a message, a plan or a reminder. |
| **Actor(s)** | UT-02 — Registered user (recipient) |
| **Related Project Plan task(s)** | T-12; triggered by T-06, T-09, T-11, T-13, T-14 and T-15; uses T-02 (blocks and suspensions) and T-16 (WBS-16.6, real-time connection) |
| **Related functional requirement(s)** | FR-12.1, FR-12.2, FR-12.3, FR-12.5, FR-12.6, FR-12.7, FR-12.9 |

**Pre-condition(s):**
An event listed in FR-12.1 has happened, and the user is one of the users it concerns.

**Main success flow:**

1. **System:** Receives the event from the feature where it happened (for example, a film twin approves the user's match request) and finds its recipients: a Movie Night or Film Event notice names them (its participants), and for the other events they follow from the event (the user whose request was approved, the other member of the private conversation, the author of the removed content).
2. **System:** Checks that the user who caused the event is not blocked by or blocking the recipient and is not suspended.
3. **System:** Checks that no unread notification exists yet for this event and recipient, and creates a notification with its type, the user who caused it, the link to its target, the time and the state "unread".
4. **System:** Stores the notification and then delivers it, with the new unread count, live to every open connection of the recipient.
5. **Actor:** Sees the bell's unread counter increase on the web or in the mobile app without reloading.

**Alternative flows:**

- **A1 — Recipient offline (branches from step 4):**
  1. The recipient has no open connection.
  2. The notification stays in the list; the next time the recipient opens the app, the counter includes it (FR-12.3). The use case ends.
- **A2 — Another message in the same conversation (branches from step 3):**
  1. The event is a private message, and the recipient already has an unread message notification of the same conversation.
  2. The system increases that notification's counter and updates its time, so it moves to the top of the list, instead of creating a new one; the flow continues at step 4.
- **A3 — The same event again (branches from step 3):**
  1. The event was already processed for this recipient.
  2. The system creates nothing new and does not count the message twice (FR-12.6). The use case ends.

**Exception / error flows (if applicable):**

- **E1 — Blocked or suspended user (occurs at step 2):** The user who caused the event is blocked by or blocking the recipient, or is suspended. The system creates no notification; the recipient sees nothing.
- **E2 — Delivery interrupted (occurs at step 4):** The connection drops during the delivery. The notification is already stored (NFR-30), and the recipient finds it in the list after reconnecting.

**Post-condition(s):**
The notification is stored exactly once and is shown as unread in the recipient's notification list.

#### UC-12.2 — Read and manage notifications (T-12 Notifications)

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-12.2 |
| **Use case name** | Read and manage notifications |
| **Goal / Purpose** | A user goes through their notifications and opens what each one is about, so that they can act on it. |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-12 |
| **Related functional requirement(s)** | FR-12.3, FR-12.4, FR-12.5, FR-12.8, FR-12.9 |

**Pre-condition(s):**
The user is logged in.

**Main success flow:**

1. **Actor:** Chooses the notification bell.
2. **System:** Shows the newest 20 notifications, grouped into "Today", "This week" and "Earlier", with the unread ones marked, and the number of unread notifications.
3. **Actor:** Chooses a notification.
4. **System:** Marks it as read, lowers the unread counter on every device of the user and opens its target (the user, room, conversation, Movie Night, Film Event or content item).

**Alternative flows:**

- **A1 — Load older notifications (branches from step 2):**
  1. The user scrolls to the end of the list.
  2. The system shows the next 20 older notifications; notifications older than 90 days are no longer kept (FR-12.8). The flow returns to step 3.
- **A2 — Mark all as read (branches from step 2):**
  1. The user chooses "Mark all as read".
  2. The system marks every notification as read and sets the counter to 0 on every device of the user. The use case ends.

**Exception / error flows (if applicable):**

- **E1 — Target no longer visible (occurs at step 2 or 4):** The user left the room or was removed from it, the room was closed, or the content was removed by moderation: the notification was deleted and is no longer in the list. A notification caused by a user blocked in either direction is left out of the list while the block exists (FR-12.5). A target deleted by its owner (a message, a Movie Night) leaves its notification in the list; opening it, or a link from an old screen, answers "not found" (FR-02.5), and the app removes the row.

**Post-condition(s):**
The opened notifications are marked as read, and the unread counter equals the number of unread notifications on every device of the user.

#### 3.4.14 UC-13.1 — [Use Case Name] (T-13 Movie Nights)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-13.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-13 |
| **Related functional requirement(s)** | FR-13.1, [FR-##] |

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

#### 3.4.15 UC-14.1 — [Use Case Name] (T-14 Film Events)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-14.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-14 |
| **Related functional requirement(s)** | FR-14.1, [FR-##] |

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

#### 3.4.16 UC-15.1 — [Use Case Name] (T-15 Content Moderation)

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-15.1 |
| **Use case name** | [Verb + object describing the user goal] |
| **Goal / Purpose** | [What the actor wants to achieve and the value provided] |
| **Actor(s)** | [UT-##] — [User type] |
| **Related Project Plan task(s)** | T-15 |
| **Related functional requirement(s)** | FR-15.1, [FR-##] |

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

![Mobile room screen of the private room "Slow Cinema Club" with 48 of 100 members: messages with names, times and the Owner and Room mod badges, a hidden spoiler about Aftersun, the user's own message on the right, and a message being written with a spoiler tag for Anatomy of a Fall](images/requirements-analysis/ui-08-chat-room.png)

**Who uses it:** a registered user (UT-02) who is a member of the room, like Deniz (P-04), on the mobile app (`M-CHAT-10`, state `.tagged-ready-to-send`). The web app has the same room in three columns, with the room list on the left and the room information on the right (`W-CHAT-07`, built in #106 and #108). The user reaches the room from the Rooms tab, from a room's preview after joining, or from a notification; the back arrow returns to the room list.

**Elements and interactions:**

- **Header:** the room's name, whether it is private or public, and its members out of 100 (FR-11.4). The (i) button opens the room information (`M-CHAT-07`): the member list with roles, and for the owner and room moderators the member actions, removed users and invite codes, and "Leave room" (UC-11.4, UC-11.3 A2).
- **Timeline:** the newest 50 messages, oldest at the top; older pages load while scrolling up (FR-11.9). Each message shows the author's name with the blue tick of a verified account (FR-03.4), an "Owner" or "Room mod" badge, and the time. The user's own messages are on the right. Movie Night and Film Event cards sit in the timeline in time order (FR-11.15). Long-pressing a message offers "Copy text", "Delete" for one's own message or for the owner and room moderators, "Report message" and "Block" (FR-11.10, FR-02.8).
- **Hidden spoiler:** the bubble shows only "Spoiler" and the film's title (here *Aftersun*); tapping it reveals the text for this reader only, and screen readers never read the hidden text (FR-11.11).
- **Composer:** the input field with a spoiler switch (eye icon), the chip of the tagged film (*Anatomy of a Fall*) with a cross to remove the tag, and the send button. The + button opens "New Movie Night" and "New Film Event" (T-13, T-14).

**Feedback and error states** (state frames of `M-CHAT-10` in the design):
- A refused message keeps its text in the field with the reason (content filter, link, too long), and a message that could not be sent shows "Not sent" with "Retry" (UC-11.1 E1, E2, E5).
- Offline, reconnecting and "back online · 12 new" banners show the state of the connection; missed messages load after the reconnection (UC-11.1 A5).
- A deleted message keeps its place as "Message deleted" (FR-11.10). An empty room invites the first message.
- A user removed while inside is told so, the composer is replaced, and the room leaves the list (UC-11.1 E3).
- The design requires a film for every spoiler tag; FR-11.11 keeps the film optional, and the web app's film search says "(optional)".

![Mobile notification center with "Mark all as read" and notifications grouped into Today, This week and Earlier: a match request, a new Movie Night, three combined messages from Selin Er, a release, an approved match, a room moderator appointment, a Movie Night reminder and a removed review](images/requirements-analysis/ui-08-notifications.png)

**Notifications (T-12):** the notification center (`M-NOTIF-01`) is opened from the bell in the app bar of the main tabs, which reads "Notifications, 4 unread" for screen readers; on the web the bell is in the page header. The list is grouped into "Today", "This week" and "Earlier", newest first, 20 at a time (FR-12.4). Each row shows an avatar for a person, a poster for a film-related notification or an icon otherwise, the text with its key part in bold, the time, and a dot while it is unread. Private messages from one conversation are combined ("3 new messages from Selin Er", FR-12.7). Opening a row marks it as read and opens its target; "Mark all as read" clears the counter on every device (UC-12.2). A new notification arrives live as a banner (`M-NOTIF-02`) and raises the counter (FR-12.3). The design notes that nothing from blocked or suspended users is shown (FR-12.5) and that a removed review links to the community rules.

**Linked stories and components:** the room is the mobile part of T-11 (WBS-11.3); the web screens are WBS-11.2 (#106, #108), both on the chat backend and its routes (WBS-11.1) and the real-time connection (WBS-16.6). It serves US-11.4, US-11.5, US-11.8 and US-11.9, and the room information serves US-11.3. The notification center serves US-12.3 and US-12.4 (WBS-12.2, WBS-12.3) on the notification backend (WBS-12.1).

### 4.9 UI-09 — Swipe voting

<!-- Owner: Ali Eren Çiftçi -->

[Embed the screen mock-up here: design frame `M-NIGHT-04` (T-13, T-14), saved as `images/requirements-analysis/ui-09-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

### 4.10 UI-10 — Moderator queue

<!-- Owner: Ali Eren Çiftçi -->

[Embed the screen mock-up here: design frame `W-MOD-01` (T-15), saved as `images/requirements-analysis/ui-10-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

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
