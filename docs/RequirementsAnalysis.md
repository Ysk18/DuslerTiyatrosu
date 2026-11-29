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

Version 1.0 is the Requirements Specification as submitted on 2026-11-08. Version 1.1 collects the changes the team made to it after the course review and the design hand-off (pull requests into `docs/requirements-spec`, merged into `main` on 2026-11-28). Version 2.0 is this Requirements Analysis. The pull request number after each change points to the full discussion.

| Version | Date | Author(s) | Section(s) affected | Change type | Description of change |
|---|---|---|---|---|---|
| 1.0 | 2026-11-08 | All members | All sections | Added | First version of the Requirements Specification: functional requirements of T-01 to T-15, non-functional requirements, user types, personas, scenarios, user stories, use case diagrams and use cases (#30–#37). |
| 1.1 | 2026-11-13 | Mehmet Akif Dündar | 2.1.5, 2.1.6, 2.2, 3.2 (FR-05.1, FR-05.2, FR-05.12–FR-05.14, NFR-21, NFR-29, US-05.1) | Updated | The film catalogue is stated as behaviour instead of implementation choices: which films are always searchable, whose details are always kept, and that other details are fetched when a page is opened (review of #38, #42). |
| 1.1 | 2026-11-15 | Ali Eren Çiftçi | 2.1.13, 2.2, 3.3.14–3.3.16, 3.4.11, 3.4.14 (FR-13.4, FR-13.6, FR-13.7, FR-13.12, NFR-31, NFR-34, UC-10.2, UC-13.1, UC-13.2) | Updated | Movie Night voting closes only at the deadline; suggestions are refreshed when a participant joins or leaves; the tie-break uses the group score; NFR-31 and NFR-34 state behaviour; diagrams drop «include» for later steps (review of #38, #41). |
| 1.1 | 2026-11-20 | Yavuz Selim Kara | 2.1.3, 2.1.9, 3.3.1, 3.3.4, 3.4.1, 3.4.4 (FR-09.1, UC-03.1) | Updated | The whole-system and T-03 diagrams drop arrows that are not UML relationships; UC-03.1 ends with the pending application, and the admin's decision is UC-04.3 (review of #38, #47). |
| 1.1 | 2026-11-25 | Emre Yazıcı | 2.1.1, 2.1.2, 2.1.4, 2.2, 3.2, 3.3.3, 3.3.5, 3.4.2 (FR-01.2, FR-01.19, FR-01.20, FR-02.3, FR-02.6, FR-02.12, FR-04.9, NFR-01, NFR-02, NFR-08, NFR-37, SC-01.3, US-01.6, US-01.7, US-02.6, UC-01.6) | Added / Updated | Added account deletion (FR-01.19, SC-01.3, UC-01.6), the logged-in hand-off from the app to web-only pages (FR-01.20), the appointment of the first Admin (FR-04.9), the watchlist privacy section and the switch for film twin lists (FR-02.12) and the e-mail service as an external dependency (NFR-37). Security NFRs state behaviour; "invitations" became match requests (review of #38, design hand-off #56, #67). |
| 1.1 | 2026-11-25 | Ali Eren Çiftçi | 2.1.13, 2.1.14, 3.4.14, 3.4.15 (FR-13.1, FR-13.10, FR-14.1, FR-14.6) | Updated | A Movie Night starts at most 180 days ahead and a Film Event at most 365 days ahead, also after a change of date (#74). |
| 1.1 | 2026-11-25 | Taha Çali | 2.1.11–2.1.13, 2.1.15, 3.2, 3.3.12, 3.3.14, 3.4.12, 3.4.14, 3.4.16 (FR-11.17, FR-11.18, FR-12.1, FR-13.14, FR-13.15, FR-15.12, US-11.10, US-11.11, US-13.8, US-13.9, US-15.6) | Added | Spoilers in chat and live Movie Nights: room moderators mark spoilers, repeated marks reach the moderator queue, a participants-only chat (Could) and a personal film clock (Could); FR-12.1 lists every notification type of the design (#59). |
| 1.1 | 2026-11-25 | Ali Eren Çiftçi | 2.1.13 (FR-13.7) | Updated | A room moderator picks the film when nobody voted yes and the night's creator has left (#87). |
| 1.1 | 2026-11-28 | Ahmet Enes Çiğdem | 2.1.1, 2.1.7, 2.1.8, 2.1.12, 3.2, 3.3.8, 3.4.8 (FR-01.16, FR-07.4, FR-07.5, FR-07.8, FR-07.9, FR-08.6, FR-12.8, US-07.2, UC-07.1, UC-07.2) | Updated | Could requirements are the optional scope of the Project Plan; the profile shows the watchlist instead of a "Coming Soon" wall; UC-07.1 covers the display name and bio (review of the plan and the profile, #45). |
| 1.1 | 2026-11-28 | Yavuz Selim Kara | 2.1.3 (FR-03.4) | Updated | The blue tick is shown wherever a user's name is shown, as in the design hand-off (#82). |
| 1.1 | 2026-11-28 | Ali Eren Çiftçi | 3.3.12, 3.3.13 | Removed | The "is a" and "triggers" arrows, which are not UML relationships, are removed from the T-11 and T-12 diagrams (#101). |
| 2.0 | 2026-11-29 | Emre Yazıcı | Cover Page, Change Log, 1 | Added / Updated | The document becomes the Requirements Analysis (version 2.0) with this Change Log; the introduction describes the new Sections 4 and 5. |
| 2.0 | 2026-11-29 | Emre Yazıcı | 2.1.1, 2.1.2, 2.1.4, 3.4.2, 3.4.3 (FR-01.12, FR-01.19, FR-02.8, FR-04.5, UC-01.3, UC-01.6, UC-02.4) | Updated | Built behaviour of the authentication core: a reset link also reaches unverified and Google-only accounts and verifies the address (FR-01.12, UC-01.3); a deletion closes the user's private conversations (FR-01.19, UC-01.6); reports name their six reasons, include custom lists and count once per reporter (FR-02.8, UC-02.4, #40, #73); the admin history also lists lifted suspensions and verification decisions, as the design shows (FR-04.5). |
| 2.0 | 2026-11-29 | Emre Yazıcı | 2.2 (NFR-21, NFR-27, NFR-33, NFR-38–NFR-42, notes) | Added / Updated | NFR-38: invalid request bodies get one fixed error (ADR 0022). NFR-39: an account deletion removes the user's data in every area or nothing (ADR 0020, ADR 0023). From the members' PRs: NFR-21 and NFR-27 state the built TMDB behaviour, NFR-33 also covers ending live nights and cancelling nights without a film, NFR-40 to NFR-42 limit public catalogue requests, TMDB calls made while a user waits and real-time connections (#107, #109, #111). The notes list every rate limit and page size built since version 1.1. |
| 2.0 | 2026-11-29 | Emre Yazıcı | 4 (UI-01–UI-03, mapping table), 5.1–5.3 | Added | User interface model of the authentication, privacy and admin screens and the mapping of all ten screens; data model (including the notification table of #105), data considerations and data flow diagrams (Levels 0, 1 and 2) of the whole system. |
| 2.0 | 2026-11-29 | Yavuz Selim Kara | 2.1.3, 2.1.9, 2.1.10, 3.1, 3.2, 3.3.1, 3.3.4, 3.3.10, 3.3.11, 3.4.4, 3.4.10, 3.4.11, 4.7 (FR-03.1–FR-03.5, FR-09.1–FR-09.4, FR-09.6, FR-10.1–FR-10.4, UC-03.1, UC-03.2, UC-09.1, UC-10.1, UC-10.2) | Updated / Added | Built behaviour of verified accounts, matching and recommendations: field rules (a link of at most 500 characters) and at most 3 applications a day, the rejection reason and the "revoked" status, applying again; the 10-rating threshold, at most 20 twins, whole percentages, withdrawing and answering match requests, at most 30 requests a day; blocked and suspended users are hidden from match lists, while a user who turned off "Use my ratings for film twins" only leaves other users' twin lists and new match requests and keeps their matches (FR-09.6, as FR-02.12); the counting rules of "also liked" and the group score. User types and personas use the new columns; T-09 gets notes on what is built. UI-07 Film twins added (#94, #104). |
| 2.0 | 2026-11-29 | Mehmet Akif Dündar | 2.1.5, 2.1.6, 3.2, 3.3.6, 3.3.7, 3.4.6, 3.4.7, 4.4 (FR-05.1–FR-05.7, FR-05.9–FR-05.12, FR-05.14, FR-05.15, FR-06.1–FR-06.9, UC-05.1, UC-06.1) | Updated / Added | Built behaviour of the catalogue: TMDB throttling, a search that tolerates small typos, the five platforms without stream / rent / buy groups (#76), the limits of on-demand fetches, the runtime in the film summaries that Movie Nights use (FR-05.12), the country kept with the account (#86); the daily upcoming import, one announcement per release, and the watchlist (T-08) naming the users to remind (FR-06.7). FR-05.15 (popular films for the recommendations fallback) and FR-06.9 (removing unused upcoming films, #91) added. UI-04 Film page added (#107). |
| 2.0 | 2026-11-29 | Taha Çali | 2.1.11, 2.1.12, 3.2, 3.3.12, 3.3.13, 3.4.12, 3.4.13, 4.8 (FR-11.1–FR-11.16, FR-12.1–FR-12.9, UC-11.1–UC-11.5, UC-12.1, UC-12.2) | Updated / Added | Built behaviour of chat and notifications: room and message limits, invite code rules (removed users get "invalid invite code", #56 question 29), pages of history, the real-time connection limits, one conversation per matched pair, room moderators may pick a night's film (FR-11.6), Film Event cards only in rooms (FR-11.15); every Movie Night and Film Event notice of FR-12.1, unread counts on every device, combined private messages; a block hides notices only while it lasts, and only leaving, a removal, a closed room or moderation deletes them (FR-12.5, UC-12.2). "Real-time connection" replaces "WebSocket" in the requirements. UI-08 Chat room and notification center added (#60, #100, #103, #105, #109). |
| 2.0 | 2026-11-29 | Ahmet Enes Çiğdem | 2.1.7, 2.1.8, 3.2, 3.3.8, 3.3.9, 3.4.8, 3.4.9, 4.5, 4.6 (FR-07.4, FR-07.6–FR-07.8, FR-08.1–FR-08.4, SC-07.1, SC-08.1, UC-07.1, UC-08.1, US-07.2) | Updated / Added | Built behaviour of the profile and the diary: photo size, type and metadata rules and the square crop (SEC-PROF-06), each film once on the shelves, list limits and the content filter on list texts; "never in the future" in the user's time zone and the rewatch mark on by default (FR-08.1); a rating from an older viewing does not replace a newer one, and ratings feed T-09 and T-10 whatever the privacy levels (FR-08.2, #49); one review per entry, and a review removed by a moderator cannot be written again on that entry (FR-08.3); deleting an entry keeps the rating, and removing a rating keeps the reviews (FR-08.4); a new "too many changes" error flow. UI-05 My cinema and UI-06 Log sheet added (#54, #95, #96, #99, #110). |
| 2.0 | 2026-11-29 | Ali Eren Çiftçi | 2.1.13–2.1.15, 3.2, 3.3.14–3.3.16, 3.4.14–3.4.16, 4.9, 4.10 (FR-13.1–FR-13.17, FR-14.1–FR-14.10, FR-15.1, FR-15.3, FR-15.5, FR-15.6, FR-15.8, UC-13.1–UC-13.3, UC-14.1, UC-14.2, UC-15.1, UC-15.2) | Updated / Added | Built behaviour of Movie Nights, Film Events and moderation: title and venue limits, leaving and the last participant, the pick among the candidates, time-zone-safe ticket cards and reminders, the filter's word and link rules, copies of the content in each report. FR-13.16, FR-13.17, FR-14.9 and FR-14.10 added (leaving or closing a room, live updates). The «extend» arrow of 3.3.16 now points the UML way. UI-09 Swipe voting and UI-10 Moderator queue added (#111). |

---

## 1. Introduction

<!-- Owner: Emre Yazıcı -->

**Project.** Solaris is a social film platform for film enthusiasts, students and friend groups. Film lovers already log films on platforms like Letterboxd, but those platforms do not help them meet people with a similar taste or watch films together. In Solaris every user's profile is their own small cinema. Users log and review films, are matched with people who share their taste, talk in chat rooms, and plan online Movie Nights and real-world Film Events. The system is delivered as a React web application (D-01), a Flutter mobile application for iOS and Android (D-02), and a Rust (Axum) backend API (D-03) on a Supabase PostgreSQL database that is filled with film data from TMDB (D-04).

**Purpose of this document.** This Requirements Analysis is version 2.0 of the Requirements Specification (version 1.0, submitted on 2026-11-08). It states what Solaris shall do and how well it shall do it, and adds the analysis models that follow from these requirements: the user interface model and the data and data flow models. Since version 1.0 the team has reviewed the specification, agreed on the design of every screen (the design hand-off, WBS-16.5) and built the first features. The requirements are updated to those decisions, and the Change Log lists every change with the pull request where it was decided. The document is the reference for the Software Design Report, for the acceptance tests that are written before the code (NFR-24) and for the Software Test Report. All Project Plan IDs are kept: tasks (`T-##`), deliverables (`D-##`) and work-breakdown activities (`WBS-#.#`). The IDs defined here carry the task number, so FR-07.2 is the second functional requirement of T-07, and SC-07.1, US-07.1 and UC-07.1 belong to the same task. IDs from version 1.0 keep their meaning. Every feature task (T-01 to T-15) is covered by at least one functional requirement, scenario, user story and use case.

**Structure of the document.**

- **Change Log:** the changes since version 1.0, with their authors, sections and reasons.
- **Section 2 — System Requirements:** the functional requirements of each feature task, each linked to its task and deliverables, with a priority (Must / Should / Could) and an acceptance condition (2.1); Could requirements are the optional scope of the Project Plan (Section 1.1), which is not estimated and is built only if time allows before the feature freeze, and the system-wide non-functional requirements (2.2).
- **Section 3 — Use Cases:** the users and external systems that interact with Solaris (3.1); the personas, a short scenario for each feature and the user stories linked to the Project Plan WBS activities (3.2); a whole-system use case diagram and one diagram for each feature (3.3); a coverage matrix and the detailed use cases with their main, alternative and error flows (3.4).
- **Section 4 — User Interface Model:** the screens that show the most important workflows, taken from the design hand-off, with the user stories, plan components and requirements they serve.
- **Section 5 — Flow Diagrams:** the entity–relationship model of the database (5.1), the data formats and exchange mechanisms (5.2) and the data flow diagrams at Levels 0, 1 and 2 (5.3).

---

## 2. System Requirements

### 2.1 Functional Requirements

Link each requirement to the matching task(s); use multiple requirements for one task when necessary. Connect it to a deliverable.

#### 2.1.1 T-01 — Authentication

<!-- Owner: Emre Yazıcı -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-01.1 | T-01 | D-01, D-02, D-03 | The system shall let a guest create an account with an e-mail address, a username and a password, and shall then send a verification link to that e-mail address. | Must | API test: a valid registration is accepted and exactly one verification e-mail containing a link is sent; the new account cannot log in yet. |
| FR-01.2 | T-01 | D-01, D-02, D-03 | The system shall accept a password only if it is 10–128 characters long and a password-strength estimate rates it at least 3 on a scale from 0 (very easy to guess) to 4 (very hard to guess). The estimate shall take common passwords, dictionary words, names, keyboard patterns, repeats and the user's own e-mail address and username into account. A rejected password shall be returned with the reason. The rule applies to registration, password reset and password change. | Must | Unit tests with short, too long, common and e-mail-based passwords; API test that the error message contains the reason. |
| FR-01.3 | T-01 | D-01, D-02, D-03 | The system shall require a unique username of 3–30 characters (lowercase letters, digits and underscore) that is not a reserved name (such as `admin`, `moderator`, `support`), and shall reject a malformed e-mail address. | Must | Unit tests for valid and invalid usernames, reserved names and e-mail formats; API test: a taken username is answered with "conflict". |
| FR-01.4 | T-01 | D-01, D-02, D-03 | The system shall not let a password account log in until its e-mail address is verified through the link. The link shall be valid for 24 hours and usable once, and the user shall be able to request a new link, which makes older links invalid. | Must | API tests: login before verification is refused with "e-mail not verified"; an expired or used link is rejected; a resent link works and the older one does not. |
| FR-01.5 | T-01 | D-03 | The system shall delete an account that is still unverified 7 days after registration, so its e-mail address and username become free again. | Should | Use-case test of the cleanup job with an 8-day-old unverified account (deleted) and a verified account (kept). |
| FR-01.6 | T-01 | D-03 | When someone registers with the e-mail address of an existing verified account, the system shall create no account, give the same response as for a new registration, and send the owner of the address a notice e-mail. | Must | API test: the response is identical to a new registration, no account is created and the notice e-mail is sent. |
| FR-01.7 | T-01 | D-01, D-02, D-03 | The system shall let a user with a verified e-mail address log in with e-mail and password and shall then start a session for that device. A wrong password and an unknown e-mail address shall get the same "invalid credentials" response. | Must | API tests: correct login returns a session; a wrong password and an unknown e-mail get identical responses. |
| FR-01.8 | T-01 | D-01, D-02, D-03 | The system shall let a user sign up or log in with a Google account. If the Google e-mail address belongs to an existing verified account, the Google account shall be linked to it; otherwise a new account, verified by Google, shall be created. | Must | API tests with test ID tokens: new user (account created), existing verified account (linked, no second account), token with a wrong audience or an unverified Google e-mail (refused). |
| FR-01.9 | T-01 | D-01, D-02, D-03 | The system shall keep a user logged in with an access token that is valid for 15 minutes and a refresh token that is replaced by a new one on every use. A session shall end 30 days after its last use, and at the latest 90 days after the login. | Must | Use-case tests with a controlled clock for rotation, the 30-day sliding expiry and the 90-day absolute expiry. |
| FR-01.10 | T-01 | D-03 | When a refresh token that was already used is presented again, the system shall end the whole session it belongs to and require a new login on that device. | Must | Use-case test: reusing a replaced token ends the session, and the newest token of that session stops working too. |
| FR-01.11 | T-01 | D-01, D-02, D-03 | The system shall let a user log out of the current device and log out of all devices. Ended sessions shall stop working from their next request, and their open real-time connections shall be closed. | Must | API tests: after logout and logout-all, refresh and API calls with the old tokens are refused; the WebSocket connections of the ended sessions are closed. |
| FR-01.12 | T-01 | D-01, D-02, D-03 | The system shall let a user who forgot their password request a reset link by e-mail (valid for 30 minutes, usable once) and set a new password with it. The link shall be sent to every existing account, also one whose e-mail address is not verified yet or one that signs in only with Google; completing the reset proves the address, so it also marks the e-mail address verified, and an account without a password gets its first password this way. The reset shall end all of the user's sessions and send a "your password was changed" notice. The request shall get the same response whether or not the e-mail address has an account. | Must | API tests: reset with a valid, an expired and a used link; all sessions ended after the reset; identical responses for known and unknown e-mail addresses; an unverified account can log in after a reset; a Google-only account can log in with the password it set. |
| FR-01.13 | T-01 | D-01, D-02, D-03 | The system shall let a logged-in user change their password after entering the current one. The user's other sessions shall end; the current session stays. | Should | API test: a wrong current password is refused; after the change the other sessions are ended and the current one still works. |
| FR-01.14 | T-01 | D-01, D-02, D-03 | The system shall let a logged-in user change their username under the rules of FR-01.3. | Should | API test: a change to a free name works; a taken or reserved name is refused. |
| FR-01.15 | T-01 | D-01, D-02, D-03 | The system shall let a logged-in user link a Google account in the settings and unlink it, provided the account still has a password. | Should | API tests: link; linking a Google account that is linked to another user (conflict); unlinking from an account without a password (refused). |
| FR-01.16 | T-01 | D-01, D-03 | The system shall let a logged-in web user add passkeys in the settings and log in with a passkey. | Could | API tests of passkey registration and login with a software authenticator. Optional scope of the Project Plan (Section 1.1), built only if time allows; mobile passkeys need the production domain. |
| FR-01.17 | T-01 | D-01, D-02 | The web and mobile apps shall provide registration, login (including "Continue with Google"), e-mail verification, forgotten-password and password-reset screens connected to the API, and shall show the reason when an action fails (invalid input, e-mail not verified, account suspended, too many attempts). | Must | E2E tests of each flow on the web (Playwright) and on mobile (Flutter integration tests). |
| FR-01.18 | T-01 | D-02 | The mobile app shall keep the user logged in between app starts and shall store its tokens only in the device's secure storage (iOS Keychain, Android Keystore). | Must | Flutter test: tokens are written only through the secure-storage plugin; after an app restart the session is restored without a new login. |
| FR-01.19 | T-01 | D-01, D-02, D-03 | The system shall let a logged-in user delete their account in the account settings, after confirming with their current password (or, for an account without a password, by typing their username). Deletion is immediate and cannot be undone: all of the user's sessions end, their open real-time connections are closed, and their account and their own data in every area are removed, so their e-mail address and username become free again. Rooms they owned pass to another member as when the owner leaves (FR-11.7), they leave their other rooms, and their private conversations (FR-11.12) are closed. Movie Nights and Film Events the user created stay for the other participants (the room's moderators can still change or cancel them, FR-13.10, FR-14.6); the user leaves those they joined. Records that concern other users keep the user's name, shown as deleted: the moderators' copy of reported content (T-15), the reports the user made about others, which stay in the moderator queue, and the decisions the user made as an Admin (FR-04.5, FR-04.6) or a Moderator (FR-15.8). An account with the Admin role cannot be deleted until another Admin removes the role (FR-04.3). | Should | Use-case tests: after deletion, login is refused, the e-mail address can register again, and no area that stores user data has any of the user's data left; the moderator queue still shows a reported message's copy with the author's name and the user's own reports with their name; a Movie Night the user created stays for its other participants; a wrong password and the deletion of an Admin are refused. |
| FR-01.20 | T-01 | D-02, D-03 | When the mobile app opens a page that exists only in the web app (the yearly statistics, FR-08.9), the user shall arrive there logged in, without entering their password again. The app shall get a single-use code that is valid for 60 seconds, and the web page shall exchange it for a web session. The code shall never be sent in a part of the address that reaches the server, its logs or other sites. | Should | API tests: a code works once and only within 60 seconds, a used or expired code is refused, and the new web session belongs to the app's user; E2E check on Android and iOS that the statistics page opens logged in; log check that no code appears in the API or proxy logs. |


#### 2.1.2 T-02 — Authorization & Security

<!-- Owner: Emre Yazıcı -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-02.1 | T-02 | D-03 | The system shall give every account exactly one platform role: User, Moderator or Admin. A new account shall get the User role; only an Admin can change a role (FR-04.3). | Must | Use-case tests: a new account has the User role; a role change by a non-admin is refused. |
| FR-02.2 | T-02 | D-03 | The system shall check the caller's login, role and suspension on the server for every protected request and refuse a protected request without a valid login. Role changes, suspensions and logouts shall take effect from the next request, without waiting for a token to expire. | Must | An automated test calls every protected route of the API without a token and expects "unauthorized"; use-case tests for role change, suspension and ended sessions. |
| FR-02.3 | T-02 | D-01, D-02, D-03 | The system shall let a user set a privacy level (public, matches only or private) for their whole profile and, separately, for their diary, reviews, lists, watchlist and statistics. The default level shall be public. Privacy levels control only what other people see: ratings are still used for taste matching and recommendations, which never show them (see FR-02.12). | Must | API tests for reading and changing each level; a new account has every level set to public. |
| FR-02.4 | T-02 | D-03 | When anyone views a user's profile or content, the system shall apply the stricter of the section's level and the profile's level: public content is visible to everyone, including guests; matches-only content only to the owner and to users with a mutually approved match (T-09); private content only to the owner. Moderators and Admins can see all content for moderation. | Must | Table test that covers every combination of block × privacy level × match × role (risk R-03). |
| FR-02.5 | T-02 | D-03 | When a requested profile, content item or user is hidden from the caller because of privacy, a block or a suspension, the system shall answer as if it did not exist ("not found"), never with "forbidden". | Must | The table test of FR-02.4 asserts "not found" for every hidden case. |
| FR-02.6 | T-02 | D-01, D-02, D-03 | The system shall let a user block another user. While a block exists in either direction, neither user shall see the other's profile, content or messages anywhere on the platform (profiles, search, reviews, chat rooms, matches, recommendations), and neither shall be able to send the other private messages or match requests (FR-09.4). The blocked user shall not be notified. | Must | Table test of FR-02.4 plus, in every area that shows other users' data, a test proving that blocked users are hidden. |
| FR-02.7 | T-02 | D-01, D-02, D-03 | The system shall show a user the list of users they blocked and let them unblock a user. | Should | API test: a blocked user appears in the list; after unblocking, the normal privacy rules apply again. |
| FR-02.8 | T-02 | D-01, D-02, D-03 | The system shall let a logged-in user report a user or a content item (profile, review, custom list, message, room, Movie Night or Film Event) with one of the reasons spam, harassment, hate speech, sexual content, spoiler or other, and an optional comment for every reason. The report shall be added to the moderator review queue (T-15); a second report of the same target by the same user is not counted again. The reported user shall not see who reported them, and the reporter sees only that their report was reviewed (FR-15.8). | Must | API tests: a report is created and appears in the moderator queue; a second report of the same target by the same user leaves one report; a target the reporter cannot see answers "not found"; the reported user cannot read the report or the reporter. |
| FR-02.9 | T-02 | D-03 | The system shall limit requests to the authentication and account routes per client IP address and per account (for example 10 logins per minute per IP address and 5 failed logins per 15 minutes per e-mail address; the full list is in the notes of Section 2.2). Over the limit, the system shall answer "too many requests" with the waiting time. Accounts are slowed down, never locked. | Must | Rate-limit tests for each rule; the response contains a `Retry-After` header; the account can log in again after the waiting time. |
| FR-02.10 | T-02 | D-01, D-02, D-03 | While a user is suspended, the system shall refuse their login and requests with "account suspended", close their open real-time connections, and hide their profile and content from everyone except Moderators and Admins. | Must | Use-case and API tests: login, token refresh and API calls of a suspended user are refused; the WebSocket is closed; the table test of FR-02.4 hides their content. |
| FR-02.11 | T-02 | D-01, D-02 | The web and mobile apps shall provide a privacy settings screen, a blocked-users list, block and unblock actions on profiles and messages, and a report action on users and content items. | Must | E2E tests on the web and on mobile: change a level, block and unblock a user, submit a report. |
| FR-02.12 | T-02 | D-01, D-02, D-03 | The system shall let a user turn off "Use my ratings for film twins" on the privacy settings screen; it is on for a new account. While it is off, the user does not appear in other users' film twin lists, match suggestions or shared favorites and does not receive new match requests; their existing match requests and matches stay (FR-09.6). They still get their own film twin list and recommendations. | Should | Use-case tests: with the setting off, the user is missing from every other user's twin list, a new match request to them answers "not found", an existing match is still listed for both users, and they still get their own list; after turning it on again, they appear again after the next recomputation (FR-09.1). |


#### 2.1.3 T-03 — Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-03.1 | T-03 | D-01, D-02, D-03 | The system shall let a registered user submit a verification application with an account type (film club, independent cinema, festival or critic), a description of 20 to 1000 characters and an `https` supporting link of at most 500 characters, from the web or mobile app. A user may have only one pending application at a time and may submit at most 3 applications per day. | Must | An application submitted on web and on mobile is stored as pending and listed in the admin panel; API tests: a second application while one is pending is refused; an invalid type, description or link is refused with the field named; a fourth application on the same day is refused with "try again later" |
| FR-03.2 | T-03 | D-01, D-02, D-03 | The system shall show the applicant the status of their latest application (pending, approved, rejected, or revoked after an approval was revoked), together with the admin's reason when a rejection gives one. | Should | The status shown to the user matches the admin's decision after an approval, a rejection with and without a reason, and a revocation |
| FR-03.3 | T-03 | D-01, D-03 | The system shall let an admin approve or reject a pending verification application, optionally with a rejection reason of at most 500 characters. An admin cannot decide on their own application, and a decision on an application that is no longer pending changes nothing. | Must | API tests: approval makes the user verified; rejection leaves the user unverified; the same request from a non-admin is refused; an admin's decision on their own application is refused; a second decision on the same application answers with its current status |
| FR-03.4 | T-03 | D-01, D-02, D-03 | The system shall display a blue tick next to a verified user's name wherever the web and mobile apps show it, for example on their profile, in chat rooms, private conversations and member lists, in film twin lists, match requests and matches, on reviews and in Movie Night and Film Event participant lists. | Must | After approval the blue tick appears on the profile, in a chat room, in a film twin list and on a review on web and mobile; API tests: the responses behind these screens carry each listed user's verified status |
| FR-03.5 | T-03 | D-01, D-03 | The system shall let an admin revoke a user's blue tick. After a revocation, and after a rejection, the user may apply again. | Must | After revocation the blue tick disappears on web and mobile and the user can no longer create a public room; rooms that are already public stay public; a new application after a revocation or a rejection is accepted |
| FR-03.6 | T-03 | D-03 | The system shall allow only verified users to create public chat rooms. | Must | API test: a public-room request from an unverified user is refused; the same request from a verified user succeeds |

#### 2.1.4 T-04 — Admin Panel

<!-- Owner: Emre Yazıcı -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-04.1 | T-04 | D-01, D-03 | The system shall allow only users with the Admin role to use the admin panel and the admin API; any other caller shall be refused. | Must | Role-matrix test: every admin route is refused for a guest, a User and a Moderator and allowed for an Admin. |
| FR-04.2 | T-04 | D-01, D-03 | The system shall let an Admin list users and search them by username or e-mail address, showing each user's role, verification and suspension status and registration date, page by page. | Must | API test with seeded users: search by part of a username and by e-mail returns the right users with their status. |
| FR-04.3 | T-04 | D-01, D-03 | The system shall let an Admin change another user's role to User, Moderator or Admin. The new role shall apply from the user's next request. An Admin cannot change their own role, so the platform always keeps at least one Admin. | Must | API tests: a promoted user can use moderator routes on the next request; a demoted user cannot; changing one's own role is refused. |
| FR-04.4 | T-04 | D-01, D-03 | The system shall let an Admin suspend another user directly, with a reason and an optional end date (without one, the suspension lasts until it is lifted), and lift a suspension. A suspension ends automatically at its end date. Its effects are those of FR-02.10. An Admin cannot suspend themselves. Moderators can also suspend a user for up to 30 days from the moderator queue (FR-15.7). | Must | API tests: a suspended user is refused from the next request; a suspension with a past end date no longer applies; lifting restores access; self-suspension is refused. |
| FR-04.5 | T-04 | D-01, D-03 | The system shall record every role change, suspension, lifted suspension and verification decision about a user with the Admin or Moderator who made it, the time and the reason, and show this history, newest first, on the user's page in the admin panel. A suspension made from the moderator queue (FR-15.7) shall be shown as such. | Should | API test: after a role change, a suspension by a Moderator, a lifted suspension and an approved application, the history lists all four, newest first, with the staff member, the time and the reason. |
| FR-04.6 | T-04 | D-01, D-03 | The system shall let an Admin list pending verification (blue tick) applications, open an application, approve or reject it, and revoke an existing blue tick, using the Verified Accounts rules of T-03. | Must | API and E2E tests: an approved applicant shows the blue tick; a rejected one does not; a revoked tick disappears. |
| FR-04.7 | T-04 | D-01, D-03 | The system shall show an Admin platform statistics: the number of users, logged films, reviews, rooms, Movie Nights, Film Events and reports. | Must | API test with seeded data: every count equals the number of seeded records. |
| FR-04.8 | T-04 | D-01 | The admin panel shall be part of the web application only; the mobile app shall have no admin screens. | Must | Review of the mobile navigation; the admin API still enforces FR-04.1 for every client. |
| FR-04.9 | T-04 | D-03 | The first Admin shall be appointed by the operator on the server, outside the API and the apps, for an account with a verified e-mail address; repeating this for an account that is already an Admin changes nothing. The API and the apps shall offer no way to get the Admin role except from another Admin (FR-04.3). | Must | Test of the server step: it makes a verified account Admin, a second run changes nothing, and an unknown or unverified e-mail address is refused; the role-matrix test of FR-04.1 finds no route that gives the Admin role to a caller who is not an Admin. |


#### 2.1.5 T-05 — Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-05.1 | T-05 | D-03, D-04 | The system shall take its film data (films, people, credits, genres, release dates and watch providers) from the TMDB API, stay within TMDB's rate limits (at most 20 requests per second, with a slower retry when TMDB answers "too many requests" or a server error), and record the start and end time, the number of updated records and the errors of every data update. | Must | Test with a mocked TMDB: after an update the films can be searched and the run is recorded with its times, counts and errors; when TMDB answers "too many requests", the update slows down and retries. |
| FR-05.2 | T-05 | D-03, D-04 | The system shall, once a night, add the films that were newly released on TMDB to the catalogue (FR-05.13) and update the vote counts and release dates of the films in the catalogue. Upcoming films have their own daily sync (FR-06.1). | Must | Test with a mocked TMDB: after the nightly sync, a newly released film is in the catalogue with its details, and a changed release date is updated. |
| FR-05.3 | T-05 | D-01, D-02, D-03 | The system shall show, for each film, a film page with its poster, title, original title, release year, runtime, genres, overview, director(s) and main cast (at most 15 people, in billing order), together with the TMDB attribution. | Must | E2E test on web and mobile: the page of a seeded film shows every field with the values in the database; director and cast names link to their person pages. |
| FR-05.4 | T-05 | D-01, D-02, D-03 | The system shall show, for each director or actor, a person page with their photo, short biography, birth and death dates and filmography, grouped by role (director, actor; with the character for an actor) and ordered by release year, newest first. The biography and dates are fetched from TMDB the first time the page is opened (FR-05.14). | Must | API test: the page of a seeded person lists every film in their credits, newest first, and each film links to its film page; the first opening fetches the biography once and a second opening does not call TMDB. |
| FR-05.5 | T-05 | D-01, D-02, D-03 | The system shall let a user search the catalogue by film title (also the original title) and by person name, and return the matching films and people, also for a part of the title or a small typo. The best match comes first, then the most popular. Films come in pages of 20 (at most 50 pages); at most 20 people are returned; a search text has at most 100 characters. | Must | API tests: a full title, a part of a title, a title with a typo and a person's name return the expected films and people; a query with no match returns an empty result; a longer text and page 51 are refused. |
| FR-05.6 | T-05 | D-01, D-02, D-03 | The system shall let a user filter films by genre (up to 10 genres; a film must have every selected genre), release year (a single year or a range), director and actor, and combine these filters with a search. | Must | API table test: each filter, and a combination of filters with a search query, return only the films that meet all of them; 11 genres are refused. |
| FR-05.7 | T-05 | D-01, D-02, D-03 | The system shall show on each film page a "Where to watch" section with one icon for each of Netflix, Prime Video, Disney+, Apple TV and HBO Max on which the film is available in the user's selected country, in this order, with the JustWatch attribution. Other providers in TMDB's data are not shown, and the section is not grouped into stream, rent and buy. | Must | For a seeded film with provider data, exactly the listed platforms among the five are shown, each once (also when TMDB lists a platform under several providers), and none for another country. |
| FR-05.8 | T-05 | D-01, D-03 | The system shall open, when a user selects a platform icon on the web app, the platform's website on a search for the film's title in a new browser tab. | Must | Unit test of the search link of each platform (title encoded in the address); E2E test: selecting the icon opens that address in a new tab. |
| FR-05.9 | T-05 | D-02, D-03 | The system shall open, when a user selects a platform icon in the mobile app, the same search link in the platform's app where the platform supports it, and otherwise the platform's website. | Must | Test on the Android and iOS test devices, with and without the platform's app installed. |
| FR-05.10 | T-05 | D-01, D-02, D-03 | The system shall show "Where to watch" for Turkey by default and let a registered user change their country in their settings; the country is kept with the account (identity, #86) and used on every film page on web and mobile. A guest always sees Turkey. | Must | A new user sees the Turkish platforms; after changing the country, the same film shows that country's platforms on web and mobile, also after logging out and in again. |
| FR-05.11 | T-05 | D-01, D-02, D-03 | The system shall hide the "Where to watch" section when the film is on none of the five platforms in the selected country. | Must | A seeded film without provider data for the selected country shows no "Where to watch" section and no error. |
| FR-05.12 | T-05 | D-01, D-02, D-03 | The system shall show films in the lists of the other features (cinema profile, watch diary, recommendations, Movie Nights) with their title, release year and poster, also when the film's details are not available (FR-05.14), and with the runtime while the details are available (Movie Night candidates and the length of a live night, FR-13.5, FR-13.9). | Should | API test: a list of film IDs returns the title, year and poster of every film in the catalogue, also for a film whose details were removed, and the runtime of every film whose details are stored; unknown IDs are left out. |
| FR-05.13 | T-05 | D-03, D-04 | The catalogue shall contain the feature films on TMDB (at least 40 minutes long, no adult content) that have at least 20 votes, and the Turkish feature films that have at least 3 votes. For every film in the catalogue the system shall show its title, original title, release year, poster and genres, and the user can find it by search (FR-05.5) and by the genre and year filters (FR-05.6). | Must | Test with a mocked TMDB: after the first update, a film with 20 votes and a Turkish film with 3 votes are in the catalogue; a short film, an adult film and a non-Turkish film with 19 votes are not. |
| FR-05.14 | T-05 | D-03, D-04 | The system shall always have the details of a film (overview, runtime, cast and crew, watch providers) for the 10,000 most popular films of the catalogue, the Turkish films and the films added by the nightly syncs. For any other film, the system shall get the details from TMDB the first time its page is opened and keep them until the page has not been opened for 30 days. When TMDB does not answer within 5 seconds, fails, or more than 30 such fetches were made in the last minute (all users together), the page shows the film's title, year, poster and genres with a notice, and a later opening tries again. | Must | Test with a mocked TMDB and a fixed clock: the first opening of such a film gets its details once and a second opening does not call TMDB; a slow, failing or over-the-limit fetch gives the basic page without an error; after 30 days without an opening the details are removed, the film can still be found, and the next opening gets them again; the details of the always-kept films are never removed. |
| FR-05.15 | T-05, T-10 | D-03 | The system shall provide the most popular released films of the catalogue, most popular first, as the films that recommendations show when no personal recommendation can be computed (FR-10.4, NFR-22). The vote count and average a film needs to be included are set by the product owner. | Should | API test with seeded films: only released films over the thresholds are returned, most popular first, at most the requested number. |

**Notes (T-05):** TMDB is the only source of film data; users cannot add or edit film metadata (out of scope). Films and people keep their TMDB IDs, so the other features refer to them by these IDs. A film outside the catalogue (FR-05.13) cannot be found in Solaris; a new release appears after the next nightly sync. The director and actor filters, people search and the person pages cover only the films whose details are available (FR-05.14), so a person's filmography can be incomplete until one of their other films is opened. The countries a user can choose for "Where to watch" are the countries for which TMDB provides watch-provider data. The five platforms of FR-05.7 cover what our users watch in Turkey, and a fixed list lets every icon open a search on the platform; TMDB gives no link to the film itself on a platform.

#### 2.1.6 T-06 — Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-06.1 | T-06 | D-03, D-04 | The system shall, once a day, import the upcoming films from TMDB: the 50 most popular films released in cinemas in Turkey in the next 30 days and the 50 most popular films worldwide released in the next 30 days (each film once, so at most 100), together with their details and Turkish release dates. The release dates of these films, and of earlier listed films that are still on someone's watchlist, are refreshed on every run. When TMDB cannot give the list, the previous list stays. | Must | Sync test with a mocked TMDB: the Turkish and the worldwide films are stored once each with their Turkish release dates; a changed release date is updated on the next run; a failed list query keeps the previous list. |
| FR-06.2 | T-06 | D-01, D-02, D-03 | The system shall show a "Coming Soon" page that lists the films of the latest import (FR-06.1) whose release date has not passed, nearest first, each with its poster, title, release date and genres, in pages of 20 films. | Must | API and E2E tests on web and mobile with seeded data: only listed films with a release date from today on are shown, in date order. |
| FR-06.3 | T-06 | D-01, D-02, D-03 | The system shall show the Turkish release date of a film when it is known, and otherwise the film's primary release date, marked as a worldwide date. | Must | Two seeded films, one with and one without a Turkish release date, show the correct date and label. |
| FR-06.4 | T-06 | D-01, D-02, D-03 | The system shall let a user filter the "Coming Soon" page by one genre. | Must | API and E2E tests: with a genre selected, only films of that genre are listed; an unknown genre ID is refused. |
| FR-06.5 | T-06 | D-01, D-02, D-03 | The system shall list a film on the "Coming Soon" page until its release day (the date in Turkey) and remove it the day after. | Must | Test with a fixed clock: the film is listed on its release day and is no longer listed the day after. |
| FR-06.6 | T-06, T-08 | D-01, D-02, D-03 | The system shall let a registered user add an upcoming film to their watchlist (T-08) from the "Coming Soon" page and from the film's page, which shows the release date in Turkey for an upcoming film. | Should | E2E test: after the user adds a film from the "Coming Soon" page, the film is in their watchlist and is shown as added. |
| FR-06.7 | T-06, T-12 | D-03 | The system shall, on the release day of a film (its Turkish release date, or its primary release date when there is no Turkish date; the day in Turkey), announce the release once. The watchlist (T-08) then names the users who have the film on their watchlist, and each of them shall receive a release reminder as an in-app notification (T-12). This holds for every film released that day, also one that is no longer on the "Coming Soon" page. | Must | Job test with a fixed clock: the release of a film is announced on its release day; end-to-end test with T-08 and T-12: each user with the film on their watchlist gets one reminder and users without it get none. |
| FR-06.8 | T-06 | D-03 | The system shall announce a film's release at most once, also when the check runs again or after a restart, so each user gets at most one release reminder per film. When the release date changes before the release day, the reminder follows the new date. | Must | Running the job twice on the same day announces the film once; after a release date is moved, the release is announced on the new date and not on the old one. |
| FR-06.9 | T-06 | D-03, D-04 | The system shall remove from the catalogue a film that only the upcoming import added when it is no longer needed: 7 days after it left the "Coming Soon" list without being released, or 30 days after its release when it still has fewer than 20 votes. A film with 20 or more votes stays as a normal catalogue film (FR-05.13), and a film that any user uses (watchlist, ratings, diary, favorites, Movie Nights, Film Events) is never removed. | Should | Test with a fixed clock: a film off the list for 7 days is removed; a film on a test watchlist is kept and is removed after the watchlist entry is deleted; a film with 20 votes is kept; a film that was in the catalogue before is never removed. |

**Notes (T-06):** The upcoming films have their own import, because the general catalogue (FR-05.13) needs 20 votes and a runtime, which films that are not out yet rarely have. The list sizes (50 and 50 films, 30 days) were chosen to start small and can be raised after the demo data is checked. The watchlist belongs to T-08 and the delivery of notifications to T-12; T-06 only decides when a release is due and announces it once. Which area turns the announcement into the list of users to remind is still to be agreed between T-06, T-08 and T-12 (the watchlist is in profile, which notifications cannot read); until that step is built, a release is announced but nobody is reminded.

#### 2.1.7 T-07 — Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

The cinema profile is the user's public face: the lobby (photo, name, bio and four favorite films), the shelves of watched films, custom lists and the watchlist. FR-07.4, FR-07.6, FR-07.7 and FR-07.8 are updated in version 2.0 to the behaviour that was built and agreed in the design hand-off (#56).

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-07.1 | T-07 | D-01, D-02, D-03 | The system shall show each user's profile as a "cinema lobby" with their profile photo, display name, username, bio and the posters of their favorite films (at most four). | Must | E2E test on web and mobile: the lobby of a seeded profile shows the photo, name, bio and the favorite posters in the chosen order |
| FR-07.2 | T-07 | D-01, D-02, D-03 | The system shall let a user choose at most four favorite films from the film database (T-05), change their order and remove them. | Must | API tests: a fifth favorite is refused; the new order is kept after a reorder; a removed film disappears from the lobby |
| FR-07.3 | T-07 | D-01, D-02, D-03 | The system shall let a user change their display name (1–50 characters) and bio (at most 300 characters). Both texts shall pass the content filter (FR-15.1) before they are stored. | Should | API tests: valid values are saved; a text that is too long is refused with the reason; a text blocked by the filter is not saved |
| FR-07.4 | T-07 | D-01, D-02, D-03 | The system shall let a user upload a profile photo in JPEG, PNG or WebP format of at most 5 MB and at most 4096 pixels on each side, and replace or remove it. The type shall be judged from the file's content, not its name; animated images shall be refused, and location and other metadata shall be removed before the photo is stored. The apps shall let the user crop the photo to a square before the upload. The photo shall be shown only to those who may see the profile (FR-07.8); a profile without a photo shall show a default image. | Must | API tests: a valid photo is stored and shown; another type, a renamed file, a larger file, an animated image and a hidden profile's photo are refused; the stored file has no metadata; after removal the default image is shown. Client compression is checked by NFR-16 |
| FR-07.5 | T-07 | D-01, D-02, D-03 | The system shall show the user's watchlist (FR-08.6) on their profile, the most recently added film first. Visitors see it only as the owner's watchlist privacy level allows (FR-02.3, FR-02.4). A film that is not released yet is marked "Coming soon" with its release date (FR-06.3). | Should | With a seeded watchlist, the owner sees every film in order, and an unreleased film shows the "Coming soon" mark with its release date; the privacy table test of FR-07.8 also covers the watchlist |
| FR-07.6 | T-07 | D-01, D-02, D-03 | The system shall show the films a user logged as watched (T-08) as poster shelves, each film once with its latest watch date and the user's current rating. The shelves can be sorted by watch date, rating or release year and filtered by the year watched. | Must | With a seeded diary that has a rewatch, each watched film is on the shelves once, and every sort and filter gives the expected order |
| FR-07.7 | T-07 | D-01, D-02, D-03 | The system shall let a user create custom lists with a title (1–100 characters) and an optional description (at most 1000 characters), add and remove films, change their order and delete a list. Titles and descriptions shall pass the content filter (FR-15.1). A user can have at most 100 lists, and a list at most 500 films. | Must | API tests for create, add, remove, reorder and delete; adding the same film to a list twice, a 101st list, a 501st film and a text blocked by the filter are refused |
| FR-07.8 | T-07 | D-01, D-02, D-03 | The system shall let a visitor open another user's cinema from a username, search, a review, a chat room or a match, and shall show its lobby, photo, shelves, lists and watchlist only as the owner's privacy levels and blocks allow (FR-02.4, FR-02.6). | Must | Table test: for every privacy level and visitor (guest, user, match, blocked user) each profile section is shown or hidden as FR-02.4 requires; a hidden profile answers "not found" (FR-02.5) |
| FR-07.9 | T-07 | D-01, D-02 | The web and mobile apps shall provide the cinema lobby, shelves, custom list and watchlist screens for the user's own cinema and for visited cinemas. The web app shall show the lobby and shelves with the themed animations of the design system. | Must | E2E tests on the web (360 px and desktop) and on Android and iOS: edit the favorites, create a list, visit another cinema |

#### 2.1.8 T-08 — Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

The watch diary records every viewing; ratings, reviews and the watchlist hang off it. FR-08.1–FR-08.4 are updated in version 2.0: the date limit follows the user's time zone, the current rating follows the newest viewing, and deleting an entry or a rating no longer removes the other.

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-08.1 | T-08 | D-01, D-02, D-03 | The system shall let a user log a film as watched with a watch date (today by default, never after today in the user's time zone) and, optionally, a rating, a review and a "rewatch" mark. The same film can be logged more than once; the rewatch mark is on by default when the film is already in the diary. | Must | API tests: a valid log is saved; a date after tomorrow (UTC) is refused; a second log of the same film is saved as a separate entry |
| FR-08.2 | T-08 | D-01, D-02, D-03 | The system shall let a user rate a film from 0.5 to 5 stars in half-star steps and keep one current rating for each user and film, which the user can change or remove. A rating given in a diary entry becomes the current rating unless a newer viewing of the film has a rating. These ratings are the input of T-09 and T-10, whatever the user's privacy levels (FR-02.3, FR-02.12). | Must | API tests: a value outside the range or not a multiple of 0.5 is refused; a new rating replaces the older one; logging an older viewing with a rating keeps the newer viewing's rating |
| FR-08.3 | T-08 | D-01, D-02, D-03 | The system shall let a user write one review of at most 5000 characters for each diary entry and mark it as containing spoilers. The review shall pass the content filter (FR-15.1) before it is stored. A spoiler review shall stay hidden until the reader chooses to show it. A review removed by a moderator (FR-15.6) cannot be written again on the same entry. | Must | API tests: a review that is too long is refused; a review blocked by the filter is not saved; writing on an entry whose review was removed is refused. E2E test: a spoiler review stays hidden until "Show" is selected |
| FR-08.4 | T-08 | D-01, D-02, D-03 | The system shall let a user edit and delete their own diary entries, ratings and reviews, and shall update the shelves (FR-07.6) and statistics (FR-08.8) after the change. Deleting an entry also deletes its review but keeps the film's current rating; removing a rating keeps the reviews. | Must | API tests: the owner can edit and delete an entry; another user's request to do so answers "not found"; after deleting an entry the rating is still there; the shelves and statistics change after an edit or delete |
| FR-08.5 | T-08 | D-01, D-02, D-03 | The system shall show a user's diary as a list of entries ordered by watch date (newest first) that can be filtered by year and month. Visitors see the diary only as the owner's diary privacy level allows (FR-02.3, FR-02.4). | Must | API test with a seeded diary: the order and filters give the expected entries; the privacy table test of FR-07.8 also covers the diary |
| FR-08.6 | T-08 | D-01, D-02, D-03 | The system shall let a user add a film to their watchlist and remove it, and shall remove a film from the watchlist automatically when the user logs it as watched. Other users see the watchlist on the profile only as the owner's watchlist privacy level allows (FR-07.5). | Must | API tests: add and remove; after the film is logged it is no longer on the watchlist |
| FR-08.7 | T-08 | D-01, D-02, D-03 | The system shall show on each film page (T-05) the film's average Solaris rating and the reviews the viewer is allowed to see, newest first. Reviews of blocked users and removed reviews (FR-15.6) shall not be shown. | Should | With seeded reviews, the average matches the ratings, and private, blocked and removed reviews are missing from the list |
| FR-08.8 | T-08 | D-01, D-03 | The system shall show a user their statistics for a chosen year: the number of films and hours watched, films per month, the rating distribution, and the most-watched genres and directors. | Should | Use-case test with a seeded diary: every figure matches the value calculated by hand |
| FR-08.9 | T-08 | D-01, D-02 | The web app shall provide diary, log and review, watchlist and yearly statistics screens. The mobile app shall provide diary, log and review, and watchlist screens, and shall open the statistics page of the web app (the statistics screen is web only, WBS-8.3). | Must | E2E tests on the web and on Android and iOS: log a film with a rating and a review, edit it, add and remove a watchlist film; on the web, open the statistics |

#### 2.1.9 T-09 — Taste Matching

<!-- Owner: Yavuz Selim Kara -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-09.1 | T-09 | D-03 | The system shall compute a similarity score between users from their film ratings, take a new rating into account for that user as soon as it is logged, and rebuild the taste model at most once an hour after ratings changed. | Must | Unit tests on known rating sets give the expected scores; after a user logs a rating, their scores change without waiting for the next rebuild |
| FR-09.2 | T-09 | D-01, D-02, D-03 | The system shall show a user with at least 10 ratings a "Find your film twin" list of at most 20 users with the highest similarity scores, best first, each with their score as a whole percentage, their first shared favorite films and the number of shared favorites. Users scoring under 1 % are left out. A user with fewer than 10 ratings is told how many more films to rate. | Must | The list is ordered by score and matches the computed scores; no listed user is under 1 %; a user with 7 ratings sees "Rate 3 more films to find your film twins" |
| FR-09.3 | T-09 | D-01, D-02, D-03 | The system shall show, for a user on the viewer's current film twin list, their shared favorite films and the films the twin rated highly that the viewer has not watched. These films follow the twin's diary privacy level; for anyone not on the list the detail is not available. | Must | With seeded data, the films shown match the two users' ratings and diaries; asking for a user who is not on the list answers "not found"; a twin with a private diary shows no films |
| FR-09.4 | T-09 | D-01, D-02, D-03 | The system shall create a match between two users only after one user sends a match request and the other user approves it, or when both users have sent each other a request. The sender may withdraw a pending request. A declined request keeps showing as sent to its sender, who may send a new request only after 30 days. A user may send at most 30 new requests per day, and only to existing users they can see. | Must | A match exists after approval and after two mutual requests; no match exists while the request is pending, after it is withdrawn or after it is declined; the sender of a declined request still sees "Request sent"; a request to an unknown or hidden user is refused as "not found" and nothing is stored; the 31st request of a day is refused |
| FR-09.5 | T-09 | D-03 | The system shall allow private messages only between matched users. | Must | API test: a private message to a user who is not a match is refused |
| FR-09.6 | T-09 | D-01, D-02, D-03 | The system shall not show a user, in film twin lists, match requests or matches, anyone they have blocked or have been blocked by or any suspended user. A user who turned off "Use my ratings for film twins" (FR-02.12) shall not appear in other users' film twin lists and shall not receive new match requests; their existing requests and matches stay. The system shall answer "not found" when a hidden user is named in a match request or a twin detail. | Must | With a block or a suspension in place, the user appears in none of these lists and a request to them answers "not found"; after an opt-out, the user is missing from other users' twin lists and a new request to them answers "not found", while an existing match is still listed for both users |

**Notes (T-09):**
- **Built and in review:** the similarity scores and the twin list (FR-09.1, FR-09.2) and the match rules of FR-09.4 are in the backend. The 30-a-day limit, withdrawing a request and the hiding of opted-out and suspended users (FR-09.6) come with #94, which is in review.
- **Blocks and the opt-out switch** are checked through T-02's access policy. Until its block and opt-out checks are in place they let everyone through, so these rules are written now and take effect with T-02.

#### 2.1.10 T-10 — Recommendations

<!-- Owner: Yavuz Selim Kara -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-10.1 | T-10 | D-01, D-02, D-03 | The system shall show each user a "For you" list of at most 20 films they have not rated or logged in their diary, ranked by their predicted rating, computed from their own ratings and the ratings of users with a similar taste. A film rated by fewer than 3 users is not recommended. | Must | With seeded data, the list contains no rated or logged films, no film with fewer than 3 raters, and follows the predicted ratings |
| FR-10.2 | T-10 | D-01, D-02, D-03 | The system shall show on each film page a "People who liked this also liked" list of at most 20 films, counted from the users who rated that film 4 or higher: the films they most often also rated 4 or higher, each liked by at least 3 of them. | Must | The list appears on web and mobile film pages; with seeded ratings it matches the counts; a film with too few such users shows no list |
| FR-10.3 | T-10 | D-03 | The system shall produce, for a Movie Night, a ranked list of candidate films that suit all of its participants: films no participant has watched, ranked by the participants' mean predicted rating, with any film predicted below 2.5 for one of them placed after every film that suits everyone. Participants with fewer than 10 ratings do not count for the score. | Must | With seeded participants, the candidates are ranked by the group's predicted ratings, a film one participant would dislike ranks last, and no candidate has been watched by any participant |
| FR-10.4 | T-10 | D-01, D-02, D-03 | The system shall show popular films instead of personalized recommendations when a user has fewer than 10 ratings or the recommendation engine is unavailable; a user with too few ratings is also asked to rate more films. | Must | A new user, and a test with the engine turned off, both receive the popular-films list; API test: the response names which of the two reasons applies |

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

<!-- Owner: Emre Yazıcı (collects the NFRs; each member sends the NFRs of their own features) -->

The quality attributes below come from the Project Plan (Section 1.4), from the agreed designs of each area (`docs/superpowers/specs/`) and from the architecture decisions (`docs/decisions/`). Members add the NFRs of their own features as new rows; thresholds are only those the team has agreed on. NFR-38 to NFR-42 are new in version 2.0.

| Requirement ID | Quality attribute | Non-functional requirement (natural language) | Applies to | Verification / measurement |
|---|---|---|---|---|
| NFR-01 | Security | The system shall store passwords only as salted hashes made with a slow, memory-hard password-hashing function, with at least the parameters the OWASP Password Storage Cheat Sheet recommends, and never store or log a password in plain text. | FR-01.1, FR-01.7, FR-01.12, FR-01.13 | Unit tests of hashing and verification; a test that captures the logs during register, login and reset and finds no password. |
| NFR-02 | Security | Refresh, verification, reset, WebSocket and app-to-web tokens shall be random values of at least 256 bits and shall be stored only as a one-way hash, so that a copy of the database contains no usable token. Access tokens shall be signed with a server secret of at least 256 bits, and the API shall refuse unsigned, changed or differently signed tokens. | FR-01.4, FR-01.9, FR-01.12 | Token unit tests (an unsigned, a changed and a differently signed token, and a token for another audience, are refused); database check that no token is stored in plain text. |
| NFR-03 | Security | All access rules (roles, privacy levels, blocks, suspensions and private-room access) shall be checked on the server in one central policy; clients are never trusted to enforce them. | FR-02.1–FR-02.6, FR-02.10, FR-04.1, T-11 | Tests for every role, privacy and block rule (table test of FR-02.4); private-room access tests of T-11. |
| NFR-04 | Security | No response or response time of the API shall reveal whether an e-mail address has an account (registration, resend verification, forgotten password and login). | FR-01.6, FR-01.7, FR-01.12 | API tests that compare responses for known and unknown e-mail addresses; login with an unknown e-mail still runs a password hash. |
| NFR-05 | Security | On the web, the refresh token shall be kept only in an `HttpOnly`, `Secure`, `SameSite=Strict` cookie limited to the authentication routes, and the access token only in memory (never in `localStorage`). On mobile, tokens shall be kept only in the device's secure storage. | FR-01.9, FR-01.18 | HTTP test of the cookie attributes and of the response body; review of the web API client; Flutter test of FR-01.18. |
| NFR-06 | Security | In production, all traffic shall use HTTPS. Requests that use the refresh cookie shall be accepted only from the Solaris origin. | Whole system | Check of the production Caddy configuration; HTTP test that a refresh with a foreign `Origin` is refused. |
| NFR-07 | Security | The system shall be protected against the OWASP Top 10 (2021). Every measure shall be listed with the threat it answers and the test that proves it in the security register (`docs/security.md`). | Whole system | OWASP checklist review against the register before the final regression. |
| NFR-08 | Security | Secrets (database URL, token signing secret, SMTP, TMDB and Google credentials) shall not be in the repository or shared with AI tools; the API shall refuse to start when a required secret is missing, and no secret shall have a default value in the code. | Whole system | Configuration unit tests; secret scanning and review of each PR. |
| NFR-09 | Security | Logs shall never contain passwords, tokens, cookies, e-mail links or the request bodies of authentication routes; internal error details shall be logged but never returned to clients. | Whole system | Log-capture test of NFR-01; HTTP tests that error responses contain only a code and a message. |
| NFR-10 | Security | The rate limits shall use the client IP address set by the reverse proxy, so a client cannot bypass them by sending a forged address header. | FR-02.9 | Test that a forged `X-Forwarded-For` or `X-Real-IP` header from an untrusted sender is ignored. |
| NFR-11 | Security | Known-vulnerable dependencies shall be detected by dependency scanning in CI. | Whole system | CI job result on every pull request. |
| NFR-12 | Privacy | The system shall store only the personal data its features need; client IP addresses are not stored in the database. | Whole system | Review of the database schema. |
| NFR-13 | Performance | The API shall answer 95% of requests (p95) in under 300 ms. | Whole system | Load test on staging. |
| NFR-14 | Performance | Recommendations shall be returned in under 1 second. | T-10 | Load test on staging. |
| NFR-15 | Performance | Chat messages shall be delivered to the other room members in under 500 ms. | T-11 | Load test on staging. |
| NFR-16 | Performance | Profile photos shall be compressed on the client before they are uploaded. | T-07 | Test that an uploaded photo is smaller than the original. |
| NFR-17 | Usability | The web and mobile apps shall use the same cinema theme (shared design system). | D-01, D-02 | Review against the design system (WBS-16.5); short usability test with students. |
| NFR-18 | Usability | The web application shall work on screens from 360 px wide up to desktop. | D-01 | E2E tests at 360 px and desktop widths; Lighthouse. |
| NFR-19 | Usability | Text and controls shall meet the WCAG AA colour-contrast level. | D-01, D-02 | Lighthouse accessibility audit; contrast check of the design-system colours. |
| NFR-20 | Portability | Every user-facing feature shall work in desktop and mobile browsers and in the iOS and Android app; admin and moderation screens and the yearly statistics screen (FR-08.9) are web only. | D-01, D-02 | Final regression on the web, Android and iOS (WBS-17.2, WBS-17.3). |
| NFR-21 | Reliability | When TMDB is unavailable, search, the filters, the "Coming Soon" page and the pages of films whose details are available (FR-05.14) shall keep working; any other film page shall show the film's title, year, poster and genres with a notice instead of an error. The "Coming Soon" page is served from the database only. A film page whose details cannot be fetched within 5 seconds shows the basics with a notice. | T-05 | Integration test with TMDB turned off. |
| NFR-22 | Reliability | When personal recommendations cannot be computed, the system shall show popular films instead. | T-10 | Integration test for a user without ratings. |
| NFR-23 | Reliability | Chat messages shall be stored before they are delivered, so an accepted message is never lost. | T-11 | Integration test that stops delivery after a message is accepted and finds it stored. |
| NFR-24 | Maintainability | Every feature shall be developed test-first: its tests are written before the code from the acceptance criteria, and a pull request is merged only when it is reviewed and its tests, Rust lints (clippy) and web lint and type checks pass in CI. | Whole system | GitHub Actions results, branch protection and the quality owner's PR checks. |
| NFR-25 | Maintainability | The API contract shall be documented as an OpenAPI document generated from the backend code, and the clients shall use types generated from it; CI shall fail when the contract or the types are out of date. | D-03, D-01 | CI job that regenerates the contract and compares it. |
| NFR-26 | Maintainability | Each backend area shall read and write only its own database schema and reach other areas' data through their services. | D-03, D-04 | Schema-boundary check in CI (`scripts/check-schema-boundaries.sh`). |
| NFR-27 | Security | The TMDB access token shall be used only by the backend and sent only in the `Authorization` header, never in a URL, a log or the web or mobile app. | T-05, T-06 | Search of the built web bundle and the mobile app for the key; review of the API responses. |
| NFR-28 | Legal compliance | Film and person pages shall show the TMDB attribution, and the "Where to watch" section shall show the JustWatch attribution, as the terms of use of these services require. | FR-05.3, FR-05.4, FR-05.7 | E2E check of the attributions on web and mobile; review against the TMDB terms of use. |
| NFR-29 | Resource use | Posters and person photos shall be loaded from TMDB's image service and shall not be stored in Solaris's database or file storage. | T-05, T-06 | Review of the database schema and of the file storage; image addresses on the pages point to TMDB's image service. |
| NFR-30 | Reliability | Notifications shall be stored before they are delivered, so a notification is not lost when the recipient is offline or the real-time connection drops. | T-12 | Integration test that closes the recipient's WebSocket connection before delivery and then finds the notification in the list. |
| NFR-31 | Performance | Checking a text of up to the maximum chat message length (2,000 characters, FR-11.8) with the content filter and the link check shall take at most 10 ms at the 95th percentile, so that chat messages are still delivered within NFR-15. Storing a flag is not included in this time. | FR-15.1, FR-15.3 | Benchmark of the filter on the labelled example set (NFR-36); chat load test of NFR-15 with the filter on. |
| NFR-32 | Reliability | A Movie Night vote shall be stored before it is counted or shown, and a repeated request shall not count a vote twice. | FR-13.5, FR-13.6 | Use-case test that sends the same vote twice and finds one vote. |
| NFR-33 | Reliability | Scheduled Movie Night and Film Event steps (closing the vote, going live, ending a live night, cancelling a night whose film was not picked by its start, reminders) shall run exactly once, also after an API restart. | FR-13.6, FR-13.9, FR-14.5 | Job tests with a controlled clock that run the job twice and after a restart. |
| NFR-34 | Usability | The creator of a Movie Night or Film Event shall enter its date and time in their own local time zone. It shall then start at the same moment for every user, and its date and time shall be shown in each user's local time zone. | FR-13.1, FR-14.1 | Unit tests of the conversion; E2E check with two devices in different time zones. |
| NFR-35 | Usability | Swipe voting shall also work with buttons and the keyboard, so that it can be used without a touch screen or swipe gestures. | FR-13.5, FR-13.13 | E2E test that votes with buttons only; Lighthouse accessibility audit. |
| NFR-36 | Maintainability | The content filter shall be tested against a labelled set of Turkish and English examples in CI, and a change to the word lists in the code shall not lower its results on that set (risk R-04). | FR-15.1 | CI job result on every pull request that changes the filter. |
| NFR-37 | Reliability | Account e-mails (verification, password reset and notices) shall be sent through an external e-mail service. When that service is unavailable, the request that sends the e-mail shall still be answered as usual, the failure shall be logged without the link, and the user can ask for a new link later (FR-01.4, FR-01.12). | FR-01.1, FR-01.4, FR-01.6, FR-01.12 | Integration test with the e-mail service unreachable: registration and password reset answer as usual, the log records the failure without the link, and a resend works once the service is reachable again. |
| NFR-38 | Security | The API shall answer every request whose body is malformed or does not match the contract with the same "validation" error and a fixed message, which never repeats a submitted value (such as a password). | Whole system | HTTP tests that send malformed JSON, a wrong field type and a missing field to authentication routes and find the same error code and message, without the submitted values. |
| NFR-39 | Reliability | Deleting an account (FR-01.19) shall remove the user's data in every area in one step: either all of it is removed, or, when any area fails, nothing is removed and the user can try again. | FR-01.19 | Use-case tests: after a deletion no area holds the user's data; when one area's deletion step fails, the account and all of its data are still there. |
| NFR-40 | Security | The public catalogue routes shall limit the requests of each client IP address before staging is opened to other people. | T-05, T-06 | HTTP test of the limit (security register SEC-CAT-03; planned for WBS-16.2). |
| NFR-41 | Resource use | TMDB calls made while a user waits shall take at most 5 seconds each and at most 30 per minute for all users together, so that no user can make the system download the catalogue. | FR-05.4, FR-05.14 | Tests in `crates/catalog/tests/film_api.rs` (SEC-CAT-01). |
| NFR-42 | Security | A user shall have at most 5 open real-time connections; a connection that is silent for 75 seconds is closed, and a client message over 4 KiB closes it. | FR-11.13 | `services/api/tests/ws.rs` (SEC-RT-01). |

**Non-functional requirement notes / assumptions:**

- **p95:** the response time that 95% of the requests in a load test stay under. The load-test conditions (number of simulated users, request mix) are set in the test strategy (WBS-17.1) and run on staging, not on developer machines.
- **Supported environments:** current versions of common desktop and mobile browsers, and the Android and iOS test devices used for the demo; the exact list is set in the test strategy (WBS-17.1).
- **Rate limits (FR-02.9, NFR-10):** login 10 per minute per IP address; failed logins 5 per 15 minutes per e-mail address; registration 5 per hour per IP address; forgotten-password and resend-verification requests 3 per hour per e-mail address and 10 per hour per IP address (over the limit the answer is the same and no e-mail is sent); forgotten-password and resend-verification requests have separate budgets, so one cannot use up the other; setting a new password with a reset link 30 per minute per IP address; token refresh and Google login 30 per minute per IP address; password change 5 per 15 minutes per user; username change 5 per day per user; account deletion 5 attempts per 15 minutes per user; real-time connection tickets 30 per minute per user; app-to-web hand-off codes (FR-01.20) 10 per minute per user. Other areas use the same limiter: verification applications 3 per day per user (FR-03.1); match requests 30 per day per user (FR-09.4); profile writes 60 per minute per user for all profile write routes together, and photo uploads 10 per hour per user on top of that (T-07, T-08); chat messages 30 per minute per user, new rooms 10 per day per user, new invite codes 20 per day per user, wrong invite codes 10 per hour per user and invite-code attempts 30 per hour per IP address (T-11); Movie Night and Film Event writes 60 per minute per user for all screenings write routes together (T-13, T-14); reports 20 per hour per user (FR-02.8). Over a limit the answer is "too many requests" with the waiting time.
- **Bounded lists:** every list the API returns has a page size and a limit, so no request can load an unbounded amount of data: film search 20 films per page and at most 50 pages; Coming Soon 20 per page; profile lists (diary, watchlist, shelves) 30 per page and at most 100 pages; public rooms and notifications 20 per page; chat history 50 messages per page; the moderator queue 50 items per page.
- **Production environment:** one cloud VM running Docker Compose with Caddy (HTTPS); PostgreSQL and Storage on Supabase free tier (Project Plan, Section 1.1). E-mails are sent over SMTP; until the project has a domain, staging uses a project mail account.
- **External services:** Solaris depends on three external services: TMDB for film data (UT-08), Google Sign-In (UT-06) and an e-mail service (UT-07). The e-mail service is reached over SMTP, so the provider can change without a change to the system: a project mail account on staging, and a transactional e-mail provider once the project has its own domain (Project Plan, risk R-13).
- **Security register:** `docs/security.md` maps every security NFR to OWASP Top 10 categories, the place where it is enforced and its test; it is the input of the OWASP checklist review (NFR-07) and of the final presentation.

---

## 3. Use Cases

### 3.1 User Types

<!-- Owner: Yavuz Selim Kara -->

List every relevant **user profile or external actor** of the software.

| User type ID | User type / actor | Description and responsibilities | Goals / typical actions | Related requirement ID(s) |
|---|---|---|---|---|
| UT-01 | Guest | A visitor who is not logged in | Register or log in, browse and search films, see a film's "also liked" list, view upcoming releases and public cinema profiles | FR-01.1–FR-01.8, FR-01.12, FR-02.4, FR-05.x, FR-06.x, FR-07.x, FR-10.2 |
| UT-02 | Registered user | A film enthusiast, student or member of a friend group with a Solaris account. Can be the owner or a moderator of the chat rooms they create or are appointed to | Log, rate and review films, build their cinema profile, find film twins and send or answer match requests, get film recommendations, chat, plan Movie Nights and Film Events, apply for a blue tick, report content | FR-01.x, FR-02.x, FR-03.1, FR-03.2, FR-05.x–FR-14.x, FR-15.1 |
| UT-03 | Verified user | A registered user with a blue tick: a film club, independent cinema, festival or critic | Everything a registered user does, plus opening public chat rooms; their name carries the blue tick everywhere it is shown | FR-03.4–FR-03.6, FR-11.x |
| UT-04 | Moderator | A user with the platform Moderator role | Review reported and flagged content in the moderator queue, remove content, suspend users for up to 30 days, manage the filter lists | FR-02.4, FR-15.x |
| UT-05 | Admin | A user with the platform Admin role | Manage users and roles, suspend users, review verification applications, revoke blue ticks, view platform statistics, everything a Moderator does | FR-03.3, FR-03.5, FR-04.x, FR-15.x |
| UT-06 | Google Sign-In | External identity provider | Authenticates users who choose to sign in with Google | FR-01.8, FR-01.15 |
| UT-07 | E-mail service | External e-mail delivery (SMTP) | Delivers verification, password-reset and notice e-mails | FR-01.1, FR-01.4, FR-01.6, FR-01.12 |
| UT-08 | TMDB API | External film data service | Supplies films, people, credits, release dates and watch providers | FR-05.x, FR-06.x |

**Access or role distinctions:**
- User, Moderator and Admin are the platform roles (T-02). A verified user is a registered user with a blue tick, not a separate role; an admin cannot decide on their own verification application (FR-03.3).
- Room owner and room moderator are roles inside a single chat room, held by registered users.
- Admin and moderation screens are available on the web app only. Every other feature is available on web and mobile.
- Profile privacy levels (public, matches only, private) and blocking limit what other users can see. Blocked and suspended users do not appear in film twin lists, match requests or matches. Users who turned off "Use my ratings for film twins" leave other users' twin lists and receive no new match requests, but keep their existing matches (FR-09.6, FR-02.12).
- Film twins, match requests and personal recommendations need an account; a registered user needs at least 10 ratings before the twin list and the "For you" list are personal (FR-09.2, FR-10.4).

### 3.2 User Scenarios

#### Personas

<!-- Owner: Yavuz Selim Kara -->

Create personas for the user types in Section 3.1. Describe each persona’s goals, context, and needs that affect how they interact with the system.

| Persona ID | Persona name | User type ID | Goals and context | Relevant needs or constraints |
|---|---|---|---|---|
| P-01 | Ada Yılmaz | UT-02 | A film student who logs every film she watches and organizes film nights with her classmates. She wants her diary to be complete and a quick way to agree on a film with a group. | Uses Solaris on her laptop and her phone, so both apps must show the same data. Keeps her diary for her matches only and needs privacy levels and blocking to be respected everywhere. |
| P-02 | Selin Aksoy | UT-05 | The platform administrator. She manages users and roles, reviews blue tick applications and checks the platform statistics. | Works in the web admin panel only. Needs each application's type, description and link in one place, and a way to give a short reason when she rejects one. |
| P-03 | Cem Demir | UT-04 | An active and fair member who became a volunteer moderator. He checks the moderator queue a few times a day. | Uses the web app. Needs the reported content with its context, and quick remove and suspend actions that are recorded. |
| P-04 | Deniz | UT-02 | A university student who watches three or four films a week, logs every film and wants to meet people with a similar taste, then talk to them about films. | Uses the mobile app most of the time and decides in seconds, so the twin list must show the match percentage and shared favorites at a glance. Wants to decline a match request without the sender learning about it. |
| P-05 | Kadraj Film Club | UT-03 | A student film club that organizes screenings and festival visits. A club officer manages the account and wants a public room for the club's audience. | Needs the blue tick so members recognize the real club and so it may open a public room. |

#### Scenario Narratives

Write a **short narrative for each scenario**. Describe the persona's situation, intention, actions, the system's response, and the resulting outcome. These are readable stories; the formal, step-by-step specifications belong in Section 3.4.

#### SC-01.1 — Ada joins Solaris and signs in on her phone (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-01.1, FR-01.2, FR-01.3, FR-01.4, FR-01.7, FR-01.8, FR-01.9, FR-01.17, FR-01.18

Ada hears about Solaris from her classmates and wants her own cinema there. On her laptop she opens the web app, chooses **Sign up** and enters her Gmail address, the username `ada_watches` and the password `ada12345`. The system rejects the password, explains that it is too easy to guess and suggests a longer phrase, so she types a passphrase instead. The system tells her to check her inbox. On her phone she opens the e-mail and taps the link; the page confirms that her address is verified. Back on the laptop she logs in with her e-mail and password and lands in her empty cinema lobby. A few days later she installs the mobile app and taps **Continue with Google** with the same Gmail account. The system sees that this e-mail address already belongs to her verified account, links her Google account to it and opens the same cinema, not a second account. The next morning the app opens without asking her to log in again. The scenario ends with Ada logged in on both devices with one account.


#### SC-01.2 — Ada gets her account back after losing her phone (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-01.11, FR-01.12, FR-02.9

Ada loses her phone on the bus; the Solaris app on it is still logged in. On a library computer she tries to log in, but she cannot remember her password. After a few wrong attempts the system asks her to wait a little before trying again. She chooses **Forgot password** and enters her e-mail address; the system answers that a link has been sent if the address has an account. She opens the e-mail, follows the link within half an hour and sets a new password. The system ends all of her sessions, so the lost phone is logged out on its next request, and sends her a "your password was changed" e-mail. Ada logs in with the new password; at the end of the library session she uses **Log out**, so the shared computer is not left logged in.


#### SC-01.3 — Deniz leaves Solaris (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

**Persona:** P-04 — Deniz
**Related requirements:** FR-01.19, FR-11.7

At the end of the term Deniz decides to stop using Solaris and wants nothing left behind. In the app's account settings Deniz chooses **Delete account**. The app explains that the account, the diary, the ratings, the matches and the messages will be removed at once and that this cannot be undone, and asks for the password. Deniz enters it and confirms. Deniz's sessions end on every device, and the app shows the welcome screen. Deniz owned the private room "Friday Film Club" (SC-11.2); its longest-serving room moderator is now the owner, and the room goes on without Deniz's messages. The scenario ends when Deniz's e-mail address and username are free to be used for a new account.


#### SC-02.1 — Ada keeps her diary for her matches and blocks a stranger (T-02 Authorization & Security)

<!-- Owner: Emre Yazıcı -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-02.3, FR-02.4, FR-02.5, FR-02.6, FR-02.7, FR-02.11, FR-02.12

Ada is happy for everyone to visit her cinema lobby, but she wants only the people she matched with to read her watch diary. In the privacy settings she leaves her profile **public** and sets her diary to **matches only**. She leaves **Use my ratings for film twins** on, because she wants to be found by people with her taste. A stranger who has not matched with her now sees her lobby and her reviews but not her diary; for him the diary does not exist. A week later a user starts sending her match requests and replying to her reviews with insulting comments. Ada opens his profile and chooses **Block**. The system does not tell him anything, but from then on her profile answers him as "not found", her reviews and messages disappear from everything he sees, and he can no longer send her match requests or message her; his messages also disappear from what Ada sees. Ada's blocked-users list in the settings shows him, so she can unblock him later if she wants. The scenario ends with Ada no longer seeing or being reached by that user.


#### SC-02.2 — Ada reports a spam review (T-02 Authorization & Security)

<!-- Owner: Emre Yazıcı -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-02.8, FR-02.11

While reading the reviews of a new release, Ada finds a "review" that only advertises a betting site with a link. She opens the review's menu and chooses **Report**, picks spam as the reason and adds a short comment. The system confirms that the report was received and adds it to the moderator review queue (T-15); the author of the review does not learn who reported it. A moderator later removes the review in the moderation queue. The scenario ends when Ada's report has reached the moderators.


#### SC-03.1 — A film club gets the blue tick (T-03 Verified Accounts)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** P-05 — Kadraj Film Club
**Related requirements:** FR-03.1, FR-03.2, FR-03.3, FR-03.4, FR-03.6

The Kadraj Film Club wants to open a public room where anyone can join its screening discussions, but only verified users can open public rooms. The club officer opens the verification form in the web app, chooses "film club" as the account type, describes the club in a few sentences and adds the `https` link of the club's website. The system checks the fields, saves the application as pending and shows its status in the account settings; while it is pending, the form cannot be sent again. Selin (P-02) reviews the application in the admin panel and approves it. The next time the club officer opens the app, the application shows "approved", and a blue tick appears next to the club's name wherever it is shown: on its profile, in chat rooms and in other users' film twin lists. The scenario ends when the club creates its first public room.

#### SC-04.1 — Selin suspends an abusive account and appoints a moderator (T-04 Admin Panel)

<!-- Owner: Emre Yazıcı -->

**Persona:** P-02 — Selin Aksoy
**Related requirements:** FR-04.1, FR-04.2, FR-04.3, FR-04.4, FR-04.5, FR-02.10

Selin is one of the Solaris admins. The moderators tell her that one account keeps posting spam in several rooms even after its messages were removed. On her laptop she opens the admin panel, which only admins can open, searches for the username and opens the account's page. She suspends the account for seven days with the reason "repeated spam". From that moment the account's requests are refused with "account suspended", its open chat connections are closed and its content is hidden from other users. In the same session the team has decided that Cem, an active and fair member, should help with moderation. Selin finds Cem's account and changes his role from User to Moderator; on his next request Cem can open the moderator queue. Both actions now appear in the history of the two accounts with Selin's name and the time. The scenario ends with the spammer suspended and a new moderator in place.


#### SC-04.2 — Selin reviews blue tick applications and checks the statistics (T-04 Admin Panel)

<!-- Owner: Emre Yazıcı -->

**Persona:** P-02 — Selin Aksoy
**Related requirements:** FR-04.1, FR-04.6, FR-04.7

Before the weekly team meeting, Selin opens the verification requests page of the admin panel. An independent cinema has applied for a blue tick with a link to its website; she checks the details and approves it, and the blue tick appears on the cinema's profile. A second application comes from a personal account that gives no reason, so she rejects it. Then she opens the statistics page and notes the number of users, logged films, reviews, rooms, Movie Nights, Film Events and reports for the meeting. The scenario ends when the pending applications are handled and Selin has the numbers.


#### SC-05.1 — Ada finds a film and where to watch it (T-05 Film Database & Where to Watch)

<!-- Owner: Mehmet Akif Dündar -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-05.3, FR-05.4, FR-05.5, FR-05.6, FR-05.7, FR-05.9, FR-05.10, FR-05.11, FR-05.14

After a class, a friend tells Ada about a Korean director whose films she has never seen. On the bus home, she opens the mobile app and types the director's name into the search, with one letter wrong. The system still lists the director among the people and shows the films with a similar title. Ada opens the director's page and sees the photo, a short biography and the films the director made, newest first. She opens one of them. The film page shows the poster, the overview, the runtime and the cast; since nobody had opened this film before, the system fetched its details from TMDB first. A "Where to watch" section for Turkey shows one icon per platform; the film is on a streaming platform she already pays for. She taps the platform's icon, and the platform's app opens on a search for the film. A month later Ada spends a semester in Germany. She changes her country in the settings, and the film pages now show the platforms available in Germany; for a film that is on none of them there, the "Where to watch" section is not shown. The scenario ends when Ada starts a film in the platform's app.

#### SC-06.1 — Ada waits for a new release (T-06 Upcoming Releases)

<!-- Owner: Mehmet Akif Dündar -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-06.1, FR-06.2, FR-06.3, FR-06.4, FR-06.6, FR-06.7, FR-06.8

Ada likes horror films and wants to know which ones are coming to cinemas in Turkey this month. On the Home screen of the app she sees the "Coming Soon" shelf and taps **See all**. The page lists the upcoming films by month, nearest release date first, each with its poster and its Turkish release date; one film has no Turkish date yet, so its worldwide date is shown with a label. She selects the horror genre, and only the horror films stay. Ada taps the bookmark of a film releasing in three weeks; the app confirms that it is on her watchlist and that she will be reminded on its release day. A week later the distributor moves the film's release one week later, and the daily import updates the date. On the new release day, Ada receives an in-app notification that the film is out in Turkey. The scenario ends when she opens the film page from the notification and starts planning a Film Event with her friends.

#### SC-07.1 — Opening the doors of a new cinema (T-07 Cinema Profile)

<!-- Owner: Ahmet Enes Çiğdem -->

**Persona:** P-04 — Deniz
**Related requirements:** FR-07.1, FR-07.2, FR-07.4, FR-07.5, FR-07.6, FR-07.7, FR-07.8, FR-07.9

Deniz has logged about forty films but their profile still shows an empty lobby, and a new film twin wants to see Deniz's taste. Deniz opens their own cinema on the web app, chooses a photo, crops it to a square and saves it, then picks four favorite films for the lobby and drags them into the right order. The system shows the posters on the lobby wall and the watched films on the shelves, each film once. Deniz creates a custom list called "Rainy Sunday films" and adds six films to it. Deniz sets the watchlist to "matches only", so only Deniz's matches can see which films Deniz plans to watch. Then Deniz opens the cinema of the new match from the match list, sorts their shelves by rating and opens their lists; one section that the match keeps private is not shown. The scenario ends when Deniz adds a film from the match's list to their own watchlist.

#### SC-08.1 — Logging the film of the night (T-08 Watch Diary & Reviews)

<!-- Owner: Ahmet Enes Çiğdem -->

**Persona:** P-04 — Deniz
**Related requirements:** FR-08.1, FR-08.2, FR-08.3, FR-08.4, FR-08.6, FR-08.8, FR-08.9

Deniz has just left a cinema after a film that was on their watchlist and wants to write down their thoughts before they fade. Deniz opens the film in the mobile app and selects "Log". The log sheet opens with today's date. Deniz gives the film 4.5 stars, writes a short review about the ending and marks it as a spoiler. The system checks the review, saves the diary entry, removes the film from the watchlist and says so. On the film page, other users see Deniz's review hidden behind a spoiler warning. The next day Deniz notices a typo and edits the review. At the end of the year Deniz opens the statistics on the web app and sees how many films and hours they watched, their busiest month and their most-watched director. The scenario ends when Deniz shares the link of their statistics page with a friend.

#### SC-09.1 — Finding a film twin (T-09 Taste Matching)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** P-04 — Deniz
**Related requirements:** FR-09.1, FR-09.2, FR-09.3, FR-09.4, FR-09.5, FR-09.6

Deniz has rated about forty films and wants to find someone with a similar taste to talk about films with. Deniz opens the "Find your film twin" screen in the mobile app. The system lists the users with the highest similarity scores, best first; each card shows the user's name with a blue tick if they are verified, the match percentage, the posters of a few shared favorites and how many favorites they share. Users Deniz has blocked, and users who keep their ratings out of film twins, are not on the list. Deniz opens the first suggestion and sees the films they both put among their favorites, and a list of films the other user loved that Deniz has not seen yet. Deniz sends a match request, and the card now shows "Request sent". The other user finds the request under "Requests" and accepts it; both users see "You're matched" and find each other under "Matches". The scenario ends when Deniz sends the first private message to the new match.

#### SC-10.1 — Picking a film for the evening (T-10 Recommendations)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** P-04 — Deniz
**Related requirements:** FR-10.1, FR-10.2, FR-10.4

On a Friday evening, Deniz wants to pick a film to watch. Deniz opens the "For you" shelf in the web app. The system lists films Deniz has neither rated nor logged in the diary, ranked by how much Deniz is predicted to like them, based on Deniz's ratings and the ratings of users with a similar taste. Deniz opens one of the films and scrolls to "People who liked this also liked", which shows the films most often liked by the users who liked this one. Deniz adds one of them to the watchlist. The scenario ends when Deniz chooses a film from the shelf for the evening. (A friend who has just joined and rated only a few films sees the popular films on the same shelf, with a note to rate more films.)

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
| US-01.1 | SC-01.1 | WBS-1.1 | As a guest, I want to create an account with my e-mail address and verify it, so that my cinema belongs only to me and nobody else can sign up with my address. | FR-01.1, FR-01.2, FR-01.3, FR-01.4, FR-01.5, FR-01.6 |
| US-01.2 | SC-01.1 | WBS-1.1 | As a user, I want to sign up and log in with my Google account, so that I do not need another password. | FR-01.8, FR-01.15 |
| US-01.3 | SC-01.1 | WBS-1.1 | As a user, I want to stay logged in on my devices without logging in every day, so that using Solaris is quick, while a stolen token stops working soon. | FR-01.7, FR-01.9, FR-01.10 |
| US-01.4 | SC-01.2 | WBS-1.1 | As a user who forgot their password or lost a device, I want to reset my password by e-mail and end my sessions, so that I get my account back and nobody else stays logged in. | FR-01.11, FR-01.12, FR-01.13 |
| US-01.5 | SC-01.1 | WBS-1.2 | As a web user, I want clear sign-up, login, verification and password-reset pages that tell me what went wrong, so that I can get into my account without help. | FR-01.14, FR-01.16, FR-01.17 |
| US-01.6 | SC-01.1 | WBS-1.3 | As a mobile user, I want the same screens in the app and to stay logged in after restarting it, with my tokens kept in the phone's secure storage, so that the app is convenient and my account stays safe. | FR-01.17, FR-01.18, FR-01.20 |
| US-01.7 | SC-01.3 | WBS-1.1 | As a user, I want to delete my account and my data myself, so that I can leave Solaris without asking anyone and nothing of mine stays behind. | FR-01.19 |

##### T-02 — Authorization & Security

<!-- Owner: Emre Yazıcı -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-02.1 | SC-02.1 | WBS-2.1 | As a user, I want my privacy levels and blocks to be enforced by the server everywhere on the platform, so that hidden content cannot be reached through any screen or through the API. | FR-02.1, FR-02.2, FR-02.3, FR-02.4, FR-02.5, FR-02.6, FR-02.7, FR-02.10 |
| US-02.2 | SC-02.2 | WBS-2.1 | As a user, I want to report a user or a content item, so that moderators can remove spam and abuse. | FR-02.8 |
| US-02.3 | SC-01.2 | WBS-2.1 | As a user, I want repeated login attempts on my account to be slowed down, so that nobody can guess my password by trying many passwords. | FR-02.9 |
| US-02.4 | SC-02.1, SC-02.2 | WBS-2.2 | As a web user, I want a privacy settings page and block and report actions where I meet other users, so that I control who sees me without searching for these options. | FR-02.11 |
| US-02.5 | SC-02.1, SC-02.2 | WBS-2.3 | As a mobile user, I want the same privacy, block and report actions in the app, so that I can protect myself wherever I use Solaris. | FR-02.11 |
| US-02.6 | SC-02.1 | WBS-2.1 | As a user, I want to decide whether my ratings make me visible to others as a film twin, so that I choose how my taste is shared. | FR-02.12 |

##### T-03 — Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-03.1 | SC-03.1 | WBS-3.1 | As an admin, I want to approve, reject (with an optional reason) and revoke verification applications so that only real film organizations and critics carry the blue tick. | FR-03.3, FR-03.5, FR-03.6 |
| US-03.2 | SC-03.1 | WBS-3.2 | As a film club, I want to apply for a blue tick and follow my application in the web app so that I can open a public room for my audience. | FR-03.1, FR-03.2, FR-03.4 |
| US-03.3 | SC-03.1 | WBS-3.3 | As a critic using the mobile app, I want to apply for a blue tick and see the blue tick on verified accounts so that users can recognize official accounts. | FR-03.1, FR-03.2, FR-03.4 |

##### T-04 — Admin Panel

<!-- Owner: Emre Yazıcı -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-04.1 | SC-04.1 | WBS-4.1 | As an admin, I want to suspend an abusive user directly, with a reason and an optional end date, so that they lose access at once without waiting for a moderator. | FR-04.1, FR-04.4, FR-04.5 |
| US-04.2 | SC-04.1 | WBS-4.1 | As an admin, I want to find a user and change their role, so that trusted members can help with moderation and staff who leave lose their rights. | FR-04.2, FR-04.3, FR-04.5 |
| US-04.3 | SC-04.2 | WBS-4.1 | As an admin, I want platform statistics, so that the team can see how Solaris is used. | FR-04.7 |
| US-04.4 | SC-04.1, SC-04.2 | WBS-4.2 | As an admin, I want web screens for users, roles, suspensions, verification requests and statistics in one place, so that I can manage the platform from my browser. | FR-04.2, FR-04.3, FR-04.4, FR-04.5, FR-04.6, FR-04.7, FR-04.8 |

##### T-05 — Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-05.1 | SC-05.1 | WBS-5.1 | As a registered user, I want the film catalogue to contain the films, directors and actors I look for, with new releases added every night, so that the information I see is complete and current. | FR-05.1, FR-05.2, FR-05.13, FR-05.14 |
| US-05.2 | SC-05.1 | WBS-5.2 | As a registered user, I want to search and filter films, also with a typo, and see on which platforms a film is available in my country so that I can find a film and know where to watch it. | FR-05.5, FR-05.6, FR-05.7, FR-05.10, FR-05.11, FR-05.12, FR-05.15 |
| US-05.3 | SC-05.1 | WBS-5.3 | As a registered user, I want film, director and actor pages and platform icons that open a search on the platform's website in the web app so that I can explore films and start watching them from my computer. | FR-05.3, FR-05.4, FR-05.5, FR-05.6, FR-05.7, FR-05.8 |
| US-05.4 | SC-05.1 | WBS-5.4 | As a registered user, I want the same pages in the mobile app, with platform icons that open the platform's app, so that I can find a film and start it on my phone. | FR-05.3, FR-05.4, FR-05.5, FR-05.6, FR-05.7, FR-05.9 |

##### T-06 — Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-06.1 | SC-06.1 | WBS-6.1 | As a registered user, I want to be reminded on the day a film on my watchlist is released in Turkey, also when its date moves, so that I do not miss it in cinemas. | FR-06.1, FR-06.7, FR-06.8, FR-06.9 |
| US-06.2 | SC-06.1 | WBS-6.2 | As a registered user, I want a "Coming Soon" page with Turkish release dates and a genre filter in the web app so that I can plan which new films to see. | FR-06.2, FR-06.3, FR-06.4, FR-06.5, FR-06.6 |
| US-06.3 | SC-06.1 | WBS-6.3 | As a registered user, I want the "Coming Soon" screen in the mobile app so that I can check upcoming releases and add them to my watchlist on my phone. | FR-06.2, FR-06.3, FR-06.4, FR-06.5, FR-06.6 |

##### T-07 — Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-07.1 | SC-07.1 | WBS-7.1 | As a registered user, I want my favorites, shelves, lists and profile photo to be saved and shown to visitors only as my privacy settings allow, so that my cinema looks the same wherever it is opened and stays under my control. | FR-07.1–FR-07.8 |
| US-07.2 | SC-07.1 | WBS-7.2 | As a registered user, I want to arrange my cinema lobby, shelves, lists and watchlist and visit other users' cinemas in the web app, so that I can show my taste and discover the taste of others. | FR-07.1, FR-07.2, FR-07.4–FR-07.9 |
| US-07.3 | SC-07.1 | WBS-7.3 | As a registered user, I want to see and edit my lobby, shelves and lists and visit other cinemas in the mobile app, so that I can show my cinema to friends wherever I am. | FR-07.1, FR-07.2, FR-07.4, FR-07.6, FR-07.7, FR-07.8, FR-07.9 |

##### T-08 — Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-08.1 | SC-08.1 | WBS-8.1 | As a registered user, I want my logs, ratings, reviews and watchlist to be stored and my yearly statistics to be calculated, so that my film history is never lost and my ratings improve my matches and recommendations. | FR-08.1–FR-08.8 |
| US-08.2 | SC-08.1 | WBS-8.2 | As a registered user, I want to log films, write reviews, manage my watchlist and see my yearly statistics in the web app, so that I can look back on my year in films. | FR-08.1–FR-08.9 |
| US-08.3 | SC-08.1 | WBS-8.3 | As a registered user, I want to log, rate and review a film and manage my watchlist in the mobile app right after I watch it, so that I do not forget what I thought about it. | FR-08.1–FR-08.6, FR-08.9 |

##### T-09 — Taste Matching

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-09.1 | SC-09.1 | WBS-9.1 | As a registered user, I want the system to calculate how similar my film taste is to other users' taste, and to keep people I blocked or who opted out off my list, so that my match suggestions are meaningful and safe. | FR-09.1, FR-09.4, FR-09.5, FR-09.6 |
| US-09.2 | SC-09.1 | WBS-9.2 | As a registered user, I want to see my film twins with our match percentage and shared favorites, and send, withdraw and answer match requests in the web app, so that I can meet people with a similar taste. | FR-09.2, FR-09.3, FR-09.4 |
| US-09.3 | SC-09.1 | WBS-9.3 | As a registered user, I want to see my film twins and send and approve match requests in the mobile app so that I can match with people wherever I am. | FR-09.2, FR-09.3, FR-09.4 |

##### T-10 — Recommendations

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-10.1 | SC-10.1 | WBS-10.1 | As a registered user, I want recommendations based on my ratings and on users with a similar taste, and popular films until I have rated enough, so that I find films I am likely to enjoy. | FR-10.1, FR-10.2, FR-10.4 |
| US-10.2 | SC-10.1 | WBS-10.2 | As a registered user, I want a "For you" shelf and an "also liked" list on film pages in the web app so that I can choose my next film quickly. | FR-10.1, FR-10.2, FR-10.4 |
| US-10.3 | SC-10.1 | WBS-10.3 | As a registered user, I want the same recommendations in the mobile app so that I can choose a film on my phone. | FR-10.1, FR-10.2, FR-10.4 |
| US-10.4 | SC-13.1 | WBS-10.1 | As a Movie Night participant, I want candidate films that suit the whole group so that we can agree on a film quickly. | FR-10.3 |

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
| — | — | WBS-16.1 | Core DB schema: the shared tables and migrations are internal storage that every feature builds on. A user never works with the schema directly; its effects are covered by the stories of the features that use it. | — |
| — | — | WBS-16.2 | CI/CD & staging: the pipeline and the staging server are used only by the team to run the tests and check the features before release. They give no function to users; they support the maintainability and security NFRs (NFR-11, NFR-24, NFR-25, NFR-26). | — |
| — | — | WBS-16.3 | Web app shell: routing, the API client and the layout are the frame that the web screens of every feature live in. Users see them only through the feature screens, which have their own stories. | — |
| — | — | WBS-16.4 | Flutter app shell: navigation, the API client and the theme are the frame of the mobile screens of every feature. Users see them only through the feature screens, which have their own stories. | — |
| — | — | WBS-16.5 | Design system: the shared colors, typography and poster and shelf components shape how every screen looks, but they are not a user goal on their own. They are checked through the usability NFRs and the feature screens. | — |
| — | — | WBS-16.6 | WebSocket base & room contract: the real-time connection and the room API contract are internal infrastructure. Users see them only through chat, notifications, Movie Nights and Film Events, which have their own stories. | — |
| — | — | WBS-16.7 | Production deployment: putting the main branch on the production server is a release task of the team. It adds no function for users; it makes the existing features available to them. | — |
| — | — | WBS-16.8 | Mobile release builds: building and signing the Android and iOS apps is a release task of the team. It adds no function for users; the mobile features are covered by the mobile stories of each feature. | — |

##### T-17 — Testing & Integration

<!-- Owner: Ahmet Enes Çiğdem -->

T-17 and T-18 have no end user, so they have no user stories; the table shows where each of their activities is checked instead.

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| — | — | WBS-17.1 | Test-first strategy: it sets the team's testing rules, definition of done, test levels and tools. It is used by the developers, adds no behavior to the system and has no end user; it is checked through NFR-24. | — |
| — | — | WBS-17.2 | E2E tests: they check the user stories of T-01 to T-15 through their acceptance conditions. They add no new behavior, so they are covered by the stories they test. | — |
| — | — | WBS-17.3 | Integration testing: it checks that the features work together through their API contracts (NFR-25). It is a developer activity without behavior that a user can see. | — |
| — | — | WBS-17.4 | Test & demo data: seed users, ratings, diaries, rooms, Movie Nights and Film Events (D-04) are used by the tests and the demo. Their users are the team, not the users of Solaris. | — |

##### T-18 — Project Management & Documentation

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| — | — | WBS-18.1 | Project management: weekly syncs, progress tracking and report coordination organize the team's work. They are not part of the software. | — |
| — | — | WBS-18.2 | Requirement reports: the Requirements Specification and this Requirements Analysis describe the system for the course (D-06). They add no system behavior. | — |
| — | — | WBS-18.3 | Software Design Report: it documents the architecture, database and UI design for the team and the instructors (D-06). It adds no system behavior. | — |
| — | — | WBS-18.4 | Software Test Report: it collects the test plans and results of every feature (D-06). It reports on the user stories but adds none. | — |
| — | — | WBS-18.5 | API docs & README: the API documentation (generated from the backend code, NFR-25) and the setup guide are for developers who run and integrate the system, not for its end users. | — |
| — | — | WBS-18.6 | Demo & presentation prep: the demo script, rehearsal and slides prepare the course presentation. They are not part of the software. | — |

### 3.3 Use Case Diagrams

Include **one diagram for the entire system** and **additional diagrams for each major software functionality**. Show actors, system boundaries, and use cases; ensure naming agrees with Sections 2 and 3.4.

The diagrams use Mermaid flowcharts in UML use case notation: actors outside the system boundary, use cases as rounded nodes, «include» and «extend» as dashed arrows.

#### 3.3.1 Whole-System Use Case Diagram

<!-- Owner: Yavuz Selim Kara (each member sends the use cases of their own features) -->

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    U["UT-02 Registered user"]
    V["UT-03 Verified user"]
    Mod["UT-04 Moderator"]
    Adm["UT-05 Admin"]

    subgraph System["Solaris / system boundary"]
        UC01(["UC-01.1: Register and verify an account"])
        UC02(["UC-02.1: Set privacy levels"])
        UC03(["UC-03.1: Apply for a verified account"])
        UC04(["UC-04.1: Change a user's role"])
        UC05(["UC-05.1: Browse and search films"])
        UC06(["UC-06.1: Follow upcoming releases"])
        UC07(["UC-07.1: Build my cinema profile"])
        UC072(["UC-07.2: Visit another user's cinema"])
        UC08(["UC-08.1: Log and review a film"])
        UC09(["UC-09.1: Find a film twin"])
        UC10(["UC-10.1: Get film recommendations"])
        UC11(["UC-11.1: Chat in a room"])
        UC112(["UC-11.2: Create a chat room"])
        UC12(["UC-12.1: Receive a notification"])
        UC13(["UC-13.1: Plan a Movie Night"])
        UC14(["UC-14.1: Organize a Film Event"])
        UC15(["UC-15.1: Check content when it is posted"])
        UC152(["UC-15.2: Review the moderator queue"])
    end

    G["UT-06 Google Sign-In"]
    Mail["UT-07 E-mail service"]
    TMDB["UT-08 TMDB API"]

    Guest --> UC01
    Guest --> UC05
    Guest --> UC06
    Guest --> UC072
    U --> UC02
    U --> UC03
    U --> UC05
    U --> UC06
    U --> UC07
    U --> UC072
    U --> UC08
    U --> UC09
    U --> UC10
    U --> UC11
    U --> UC112
    U --> UC12
    U --> UC13
    U --> UC14
    U --> UC15
    V --> UC112
    Mod --> UC152
    Adm --> UC04
    Adm --> UC152
    UC01 --- G
    UC01 --- Mail
    UC05 --- TMDB
    UC06 --- TMDB
```

**Whole-system diagram notes:**
- Every Project Plan feature task (T-01 to T-15) has its main use case in the diagram; the names are those of Section 3.4. T-07 also shows UC-07.2, because guests can visit public cinemas; T-11 shows UC-11.2, because creating a public room is reserved for verified users; T-15 shows UC-15.2, the moderators' and admins' side of moderation. The other use cases are in Section 3.4, and the feature diagrams in Sections 3.3.2–3.3.16 show their supporting use cases.
- A guest becomes a registered user through UC-01.1 and can browse films, upcoming releases and public cinemas without an account (FR-02.4).
- A verified user is a registered user with a blue tick and can do everything a registered user can (Section 3.1). The diagram links the verified user only to the use case it adds, UC-11.2, which stands for creating public chat rooms (FR-03.6); the shared use cases are not drawn twice.
- Every text a registered user posts goes through UC-15.1; flagged content and reports reach the moderator queue (UC-15.2), which moderators and admins work on.
- Taste matching (UC-09.1) and recommendations (UC-10.1) need an account. A guest still sees a film's "also liked" list on the film page, which is part of browsing films (UC-05.1, FR-10.2).
- Google Sign-In, the e-mail service and TMDB are external systems. They take part in a use case but never start one.

#### 3.3.2 Functionality-Specific Use Case Diagram — T-01 Authentication

<!-- Owner: Emre Yazıcı -->

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    User["UT-02 Registered user"]
    Google["UT-06 Google Sign-In<br/>(external system)"]
    Mail["UT-07 E-mail service<br/>(external system)"]

    subgraph System["Authentication / system boundary"]
        UC011(["UC-01.1: Register and verify an account"])
        UC012(["UC-01.2: Log in"])
        UC013(["UC-01.3: Reset a forgotten password"])
        UC014(["UC-01.4: Stay logged in and log out"])
        UC015(["UC-01.5: Manage sign-in settings"])
        UC016(["UC-01.6: Delete my account"])
        GoogleIn(["Continue with Google"])
        Passkey(["Log in with a passkey (Could)"])
        SendMail(["Send account e-mail"])
        Limit(["Apply rate limits"])
    end

    Guest --> UC011
    Guest --> UC012
    Guest --> UC013
    User --> UC014
    User --> UC015
    User --> UC016

    GoogleIn -.->|«extend»| UC011
    GoogleIn -.->|«extend»| UC012
    Passkey -.->|«extend»| UC012
    UC011 -.->|«include»| SendMail
    UC013 -.->|«include»| SendMail
    UC011 -.->|«include»| Limit
    UC012 -.->|«include»| Limit
    UC013 -.->|«include»| Limit

    GoogleIn --- Google
    SendMail --- Mail
```

**Functionality covered:** T-01 / FR-01.1–FR-01.20 / UC-01.1–UC-01.6
**Diagram notes:** A guest registers (UC-01.1), logs in (UC-01.2) or resets a forgotten password (UC-01.3); after logging in, the guest becomes a registered user, whose session is kept and ended in UC-01.4 and whose password, username, Google link and passkeys are managed in UC-01.5. A registered user can also delete their account (UC-01.6), which removes it at once (FR-01.19). "Continue with Google" extends both registration and login, because one Google Sign-In either creates or opens an account; passkey login is an optional extension (FR-01.16, Could). Registration and password reset always send an e-mail through the e-mail service, and every public authentication step applies the rate limits of FR-02.9 (T-02).


#### 3.3.3 Functionality-Specific Use Case Diagram — T-02 Authorization & Security

<!-- Owner: Emre Yazıcı -->

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    User["UT-02 Registered user"]
    Mod["UT-04 Moderator"]

    subgraph System["Authorization & Security / system boundary"]
        UC021(["UC-02.1: Set privacy levels"])
        UC022(["UC-02.2: View another user's content"])
        UC023(["UC-02.3: Block or unblock a user"])
        UC024(["UC-02.4: Report a user or content"])
        Check(["Check access rules<br/>(role, privacy, block, suspension)"])
    end

    Queue(["Review the moderation queue<br/>(T-15)"])

    User --> UC021
    User --> UC022
    Guest --> UC022
    User --> UC023
    User --> UC024
    Mod --> UC022
    Mod --> Queue

    UC022 -.->|«include»| Check
```

**Functionality covered:** T-02 / FR-02.1–FR-02.12 / UC-02.1–UC-02.4
**Diagram notes:** A registered user sets privacy levels (UC-02.1), blocks or unblocks other users (UC-02.3) and reports users or content (UC-02.4). Whenever anyone (a guest, a user or a moderator) views another user's content (UC-02.2), the system includes the central access check, which applies roles, privacy levels, blocks and suspensions; the same check is used by every feature that shows other users' data (T-07, T-08, T-09, T-11, T-13, T-14). A submitted report becomes an item of the moderator queue (FR-02.8, FR-15.5), which belongs to Content Moderation (T-15) and is outside this boundary. The report only adds data to the queue, which is not a UML relationship between use cases, so the diagram draws no arrow between UC-02.4 and the queue. Rate limiting (FR-02.9) is shown in the T-01 diagram, where it applies.


#### 3.3.4 Functionality-Specific Use Case Diagram — T-03 Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    U["UT-02 Registered user"]
    V["UT-03 Verified user"]
    Adm["UT-05 Admin"]

    subgraph System["Verified Accounts / system boundary"]
        UC1(["UC-03.1: Apply for a verified account"])
        Status(["View application status"])
        Review(["UC-04.3: Review verification requests (T-04)"])
        UC2(["UC-03.2: Revoke a blue tick"])
        Public(["Open a public chat room (T-11)"])
    end

    U --> UC1
    U --> Status
    Adm --> Review
    Adm --> UC2
    V --> Public
```

**Functionality covered:** T-03 / FR-03.1–FR-03.6 / UC-03.1, UC-03.2
**Diagram notes:** A registered user applies (UC-03.1) and can later check the status of the application, which shows pending, approved, rejected with the admin's reason, or revoked (FR-03.2). An admin approves or rejects the application later, in the admin panel (UC-04.3, T-04); an admin never decides on their own application. This is not an «include» of UC-03.1, because another actor does it at another time. After approval the user becomes a verified user, who can open public chat rooms; the room itself belongs to T-11. The admin can later revoke the blue tick (UC-03.2), after which the user may apply again. The blue tick shown next to names (FR-03.4) is part of every screen that shows a name, not a use case of its own.

#### 3.3.5 Functionality-Specific Use Case Diagram — T-04 Admin Panel

<!-- Owner: Emre Yazıcı -->

```mermaid
flowchart LR
    Admin["UT-05 Admin"]

    subgraph System["Admin Panel (web only) / system boundary"]
        UC041(["UC-04.1: Change a user's role"])
        UC042(["UC-04.2: Suspend or unsuspend a user"])
        UC043(["UC-04.3: Review verification requests"])
        UC044(["UC-04.4: View platform statistics"])
        Find(["Find a user"])
        Audit(["Record in the user's history"])
    end

    Admin --> UC041
    Admin --> UC042
    Admin --> UC043
    Admin --> UC044

    UC041 -.->|«include»| Find
    UC042 -.->|«include»| Find
    UC041 -.->|«include»| Audit
    UC042 -.->|«include»| Audit
```

**Functionality covered:** T-04 / FR-04.1–FR-04.9 / UC-04.1–UC-04.4
**Diagram notes:** Only the Admin role can reach these use cases (FR-04.1), and only in the web application (FR-04.8). Changing a role and suspending a user both start by finding the user (FR-04.2) and are always written to the user's history (FR-04.5). Reviewing verification requests (UC-04.3) approves or rejects applications by the rules of Verified Accounts (FR-03.3); revoking a blue tick is UC-03.2 of T-03 and is drawn in the T-03 diagram. The first Admin is appointed by the operator on the server (FR-04.9), outside the apps, so it is not a use case of this diagram.


#### 3.3.6 Functionality-Specific Use Case Diagram — T-05 Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    U["UT-02 Registered user"]

    subgraph System["Film Database & Where to Watch / system boundary"]
        UC1(["UC-05.1: Browse and search films"])
        Filter(["Filter films by genre, year, director, actor"])
        Film(["View a film page"])
        Person(["View a director or actor page"])
        Where(["See where to watch"])
        Open(["Open the film on a platform"])
        Country(["Change the country"])
        Sync(["Sync the catalogue"])
    end

    TMDB["UT-08 TMDB API"]

    Guest --> UC1
    U --> UC1
    Filter -.->|«extend»| UC1
    UC1 -.->|«include»| Film
    Person -.->|«extend»| UC1
    Film -.->|«include»| Where
    Open -.->|«extend»| Where
    U --> Country
    Sync --- TMDB
    Film --- TMDB
```

**Functionality covered:** T-05 / FR-05.1–FR-05.15 / UC-05.1
**Diagram notes:** Film, director and actor pages are public, so both guests and registered users can search and browse the catalogue (UC-05.1); only a registered user can change the country, and guests always see Turkey. Filtering and opening a director or actor page are optional steps. Viewing a film page always includes its "Where to watch" section for the user's country (one icon per platform among Netflix, Prime Video, Disney+, Apple TV and HBO Max; hidden when the film is on none of them), and the user may open the film on a platform's website or app, on a search for the film. "Sync the catalogue" is done by the system every night and reads from the TMDB API, which is an external system; it is not started by a user. When the details of a film are not available, viewing its page gets them from the TMDB API (FR-05.14), within a time and a per-minute limit; a director's or actor's biography is fetched the same way. The film summaries and the popular films given to other features (FR-05.12, FR-05.15) are internal services and are not shown.

#### 3.3.7 Functionality-Specific Use Case Diagram — T-06 Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    U["UT-02 Registered user"]

    subgraph System["Upcoming Releases / system boundary"]
        UC1(["UC-06.1: Follow upcoming releases"])
        Genre(["Filter by genre"])
        Watch(["Add a film to the watchlist (T-08)"])
        Remind(["Receive a release reminder (T-12)"])
        Sync(["Sync upcoming films and Turkish release dates"])
        Clean(["Remove unused upcoming films"])
    end

    TMDB["UT-08 TMDB API"]

    Guest --> UC1
    U --> UC1
    Genre -.->|«extend»| UC1
    Watch -.->|«extend»| UC1
    U --> Remind
    Sync --- TMDB
```

**Functionality covered:** T-06 / FR-06.1–FR-06.9 / UC-06.1
**Diagram notes:** The "Coming Soon" page is public, so guests and registered users can open it (UC-06.1) and filter it by genre. Only a registered user can add a film to the watchlist, which belongs to the watch diary (T-08); this is also possible from the film page of an upcoming film. For films on the watchlist, the user receives a release reminder on the release day; the system announces each release once and the notifications feature (T-12) delivers the reminders. The upcoming films and their Turkish release dates come from the TMDB API through the daily import, which is not started by a user. "Remove unused upcoming films" (FR-06.9) also runs after the import without a user; it never removes a film that a user has on a watchlist or has otherwise used.

#### 3.3.8 Functionality-Specific Use Case Diagram — T-07 Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
flowchart LR
    U["UT-02 Registered user"]
    V["UT-02 Registered user (visitor)<br/>or UT-01 Guest"]

    subgraph System["Cinema Profile / system boundary"]
        UC1(["UC-07.1: Build my cinema profile"])
        Bio(["Edit display name and bio"])
        Fav(["Choose favorite films"])
        Photo(["Crop and upload a profile photo"])
        Lists(["Manage custom lists"])
        Filter(["Check the text with the content filter (T-15)"])
        UC2(["UC-07.2: Visit another user's cinema"])
        Shelves(["Browse the shelves"])
        Priv(["Apply privacy levels and blocks (T-02)"])
    end

    U --> UC1
    Bio -.->|«extend»| UC1
    Fav -.->|«extend»| UC1
    Photo -.->|«extend»| UC1
    Lists -.->|«extend»| UC1
    Bio -.->|«include»| Filter
    Lists -.->|«include»| Filter
    V --> UC2
    UC2 -.->|«include»| Priv
    Shelves -.->|«extend»| UC2
```

**Functionality covered:** T-07 / FR-07.1–FR-07.9 / UC-07.1, UC-07.2
**Diagram notes:** The owner builds their cinema (UC-07.1); editing the display name and bio, choosing favorites, uploading a photo and managing lists are optional steps of it. The display name, bio and list texts are always checked by the content filter of T-15, so that check is included. Any user, or a guest for a public profile, can visit another cinema (UC-07.2). Every visit, including loading the photo, applies the owner's privacy levels and blocks from T-02, so that use case is included. The shelves are built from the diary and the watchlist section shows the watchlist (T-08), so the owner does not fill them by hand. The file storage for profile photos is part of the system, so it is not an actor.

#### 3.3.9 Functionality-Specific Use Case Diagram — T-08 Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
flowchart LR
    U["UT-02 Registered user"]

    subgraph System["Watch Diary & Reviews / system boundary"]
        UC1(["UC-08.1: Log and review a film"])
        Rate(["Rate the film"])
        Review(["Write a review"])
        Filter(["Check the text with the content filter (T-15)"])
        Edit(["Edit or delete a diary entry"])
        Watch(["Manage the watchlist"])
        Diary(["Browse the diary"])
        Stats(["View yearly statistics (web)"])
    end

    U --> UC1
    Rate -.->|«extend»| UC1
    Review -.->|«extend»| UC1
    Review -.->|«include»| Filter
    U --> Edit
    U --> Watch
    U --> Diary
    U --> Stats
```

**Functionality covered:** T-08 / FR-08.1–FR-08.9 / UC-08.1
**Diagram notes:** The main use case is logging a watched film (UC-08.1). A rating and a review are optional parts of a log. Every review is checked by the content filter of T-15 before it is stored. Logging a film also removes it from the watchlist. Managing the watchlist, browsing the diary, editing an entry and viewing the yearly statistics are separate goals of the same user; the statistics screen is web only. The current rating belongs to the film, not to one entry, so deleting an entry keeps it (FR-08.4).

#### 3.3.10 Functionality-Specific Use Case Diagram — T-09 Taste Matching

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    U["UT-02 Registered user"]
    O["UT-02 Other registered user"]

    subgraph System["Taste Matching / system boundary"]
        UC1(["UC-09.1: Find a film twin"])
        Detail(["View a twin's shared favorites and unseen films"])
        Request(["Send a match request"])
        Withdraw(["Withdraw a match request"])
        Approve(["Approve or decline a match request"])
        Matches(["View my matches"])
        Message(["Send a private message (T-11)"])
    end

    U --> UC1
    Detail -.->|«extend»| UC1
    Request -.->|«extend»| UC1
    U --> Withdraw
    O --> Approve
    U --> Matches
    U --> Message
```

**Functionality covered:** T-09 / FR-09.1–FR-09.6 / UC-09.1
**Diagram notes:** The user opens the film twin list (UC-09.1). Each card already shows the match percentage and the first shared favorites; opening a twin's detail, with all shared favorites and the films the twin loved that the user has not seen, is optional, as is sending a match request, so both extend UC-09.1. The sender can withdraw a pending request. The other user approves or declines it on their Requests tab; the sender is never told about a decline. Both users then find each other under "View my matches", and private messages (T-11) are possible only after approval. The similarity scores come from the taste model inside the system, which takes a new rating into account at once and is rebuilt at most once an hour, so it is not shown as an actor. Blocked and suspended users never appear in these use cases; a user who opted out leaves other users' twin lists and cannot be sent a new request, but keeps their matches (FR-09.6).

#### 3.3.11 Functionality-Specific Use Case Diagram — T-10 Recommendations

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    U["UT-02 Registered user"]

    subgraph System["Recommendations / system boundary"]
        UC1(["UC-10.1: Get film recommendations"])
        Also(["View 'also liked' films"])
        Popular(["Show popular films"])
        Night(["Plan a Movie Night (UC-13.1)"])
        UC2(["UC-10.2: Get group recommendations"])
    end

    U --> UC1
    U --> Also
    Guest --> Also
    Popular -.->|«extend»| UC1
    U --> Night
    Night -.->|«include»| UC2
```

**Functionality covered:** T-10 / FR-10.1–FR-10.4 / UC-10.1, UC-10.2
**Diagram notes:** The user gets a personalized "For you" list (UC-10.1). Anyone, guests included, sees the "also liked" films on a film page, because they are counted from all users' ratings and show no personal data. When the user has fewer than 10 ratings or the engine is unavailable, popular films are shown instead, with the reason. Planning a Movie Night (T-13) always includes group recommendations (UC-10.2).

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

<!-- Owner: Ahmet Enes Çiğdem -->

| Project Plan task ID | Functional requirement ID(s) | Use case ID(s) | Scenario ID(s) |
|---|---|---|---|
| T-01 | FR-01.1–FR-01.20 | UC-01.1–UC-01.6 | SC-01.1–SC-01.3 |
| T-02 | FR-02.1–FR-02.12 | UC-02.1–UC-02.4 | SC-02.1–SC-02.2 |
| T-03 | FR-03.1–FR-03.6 | UC-03.1–UC-03.2 | SC-03.1 |
| T-04 | FR-04.1–FR-04.9 | UC-04.1–UC-04.4 | SC-04.1–SC-04.2 |
| T-05 | FR-05.1–FR-05.15 | UC-05.1 | SC-05.1 |
| T-06 | FR-06.1–FR-06.9 | UC-06.1 | SC-06.1 |
| T-07 | FR-07.1–FR-07.9 | UC-07.1–UC-07.2 | SC-07.1 |
| T-08 | FR-08.1–FR-08.9 | UC-08.1 | SC-08.1 |
| T-09 | FR-09.1–FR-09.6 | UC-09.1 | SC-09.1 |
| T-10 | FR-10.1–FR-10.4 | UC-10.1–UC-10.2 | SC-10.1 |
| T-11 | FR-11.1–FR-11.18 | UC-11.1–UC-11.5 | SC-11.1–SC-11.2 |
| T-12 | FR-12.1–FR-12.9 | UC-12.1–UC-12.2 | SC-12.1 |
| T-13 | FR-13.1–FR-13.17 | UC-13.1–UC-13.3 | SC-13.1 |
| T-14 | FR-14.1–FR-14.10 | UC-14.1–UC-14.2 | SC-14.1 |
| T-15 | FR-15.1–FR-15.12 | UC-15.1–UC-15.3 | SC-15.1 |
| T-16 | — | — | — |
| T-17 | — | — | — |
| T-18 | — | — | — |

Could requirements (optional scope, 2.1): FR-01.16, FR-11.18, FR-12.8, FR-13.14, FR-13.15. T-16–T-18 add no user-facing behavior; their WBS activities are mapped in the 3.2 user story tables.

#### 3.4.2 UC-01.1 — Register and verify an account (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-01.1 |
| **Use case name** | Register and verify an account |
| **Goal / Purpose** | A guest creates their own Solaris account and proves that the e-mail address is theirs, so that they can log in and build their cinema. |
| **Actor(s)** | UT-01 — Guest; UT-07 — E-mail service (secondary) |
| **Related Project Plan task(s)** | T-01 |
| **Related functional requirement(s)** | FR-01.1, FR-01.2, FR-01.3, FR-01.4, FR-01.5, FR-01.6, FR-01.8, FR-01.17, FR-02.9 |

**Pre-condition(s):**
The guest is not logged in and has access to the inbox of the e-mail address they enter.

**Main success flow:**

1. **Actor:** Opens the sign-up screen on the web or in the mobile app.
2. **System:** Shows a form for e-mail address, username and password.
3. **Actor:** Enters an e-mail address, a username and a password and submits the form.
4. **System:** Checks the rate limit, the e-mail format, the username rules (FR-01.3) and the password rules (FR-01.2); creates an unverified account; sends a verification e-mail with a link valid for 24 hours.
5. **System:** Tells the guest to open the link in the e-mail.
6. **Actor:** Opens the link (on any device).
7. **System:** Checks that the link is valid, unused and not expired, marks the e-mail address as verified and tells the user they can now log in.

**Alternative flows:**

- **A1 — Weak or invalid input (branches from step 4):**
  1. The password breaks FR-01.2, the username is malformed or reserved, or the e-mail address is malformed.
  2. The system shows the reason (with the strength estimator's suggestion for a weak password); nothing is created.
  3. The flow returns to step 3.
- **A2 — Username already taken (branches from step 4):**
  1. Another account already uses the username.
  2. The system answers "username taken" (usernames are public, so this reveals nothing private).
  3. The flow returns to step 3.
- **A3 — E-mail of an existing verified account (branches from step 4):**
  1. The e-mail address already belongs to a verified account.
  2. The system creates nothing, sends the address owner a notice ("someone tried to register with your e-mail; log in or reset your password"), and continues with step 5 as if the registration had been accepted (FR-01.6).
  3. The use case ends without a new account.
- **A4 — E-mail of a pending unverified account (branches from step 4):**
  1. An unverified account with this e-mail address exists.
  2. The system replaces the pending account with the new registration and sends a new link; the flow continues with step 5.
- **A5 — Lost or expired e-mail (branches from step 6):**
  1. The user did not receive the e-mail or the link expired.
  2. The user asks for a new link; the system answers the same way whether or not the address has an unverified account, sends a new link when it has one and makes older links invalid (FR-01.4).
  3. The flow returns to step 6.
- **A6 — Sign up with Google (branches from step 2):**
  1. The guest chooses "Continue with Google" and signs in at Google.
  2. The system verifies the Google token and creates a verified account with a generated username, or links Google to an existing verified account with the same e-mail address (FR-01.8). No verification e-mail is needed.
  3. The guest is logged in as in UC-01.2; the use case ends.

**Exception / error flows (if applicable):**

- **E1 — Too many registrations (occurs at step 4):** More than 5 registrations per hour come from the same IP address. The system answers "too many requests" with the waiting time and creates nothing; the guest can try again later.
- **E2 — Invalid, used or expired link (occurs at step 7):** The system answers "invalid or expired link" and offers to send a new one (A5). The account stays unverified.
- **E3 — Never verified (after step 5):** If the account is still unverified 7 days later, the system deletes it (FR-01.5); the e-mail address and username become free again.

**Post-condition(s):**
A verified account with the User role and default (public) privacy levels exists for the e-mail address; no session has been started yet; the verification link can no longer be used.


#### UC-01.2 — Log in (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-01.2 |
| **Use case name** | Log in |
| **Goal / Purpose** | A user with an account starts a session on a device so that they can use the features that need a login. |
| **Actor(s)** | UT-01 — Guest (who owns an account); UT-06 — Google Sign-In (secondary) |
| **Related Project Plan task(s)** | T-01 |
| **Related functional requirement(s)** | FR-01.7, FR-01.8, FR-01.9, FR-01.16, FR-01.17, FR-02.9, FR-02.10 |

**Pre-condition(s):**
The user has an account and is not logged in on this device.

**Main success flow:**

1. **Actor:** Opens the login screen.
2. **System:** Shows e-mail and password fields and the "Continue with Google" button.
3. **Actor:** Enters the e-mail address and the password and submits.
4. **System:** Checks the rate limits, verifies the password and checks that the e-mail address is verified and the account is not suspended.
5. **System:** Starts a session for this device: issues an access token (15 minutes) and a refresh token (an `HttpOnly` cookie on the web, secure storage on mobile) and opens the user's home screen.

**Alternative flows:**

- **A1 — Continue with Google (branches from step 3):**
  1. The user chooses "Continue with Google" and signs in at Google.
  2. The system verifies the Google token (signature, issuer, audience, expiry, verified e-mail) and finds the linked account, links Google to the verified account with the same e-mail, or creates a new account (FR-01.8).
  3. The flow continues with the suspension check of step 4 and then step 5.
- **A2 — Log in with a passkey (branches from step 3, Could, web only):**
  1. The user chooses "Log in with a passkey" and confirms on their device.
  2. The system verifies the passkey assertion; the flow continues with step 4 (suspension check) and step 5.

**Exception / error flows (if applicable):**

- **E1 — Wrong credentials (occurs at step 4):** The e-mail address is unknown or the password is wrong. The system answers "invalid e-mail or password" in both cases with the same timing, and the failure counts towards the per-e-mail limit; the flow returns to step 3.
- **E2 — E-mail not verified (occurs at step 4):** The password is correct but the e-mail address is not verified. The system answers "e-mail not verified" and the app offers to resend the link (UC-01.1, A5). No session is started.
- **E3 — Account suspended (occurs at step 4):** The system answers "account suspended" and the app shows the suspended screen. No session is started.
- **E4 — Too many attempts (occurs at step 4):** More than 10 logins per minute from the IP address or 5 failed logins in 15 minutes for the e-mail address. The system answers "too many requests" with the waiting time; the account is not locked.
- **E5 — Invalid Google token (occurs at A1 step 2):** The token is forged, expired, issued for another application or has an unverified e-mail. The system answers "unauthorized" and starts no session.

**Post-condition(s):**
A new session exists for this device; the client holds a valid access token and refresh token; the user's role is read from the server on every request.


#### UC-01.3 — Reset a forgotten password (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-01.3 |
| **Use case name** | Reset a forgotten password |
| **Goal / Purpose** | A user who cannot log in sets a new password through their e-mail address and makes sure that no other device stays logged in. |
| **Actor(s)** | UT-01 — Guest (who owns an account); UT-07 — E-mail service (secondary) |
| **Related Project Plan task(s)** | T-01 |
| **Related functional requirement(s)** | FR-01.2, FR-01.12, FR-01.17, FR-02.9 |

**Pre-condition(s):**
The user is not logged in on this device and can read the inbox of the e-mail address of their account.

**Main success flow:**

1. **Actor:** Chooses "Forgot password" on the login screen and enters the e-mail address.
2. **System:** Checks the rate limits; if the address has an account, sends a reset link valid for 30 minutes; answers "if this address has an account, we sent a link" in every case.
3. **Actor:** Opens the link and enters a new password.
4. **System:** Checks that the link is valid, unused and not expired and that the new password meets FR-01.2; saves the new password; ends all of the user's sessions; marks the link used.
5. **System:** Sends a "your password was changed" e-mail and asks the user to log in with the new password (UC-01.2).

**Alternative flows:**

- **A1 — Account without a password (branches from step 2):**
  1. The account was created with Google and has no password.
  2. The same flow sets its first password; the flow continues with step 3.
- **A2 — Unknown e-mail address (branches from step 2):**
  1. No account has this address.
  2. The system sends nothing but gives the same answer as in step 2; the use case ends.
- **A3 — E-mail address not verified yet (branches from step 4):**
  1. The account never opened its verification link (FR-01.4).
  2. Opening the reset link proves the address too, so the system also marks the e-mail address verified; the flow continues with step 5, and the user can now log in.
- **A4 — Suspended account (branches from step 5):**
  1. The account is suspended (FR-02.10).
  2. The password is changed as usual, but a login with it is still refused with "account suspended" until the suspension ends; the use case ends.

**Exception / error flows (if applicable):**

- **E1 — Invalid, used or expired link (occurs at step 4):** The system answers "invalid or expired link"; the password is not changed. The user can return to step 1.
- **E2 — Weak new password (occurs at step 4):** The system shows the reason; the link stays valid until it expires; the flow returns to step 3.
- **E3 — Too many requests (occurs at step 2):** More than 3 requests per hour for the address or 10 per hour from the IP address. The system gives the same answer as in step 2 but sends no e-mail.

**Post-condition(s):**
The account has the new password and a verified e-mail address; every earlier session (including lost devices) is ended; no reset link of the account can be used again; the user has been notified by e-mail.


#### UC-01.4 — Stay logged in and log out (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-01.4 |
| **Use case name** | Stay logged in and log out |
| **Goal / Purpose** | A logged-in user keeps using Solaris without logging in again, and ends one or all of their sessions when they want. |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-01 |
| **Related functional requirement(s)** | FR-01.9, FR-01.10, FR-01.11, FR-01.18, FR-01.20, FR-02.2 |

**Pre-condition(s):**
The user is logged in on the device (UC-01.2).

**Main success flow:**

1. **Actor:** Uses the app; after 15 minutes the access token expires.
2. **System:** The client presents the refresh token; the system checks that the session is alive and the account not suspended, replaces the refresh token with a new one and issues a new access token. The user notices nothing.
3. **Actor:** Later chooses "Log out".
4. **System:** Ends the session of this device, removes the tokens from the client and closes its real-time connection.

**Alternative flows:**

- **A1 — Log out of all devices (branches from step 3):**
  1. The user chooses "Log out of all devices" in the settings.
  2. The system ends every session of the user; each device is refused on its next request and its real-time connection is closed. The use case ends.
- **A2 — Mobile app restart (branches from step 1):**
  1. The user closes and reopens the mobile app.
  2. The app reads the tokens from secure storage and continues with step 2 if the access token has expired (FR-01.18).
- **A3 — Open a web-only page from the mobile app (branches from step 1):**
  1. The user opens the yearly statistics in the mobile app (FR-08.9).
  2. The app gets a single-use code from the system and opens the web page with it in the browser.
  3. The web page exchanges the code for a web session and shows the statistics; the user is logged in on the web as well (FR-01.20). If the code is used or expired, the web page asks the user to log in and then shows the statistics.

**Exception / error flows (if applicable):**

- **E1 — Refresh token reused (occurs at step 2):** A refresh token that was already replaced is presented again (for example, a stolen copy). The system ends the whole session, logs the event without the token, and the device must log in again (FR-01.10).
- **E2 — Session expired (occurs at step 2):** The refresh token was not used for 30 days, or the session is older than 90 days. The system refuses the refresh and the app shows the login screen.
- **E3 — Account suspended (occurs at step 2):** The system answers "account suspended" and the app shows the suspended screen instead of refreshing again.

**Post-condition(s):**
Either the session continues with a new pair of tokens, or the chosen sessions are ended and can no longer be used.


#### UC-01.5 — Manage sign-in settings (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-01.5 |
| **Use case name** | Manage sign-in settings |
| **Goal / Purpose** | A logged-in user changes their password or username, links or unlinks Google, or adds a passkey. |
| **Actor(s)** | UT-02 — Registered user; UT-06 — Google Sign-In (secondary) |
| **Related Project Plan task(s)** | T-01 |
| **Related functional requirement(s)** | FR-01.2, FR-01.3, FR-01.13, FR-01.14, FR-01.15, FR-01.16 |

**Pre-condition(s):**
The user is logged in.

**Main success flow:**

1. **Actor:** Opens the account settings and chooses "Change password".
2. **System:** Asks for the current password and the new password.
3. **Actor:** Enters both and submits.
4. **System:** Checks the current password and the rules of FR-01.2, saves the new password and ends all other sessions of the user; the current session stays.
5. **System:** Confirms the change.

**Alternative flows:**

- **A1 — Change username (branches from step 1):**
  1. The user enters a new username.
  2. The system checks FR-01.3 and saves it; the old username becomes free immediately. The use case ends.
- **A2 — Link or unlink Google (branches from step 1):**
  1. The user links a Google account by signing in at Google, or unlinks it.
  2. The system links the verified Google account; it refuses to link a Google account that is already linked to another user, and refuses to unlink when the account has no password (the user would be locked out). The use case ends.
- **A3 — Add a passkey (branches from step 1, Could, web only):**
  1. The user chooses "Add a passkey" and confirms on their device.
  2. The system stores the passkey; the user can now log in with it (UC-01.2, A2). The use case ends.

**Exception / error flows (if applicable):**

- **E1 — Wrong current password (occurs at step 4):** The system answers "wrong password" and changes nothing; the flow returns to step 3.
- **E2 — Too many changes (occurs at step 4 or A1):** More than 5 password changes in 15 minutes or 5 username changes per day. The system answers "too many requests" with the waiting time.

**Post-condition(s):**
The chosen setting is changed; after a password change only the current session remains.


#### UC-01.6 — Delete my account (T-01 Authentication)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-01.6 |
| **Use case name** | Delete my account |
| **Goal / Purpose** | A user leaves Solaris and removes their account and their data. |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-01 |
| **Related functional requirement(s)** | FR-01.19, FR-04.3, FR-11.7, FR-11.12, FR-13.10, FR-14.6, FR-15.8 |

**Pre-condition(s):**
The user is logged in.

**Main success flow:**

1. **Actor:** Opens the account settings and chooses "Delete account".
2. **System:** Explains that the deletion is immediate and cannot be undone, and asks for the current password.
3. **Actor:** Enters the password and confirms.
4. **System:** Checks the password, ends all of the user's sessions and closes their real-time connections.
5. **System:** Removes the account and the user's data in every area in one step (NFR-39); rooms the user owned pass to another member (FR-11.7), the user leaves their other rooms, their private conversations are closed, Movie Nights and Film Events the user created stay for the other participants, and the user leaves those they joined. The moderators' copy of reported content, the user's reports about others and the user's earlier decisions as an Admin or Moderator (FR-04.5, FR-15.8) keep the user's name, shown as deleted.
6. **System:** Shows the welcome screen with a confirmation that the account was deleted.

**Alternative flows:**

- **A1 — Account without a password (branches from step 2):**
  1. The account signs in only with Google or a passkey, so the system asks the user to type their username instead.
  2. The user types it and confirms; the flow continues with step 4.

**Exception / error flows (if applicable):**

- **E1 — Wrong password or username (occurs at step 4):** The system answers "wrong password" (or "the username does not match") and deletes nothing; the flow returns to step 3.
- **E2 — The user is an Admin (occurs at step 2):** The system explains that another Admin must remove the Admin role first (FR-04.3) and deletes nothing. The use case ends.
- **E3 — Too many attempts (occurs at step 4):** More than 5 attempts in 15 minutes. The system answers "too many requests" with the waiting time and deletes nothing.
- **E4 — An area cannot finish its part (occurs at step 5):** The system removes nothing, keeps the account and its sessions ended, and answers with an error; the user can log in again and repeat the deletion.

**Post-condition(s):**
The account no longer exists: it cannot log in, and its e-mail address and username can be registered again.


#### 3.4.3 UC-02.1 — Set privacy levels (T-02 Authorization & Security)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-02.1 |
| **Use case name** | Set privacy levels |
| **Goal / Purpose** | A user decides who can see their profile and each part of it, so that they share as much as they want. |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-02 |
| **Related functional requirement(s)** | FR-02.3, FR-02.4, FR-02.11, FR-02.12 |

**Pre-condition(s):**
The user is logged in.

**Main success flow:**

1. **Actor:** Opens the privacy settings.
2. **System:** Shows the current level (public, matches only or private) of the profile and of the diary, reviews, lists, watchlist and statistics, and the "Use my ratings for film twins" setting; a new account has every level set to public and the setting on.
3. **Actor:** Changes one or more levels and saves.
4. **System:** Saves the levels and confirms.
5. **System:** From the next request, applies the new levels wherever the content is shown (UC-02.2).

**Alternative flows:**

- **A1 — Profile stricter than a section (branches from step 3):**
  1. The user sets the profile to a stricter level than a section (for example, profile private, reviews public).
  2. The system saves both and explains that the stricter level applies to every section (FR-02.4); the flow continues with step 4.
- **A2 — Stop being shown as a film twin (branches from step 3):**
  1. The user turns off "Use my ratings for film twins" and saves.
  2. The system saves the setting. After the next recomputation (FR-09.1) the user no longer appears in other users' twin lists, match suggestions or shared favorites, and still gets their own (FR-02.12). The use case ends.

**Exception / error flows (if applicable):**

- **E1 — Saving fails (occurs at step 4):** The system shows an error and keeps the previous levels; the user can try again.

**Post-condition(s):**
The new levels are stored and are applied to every viewer on their next request.


#### UC-02.2 — View another user's content (T-02 Authorization & Security)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-02.2 |
| **Use case name** | View another user's content |
| **Goal / Purpose** | A visitor sees another user's cinema, diary, reviews, lists or statistics, while the owner's privacy levels, blocks and suspensions are respected. This is the access check that every feature showing other users' data relies on. |
| **Actor(s)** | UT-01 — Guest; UT-02 — Registered user; UT-04 — Moderator; UT-05 — Admin |
| **Related Project Plan task(s)** | T-02 (used by T-07, T-08, T-09, T-11, T-13, T-14) |
| **Related functional requirement(s)** | FR-02.1, FR-02.2, FR-02.4, FR-02.5, FR-02.6, FR-02.10 |

**Pre-condition(s):**
The owner's account exists. The viewer is either a guest or logged in.

**Main success flow:**

1. **Actor:** Opens another user's profile or a section of it (for example, the diary).
2. **System:** If the viewer is logged in, checks the login, the viewer's role and that the viewer is not suspended.
3. **System:** Checks that there is no block between the viewer and the owner and that the owner is not suspended.
4. **System:** Takes the stricter of the section's level and the profile's level and checks it against the viewer: public allows everyone, matches only allows users with a mutually approved match, private allows only the owner.
5. **System:** Shows the content.

**Alternative flows:**

- **A1 — Own content (branches from step 3):**
  1. The viewer is the owner.
  2. The system shows all of the content; the flow continues with step 5.
- **A2 — Moderator or admin (branches from step 3):**
  1. The viewer has the Moderator or Admin role.
  2. The system shows the content for moderation, whatever the privacy level or suspension; the flow continues with step 5.
- **A3 — Lists and feeds (branches from step 1):**
  1. The content is part of a list with many owners (search results, a room's messages, a feed).
  2. The system applies steps 3–4 to every owner in one check and leaves out the content of owners the viewer may not see.

**Exception / error flows (if applicable):**

- **E1 — Hidden content (occurs at step 3 or 4):** A block exists in either direction, the owner is suspended, or the level does not allow the viewer. The system answers "not found", exactly as for content that does not exist, so the viewer cannot tell that they are blocked or that the content exists (FR-02.5).
- **E2 — Invalid or expired login (occurs at step 2):** The system answers "unauthorized"; the client refreshes its token (UC-01.4) and repeats the request.
- **E3 — Viewer suspended (occurs at step 2):** The system answers "account suspended".

**Post-condition(s):**
The viewer has seen only content they are allowed to see; nothing reveals hidden content or a block.


#### UC-02.3 — Block or unblock a user (T-02 Authorization & Security)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-02.3 |
| **Use case name** | Block or unblock a user |
| **Goal / Purpose** | A user stops another user from seeing or contacting them anywhere on the platform. |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-02 |
| **Related functional requirement(s)** | FR-02.6, FR-02.7, FR-02.11 |

**Pre-condition(s):**
The user is logged in and can see the other user (on a profile, in a room or in a message).

**Main success flow:**

1. **Actor:** Chooses "Block" on the other user's profile or message.
2. **System:** Asks for confirmation and explains what blocking does.
3. **Actor:** Confirms.
4. **System:** Saves the block without notifying the blocked user.
5. **System:** From the next request, hides each user's profile, content and messages from the other and refuses private messages and match requests between them (FR-02.6); the blocked user is added to the blocker's blocked-users list.

**Alternative flows:**

- **A1 — Unblock (branches from step 1):**
  1. The user opens the blocked-users list in the settings and chooses "Unblock" for a user.
  2. The system removes the block; the normal privacy levels apply again. Earlier matches, messages or match requests are not restored automatically.
- **A2 — Already blocked (branches from step 4):**
  1. The block already exists.
  2. The system keeps the existing block and confirms; nothing else changes.

**Exception / error flows (if applicable):**

- **E1 — Blocking oneself (occurs at step 4):** The system refuses with an "invalid request" message.

**Post-condition(s):**
While the block exists, the two users cannot see or contact each other anywhere on the platform; the blocked user has not been told.


#### UC-02.4 — Report a user or content (T-02 Authorization & Security)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-02.4 |
| **Use case name** | Report a user or content |
| **Goal / Purpose** | A user tells the moderators about a user or a content item that breaks the rules, so that it can be reviewed and removed. |
| **Actor(s)** | UT-02 — Registered user; UT-04 — Moderator (receives the report, T-15) |
| **Related Project Plan task(s)** | T-02 (report), T-15 (review) |
| **Related functional requirement(s)** | FR-02.8, FR-02.11 |

**Pre-condition(s):**
The user is logged in and can see the user or content item they want to report.

**Main success flow:**

1. **Actor:** Chooses "Report" on a user, a review, a custom list, a message, a room, a Movie Night or a Film Event.
2. **System:** Shows a form with the reasons spam, harassment, hate speech, sexual content, spoiler and other, and an optional comment.
3. **Actor:** Picks a reason, optionally writes a comment and sends the report.
4. **System:** Stores the report with the reporter, the target and the reason and adds it to the moderator review queue (T-15).
5. **System:** Confirms to the user that the report was received; the reported user is not told who reported them.

**Alternative flows:**

- **A1 — Report and block (branches from step 5):**
  1. The user also wants to stop seeing the reported user.
  2. The app offers "Block this user", which continues with UC-02.3.
- **A2 — Target already reported by this user (branches from step 4):**
  1. The user has already reported this target and the moderators have not closed it yet.
  2. The system keeps the earlier report and does not count a second one; the flow continues with step 5.

**Exception / error flows (if applicable):**

- **E1 — Target no longer exists (occurs at step 4):** The content was removed or is now hidden from the reporter. The system answers "not found" and stores nothing.
- **E2 — Missing reason (occurs at step 4):** The system asks for a reason and stores nothing; the flow returns to step 3.
- **E3 — Too many reports (occurs at step 4):** More than 20 reports in an hour. The system answers "too many requests" with the waiting time and stores nothing.

**Post-condition(s):**
The report is in the moderator review queue; the reporter's identity is visible only to moderators and admins.


#### 3.4.4 UC-03.1 — Apply for a verified account (T-03 Verified Accounts)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-03.1 |
| **Use case name** | Apply for a verified account |
| **Goal / Purpose** | A film club, independent cinema, festival or critic gets the blue tick, so that users can recognize the account and it can open public chat rooms |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-03 |
| **Related functional requirement(s)** | FR-03.1, FR-03.2 |

**Pre-condition(s):**
The user is logged in and is not verified.

**Main success flow:**

1. **Actor:** Opens the verification form from the account settings on web or mobile.
2. **System:** Shows the form with the account types (film club, independent cinema, festival, critic), a description field (20 to 1000 characters) and a supporting link field (`https` only).
3. **Actor:** Fills in the form and submits it.
4. **System:** Validates the fields, saves the application as pending and shows the status "pending" in the account settings.

An admin decides on the application later, in the admin panel (UC-04.3). The user sees the decision ("approved", or "rejected" with the admin's reason when one is given) in the account settings (FR-03.2). After an approval the user gets the blue tick (FR-03.4) and can create public chat rooms (FR-03.6); after a rejection the user can apply again at once.

**Alternative flows:**

- **A1 — The user's last application was rejected (branches from step 1):**
  1. The system shows the status "rejected" above the form, with the admin's reason if there is one.
  2. The flow continues from step 2.
- **A2 — The user already has a pending application (branches from step 1):**
  1. The system shows the status of the pending application instead of the form.
  2. The flow ends.
- **A3 — The user's blue tick was revoked (branches from step 1):**
  1. The system shows the status "revoked" above the form.
  2. The flow continues from step 2.

**Exception / error flows (if applicable):**

- **E1 — Invalid input (occurs at step 4):** The account type is not one of the four, the description is shorter than 20 or longer than 1000 characters, or the link is not an `https` address with a host name of at most 500 characters. The system marks the field, saves nothing and returns to step 3.
- **E2 — A pending application already exists (occurs at step 4):** The form was sent twice, for example from two devices. The system saves nothing, says that an application is already pending and shows its status (as in A2).
- **E3 — Too many applications (occurs at step 4):** The user has already sent 3 applications today. The system saves nothing and asks the user to try again later.

**Post-condition(s):**
The application is stored as pending and appears in the admin panel's verification requests (UC-04.3). The user sees its status in the account settings.

#### UC-03.2 — Revoke a blue tick (T-03 Verified Accounts)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-03.2 |
| **Use case name** | Revoke a blue tick |
| **Goal / Purpose** | The admin removes the blue tick from an account that should no longer be verified |
| **Actor(s)** | UT-05 — Admin |
| **Related Project Plan task(s)** | T-03, T-04 |
| **Related functional requirement(s)** | FR-03.2, FR-03.5 |

**Pre-condition(s):**
The admin is logged in to the web admin panel, and the target user is verified.

**Main success flow:**

1. **Actor:** Opens the target user in the admin panel.
2. **System:** Shows the user's details, including the verified status.
3. **Actor:** Selects "Revoke blue tick" and confirms.
4. **System:** Removes the verified status and the blue tick on web and mobile.
5. **System:** Shows the updated status of the user.

**Alternative flows:**

- **A1 — The admin cancels (branches from step 3):**
  1. The admin cancels the confirmation.
  2. Nothing changes, and the flow ends.

**Exception / error flows (if applicable):**

- **E1 — The user is no longer verified (occurs at step 4):** Another admin revoked the blue tick a moment earlier. The system changes nothing, says that the user is not verified and shows the current status.

**Post-condition(s):**
The user has no blue tick and can no longer create public chat rooms; rooms that are already public stay public. The user's application status shows "revoked", and the user may apply again (UC-03.1 A3).

#### 3.4.5 UC-04.1 — Change a user's role (T-04 Admin Panel)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-04.1 |
| **Use case name** | Change a user's role |
| **Goal / Purpose** | An admin gives a user the Moderator or Admin role, or takes it away, so that the right people can moderate and administer the platform. |
| **Actor(s)** | UT-05 — Admin |
| **Related Project Plan task(s)** | T-04 |
| **Related functional requirement(s)** | FR-04.1, FR-04.2, FR-04.3, FR-04.5, FR-04.8, FR-02.1, FR-02.2 |

**Pre-condition(s):**
The admin is logged in on the web application with the Admin role.

**Main success flow:**

1. **Actor:** Opens the users page of the admin panel and searches by username or e-mail address.
2. **System:** Lists the matching users with their role, verification and suspension status and registration date.
3. **Actor:** Opens a user's page and chooses a new role (User, Moderator or Admin).
4. **System:** Asks for confirmation.
5. **Actor:** Confirms.
6. **System:** Saves the new role, records the change with the admin and the time in the user's history, and shows the updated role.

**Alternative flows:**

- **A1 — Admin cancels (branches from step 4):**
  1. The admin cancels the confirmation.
  2. Nothing changes; the flow returns to step 3.
- **A2 — No matching user (branches from step 2):**
  1. No user matches the search.
  2. The system shows an empty result; the flow returns to step 1.

**Exception / error flows (if applicable):**

- **E1 — Own role (occurs at step 6):** The admin tries to change their own role. The system refuses, so the platform always keeps at least one admin.
- **E2 — Caller is not an admin (occurs at step 1):** A user without the Admin role opens the admin panel or calls the admin API. The system refuses every admin request (FR-04.1).

**Post-condition(s):**
The user has the new role, which applies from their next request (they gain or lose moderator or admin functions without logging in again); the change is in the user's history.


#### UC-04.2 — Suspend or unsuspend a user (T-04 Admin Panel)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-04.2 |
| **Use case name** | Suspend or unsuspend a user |
| **Goal / Purpose** | An admin stops an abusive account from using Solaris at once, and gives access back when the suspension should end. |
| **Actor(s)** | UT-05 — Admin |
| **Related Project Plan task(s)** | T-04 |
| **Related functional requirement(s)** | FR-04.1, FR-04.2, FR-04.4, FR-04.5, FR-02.10 |

**Pre-condition(s):**
The admin is logged in on the web application with the Admin role; the target account exists.

**Main success flow:**

1. **Actor:** Finds the user as in UC-04.1, steps 1–2, and opens the user's page.
2. **System:** Shows the account, its current status and its history.
3. **Actor:** Chooses "Suspend", enters a reason and optionally an end date, and confirms.
4. **System:** Saves the suspension and records it with the admin and the time in the user's history.
5. **System:** From the user's next request, refuses their requests with "account suspended", closes their open real-time connections and hides their profile and content from everyone except moderators and admins.

**Alternative flows:**

- **A1 — Lift a suspension (branches from step 3):**
  1. The user is suspended and the admin chooses "Lift suspension".
  2. The system ends the suspension and records it in the history; the user can log in and use the platform again. The use case ends.
- **A2 — Suspension ends by itself (after step 5):**
  1. The suspension has an end date and that date passes.
  2. The suspension no longer applies; the user can log in again without an admin action.

**Exception / error flows (if applicable):**

- **E1 — Self-suspension (occurs at step 4):** The admin tries to suspend their own account. The system refuses.
- **E2 — Missing reason (occurs at step 4):** The reason is empty. The system asks for it and saves nothing; the flow returns to step 3.

**Post-condition(s):**
The account is suspended (or no longer suspended); the effect is immediate on every device and connection; the action is in the user's history.


#### UC-04.3 — Review verification requests (T-04 Admin Panel)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-04.3 |
| **Use case name** | Review verification requests |
| **Goal / Purpose** | An admin decides on blue tick applications and removes a blue tick that should no longer be shown. |
| **Actor(s)** | UT-05 — Admin |
| **Related Project Plan task(s)** | T-04 (screens), T-03 (verification rules) |
| **Related functional requirement(s)** | FR-03.3, FR-03.4, FR-04.1, FR-04.6, FR-04.8 |

**Pre-condition(s):**
The admin is logged in on the web application with the Admin role; at least one user has applied for a blue tick (T-03).

**Main success flow:**

1. **Actor:** Opens the verification requests page of the admin panel.
2. **System:** Lists the pending applications with the applicant and the date.
3. **Actor:** Opens an application and reads its details.
4. **Actor:** Chooses "Approve".
5. **System:** Approves the application by the rules of FR-03.3: the applicant gets the blue tick (FR-03.4), and the application leaves the pending list.

**Alternative flows:**

- **A1 — Reject (branches from step 4):**
  1. The admin chooses "Reject".
  2. The system records the rejection through T-03; no blue tick is given, and the application leaves the pending list.
- **A2 — Revoke a blue tick (branches from step 1):** The admin revokes the blue tick of a verified user as specified in UC-03.2 (T-03). The use case ends.

**Exception / error flows (if applicable):**

- **E1 — Already decided (occurs at step 5):** Another admin decided on the same application in the meantime. The system shows the current decision and changes nothing.

**Post-condition(s):**
Every application the admin handled is approved or rejected; the blue tick on profiles matches the decisions. The rules for applying and for what a verified user may do are specified with T-03 (Section 3.4.4).


#### UC-04.4 — View platform statistics (T-04 Admin Panel)

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-04.4 |
| **Use case name** | View platform statistics |
| **Goal / Purpose** | An admin sees how Solaris is used, to report to the team and to notice problems such as a rise in reports. |
| **Actor(s)** | UT-05 — Admin |
| **Related Project Plan task(s)** | T-04 |
| **Related functional requirement(s)** | FR-04.1, FR-04.7, FR-04.8 |

**Pre-condition(s):**
The admin is logged in on the web application with the Admin role.

**Main success flow:**

1. **Actor:** Opens the statistics page of the admin panel.
2. **System:** Collects the counts from the areas that own the data.
3. **System:** Shows the number of users, logged films, reviews, rooms, Movie Nights, Film Events and reports.

**Alternative flows:**

- **A1 — Empty platform (branches from step 3):**
  1. An area has no records yet.
  2. The system shows 0 for it; the other counts are shown normally.

**Exception / error flows (if applicable):**

- **E1 — A count cannot be read (occurs at step 2):** The system shows an error message for the page and logs the internal error without returning its details; the admin can reload the page.

**Post-condition(s):**
The admin has seen the current counts; no data has changed.


#### 3.4.6 UC-05.1 — Browse and search films (T-05 Film Database & Where to Watch)

<!-- Owner: Mehmet Akif Dündar -->

| Field | Description |
|---|---|
| **Use case ID** | UC-05.1 |
| **Use case name** | Browse and search films |
| **Goal / Purpose** | The user finds a film by searching and filtering the catalogue, reads about it and its people, and learns where it can be watched in their country, so that they can start watching it |
| **Actor(s)** | UT-02 — Registered user (primary); UT-01 — Guest (browsing only); UT-08 — TMDB API (secondary, through the nightly sync and when a film's details are fetched) |
| **Related Project Plan task(s)** | T-05; uses T-01 (the logged-in user's country setting) |
| **Related functional requirement(s)** | FR-05.1, FR-05.2, FR-05.3, FR-05.4, FR-05.5, FR-05.6, FR-05.7, FR-05.8, FR-05.9, FR-05.10, FR-05.11, FR-05.13, FR-05.14 |

**Pre-condition(s):**
The film catalogue is available (FR-05.13). Film, director and actor pages are public, so the user does not need to be logged in; a logged-in user's country comes from their settings (Turkey by default), and a guest always gets Turkey.

**Main success flow:**

1. **Actor:** Enters a film title or a person's name into the search.
2. **System:** Lists the matching films (poster, title, year), best match first, also for a part of the title or a small typo, and the matching people.
3. **Actor:** Optionally selects filters (genres, release year or year range, director, actor).
4. **System:** Shows only the films that match the search and all selected filters, 20 per page.
5. **Actor:** Selects a film.
6. **System:** Shows the film page: poster, title, original title, release year, runtime, genres, overview, director(s) and main cast, with the TMDB attribution. If the film's details are not stored, the system first gets them from TMDB and keeps them (FR-05.14).
7. **System:** Shows the "Where to watch" section for the user's country: one icon for each of the five platforms (FR-05.7) on which the film is available, and the JustWatch attribution.
8. **Actor:** Selects a platform's icon.
9. **System:** On the web, opens the platform's website on a search for the film's title in a new tab; in the mobile app, opens the same search in the platform's app.

**Alternative flows:**

- **A1 — The user opens a director or actor page (branches from step 2 or step 6):**
  1. The user selects a person in the search results or in the film's credits.
  2. The system shows the person page: photo, short biography, dates and the filmography grouped by role, newest first. The first time the page is opened, the biography and dates are fetched from TMDB; until then, or when TMDB does not answer, the page shows the photo and the filmography without them.
  3. The user selects a film in the filmography, and the flow continues at step 6.
- **A2 — No match (branches from step 2 or step 4):**
  1. No film or person matches the search and the filters.
  2. The system shows an empty result with a message and keeps the search and the filters, so the user can change them.
  3. The flow returns to step 1 or step 3.
- **A3 — The film is on none of the five platforms in the country (branches from step 7):**
  1. The film has no provider data in the user's country, or only providers other than the five.
  2. The system does not show the "Where to watch" section.
  3. The flow ends with the film page shown.
- **A4 — The user changes the country (branches from step 7):**
  1. The user opens the settings and selects another country.
  2. The system saves the country for the user and shows the platforms of the new country on every film page, on web and mobile.
  3. The flow returns to step 7. A guest who tries to change the country is asked to log in first.
- **A5 — The platform's app is not installed or does not support the search (branches from step 9, mobile only):**
  1. The platform's app cannot be opened on the search.
  2. The system opens the platform's website on a search for the film instead.
  3. The flow ends.

**Exception / error flows (if applicable):**

- **E1 — The details cannot be loaded (occurs at step 6 or A1.2):** TMDB is unavailable, does not answer within 5 seconds, or more than 30 films were already fetched in the last minute (all users together). Search, the filters and the pages of films whose details are stored work as usual (NFR-21). For the selected film, the system shows its title, year, poster and genres with a notice that the details cannot be loaded right now, without an error; opening the page later tries again. New releases are added by the next successful nightly sync.
- **E2 — Unknown film or person (occurs at step 6 or A1.2):** The requested film or person is not in the catalogue (for example, an old link). The system shows a "not found" page with a link back to the search.
- **E3 — Invalid search or filter (occurs at step 1 or step 3):** The search text is longer than 100 characters, more than 10 genres are selected, a year is out of range or the page is beyond the last one. The system refuses the request with a validation message and keeps the previous result.

**Post-condition(s):**
The user has seen the film's details and the platforms where it is available in their country, and, if they selected a platform, the platform's website or app is open on a search for the film. The catalogue data is not changed by the user; the details fetched for the film are kept for later visitors (FR-05.14).

#### 3.4.7 UC-06.1 — Follow upcoming releases (T-06 Upcoming Releases)

<!-- Owner: Mehmet Akif Dündar -->

| Field | Description |
|---|---|
| **Use case ID** | UC-06.1 |
| **Use case name** | Follow upcoming releases |
| **Goal / Purpose** | The user sees which films are coming soon in Turkey, keeps the ones they want on their watchlist and is reminded when they are released, so that they do not miss them |
| **Actor(s)** | UT-02 — Registered user (primary); UT-01 — Guest (viewing the page only); UT-08 — TMDB API (secondary, through the daily import) |
| **Related Project Plan task(s)** | T-06; uses T-05 (film data), T-08 (watchlist), T-12 (notifications) |
| **Related functional requirement(s)** | FR-06.1, FR-06.2, FR-06.3, FR-06.4, FR-06.5, FR-06.6, FR-06.7, FR-06.8, FR-06.9 |

**Pre-condition(s):**
The upcoming films and their Turkish release dates have been imported by the daily import (FR-06.1). The "Coming Soon" page is public; adding to the watchlist and receiving reminders (steps 5–8) need a logged-in user.

**Main success flow:**

1. **Actor:** Opens the "Coming Soon" page (from the menu, or with "See all" on the Coming Soon shelf of Home).
2. **System:** Lists the films of the latest import whose release date has not passed, nearest first and grouped by month, each with its poster, title, genres and its Turkish release date.
3. **Actor:** Selects a genre.
4. **System:** Shows only the upcoming films of that genre.
5. **Actor:** Adds a film to the watchlist with its bookmark.
6. **System:** Saves the film in the user's watchlist (T-08), marks it as added and confirms that the user will be reminded on the release day; the user can undo it.
7. **System:** On the film's release day, the system announces the release once.
8. **System:** The user receives a release reminder as an in-app notification (T-12), which links to the film page.

**Alternative flows:**

- **A1 — No Turkish release date (branches from step 2):**
  1. A film has no Turkish release date in TMDB.
  2. The system shows the film's primary release date labelled as a worldwide date, and uses this date for ordering and for the reminder.
  3. The flow continues at step 3.
- **A2 — The release date changes (branches between step 6 and step 7):**
  1. The daily import receives a new release date for the film from TMDB, also when the film has left the list.
  2. The system updates the date on the "Coming Soon" page and announces the release on the new date instead.
  3. The flow continues at step 7.
- **A3 — The film is already on the watchlist (branches from step 5):**
  1. The film was added before, for example from its film page.
  2. The system shows it as already added and does not add it again.
  3. The flow continues at step 7.
- **A4 — No upcoming film in the genre (branches from step 4):**
  1. No upcoming film has the selected genre.
  2. The system shows an empty list with a message, and the user can select another genre.
  3. The flow returns to step 3.
- **A5 — A guest tries to add a film (branches from step 5):**
  1. The actor is not logged in.
  2. The system asks the actor to log in or sign up (T-01); after logging in, the actor returns to the "Coming Soon" page.
  3. The flow returns to step 5.
- **A6 — The user opens the film first (branches from step 2):**
  1. The user selects a film on the page.
  2. The system shows its film page with a banner stating the release date in Turkey; overview, cast and "Where to watch" are shown when TMDB has them.
  3. The user adds the film to the watchlist there, and the flow continues at step 6.

**Exception / error flows (if applicable):**

- **E1 — TMDB is unavailable during the import (occurs before step 1):** The import run is recorded as failed, and the page keeps showing the list of the last successful import. Releases are still announced from the stored release dates.
- **E2 — The release check runs twice on the same day (occurs at step 7):** The system finds that the film's release was already announced and does not announce it again (FR-06.8).
- **E3 — The announcement is lost (occurs between step 7 and step 8):** If the API stops right after the release was recorded, the reminder for that film is not sent again. This is a known gap until the reminders are delivered through a stored queue (`docs/security.md`, SEC-CAT-05).

**Post-condition(s):**
The film is on the user's watchlist, and on its release day the user has received exactly one release reminder for it. Once the release date has passed, the film is no longer listed on the "Coming Soon" page.

#### 3.4.8 UC-07.1 — Build my cinema profile (T-07 Cinema Profile)

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-07.1 |
| **Use case name** | Build my cinema profile |
| **Goal / Purpose** | The user sets up their profile as their own cinema, so that visitors see their taste at a glance |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-07 |
| **Related functional requirement(s)** | FR-07.1, FR-07.2, FR-07.3, FR-07.4, FR-07.6, FR-07.7, FR-07.9 |

**Pre-condition(s):**
The user is logged in and is not suspended.

**Main success flow:**

1. **Actor:** Opens their own cinema and selects "Edit cinema".
2. **System:** Shows the current profile photo, display name, bio and the four favorite slots in place.
3. **Actor:** Changes the display name and the bio and saves them.
4. **System:** Checks that the display name has 1–50 characters and the bio at most 300 characters, checks both texts with the content filter (FR-15.1), saves them and shows them in the lobby (FR-07.3).
5. **Actor:** Chooses a new profile photo and crops it to a square.
6. **System:** The app compresses the cropped photo (NFR-16). The system checks its real type, size and dimensions, removes its metadata, stores it and shows it in the lobby (FR-07.4).
7. **Actor:** Searches for a film, puts it into a free favorite slot and drags the favorites into a new order.
8. **System:** Saves the favorites in the chosen order and shows their posters on the lobby wall.
9. **Actor:** Creates a custom list with a title and a description and adds films to it.
10. **System:** Checks the texts with the content filter (FR-15.1), saves the list and shows it among the profile's lists.
11. **System:** Shows the updated lobby with the shelves of watched films built from the diary.

**Alternative flows:**

- **A1 — All four favorite slots are full (branches from step 7):**
  1. The system asks the actor which favorite the new film replaces.
  2. The actor chooses one, and the flow returns to step 8.
- **A2 — The actor removes the photo (branches from step 5):**
  1. The actor selects "Remove photo".
  2. The system deletes the stored photo and shows the default image. The flow continues at step 7.
- **A3 — The diary is empty (branches from step 11):**
  1. The actor has not logged any film yet.
  2. The system shows empty shelves with a link to log a film (UC-08.1). The flow ends.
- **A4 — The actor keeps the name and bio (branches from step 3):**
  1. The actor does not change the display name or the bio. The flow continues at step 5.

**Exception / error flows (if applicable):**

- **E1 — Invalid photo (occurs at step 6):** The file is not a JPEG, PNG or WebP image, is animated, is larger than 5 MB or is more than 4096 pixels on a side. The system refuses it with the reason and keeps the previous photo.
- **E2 — Text blocked by the content filter (occurs at step 4 or 10):** The system shows the reason and saves nothing. The actor can change the text and save again.
- **E3 — Storage unavailable or upload failed (occurs at step 6):** The app shows "Couldn't save" and keeps the cropped photo, so the actor can try again. The previous photo is kept.
- **E4 — Display name or bio too long or empty (occurs at step 4):** The display name is empty or longer than 50 characters, or the bio is longer than 300 characters. The system refuses the change with the reason and keeps the previous texts.
- **E5 — Too many changes (occurs at any System step):** The actor exceeded the limit on profile changes or photo uploads (Section 2.2, rate limits). The system answers "too many attempts" with the waiting time and saves nothing.

**Post-condition(s):**
The profile shows the new display name and bio, the new photo, the favorites in the chosen order and the new list, and visitors see them as the actor's privacy levels allow.

#### UC-07.2 — Visit another user's cinema (T-07 Cinema Profile)

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-07.2 |
| **Use case name** | Visit another user's cinema |
| **Goal / Purpose** | The visitor explores another user's taste through their lobby, shelves, lists and watchlist |
| **Actor(s)** | UT-02 — Registered user (visitor); UT-01 — Guest (public profiles only) |
| **Related Project Plan task(s)** | T-07 (privacy rules from T-02) |
| **Related functional requirement(s)** | FR-07.1, FR-07.5, FR-07.6, FR-07.8, FR-07.9, FR-02.4, FR-02.5, FR-02.6 |

**Pre-condition(s):**
The owner's account exists.

**Main success flow:**

1. **Actor:** Opens another user's cinema from search, a review, a chat room or the match list.
2. **System:** Checks the owner's profile privacy level, blocks in both directions and the owner's suspension.
3. **System:** Shows the lobby with the owner's photo, name, bio and favorite posters.
4. **Actor:** Opens the shelves and sorts them by rating.
5. **System:** Shows the watched films in the chosen order. Sections that the actor may not see are not shown.
6. **Actor:** Opens a custom list or the watchlist.
7. **System:** Shows the films of the list or the watchlist.

**Alternative flows:**

- **A1 — The visitor is a guest (branches from step 2):**
  1. The system shows only the sections whose level is public.
  2. Actions that need an account (match request, report, adding a film to a watchlist) ask the guest to log in. The flow continues at step 3.
- **A2 — The visitor is a match (branches from step 2):**
  1. The system also shows the sections whose level is "matches only". The flow continues at step 3.

**Exception / error flows (if applicable):**

- **E1 — The profile is hidden (occurs at step 2):** The profile is private, one of the users blocked the other, or the owner is suspended. The system answers "not found" (FR-02.5), the same answer as for a username that does not exist, and the flow ends.

**Post-condition(s):**
The visitor has seen only the content the owner's privacy levels allow, and nothing about the visit is changed in the owner's cinema.

#### 3.4.9 UC-08.1 — Log and review a film (T-08 Watch Diary & Reviews)

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-08.1 |
| **Use case name** | Log and review a film |
| **Goal / Purpose** | The user records that they watched a film, with a rating and a review, so that their diary, shelves, statistics, matches and recommendations stay up to date |
| **Actor(s)** | UT-02 — Registered user |
| **Related Project Plan task(s)** | T-08 |
| **Related functional requirement(s)** | FR-08.1, FR-08.2, FR-08.3, FR-08.4, FR-08.6, FR-08.9 |

**Pre-condition(s):**
The user is logged in and is not suspended, and the film exists in the film database (T-05).

**Main success flow:**

1. **Actor:** Opens the film page and selects "Log".
2. **System:** Shows the log sheet with today's date, the rating stars, "Add a review", and the "rewatch" mark.
3. **Actor:** Sets the watch date, gives a rating, writes a review, marks it as a spoiler and saves.
4. **System:** Checks the date, the rating and the review length, and checks the review with the content filter (FR-15.1).
5. **System:** Saves the diary entry, sets the actor's current rating of the film, stores the review and removes the film from the actor's watchlist if it was there.
6. **System:** Confirms the log ("Logged. Removed from your watchlist."), shows the entry at the top of the diary and adds the film to the shelves. The review appears on the film page behind a spoiler warning, as the actor's privacy levels allow.

**Alternative flows:**

- **A1 — Log without a rating or review (branches from step 3):**
  1. The actor saves only the watch date.
  2. The system saves the entry without a rating or review. The flow continues at step 5.
- **A2 — The film was logged before (branches from step 2):**
  1. The system turns the "rewatch" mark on and shows the current rating.
  2. A new entry is saved at step 5, and the new rating replaces the current rating (FR-08.2). The flow continues at step 3.
- **A3 — The actor edits or deletes an entry later (branches from step 6):**
  1. The actor opens the entry from the diary and changes or deletes it.
  2. The system saves the change and updates the shelves and statistics; a deleted entry takes its review with it, and the film's current rating stays (FR-08.4). The flow ends.

**Exception / error flows (if applicable):**

- **E1 — Invalid date or rating (occurs at step 4):** The date is after today or the rating is not a valid half-star value. The system refuses the log with the reason and keeps the sheet filled in. The date picker does not offer future days.
- **E2 — Review blocked by the content filter (occurs at step 4):** The system shows the reason and saves nothing. The actor can change the review and save again. In flag-only mode (FR-15.2) the review is saved and added to the moderator queue instead.
- **E3 — Connection lost (occurs at step 5):** The app shows "Couldn't save. Your log is still here." and keeps the sheet content, so the actor can try again.
- **E4 — Too many changes (occurs at step 4):** The actor exceeded the limit on diary changes (Section 2.2, rate limits). The system answers "too many attempts" with the waiting time and saves nothing.

**Post-condition(s):**
The diary has the new entry, the actor's current rating of the film is the new rating, the film is not on the watchlist, and the statistics of that year include the film.

#### 3.4.10 UC-09.1 — Find a film twin (T-09 Taste Matching)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-09.1 |
| **Use case name** | Find a film twin |
| **Goal / Purpose** | The user finds people with a similar film taste and becomes a match with one of them, so that they can talk about films |
| **Actor(s)** | UT-02 — Registered user (primary); UT-02 — Other registered user (secondary) |
| **Related Project Plan task(s)** | T-09 |
| **Related functional requirement(s)** | FR-09.1, FR-09.2, FR-09.3, FR-09.4, FR-09.5, FR-09.6 |

**Pre-condition(s):**
The user is logged in and has rated at least 10 films, and the taste model has taken the user's ratings into account.

**Main success flow:**

1. **Actor:** Opens the "Find your film twin" screen.
2. **System:** Lists at most 20 users with the highest similarity scores, best first. Each card shows the user's name with a blue tick if they are verified, the score as a whole percentage, the posters of up to 3 shared favorite films, the number of shared favorites and where the two users stand ("Send request", "Request sent", "Accept / Decline" or "Matched"). Users under 1 %, users blocked by or blocking the actor, users who turned off "Use my ratings for film twins" and suspended users are not listed.
3. **Actor:** Selects a suggested user.
4. **System:** Shows the match percentage, all shared favorite films and the films the suggested user rated highly that the actor has not watched. These films follow the suggested user's diary privacy level.
5. **Actor:** Sends a match request.
6. **System:** Saves the request as pending, shows "Request sent" on the card and in the detail, and notifies the other user.
7. **Other user:** Opens the Requests tab and accepts the request.
8. **System:** Creates the match, shows "You're matched" to the accepting user, lists each user in the other's matches and allows private messages between them.

**Alternative flows:**

- **A1 — Not enough ratings (branches from step 2):**
  1. The actor has rated fewer than 10 films.
  2. The system shows "Rate {n} more films to find your film twins" instead of the list.
  3. The flow ends.
- **A2 — The other user declines (branches from step 7):**
  1. The other user selects "Decline" and confirms; the system says that the sender will not be told.
  2. No match is created, and private messages stay disabled. The actor keeps seeing "Request sent" and may send a new request only after 30 days.
  3. The flow ends.
- **A3 — The users are already matched (branches from step 4):**
  1. The system shows "Matched" and a "Message" action instead of "Send request".
  2. The flow continues in the chat feature (T-11).
- **A4 — The other user had already sent a request to the actor (branches from step 5):**
  1. The system creates the match at once, without a second approval, and shows "You're matched".
  2. The flow continues from step 8.
- **A5 — The actor withdraws the request (branches from step 6):**
  1. The actor selects "Request sent", then "Withdraw", and confirms; the system says that the other user will not be told.
  2. The system deletes the request. The actor may send a new one at once, and the flow ends.
- **A6 — The suggested user's diary is private (branches from step 4):**
  1. The system shows the match percentage and a note that the user's films are not shown, instead of the film lists.
  2. The flow continues from step 5.

**Exception / error flows (if applicable):**

- **E1 — The other user blocks the actor (occurs at step 7):** No match is created, the pending request is no longer shown to either user, and each user disappears from the other's list.
- **E2 — The suggested user is no longer available (occurs at step 4 or 5):** The user left the actor's twin list, was blocked, opted out or was suspended. The system answers as if the user did not exist, stores nothing and offers a way back to the list.
- **E3 — Too many requests (occurs at step 6):** The actor has already sent 30 match requests today. The system stores nothing and asks the actor to try again later.
- **E4 — The request was already sent (occurs at step 6):** The actor sent the same request from another device. The system stores nothing new, says that the request is already sent and shows "Request sent".

**Post-condition(s):**
The two users are a match and can send private messages to each other.

#### 3.4.11 UC-10.1 — Get film recommendations (T-10 Recommendations)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-10.1 |
| **Use case name** | Get film recommendations |
| **Goal / Purpose** | The user discovers films they are likely to enjoy |
| **Actor(s)** | UT-02 — Registered user; UT-01 — Guest (alternative flow A2 only) |
| **Related Project Plan task(s)** | T-10 |
| **Related functional requirement(s)** | FR-10.1, FR-10.2, FR-10.4 |

**Pre-condition(s):**
The user is logged in.

**Main success flow:**

1. **Actor:** Opens the "For you" shelf on web or mobile.
2. **System:** Finds films the actor has neither rated nor logged in the diary and that at least 3 users have rated, and ranks them by the actor's predicted rating.
3. **System:** Shows at most 20 films as a shelf of posters.
4. **Actor:** Opens one of the films.
5. **System:** Shows the film page with a "People who liked this also liked" list.
6. **Actor:** Adds a film to the watchlist or opens another recommended film.

**Alternative flows:**

- **A1 — Too few ratings (branches from step 2):**
  1. The actor has fewer than 10 ratings.
  2. The system selects popular films instead and asks the actor to rate more films.
  3. The flow returns to step 3.
- **A2 — Starting from a film page (branches from step 1):**
  1. The actor, logged in or a guest, opens any film page.
  2. The system shows the "People who liked this also liked" list: the films most often rated 4 or higher by the users who rated this film 4 or higher. When fewer than 3 such users liked any other film, the list is not shown.
  3. The flow continues from step 6; a guest is asked to log in before adding a film to the watchlist.

**Exception / error flows (if applicable):**

- **E1 — The recommendation engine is unavailable (occurs at step 2):** The system shows popular films instead, without an error message, and the flow continues from step 3.

**Post-condition(s):**
The actor sees a list of recommended films and can open them or add them to the watchlist.

#### UC-10.2 — Get group recommendations (T-10 Recommendations)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-10.2 |
| **Use case name** | Get group recommendations |
| **Goal / Purpose** | The participants of a Movie Night get candidate films that suit the whole group |
| **Actor(s)** | UT-02 — Registered user (the Movie Night creator, or a participant who joins or leaves); the system starts this use case inside UC-13.1 |
| **Related Project Plan task(s)** | T-10, T-13 |
| **Related functional requirement(s)** | FR-10.3, FR-10.4, FR-13.4 |

**Pre-condition(s):**
A Movie Night is being created (UC-13.1, step 4), or a participant has just joined or left it (UC-13.1, step 7).

**Main success flow:**

1. **Actor:** Creates the Movie Night, joins it or leaves it (UC-13.1).
2. **System:** Predicts the rating of each participant who has at least 10 ratings, for films that none of the participants has rated or logged in the diary and that are not already candidates of the night.
3. **System:** Ranks the films by the mean of these predicted ratings; a film predicted below 2.5 for any of these participants ranks after every film that suits them all.
4. **System:** Removes the suggestions that nobody has voted on yet, then adds the best-ranked films as suggestions, skipping films already on the list, until the list holds 5 suggestions in all (suggestions with votes count) or 10 candidates. Suggestions with votes and films added by participants stay (FR-13.4).
5. **System:** Shows the updated candidate list; voting continues in UC-13.2.

**Alternative flows:**

- **A1 — The participants have too few ratings (branches from step 2):**
  1. No participant has 10 ratings, or the recommendation engine is unavailable.
  2. The system ranks popular films instead (NFR-22).
  3. The flow continues from step 4.

**Post-condition(s):**
The candidate list holds up to 5 suggestions for the current participants and the films the participants added, at most 10 candidates in all.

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

<!-- Owner: Emre Yazıcı (mapping table; the rows come from each screen's owner) -->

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

The screens come from the design hand-off (`design/`, WBS-16.5, #56), which draws every screen of the web and mobile apps with a frozen screen ID (`M-` mobile, `W-` web) and maps each screen to its requirements in `design/screen-map.md`. The images show the dark theme of the shared design system (NFR-17).

| Screen ID | Screen name | User story ID(s) | Project Plan component(s) | Related requirement or use case ID(s) |
|---|---|---|---|---|
| UI-01 | Log in (`M-AUTH-04`, mobile) | US-01.3, US-01.6, US-02.3 | T-01 Authentication — WBS-1.3 Auth mobile, WBS-1.1 Auth backend | FR-01.4, FR-01.7, FR-01.8, FR-01.12, FR-01.17, FR-01.18, FR-02.9, UC-01.2, UC-01.3 |
| UI-02 | Privacy settings (`W-PRIVACY-01`, web) | US-02.1, US-02.4, US-02.6 | T-02 Authorization & Security — WBS-2.2 Authorization web, WBS-2.1 Authorization backend | FR-02.3, FR-02.4, FR-02.11, FR-02.12, UC-02.1, UC-02.2 |
| UI-03 | Admin user page (`W-ADMIN-03`, web) | US-04.1, US-04.2, US-04.4 | T-04 Admin Panel — WBS-4.2 Admin web, WBS-4.1 Admin backend | FR-04.1–FR-04.6, FR-02.10, UC-04.1, UC-04.2 |
| UI-04 | Film page (`M-FILM-01`, mobile, with its upcoming state) | US-05.2, US-05.3, US-05.4, US-06.3 | T-05 Film Database & Where to Watch — WBS-5.4 Film mobile, WBS-5.2 Film API, WBS-5.1 TMDB import & sync | FR-05.3, FR-05.4, FR-05.7, FR-05.9–FR-05.11, FR-05.14, FR-06.3, FR-06.6, FR-06.7, UC-05.1 |
| UI-05 | My cinema (`W-PROFILE-05`, web) | US-07.1, US-07.2 | T-07 Cinema Profile — WBS-7.2 Profile web, WBS-7.1 Profile backend | FR-07.1–FR-07.7, FR-07.9, FR-08.5, FR-08.8, UC-07.1 |
| UI-06 | Log sheet (`M-DIARY-01`, mobile) | US-08.1, US-08.3 | T-08 Watch Diary & Reviews — WBS-8.3 Diary mobile, WBS-8.1 Diary backend | FR-08.1–FR-08.3, FR-08.6, FR-08.9, UC-08.1 |
| UI-07 | Film twins (`M-TWINS-02`, mobile) | US-09.2, US-09.3, US-03.3 | T-09 Taste Matching — WBS-9.3 Matching mobile, WBS-9.1 Matching engine | FR-09.1–FR-09.6, FR-03.4, UC-09.1 |
| UI-08 | Chat room (`M-CHAT-10`, mobile) and notification center (`M-NOTIF-01`, mobile) | US-11.3, US-11.4, US-11.5, US-11.8, US-11.9, US-12.3, US-12.4 | T-11 Chat Rooms & Private Messages — WBS-11.3 Chat mobile, WBS-11.1 Chat backend, WBS-16.6 WebSocket base; T-12 Notifications — WBS-12.3 Notifications mobile, WBS-12.1 Notifications backend | FR-11.4, FR-11.9–FR-11.11, FR-11.15, FR-12.4, FR-12.7, FR-02.8, FR-03.4, UC-11.1, UC-11.4, UC-12.2 |
| UI-09 | Swipe voting (`M-NIGHT-04`, mobile) | US-13.4, US-13.7 | T-13 Movie Nights — WBS-13.3 Movie Night mobile, WBS-13.1 Movie Night backend | FR-13.5, FR-13.6, FR-13.7, FR-13.13, FR-13.17, UC-13.2 |
| UI-10 | Moderator queue (`W-MOD-01`, web) | US-15.2, US-15.3, US-15.5 | T-15 Content Moderation — WBS-15.2 Moderation web, WBS-15.1 Moderation backend | FR-15.5, FR-15.6, FR-15.7, FR-15.8, FR-15.10, FR-15.11, UC-15.2 |

### 4.1 UI-01 — Log in

<!-- Owner: Emre Yazıcı -->

![Mobile log-in screen with "Continue with Google", e-mail and password fields, a "Forgot password?" link and a "Log in" button](images/requirements-analysis/ui-01-log-in.png)

**Who uses it:** a guest (UT-01) with an account, on the mobile app; the web app has the same screen (`W-AUTH-02`). The user reaches it from the welcome screen, from "Already have an account? Log in" on the sign-up screen, after verifying the e-mail address, and whenever a session has ended (an expired session, a password reset or "log out of all devices" elsewhere).

**Elements and interactions:**

- **Continue with Google** starts Google Sign-In (UT-06). The app sends the Google ID token to the API, which links it to the account with the same verified e-mail address or creates a new account (FR-01.8). A new Google account continues to "Choose your username" (`M-AUTH-06`).
- **E-mail** and **Password** fields use the e-mail keyboard and the platform's autofill hints; the eye icon shows or hides the password.
- **Forgot password?** opens the reset flow (`M-AUTH-07`, UC-01.3, FR-01.12).
- **Log in** sends the e-mail and password (UC-01.2, FR-01.7). On success the app stores the tokens in the device's secure storage (FR-01.18) and opens Home; on the next app start it opens Home without this screen.
- **New here? Create account** opens the sign-up screen (`M-AUTH-02`, UC-01.1).

**Feedback and error states** (state frames of `M-AUTH-04` in the design): "wrong e-mail or password", one message for both cases so that the screen does not reveal which e-mail addresses have an account (FR-01.7, NFR-04); "e-mail not verified" with a button to resend the link (FR-01.4); "too many attempts" with the waiting time (FR-02.9); "account suspended" opens its own screen (`M-AUTH-08`, FR-02.10); a loading state while logging in, a network error and "your session has ended" when the user was logged out elsewhere (FR-01.11).

**Linked stories and components:** the screen is the mobile part of T-01 (WBS-1.3) on the authentication backend (WBS-1.1). It serves US-01.3 (stay logged in on my devices), US-01.6 (the same screens in the app, tokens in secure storage) and US-02.3 (repeated login attempts are slowed down).

### 4.2 UI-02 — Privacy settings

<!-- Owner: Emre Yazıcı -->

![Web privacy settings page with a three-way control for the whole profile and for the diary, reviews, lists, watchlist and statistics, and an explanation of each level](images/requirements-analysis/ui-02-privacy-settings.png)

**Who uses it:** a registered user (UT-02), from Settings → Privacy on the web; the mobile app has the same screen (`M-PRIVACY-01`). The settings menu on the left also leads to Account, Blocked users (FR-02.7), Verified account (T-03), Region (FR-05.10) and About.

**Elements and interactions:**

- **Whole profile — My cinema:** a three-way control (Public, Matches only, Private) for the whole cinema (FR-02.3).
- **Sections:** the same control for the other five sections of FR-02.3: Diary (entries, watched shelves and individual ratings), Reviews, Lists, Watchlist and Statistics. With the whole profile, these are the six privacy levels of FR-02.3. Each control is a radio group, and the chosen level carries a check mark, so the choice does not depend on colour alone (NFR-19). A change is saved at once, with a "saving" and a "save failed" state.
- **"The stricter level wins"** explains FR-02.4: a section is never more visible than the whole profile. The text also says that ratings still help to find film twins but nobody sees them; the switch "Use my ratings for film twins" (FR-02.12) is added to this screen in the next design export (open question 25 of the design hand-off).
- **What each level means** (right column on desktop) explains Public, Matches only and Private, and that hidden sections simply do not appear and a hidden cinema shows "not found" (FR-02.5).
- **Preview my cinema as** (`M-PRIVACY-02`) is drawn in the design but is not part of the first version: no requirement asks for it, and the profile API cannot show a cinema as another viewer sees it.
- **Log out** at the bottom ends the session on this device (FR-01.11).

**Linked stories and components:** the screen is the web part of T-02 (WBS-2.2); the rules are enforced by the authorization backend (WBS-2.1) through the central access policy (NFR-03). It serves US-02.1 (privacy enforced everywhere), US-02.4 (a privacy settings page) and US-02.6 (deciding whether my ratings make me visible as a film twin).

### 4.3 UI-03 — Admin user page

<!-- Owner: Emre Yazıcı -->

![Admin panel user page of a suspended user, with the user's role, e-mail, registration date and status, "Change role" and "Lift suspension" buttons, and a history of staff actions](images/requirements-analysis/ui-03-admin-user-page.png)

**Who uses it:** an Admin (UT-05), on the web only (FR-04.8). The Admin reaches it from Staff → Admin → Users (`W-ADMIN-02`) by searching for a username or an e-mail address (FR-04.2), and returns with the breadcrumb or "Back to Solaris". The banner "Staff area · actions are logged" reminds the Admin that every action is recorded (FR-04.5). Every admin route refuses callers who are not Admins (FR-04.1).

**Elements and interactions:**

- **Header:** the user's name, role badge (User), status badge (Suspended until 21 Nov), username, e-mail address, registration date and status, and "View cinema" to open their profile.
- **Change role** opens a dialog (`W-ADMIN-04`) to make the user a User, Moderator or Admin (UC-04.1, FR-04.3); the new role applies from the user's next request. On the Admin's own page, "Change role" and "Suspend" are disabled and the reason is shown as text ("You can't change your own role."), so the platform always keeps an Admin.
- **Suspend / Lift suspension:** for an active user the button opens the suspend dialog (`W-ADMIN-05`) with a reason and an optional end date (UC-04.2, FR-04.4); for a suspended user, as here, it lifts the suspension (`W-ADMIN-06`). For a verified user a "Revoke blue tick" action appears (`W-ADMIN-07`, FR-04.6, UC-03.2).
- **History** lists, newest first, every role change, suspension, lifted suspension and verification decision with the staff member and their role, the time and the reason. A suspension made by a Moderator from the moderation queue is marked "from the moderation queue" (FR-04.5, FR-15.7).

**Feedback and error states:** dialogs check that a reason is given before suspending; after an action a toast confirms it and the history gains a row. Decisions are final: a mistake is corrected with the opposite action (change the role back, lift the suspension), so there is no "undo". If the action fails, the page shows "action failed" and nothing changes.

**Linked stories and components:** the screen is the web part of T-04 (WBS-4.2) on the admin backend (WBS-4.1). It serves US-04.1 (suspend an abusive user directly), US-04.2 (find a user and change their role) and US-04.4 (user, role, suspension and verification screens in one place).

### 4.4 UI-04 — Film page

<!-- Owner: Mehmet Akif Dündar -->

![Mobile film page of "Lady Bird": a backdrop and poster, the title, year, runtime and director, genre chips, "Log", "Review" and "Watchlist" buttons, the overview, a "Where to watch" section for Turkey with a "Change" link and a JustWatch line, the cast as round photos and the TMDB attribution at the bottom](images/requirements-analysis/ui-04-film-page.png)

![Mobile film page of an upcoming film, "Salt Year", with a banner "Releases in Turkey on 12 Dec 2026 · On your watchlist · we'll remind you that day", genre chips, the "On watchlist" button lit, the overview and cast still loading and no "Where to watch" section](images/requirements-analysis/ui-04-film-page-upcoming.png)

**Who uses it:** a guest (UT-01) or a registered user (UT-02) on the mobile app, like Ada (P-01) in SC-05.1 and SC-06.1; the web app has the same page (`W-FILM-01`). The user reaches it from the search results (`M-SEARCH-01`), a director's or actor's page (`M-PERSON-01`), "Coming Soon" (`M-SOON-01`), a release reminder, and from any film shown in another feature: a cinema profile, the diary, recommendations, Movie Nights and Film Events. The back arrow returns to where the user came from.

**Elements and interactions:**

- **Header:** the backdrop, the poster, the title, the release year, the runtime and the director, whose name opens the director's page (FR-05.3, FR-05.4). The genre chips show the film's genres.
- **Log, Review and Watchlist** are the actions of the watch diary (T-08): logging opens the log sheet (`M-DIARY-01`, UI-06), and the watchlist button adds or removes the film (FR-06.6, FR-08.6). For a guest they ask to log in first.
- **Overview** and **Cast:** the overview and the main cast with their characters; each person opens their page (FR-05.3, UC-05.1 A1).
- **Where to watch:** the selected country with a **Change** link to the settings (FR-05.10; a guest sees Turkey without the link), one row per platform on which the film is available, and the JustWatch attribution (FR-05.7, NFR-28). Selecting a row opens the platform's app, or its website, on a search for the film (FR-05.9, UC-05.1 steps 8–9).
- **Footer:** the TMDB attribution (FR-05.3, NFR-28). Further down, outside the image, the page shows the film's Solaris rating and the reviews the viewer may see (FR-08.7) and "also liked" films (FR-10.2).
- **Upcoming film** (second image, `M-FILM-01.upcoming`): a banner under the title gives the release date in Turkey and, when the film is on the watchlist, says that the user will be reminded that day (FR-06.3, FR-06.6, FR-06.7). Films that are not out yet often have no overview, cast or provider data yet; the page then leaves these parts out.

**Differences from the design:** the design draws "Where to watch" grouped as stream, rent and buy, with providers such as MUBI and Google Play. Since the film API (#76), the section shows only Netflix, Prime Video, Disney+, Apple TV and HBO Max, once each and without groups (FR-05.7), and each row opens a search for the film on the platform. The design hand-off's open question 28 said "the platform's home page", because TMDB gives no link to the film; #76 replaced this with the search link. The next design export redraws the section; the web and mobile screens follow the requirement.

**Feedback and error states** (state frames of `M-FILM-01` in the design): "basics shown, details loading" while the details are fetched from TMDB, and the same basics with a notice when they cannot be loaded (FR-05.14, NFR-21, UC-05.1 E1); "no data for country, section hidden" (FR-05.11, UC-05.1 A3); "visitor, Turkey fixed" for a guest (FR-05.10); "not found" for an unknown film (UC-05.1 E2).

**Linked stories and components:** the screen is the mobile part of T-05 (WBS-5.4) on the catalogue and film API (WBS-5.1, WBS-5.2); the web version is WBS-5.3. It serves US-05.3 and US-05.4 (film pages and platform icons), US-05.2 (where to watch in my country) and US-06.3 (add an upcoming film to the watchlist and be reminded), and carries the entry points of T-08 (US-08.1) and T-10 (FR-10.2).

### 4.5 UI-05 — My cinema

<!-- Owner: Ahmet Enes Çiğdem -->

![Web "My cinema" page: the lobby with photo, name, bio and Edit cinema button, four framed favorite posters, the watchlist with "Coming soon" labels, the Watched shelf with sort and year filter, the lists, and links to the diary and the year in film](images/requirements-analysis/ui-05-my-cinema.png)

**Who uses it:** a registered user (UT-02) looking at their own cinema on the web (`W-PROFILE-05`, desktop); the design also has tablet and phone layouts and the mobile app has the same screen (`M-PROFILE-02`). The user reaches it from "Profile" in the sidebar or bottom navigation. A visitor (UT-01 or UT-02) sees the same layout without the owner's actions, for any username (`W-PROFILE-01`).

**Elements and interactions:**

- **Lobby header:** the profile photo (or the default image), display name with the blue tick of a verified user (T-03), username, bio and the counts of films, reviews and lists (FR-07.1).
- **Edit cinema** puts the lobby into edit mode in place: the photo, name, bio and the four frames become editable (UC-07.1). Clicking the photo opens the file picker and the square crop (FR-07.4). **Share** copies the cinema's link; **⋯** holds the other actions.
- **Now showing · favorites:** the four framed favorite posters in their chosen order (FR-07.2). In edit mode each frame has a drag handle, × and Replace, and a selected frame moves with the arrow keys, so the order does not need a mouse.
- **Watchlist:** the newest film first, with "Coming soon" and the release date on unreleased films (FR-07.5, FR-06.3). **See all** opens the full watchlist.
- **Watched:** the shelf of watched films, each once with the current rating, with the sort ("Date watched", rating, release year) and the year filter (FR-07.6).
- **Lists:** each custom list with its first posters and film count, and **New list** (FR-07.7).
- **Diary and stats:** the diary with this year's number of entries (FR-08.5), and **Year in film**, which opens the statistics page in a new tab (FR-08.8).

**Feedback and error states** (state frames of `W-PROFILE-05`): a first-time empty lobby that invites the user to pick four films; "Saving your lobby…", "Your lobby is saved", and "Couldn't save. Your changes are still here." with Try again; a content filter refusal under the bio field that keeps the text (FR-07.3); "Leave without saving?" when the user navigates away from unsaved changes.

**Linked stories and components:** the screen is the web part of T-07 (WBS-7.2) on the profile backend (WBS-7.1) and shows the diary data of T-08. It serves US-07.1 (my cinema is saved and shown only as my privacy allows) and US-07.2 (arranging my lobby, shelves, lists and watchlist on the web).

### 4.6 UI-06 — Log sheet

<!-- Owner: Ahmet Enes Çiğdem -->

![Mobile log sheet over the film page of Past Lives: poster and title, a Today date button, five stars with 4.5 selected, a Rewatch switch, "Add a review" and a Save button](images/requirements-analysis/ui-06-log-sheet.png)

**Who uses it:** a registered user (UT-02) in the mobile app, right after watching a film (`M-DIARY-01`, state "rated 4.5"); the web app has the same form (`W-DIARY-01`). The sheet opens from **Log** on the film page (`M-FILM-01`) or from a film's ⋯ menu on the watchlist (`M-DIARY-05`), and closes back to the screen it was opened from.

**Elements and interactions:**

- **Film header:** poster, title, year and director, so it is clear which film is logged.
- **Date button:** today by default; it opens a date picker where future days are disabled, with "Today" and "Yesterday" shortcuts (FR-08.1).
- **Stars:** each star has two halves; a tap gives a full star, a second tap a half, and dragging scrubs across. Screen readers get a slider ("4.5 stars, adjustable") that moves in 0.5 steps (FR-08.2). The line under the stars says the rating helps matches and recommendations (T-09, T-10).
- **Rewatch:** a switch, already on when the film is in the diary (FR-08.1).
- **Add a review** opens the review editor (`M-DIARY-02`) with the spoiler switch and the content filter's refusal message (FR-08.3).
- **Save** logs the film; everything except the date is optional (UC-08.1).

**Feedback and error states** (state frames of `M-DIARY-01`): "Saving" locks the sheet; "Logged. Removed from your watchlist." with **View in diary** after a save (FR-08.6); "Couldn't save. Your rating and date are still here." with Try again; when the film is already in the diary, "Your rating is 4.5 · changing it updates the film, not just this log" (FR-08.2).

**Linked stories and components:** the screen is the mobile part of T-08 (WBS-8.3) on the diary backend (WBS-8.1); the web form is part of WBS-8.2. It serves US-08.3 (log, rate and review in the app right after watching) and US-08.1 (logs and ratings are stored and feed matches and recommendations).

### 4.7 UI-07 — Film twins

<!-- Owner: Yavuz Selim Kara -->

![Mobile "Film twins" screen with the Twins, Requests and Matches tabs and a list of users, each with an avatar, name, shared favorites, a match percentage badge and a relation button: send request, request sent, message, or accept and decline](images/requirements-analysis/ui-07-film-twins.png)

**Who uses it:** a registered user (UT-02) on the mobile app, like Deniz (P-04); the web app has the same screen with the list and the twin detail side by side (`W-TWINS-02`). The user reaches it from the "Film twins" entry of their cinema profile (Profile tab), and on the web from the "Film twins" link in the header. The back arrow returns to the profile; the bottom navigation leaves for Home, Search or Rooms.

**Elements and interactions:**

- **Tabs.** *Twins* lists the film twins; *Requests* lists the requests the user received (with the number waiting on the tab) and the ones they sent; *Matches* lists the user's matches, newest first (FR-09.4).
- **Twin row** (`C-USER-CHIP`): the avatar, the name with the blue tick for a verified account such as the Kadıköy film club (FR-03.4), and how many favorite films the two users share. Tapping the row opens the twin detail (`M-TWINS-01`): all shared favorites and the films the twin loved that the user has not watched (FR-09.3, UC-09.1 step 4).
- **Match badge** (`C-MATCH-BADGE`): the similarity score as a whole percentage, best first; at most 20 twins and none under 1 % (FR-09.2).
- **Relation button** (`C-RELATION-BUTTON`) shows where the user stands with each twin and acts on it: *Send request* (person with a plus); *Request sent* (dashed outline), which offers to withdraw the request; *Accept* and *Decline* when the twin has already asked; *Message* once they are matched, which opens the private conversation (FR-09.4, FR-09.5).
- The subtitle states that the list holds the closest matches by taste. The design text says "Updated daily"; the list in fact follows a new rating as soon as it is logged (FR-09.1), so the web app's text leaves the timing out and the mobile app will do the same.

**Feedback and error states** (state frames of `M-TWINS-02` in the design):
- Declining and withdrawing ask for confirmation first and say that the other user will not be told (UC-09.1 A2, A5).
- Accepting a request, or sending one to a twin who had already asked, shows "You're matched with {name}" (UC-09.1 step 8, A4).
- With fewer than 10 ratings the list is replaced by "Rate {n} more films to find your film twins" (UC-09.1 A1).
- Empty tabs say what will appear there.
- More than 30 requests in a day, or a user who is no longer available, gets a short message instead of a generic error (UC-09.1 E2, E3).
- Blocked and suspended users never appear in any tab. A user who opted out is missing from the twin list but stays under Requests and Matches (FR-09.6, FR-02.12).

**Linked stories and components:** the screen is the mobile part of T-09 (WBS-9.3); the web version is WBS-9.2, both on the matching engine and its routes (WBS-9.1). It serves US-09.2 and US-09.3 (see twins, send and answer requests) and shows the blue tick of US-03.3. Its components are `C-USER-CHIP`, `C-MATCH-BADGE` and `C-RELATION-BUTTON`.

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

Solaris keeps its data in one PostgreSQL 17 database (Supabase in production) with **one schema per backend area**: `identity`, `catalog`, `profile`, `recommender`, `chat`, `screenings`, `moderation` and `notification`. An area reads and writes only its own schema and gets other data from the owning area's service (NFR-26). Foreign keys across schemas are allowed only to `identity.users` and `catalog.films`; every other reference to another area (for example a Movie Night's chat room) is a plain id that the owning area checks. The schema is created only by migrations in `db/migrations/`.

The model is drawn in four parts that share the two hub entities `identity_users` and `catalog_films` (names are `<schema>_<table>`). It contains the tables on `develop` and the tables of the open feature pull requests (profile #54, #55, #95–#99, #112, chat user keys #78, Coming Soon #91, country setting #86, notifications #105). Entities whose key attribute says "planned" are designed in `docs/superpowers/specs/` but not built yet; the moderators' decisions, word lists and spoiler marks (T-15) and passkeys (FR-01.16, Could) are not designed at table level yet and are added by their owners.

**Notation.** Crow's-foot notation: `||` exactly one, `o|` zero or one, `|{` one or more, `o{` zero or more. A solid line is a foreign key in the database; a dotted line is a reference by id without a foreign key (to another area, or to a model-computed table). `PK` primary key, `FK` foreign key, `UK` unique.

#### 5.1.1 Identity and moderation

```mermaid
erDiagram
    identity_users {
        uuid id PK "UUIDv7"
        citext email UK "max 254"
        citext username UK "3-30, a-z 0-9 _"
        text password_hash "argon2id; null for Google-only"
        enum role "user, moderator, admin"
        timestamptz email_verified_at "null until verified"
        text country "ISO 3166-1 alpha-2, default TR"
        timestamptz created_at
    }
    identity_sessions {
        uuid id PK "one per device login"
        uuid user_id FK
        timestamptz last_used_at
        timestamptz expires_at "login + 90 days"
        timestamptz revoked_at
    }
    identity_refresh_tokens {
        uuid id PK
        uuid session_id FK
        bytea token_hash UK "SHA-256 of the token"
        timestamptz expires_at
        timestamptz used_at "reuse ends the session"
        uuid replaced_by
    }
    identity_email_tokens {
        uuid id PK
        uuid user_id FK
        enum kind "verify_email, reset_password"
        bytea token_hash UK
        timestamptz expires_at "24 h or 30 min"
        timestamptz used_at
    }
    identity_suspensions {
        uuid id PK
        uuid user_id FK
        text reason
        uuid suspended_by FK "SET NULL, name kept"
        timestamptz starts_at
        timestamptz ends_at "null = until lifted"
        timestamptz lifted_at
        uuid lifted_by FK "SET NULL, name kept"
    }
    identity_verification_requests {
        uuid id PK
        uuid user_id FK
        text account_type "film_club, independent_cinema, festival, critic"
        text description "20-1000"
        text link "https, max 500"
        text status "pending, approved, rejected"
        uuid decided_by FK "SET NULL, name kept"
        text rejection_reason
        timestamptz revoked_at
        uuid revoked_by FK "SET NULL, name kept"
    }
    identity_privacy_settings {
        uuid user_id PK, FK "planned"
        enum profile "public, matches_only, private"
        enum diary
        enum reviews
        enum lists
        enum watchlist
        enum stats
        boolean use_ratings_for_twins "default true"
    }
    identity_blocks {
        uuid blocker PK, FK "planned"
        uuid blocked PK, FK
        timestamptz created_at
    }
    identity_oauth_identities {
        text provider PK "planned: google"
        text subject PK
        uuid user_id FK
        citext email
    }
    identity_role_changes {
        uuid user_id FK "planned"
        enum old_role
        enum new_role
        uuid changed_by FK "null = operator"
        timestamptz changed_at
    }
    moderation_queue_items {
        uuid id PK
        text kind "user, review, list, message, room, movie_night, film_event"
        uuid target_id "id in the owning area"
        uuid author_id FK "SET NULL, name kept"
        text text "copy of the content"
        timestamptz opened_at
        timestamptz updated_at "latest report or flag"
        timestamptz closed_at "one open item per target"
    }
    moderation_reports {
        uuid id PK
        uuid item_id FK
        uuid reporter_id FK "SET NULL, name kept"
        text reason "spam, harassment, hate_speech, sexual_content, spoiler, other"
        text comment "optional, max 500"
        text text "content as this reporter saw it"
    }
    moderation_flags {
        uuid id PK
        uuid item_id FK
        text_array reasons "filter results"
        text text
    }

    identity_users ||--o{ identity_sessions : "logs in with"
    identity_sessions ||--|{ identity_refresh_tokens : "rotates"
    identity_users ||--o{ identity_email_tokens : "receives"
    identity_users ||--o{ identity_suspensions : "is suspended in"
    identity_users |o--o{ identity_suspensions : "suspends or lifts"
    identity_users ||--o{ identity_verification_requests : "applies with"
    identity_users |o--o{ identity_verification_requests : "decides or revokes"
    identity_users ||--o| identity_privacy_settings : "sets"
    identity_users ||--o{ identity_blocks : "blocks or is blocked in"
    identity_users ||--o{ identity_oauth_identities : "signs in with"
    identity_users ||--o{ identity_role_changes : "has role history"
    identity_users |o--o{ moderation_queue_items : "is author of"
    moderation_queue_items ||--o{ moderation_reports : "collects"
    moderation_queue_items ||--o{ moderation_flags : "collects"
    identity_users |o--o{ moderation_reports : "files"
```

- **users** is the account (T-01, T-02). The e-mail address and username are unique without regard to case; `password_hash` is empty for an account that signs in only with Google; `role` is the single platform role (FR-02.1); `country` selects the "Where to watch" region (FR-05.10).
- **sessions** is one login on one device; **refresh_tokens** are its rotating refresh tokens. Every refresh replaces the token (`replaced_by`), and a token that was already used ends the whole session (FR-01.9, FR-01.10). Tokens are stored only as hashes (NFR-02).
- **email_tokens** are the single-use verification (24 hours) and reset (30 minutes) links (FR-01.4, FR-01.12).
- **suspensions** keep every suspension with its reason, start, optional end and lift. A suspension is active while it has started, has not ended and has not been lifted (FR-02.10, FR-04.4, FR-15.7).
- **verification_requests** are the blue tick applications (T-03). One pending application per user and one approved, unrevoked application per user are enforced by partial unique indexes.
- **privacy_settings**, **blocks**, **oauth_identities** and **role_changes** are designed and built by the next identity parts (T-02 privacy and blocks, Google sign-in, admin history FR-04.5).
- **queue_items** is one moderation item per reported or flagged target, with a copy of the content and the time of its latest report or flag, by which the queue is shown; **reports** and **flags** are the reasons that opened it, and each report keeps the reporter's optional comment and the content as that reporter saw it (FR-15.5). A user reports a target at most once (`UNIQUE (item_id, reporter_id)`, FR-02.8). `target_id` points into the area that owns the content, so it has no foreign key.

**Rules about deleting a user (ADR 0020).** A column that holds the user's own data references `identity.users` with `ON DELETE CASCADE`, so deleting an account removes its data in every area at once (FR-01.19). A column that records what a user did to someone else (`suspended_by`, `lifted_by`, `decided_by`, `revoked_by`, `changed_by`, a report's reporter or a queue item's author) is optional, uses `ON DELETE SET NULL` and keeps a copy of the username, so the record reads "<name> (deleted)" afterwards. This is why those relationships are drawn as zero-or-one (`o|`).

#### 5.1.2 Film catalogue

```mermaid
erDiagram
    catalog_films {
        bigint id PK "TMDB film id"
        text title
        text original_title
        date release_date
        text poster_path "image on TMDB"
        int_array genre_ids
        real popularity
        real vote_average "0-10"
        int vote_count
    }
    catalog_genres {
        int id PK "TMDB genre id"
        text name
    }
    catalog_film_details {
        bigint film_id PK, FK
        text overview
        int runtime_minutes
        boolean permanent "kept, never evicted"
        timestamptz last_viewed_at "evicted after 30 days"
    }
    catalog_people {
        bigint id PK "TMDB person id"
        text name
        text biography
        text profile_path "image on TMDB"
        timestamptz details_fetched_at
    }
    catalog_credits {
        text id PK "TMDB credit id"
        bigint film_id FK
        bigint person_id FK
        text kind "cast, crew"
        text character
        text job "Director, ..."
        int position "billing order"
    }
    catalog_providers {
        int id PK "TMDB provider id"
        text name
        text logo_path
    }
    catalog_film_providers {
        bigint film_id PK, FK
        char country PK "ISO 3166-1 alpha-2"
        text kind PK "stream, rent, buy"
        int provider_id PK, FK
    }
    catalog_releases_tr {
        bigint film_id PK, FK
        date release_date "Turkish release"
        smallint release_type "1-6"
    }
    catalog_upcoming_films {
        bigint film_id PK, FK
        boolean listed "on Coming Soon"
        boolean added_by_sync "only these may be removed"
        date last_listed_on
    }
    catalog_release_reminders {
        bigint film_id PK, FK
        date release_date
        timestamptz published_at "reminder sent once"
    }
    catalog_import_runs {
        uuid id PK
        text kind "initial, nightly, upcoming"
        text status "running, succeeded, failed"
        timestamptz started_at
        timestamptz finished_at
        int films_upserted
        text error
    }

    catalog_films ||--o| catalog_film_details : "has details"
    catalog_film_details ||--o{ catalog_credits : "lists"
    catalog_people ||--o{ catalog_credits : "appears in"
    catalog_film_details ||--o{ catalog_film_providers : "is available on"
    catalog_providers ||--o{ catalog_film_providers : "offers"
    catalog_films ||--o| catalog_releases_tr : "is released in Turkey"
    catalog_films ||--o| catalog_upcoming_films : "is listed as upcoming"
    catalog_films ||--o| catalog_release_reminders : "is reminded"
    catalog_genres }o..o{ catalog_films : "classifies"
```

- **films** is the searchable catalogue (FR-05.5, FR-05.13): every film keeps its TMDB id as primary key, so imports and pages refer to the same film. Genres are stored as an array of genre ids, so the film–genre relationship has no foreign key (dotted line).
- **film_details** holds the data of the film page (FR-05.3). The details of popular, Turkish and new films are `permanent`; others are fetched when their page is opened and removed after 30 days without a view (FR-05.14, NFR-21). Credits and watch providers belong to the details and go with them.
- **people** and **credits** give the person pages and filmographies (FR-05.4); **providers** and **film_providers** give "Where to watch" per country (FR-05.7, FR-05.10); the kind (stream, rent, buy) is stored but no longer shown, since FR-05.7 lists each platform once.
- **releases_tr**, **upcoming_films** and **release_reminders** serve the Coming Soon page and the release reminders (T-06); a reminder is published once per film. Only films that the upcoming import itself added (`added_by_sync`) may be removed when nobody uses them (FR-06.9).
- **import_runs** records every TMDB update with its times, counts and error (FR-05.1). Posters and photos stay on TMDB's image service; only their paths are stored (NFR-29).
- Films are never deleted while other areas refer to them: references from other schemas use `ON DELETE RESTRICT`.

#### 5.1.3 Cinema profile and recommendations

```mermaid
erDiagram
    identity_users
    catalog_films
    profile_ratings {
        uuid user_id PK, FK
        bigint film_id PK, FK
        smallint half_stars "1-10 = 0.5-5 stars"
        timestamptz rated_at
    }
    profile_watchlist {
        uuid user_id PK, FK
        bigint film_id PK, FK
        timestamptz added_at
    }
    profile_diary_entries {
        uuid id PK
        uuid user_id FK
        bigint film_id FK
        date watched_on
        smallint half_stars "rating of this log"
        boolean rewatch
    }
    profile_reviews {
        uuid id PK
        uuid entry_id FK, UK "one review per entry"
        text body "1-5000"
        boolean spoiler
        timestamptz removed_at "by moderation"
    }
    profile_favorites {
        uuid user_id PK, FK
        smallint position PK "lobby order"
        bigint film_id FK "UK with user_id: once per lobby"
    }
    profile_lists {
        uuid id PK
        uuid user_id FK
        text title "1-100"
        text description "1-1000"
        timestamptz removed_at
    }
    profile_list_films {
        uuid list_id PK, FK
        bigint film_id PK, FK
        int position
    }
    profile_about {
        uuid user_id PK, FK
        text display_name "1-50"
        text bio "1-300"
        timestamptz updated_at
    }
    profile_photos {
        uuid user_id PK, FK
        text object_key UK "file in storage"
        text content_type "jpeg, png, webp"
        int byte_size "max 5 MB"
    }
    recommender_match_requests {
        uuid requester_id PK
        uuid target_id PK
        timestamptz created_at
        timestamptz declined_at
    }
    recommender_matches {
        uuid user_a PK "user_a < user_b"
        uuid user_b PK
        timestamptz matched_at
    }
    recommender_models {
        bigint version PK
        timestamptz fitted_at
        float mean
    }
    recommender_user_vectors {
        uuid user_id PK
        bigint model_version FK
        float_array vector "taste vector"
    }
    recommender_film_vectors {
        bigint model_version PK, FK
        int position PK
        bigint film_id
        float_array direction
        int raters
    }
    recommender_also_liked {
        bigint model_version PK, FK
        bigint film_id PK
        smallint rank PK
        bigint other_film_id
        int likers
    }

    identity_users ||--o{ profile_ratings : "rates"
    catalog_films ||--o{ profile_ratings : "is rated in"
    identity_users ||--o{ profile_watchlist : "plans"
    catalog_films ||--o{ profile_watchlist : "is planned in"
    identity_users ||--o{ profile_diary_entries : "logs"
    catalog_films ||--o{ profile_diary_entries : "is logged in"
    profile_diary_entries ||--o| profile_reviews : "has"
    identity_users ||--o{ profile_favorites : "shows"
    catalog_films ||--o{ profile_favorites : "is shown in"
    identity_users ||--o{ profile_lists : "creates"
    profile_lists ||--o{ profile_list_films : "contains"
    catalog_films ||--o{ profile_list_films : "is in"
    identity_users ||--o| profile_photos : "has"
    identity_users ||--o| profile_about : "describes itself in"
    identity_users ||..o{ recommender_match_requests : "sends or receives"
    identity_users ||..o{ recommender_matches : "is matched in"
    identity_users ||..o| recommender_user_vectors : "is described by"
    recommender_models ||--o{ recommender_user_vectors : "fits"
    recommender_models ||--|{ recommender_film_vectors : "fits"
    recommender_models ||--o{ recommender_also_liked : "derives"
```

- **ratings** keep one current rating per user and film (FR-08.2), in half stars; a **diary_entry** is one viewing with the rating given at that time (FR-08.1) and may carry one **review** (FR-08.3). **watchlist**, **favorites**, **lists** and **list_films** build the cinema lobby and shelves (T-07); a film is in a lobby's favorites at most once. **about** holds the display name and bio (FR-07.3), and **photos** points to the profile photo in the file storage (FR-07.4, NFR-16). Removing a reported profile clears these texts and the photo; the account stays (#112).
- **match_requests** and **matches** hold film twin requests and mutual approvals (FR-09.4); a match is stored once, with the smaller id first. A declined request stays hidden from its sender (`declined_at`).
- **models**, **user_vectors**, **film_vectors** and **also_liked** are the fitted recommendation model: one version is current, and its vectors and "also liked" lists are recomputed from the ratings (T-09, T-10). They are derived data that the recommender can rebuild at any time, so they reference users and films by id only (dotted lines).

#### 5.1.4 Chat, Movie Nights and Film Events

```mermaid
erDiagram
    identity_users
    catalog_films
    chat_rooms {
        uuid id PK
        text kind "public, private, direct"
        text name "3-50, none for direct"
        text description "max 300"
        timestamptz closed_at
        timestamptz removed_at "by moderation"
    }
    chat_members {
        uuid room_id PK, FK
        uuid user_id PK, FK
        text role "owner, moderator, member"
        timestamptz joined_at
    }
    chat_conversations {
        uuid user_low PK, FK
        uuid user_high PK, FK
        uuid room_id FK, UK
    }
    chat_messages {
        uuid id PK
        uuid room_id FK
        uuid author_id FK
        text body "1-2000"
        text card_kind "movie_night, film_event"
        uuid card_id "night or event id"
        boolean spoiler
        bigint spoiler_film_id FK
        timestamptz deleted_at
        timestamptz removed_at
    }
    chat_invites {
        text code PK "8 characters"
        uuid room_id FK
        uuid created_by FK
        timestamptz expires_at "7 days"
        timestamptz revoked_at
    }
    chat_removals {
        uuid room_id PK, FK
        uuid user_id PK, FK
        uuid removed_by FK
    }
    chat_read_marks {
        uuid room_id PK, FK
        uuid user_id PK, FK
        timestamptz last_read_at
    }
    screenings_movie_nights {
        uuid id PK
        uuid room_id "chat room"
        uuid created_by FK "SET NULL, name kept"
        text title "optional, max 80"
        timestamptz starts_at "max 180 days ahead"
        timestamptz voting_deadline
        text state "voting, awaiting_pick, scheduled, live, ended, cancelled"
        bigint winner_film_id FK
        timestamptz ends_at "start + winner's runtime"
        text cancel_reason
        timestamptz removed_at "by moderation"
    }
    screenings_night_participants {
        uuid night_id PK, FK
        uuid user_id PK, FK
    }
    screenings_night_candidates {
        uuid night_id PK, FK
        bigint film_id PK, FK
        text source "suggested, added"
        uuid added_by FK "SET NULL, name kept"
        timestamptz added_at "tie-break: added first"
    }
    screenings_night_votes {
        uuid night_id PK, FK
        bigint film_id PK, FK
        uuid user_id PK, FK
        boolean yes
    }
    screenings_film_events {
        uuid id PK
        uuid room_id "chat room"
        uuid created_by FK "SET NULL, name kept"
        bigint film_id FK
        timestamptz starts_at "max 365 days ahead"
        text venue_name
        text venue_address
        text festival_url "https"
        text ticket_url "https"
        text note "max 500"
        timestamptz cancelled_at
        text cancel_reason
        timestamptz removed_at "by moderation"
    }
    screenings_event_participants {
        uuid event_id PK, FK
        uuid user_id PK, FK
        boolean has_ticket
    }

    chat_rooms ||--o{ chat_members : "has"
    identity_users ||--o{ chat_members : "joins as"
    chat_rooms ||--o| chat_conversations : "is the room of"
    identity_users ||--o{ chat_conversations : "talks in"
    chat_rooms ||--o{ chat_messages : "contains"
    identity_users |o--o{ chat_messages : "writes"
    catalog_films |o--o{ chat_messages : "is spoiled in"
    chat_rooms ||--o{ chat_invites : "is joined with"
    chat_rooms ||--o{ chat_removals : "removed"
    chat_rooms ||--o{ chat_read_marks : "is read up to"
    chat_rooms ||..o{ screenings_movie_nights : "hosts"
    chat_rooms ||..o{ screenings_film_events : "hosts"
    identity_users |o--o{ screenings_movie_nights : "creates"
    screenings_movie_nights ||--o{ screenings_night_participants : "is joined by"
    identity_users ||--o{ screenings_night_participants : "takes part as"
    screenings_movie_nights ||--o{ screenings_night_candidates : "proposes"
    catalog_films ||--o{ screenings_night_candidates : "is candidate in"
    identity_users |o--o{ screenings_night_candidates : "adds"
    screenings_night_candidates ||--o{ screenings_night_votes : "receives"
    screenings_night_participants ||--o{ screenings_night_votes : "casts"
    catalog_films |o--o{ screenings_movie_nights : "wins"
    identity_users |o--o{ screenings_film_events : "creates"
    catalog_films ||--o{ screenings_film_events : "is screened at"
    screenings_film_events ||--o{ screenings_event_participants : "is joined by"
    identity_users ||--o{ screenings_event_participants : "goes as"
```

- A **room** is public, private or a direct (one-to-one) conversation between two matched users (T-11, FR-11.12). **members** gives each member one role in the room, with exactly one owner (a partial unique index); **conversations** maps a pair of users to their direct room, with the smaller id first.
- **messages** are stored before they are delivered (NFR-23). A message has either a text `body` or a card (`card_kind`, `card_id`) that shows a Movie Night or Film Event in the room; a spoiler mark can name the film (FR-11.17). Deleted and removed messages stay as rows with their time, so the room can show "message deleted" and moderators keep their copy.
- **invites** are the 8-character invite codes of private rooms (FR-11.3); **removals** keep who was removed, so a removed user cannot rejoin with a code; **read_marks** give unread counts.
- A **Movie Night** belongs to a room (by id, since rooms are in another schema) and moves through the states voting → awaiting_pick or scheduled → live → ended, or cancelled (T-13). **candidates** are suggested or added films (the time a film was added breaks a tie, FR-13.7), and **votes** are one yes or no per participant and candidate; both foreign keys of a vote point to its candidate and its participant, so a vote cannot outlive either (NFR-32).
- A **Film Event** is a screening in the real world with its venue and https links (T-14); **event_participants** marks who goes and who has a ticket (FR-14.3, FR-14.4).
- A night ends at its start plus the winner's runtime (`ends_at`, FR-13.9). A night or event removed by moderation keeps its row with `removed_at`, which makes it "not found" for users (FR-15.6).
- Nights and events created by a deleted user stay for the others (`created_by` and `added_by` are set to null and the name is kept, FR-01.19).

#### 5.1.5 Notifications

```mermaid
erDiagram
    identity_users
    notification_notifications {
        uuid id PK
        uuid recipient_id FK
        text kind "16 kinds: match_requested ... event_reminder"
        uuid actor_id FK "who caused it"
        text target_kind "user, conversation, room, movie_night, film_event, review, list, message"
        uuid target_id "id in the owning area"
        uuid room_id "chat room, if any"
        text detail "removal reason only"
        int count "combined private messages"
        text event_key "one unread row per key"
        text source
        timestamptz created_at
        timestamptz updated_at "last change"
        timestamptz read_at
    }

    identity_users ||--o{ notification_notifications : "receives"
    identity_users |o--o{ notification_notifications : "causes"
```

- **notifications** has one row per recipient and notification (T-12). `kind` is one of the notification types of FR-12.1; the text is written when the notification is read, so a changed username shows (FR-12.2). The target and the room are ids in their owning areas, without foreign keys.
- A partial unique index keeps one *unread* row per recipient and `event_key` (FR-12.6); repeated private messages update that row's `count` and `updated_at` instead of adding rows (FR-12.7). The list is ordered by `updated_at`.
- Notifications are stored before they are delivered (NFR-30). Both user columns cascade: a deleted account's notifications go, and so do the notifications it caused.

### 5.2 Important Data Considerations

<!-- Owner: Emre Yazıcı -->

Describe any applicable data formats and exchange mechanisms. Examples include JSON or XML payloads and asynchronous requests using Ajax.

| Interface or data exchange | Format or mechanism | Reason for choice | Validation or compatibility constraints |
|---|---|---|---|
| Web and mobile apps ↔ backend API | JSON over HTTPS, REST routes under `/api`, called asynchronously (`fetch` on the web, the generated Dart client on mobile) | One format that the browser, Flutter and Rust all read natively; REST routes are easy to test and to document | Described by an OpenAPI 3.1 contract generated from the Rust handlers (`contracts/openapi.json`); the TypeScript and Dart types are generated from it and CI fails when they are out of date (NFR-25). UTF-8; ids are UUID strings, TMDB ids integers, times RFC 3339 in UTC; every error is `{"error": {"code", "message"}}` (NFR-09); an invalid body gets one fixed "validation" error (NFR-38). |
| Real-time updates (chat messages, live Movie Nights, notifications) | One WebSocket per client at `/ws`; JSON frames `{"type": "...", "data": {...}}` | Messages must reach the other room members within 500 ms (NFR-15) without polling | The socket opens with a single-use ticket from `POST /api/auth/ws-ticket`, so no token appears in the address; a message is stored before it is sent (NFR-23); missed messages are read again over REST after a reconnect. |
| Login state | Access token: a signed JWT (HS256, 15 minutes) in the `Authorization: Bearer` header. Refresh token: a random 256-bit value in an `HttpOnly`, `Secure`, `SameSite=Strict` cookie on the web and in the device's secure storage on mobile | Short-lived access tokens avoid a database lookup for the signature, while every request still checks the session, role and suspension (FR-02.2); refresh tokens are kept out of reach of page scripts (NFR-05) | The API refuses unsigned, changed or foreign tokens (NFR-02); the refresh cookie is accepted only from the Solaris origin (NFR-06). |
| App → web hand-off (FR-01.20) | A single-use code valid for 60 seconds, put in the URL fragment (`/stats#code=…`) and posted as JSON by the page | The browser opens a web-only page already logged in, without the password and without a token in a logged part of the address | The fragment is never sent to the server, its logs or other sites; the code works once. |
| Google Sign-In | OpenID Connect ID token (a JWT) that the app gets from Google and sends to the API | Standard, so no Google password ever reaches Solaris | The API checks the signature with Google's published keys, the audience, the issuer and that Google verified the e-mail address (FR-01.8). |
| Account e-mails (verification, reset, notices) | SMTP to an external e-mail service; multipart messages with an HTML and a plain-text part, from the templates E-01–E-04 | SMTP lets the provider change without a code change (a project Gmail account on staging, a transactional provider later) | Links carry single-use tokens and are never logged (NFR-09); times are written in Istanbul time with the zone; a failed send is logged without the link and the request still succeeds (NFR-37). |
| Film data import (TMDB) | TMDB REST API (JSON over HTTPS) with a bearer token held only by the backend | TMDB is the agreed data source for films, people, release dates and watch providers | The token never reaches the clients (NFR-27); requests stay within TMDB's limits and are retried when TMDB answers "too many requests" (FR-05.1); each run is recorded in `catalog.import_runs`; images are not copied, the pages load them from TMDB's image service (NFR-29). |
| Profile photo upload | `PUT /api/profiles/me/photo` with the image bytes (`application/octet-stream`); kept in Supabase Storage (S3-compatible) under an object key once the storage adapter (#52) is built, and in the server's memory until then | Photos do not belong in the database; the client crops them to a square and compresses them before the upload (NFR-16) | The server judges the type from the bytes, not from the declared type, and accepts only JPEG, PNG and WebP up to 5 MB and 4096 px a side, without animation; it removes location and other metadata before storing (FR-07.4, SEC-PROF-06). The database keeps the object key, type and size (`profile.photos`). |
| Database | PostgreSQL 17, one schema per area, changed only through sqlx migrations | One database keeps transactions across a request; schemas keep the areas apart (NFR-26) | Case-insensitive text (`citext`) for e-mail addresses and usernames; times as `timestamptz`; countries as ISO 3166-1 alpha-2 codes; CI checks the schema boundaries. |

**Effect on the components.** Because the contract is generated from the backend, the web and mobile clients cannot drift from the API: a changed route or field shows up as a type error in CI before it reaches a user. Keeping all times in UTC and converting only on the screen lets a Movie Night start at the same moment for every user while each user sees their own local time (NFR-34). The WebSocket carries only notifications of change; the stored data stays the truth and is always readable over REST, so a dropped connection loses nothing. Tokens and single-use codes are never placed in a part of a request that servers log.

### 5.3 Data Flow Diagrams

<!-- Owner: Emre Yazıcı -->

Provide diagrams for **Levels 0, 1, and 2**. Explain all external entities, processes, data stores, and named data flows shown at each level. Use consistent names and check that the inputs and outputs of each decomposed process match its parent diagram.

**Notation.** Rectangles are external entities, circles are processes (numbered by level), cylinders are data stores, and labelled arrows are data flows. Each data store at Level 1 is the schema of one area (Section 5.1).

#### 5.3.1 Level 0

```mermaid
flowchart LR
    G["Guest"]
    U["Registered user<br/>(incl. verified user)"]
    M["Moderator"]
    A["Admin"]
    O["Operator"]
    GS["Google Sign-In"]
    ES["E-mail service"]
    T["TMDB API"]

    S(("0<br/>Solaris"))

    G -->|"registration details, login credentials, search queries"| S
    S -->|"film and person pages, public cinemas, Coming Soon"| G
    U -->|"ratings, diary entries, reviews, lists, messages, nights, events, votes, privacy settings, blocks, reports, applications"| S
    S -->|"cinemas, film twins, recommendations, messages, live updates, notifications"| U
    M -->|"moderation decisions, word lists, blocked domains"| S
    S -->|"queue items, decision history"| M
    A -->|"role changes, suspensions, verification decisions"| S
    S -->|"user list, user history, applications, statistics"| A
    O -->|"e-mail address of the first Admin"| S
    GS -->|"ID token claims, signing keys"| S
    S -->|"account e-mails"| ES
    S -->|"film data requests"| T
    T -->|"films, people, credits, release dates, watch providers"| S
```

The context diagram shows Solaris as one process and the eight external entities it exchanges data with:

- **Guest** (UT-01) sends registration details, login credentials and search queries, and receives public pages: films, people, public cinemas and Coming Soon.
- **Registered user** (UT-02, UT-03) sends everything they create (ratings, diary entries, reviews, lists, messages, Movie Nights, Film Events, votes), their privacy settings, blocks, reports and blue tick applications, and receives cinemas, film twins, recommendations, messages, live updates and notifications.
- **Moderator** (UT-04) receives queue items and decision histories and sends decisions and filter-list changes.
- **Admin** (UT-05) sends role changes, suspensions and verification decisions and receives the user list, user histories, applications and statistics.
- **Operator** is the person who runs the server; they appoint the first Admin with the server step of FR-04.9, outside the apps.
- **Google Sign-In** (UT-06) supplies the identity claims of a user who continues with Google and the keys to check them.
- **E-mail service** (UT-07) receives the account e-mails to deliver.
- **TMDB API** (UT-08) answers the catalogue's data requests with film data.

#### 5.3.2 Level 1

The Level 1 diagram is drawn in two views of the same eight processes, so that the flows stay readable: view (a) shows each process with its data store and the external entities it serves; view (b) shows the data flows between the processes.

**(a) Processes, data stores and external entities**

```mermaid
flowchart LR
    U["Guest / Registered user"]
    GS["Google Sign-In"]
    O["Operator"]
    A["Admin"]
    ES["E-mail service"]
    T["TMDB API"]
    M["Moderator"]

    subgraph A1[" "]
        P1(("1.0<br/>Manage identity<br/>and access"))
        D1[("D1 Identity")]
    end
    subgraph A2[" "]
        P2(("2.0<br/>Maintain the<br/>film catalogue"))
        D2[("D2 Catalog")]
    end
    subgraph A3[" "]
        P3(("3.0<br/>Keep cinemas<br/>and diaries"))
        D3[("D3 Profile")]
        D9[("D9 Photo storage")]
    end
    subgraph A4[" "]
        P4(("4.0<br/>Match tastes<br/>and recommend"))
        D4[("D4 Recommender")]
    end
    subgraph A5[" "]
        P5(("5.0<br/>Run chat rooms"))
        D5[("D5 Chat")]
    end
    subgraph A6[" "]
        P6(("6.0<br/>Plan nights<br/>and events"))
        D6[("D6 Screenings")]
    end
    subgraph A7[" "]
        P7(("7.0<br/>Moderate content"))
        D7[("D7 Moderation")]
    end
    subgraph A8[" "]
        P8(("8.0<br/>Notify users"))
        D8[("D8 Notifications")]
    end

    U -->|"credentials, account settings, privacy settings, blocks, applications"| P1
    P1 -->|"tokens, account state"| U
    GS -->|"ID token claims, signing keys"| P1
    O -->|"e-mail address of the first Admin"| P1
    A -->|"role changes, suspensions, verification decisions"| P1
    P1 -->|"user list, user history, applications, statistics"| A
    P1 -->|"account e-mails"| ES
    P1 <-->|"accounts, sessions, suspensions, privacy, blocks"| D1

    U -->|"search queries"| P2
    P2 -->|"film and person pages, Coming Soon"| U
    T -->|"films, people, credits, release dates, watch providers"| P2
    P2 -->|"film data requests"| T
    P2 <-->|"films, details, people"| D2

    U -->|"ratings, diary entries, reviews, lists, photo"| P3
    P3 -->|"cinemas, diaries, statistics"| U
    P3 <-->|"profile data"| D3
    P3 <-->|"photo files"| D9

    U -->|"match requests"| P4
    P4 -->|"film twins, recommendations"| U
    P4 <-->|"matches, model"| D4

    U -->|"messages, room actions"| P5
    P5 -->|"messages, live updates"| U
    P5 <-->|"rooms, members, messages"| D5

    U -->|"nights, events, votes"| P6
    P6 -->|"night and event cards, results"| U
    P6 <-->|"nights, votes, events"| D6

    U -->|"reports"| P7
    M -->|"moderation decisions, word lists, blocked domains"| P7
    P7 -->|"queue items, decision history"| M
    P7 <-->|"queue items, reports, flags"| D7

    P8 -->|"notifications"| U
    P8 <-->|"notifications"| D8
```

**(b) Data flows between the processes**

```mermaid
flowchart LR
    P1(("1.0<br/>Manage identity<br/>and access"))
    P2(("2.0<br/>Maintain the<br/>film catalogue"))
    P3(("3.0<br/>Keep cinemas<br/>and diaries"))
    P4(("4.0<br/>Match tastes<br/>and recommend"))
    P5(("5.0<br/>Run chat rooms"))
    P6(("6.0<br/>Plan nights<br/>and events"))
    P7(("7.0<br/>Moderate content"))
    P8(("8.0<br/>Notify users"))

    P1 -->|"access decisions"| P3 & P4 & P5 & P6
    P1 -->|"deletion steps"| P5
    P2 -->|"film summaries"| P3 & P4 & P6
    P3 -->|"ratings"| P4
    P4 -->|"group candidates"| P6
    P5 -->|"room membership"| P6
    P3 & P5 & P6 -->|"texts to check, content copies"| P7
    P7 -->|"removals"| P3 & P5 & P6
    P7 -->|"moderator suspensions"| P1
    P1 & P2 & P3 & P4 & P5 & P6 & P7 -.->|"events"| P8
```

Level 1 splits Solaris into the eight backend areas. The dashed arrows of view (b) are events, which a process publishes after its change is stored. Each process owns exactly one data store, and other processes reach its data only through the process (NFR-26).

- **1.0 Manage identity and access** (T-01–T-04) keeps accounts, sessions, suspensions, privacy settings, blocks and blue tick applications in **D1**. It answers every other process with **access decisions**: who the caller is, their role, whether they are suspended, and what privacy and blocks allow them to see (NFR-03). It runs the **deletion steps** of other areas inside an account deletion (NFR-39) and receives the **moderator suspensions** of 7.0. It sends the account e-mails and takes the first Admin from the operator.
- **2.0 Maintain the film catalogue** (T-05, T-06) imports film data from TMDB into **D2**, answers searches with film and person pages and gives other processes **film summaries** (title, year, poster).
- **3.0 Keep cinemas and diaries** (T-07, T-08) stores ratings, diary entries, reviews, lists and the watchlist in **D3** and photo files in **D9**, and gives the **ratings** to 4.0.
- **4.0 Match tastes and recommend** (T-09, T-10) fits the model in **D4**, finds film twins, handles match requests and gives **group candidates** to the Movie Nights of 6.0.
- **5.0 Run chat rooms** (T-11, with the WebSocket hub) stores rooms and messages in **D5**, delivers messages and live updates and tells 6.0 who is a **room member**.
- **6.0 Plan nights and events** (T-13, T-14) stores Movie Nights, votes and Film Events in **D6**.
- **7.0 Moderate content** (T-15) checks the **texts** of 3.0, 5.0 and 6.0 before they are stored, keeps reports and flags in **D7**, shows the queue to moderators and sends **removals** back to the area that owns the content.
- **8.0 Notify users** (T-12) turns the **events** of the other processes (a match, a message, a reminder, a removal) into stored notifications in **D8** and delivers them.

The flows to and from the external entities are those of Level 0, split by the process that handles them, so the diagram is balanced with its parent.

#### 5.3.3 Level 2 — process 1.0 Manage identity and access

```mermaid
flowchart LR
    U["Guest / Registered user"]
    A["Admin"]
    O["Operator"]
    GS["Google Sign-In"]
    ES["E-mail service"]
    OP["3.0–6.0<br/>Other processes"]
    P5["5.0 Run chat rooms"]
    P7["7.0 Moderate content"]
    P8["8.0 Notify users"]

    S11(("1.1<br/>Register and<br/>verify e-mail"))
    S12(("1.2<br/>Authenticate and<br/>keep sessions"))
    S13(("1.3<br/>Recover and change<br/>credentials"))
    S14(("1.4<br/>Delete an<br/>account"))
    S15(("1.5<br/>Manage privacy<br/>and blocks"))
    S16(("1.6<br/>Decide access"))
    S17(("1.7<br/>Administer users<br/>and blue ticks"))

    D11[("D1.1 Users")]
    D12[("D1.2 Sessions and<br/>refresh tokens")]
    D13[("D1.3 E-mail tokens")]
    D14[("D1.4 Suspensions and<br/>role changes")]
    D15[("D1.5 Privacy settings<br/>and blocks")]
    D16[("D1.6 Verification<br/>requests")]
    M1[("M1 Rate-limit counters,<br/>tickets, hand-off codes<br/>(in memory)")]

    U -->|"registration details, verification link"| S11
    S11 -->|"verification e-mail, attempt notice"| ES
    S11 <-->|"new account, verified flag"| D11
    S11 <-->|"verification tokens"| D13

    U -->|"credentials, refresh token, hand-off code"| S12
    GS -->|"ID token claims, signing keys"| S12
    S12 -->|"access and refresh tokens, WebSocket ticket"| U
    S12 -->|"account and password hash"| D11
    S12 <-->|"sessions, rotated tokens"| D12
    S12 <-->|"counters, tickets, codes"| M1

    U -->|"e-mail address, reset link, new password, new username, country"| S13
    S13 -->|"reset e-mail, password-changed notice"| ES
    S13 <-->|"password hash, username, country"| D11
    S13 <-->|"reset tokens"| D13
    S13 -->|"ended sessions"| D12

    U -->|"deletion confirmation"| S14
    S14 -->|"account removed"| D11
    S14 -->|"ended sessions"| D12
    S14 -->|"deletion step"| P5
    S14 -->|"sessions revoked"| P8

    U -->|"privacy levels, twin switch, blocks"| S15
    S15 <-->|"settings, blocks"| D15

    OP -->|"access question"| S16
    S16 -->|"access decisions"| OP
    D11 -->|"role, verified e-mail"| S16
    D12 -->|"session state"| S16
    D14 -->|"active suspensions"| S16
    D15 -->|"privacy levels, blocks"| S16

    A -->|"role changes, suspensions, verification decisions"| S17
    S17 -->|"user list, user history, applications, statistics"| A
    U -->|"blue tick application"| S17
    S17 -->|"application status"| U
    O -->|"e-mail address of the first Admin"| S17
    P7 -->|"moderator suspensions"| S17
    S17 <-->|"suspensions, role changes"| D14
    S17 <-->|"applications"| D16
    S17 -->|"new role"| D11
    S17 -->|"suspension and role events"| P8
```

Process 1.0 is split into seven subprocesses:

- **1.1 Register and verify e-mail** creates an unverified account in **D1.1**, stores a single-use verification token in **D1.3** and sends the verification e-mail (FR-01.1–FR-01.6). When the address already has a verified account it sends the owner an "attempt" notice instead.
- **1.2 Authenticate and keep sessions** checks credentials or the Google ID token against **D1.1**, opens a session in **D1.2** and returns the access and refresh tokens; it rotates refresh tokens, exchanges hand-off codes and issues WebSocket tickets (FR-01.7–FR-01.11, FR-01.20). Rate-limit counters, tickets and hand-off codes live only in memory (**M1**).
- **1.3 Recover and change credentials** handles forgotten passwords, password and username changes and the country setting (FR-01.12–FR-01.14, FR-05.10). A reset or password change ends the sessions in **D1.2**.
- **1.4 Delete an account** removes the account from **D1.1**, which removes the user's data in every schema; it first runs the deletion steps of other areas (chat passes rooms on and closes private conversations), and the ended sessions close the user's open connections (FR-01.19, NFR-39).
- **1.5 Manage privacy and blocks** stores the privacy levels, the film twin switch and blocks in **D1.5** (FR-02.3, FR-02.6, FR-02.7, FR-02.12).
- **1.6 Decide access** is the central access policy. For every request of the other processes it reads the role and session, active suspensions, privacy settings and blocks and returns an access decision; hidden content is answered as "not found" (FR-02.2, FR-02.4, FR-02.5, NFR-03).
- **1.7 Administer users and blue ticks** applies the Admin's role changes and suspensions, the moderators' suspensions from 7.0 and the first Admin from the operator, records them in **D1.4** and lists users and their history for the Admin (FR-04.2–FR-04.5, FR-04.9). It also stores blue tick applications in **D1.6** and the Admin's decisions on them (FR-03.1–FR-03.5, FR-04.6). The statistics of FR-04.7 are counted from the other processes; where the counting runs is decided when the admin API is built.

**Balance with Level 1.** Every flow of process 1.0 at Level 1 appears at Level 2: the user's credentials, account settings, privacy settings, blocks and applications go to 1.1–1.5 and 1.7, and tokens and account state come back from 1.2, 1.3 and 1.7; the Google claims go to 1.2; the Admin's and the operator's inputs and the moderator suspensions of 7.0 go to 1.7, which returns the Admin's lists and statistics; the account e-mails come from 1.1 and 1.3; the access decisions to 3.0–6.0 come from 1.6; the deletion steps to 5.0 come from 1.4; and the events to 8.0 come from 1.4 and 1.7. Store D1 of Level 1 is split into D1.1–D1.6; M1 is internal to the process and does not appear at Level 1.
