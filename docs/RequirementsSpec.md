# Software Engineering — Requirements Specification

> **Template instructions:** Replace all text in `[square brackets]` with your project's information. Add or remove rows and repeatable subsections as needed. Keep task (`T-##`), deliverable (`D-##`), and work-breakdown (`WBS-#.#`) IDs consistent with your **Project Plan**; assign unique functional requirement (`FR-##`), non-functional requirement (`NFR-##`), user type (`UT-##`), persona (`P-##`), scenario (`SC-##`), user story (`US-##`), and use case (`UC-##`) IDs in this document. **Cover every planned feature/task with at least one corresponding requirement and use case.** The diagram and table entries below are placeholders, not completed project content.
>
> **Course guideline note:** The supplied outline refers to requirements-writing rules in lecture notes, but those notes were not provided. Check the final wording and level of detail against your instructor's lecture guidelines before submission.

<!--
Team workflow (not rendered):
- Create your own branch from docs/requirements-spec and open a PR into docs/requirements-spec.
- Edit only the blocks marked "Owner: <your name>". Every feature has its own subsection and table, so merges do not conflict.
- IDs carry the Project Plan task number: FR-07.1, FR-07.2 ... for T-07; SC-07.1; US-07.1; UC-07.1.
- NFR-##, UT-## and P-## are shared and filled by the owners of those sections.
-->

## Cover Page

| Field | Details |
|---|---|
| **Course** | BLG 411E Software Engineering |
| **Report name** | Requirements Specification |
| **Project title** | Solaris |
| **Group name / number** | Düşler Tiyatrosu |
| **Group members** | Yavuz Selim Kara — 150220032, Ahmet Enes Çiğdem — 150220079, Ali Eren Çiftçi — 150220022, Emre Yazıcı — 150220063, Taha Çali — 150220050, Mehmet Akif Dündar — 150220015 |
| **Instructor** | Prof. Dr. Tolga Ovatman, Assoc. Prof. Dr. Ayşe Tosun Kühn |
| **Submission date** | [YYYY-MM-DD] |
| **Document version** | 1.0 |

---

## 1. Introduction

<!-- Owner: Ahmet Enes Çiğdem -->

**Project.** Solaris is a social film platform for film enthusiasts, students and friend groups. Film lovers already log films on platforms like Letterboxd, but those platforms do not help them meet people with a similar taste or watch films together. In Solaris every user's profile is their own small cinema. Users log and review films, are matched with people who share their taste, talk in chat rooms, and plan online Movie Nights and real-world Film Events. The system is delivered as a React web application (D-01), a Flutter mobile application for iOS and Android (D-02), and a Rust (Axum) backend API (D-03) on a Supabase PostgreSQL database that is filled with film data from TMDB (D-04).

**Purpose of this document.** This Requirements Specification states what Solaris shall do and how well it shall do it, at a level of detail that can be designed, built and tested. It turns the tasks of the Project Plan into functional requirements, non-functional requirements, scenarios, user stories and use cases. It is the reference for the Software Design Report, for the acceptance tests that are written before the code (NFR-24), and for the Software Test Report. All Project Plan IDs are kept: tasks (`T-##`), deliverables (`D-##`) and work-breakdown activities (`WBS-#.#`). The IDs defined here carry the task number, so FR-07.2 is the second functional requirement of T-07, and SC-07.1, US-07.1 and UC-07.1 belong to the same task. Every feature task (T-01 to T-15) is covered by at least one functional requirement, scenario, user story and use case.

**Structure of the document.**

- **Section 2 — System Requirements:** the functional requirements of each feature task, each linked to its task and deliverables, with a priority (Must / Should / Could) and an acceptance condition (2.1), and the system-wide non-functional requirements (2.2).
- **Section 3.1 — User Types:** the users and external systems that interact with Solaris.
- **Section 3.2 — User Scenarios:** the personas, a short scenario for each feature, and the user stories linked to the Project Plan WBS activities. The technical tasks T-16 to T-18 have no user stories; the reason is given for each activity.
- **Section 3.3 — Use Case Diagrams:** a whole-system diagram and one diagram for each feature.
- **Section 3.4 — Use Cases:** a coverage matrix that links every task to its requirements, use cases and scenarios, followed by the detailed use cases with their main, alternative and error flows.

---

## 2. System Requirements

### 2.1 Functional Requirements

Link each requirement to the matching task(s); use multiple requirements for one task when necessary. Connect it to a deliverable.


#### 2.1.1 T-01 — Authentication

<!-- Owner: Emre Yazıcı -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-01.1 | T-01 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-01.2 | T-01 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.2 T-02 — Authorization & Security

<!-- Owner: Emre Yazıcı -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-02.1 | T-02 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-02.2 | T-02 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.3 T-03 — Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-03.1 | T-03 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-03.2 | T-03 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.4 T-04 — Admin Panel

<!-- Owner: Emre Yazıcı -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-04.1 | T-04 | D-01, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-04.2 | T-04 | D-01, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.5 T-05 — Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-05.1 | T-05 | D-01, D-02, D-03, D-04 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-05.2 | T-05 | D-01, D-02, D-03, D-04 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.6 T-06 — Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-06.1 | T-06 | D-01, D-02, D-03, D-04 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-06.2 | T-06 | D-01, D-02, D-03, D-04 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.7 T-07 — Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-07.1 | T-07 | D-01, D-02, D-03 | The system shall show each user's profile as a "cinema lobby" with their profile photo, display name, username, bio and the posters of their favorite films (at most four). | Must | E2E test on web and mobile: the lobby of a seeded profile shows the photo, name, bio and the favorite posters in the chosen order |
| FR-07.2 | T-07 | D-01, D-02, D-03 | The system shall let a user choose at most four favorite films from the film database (T-05), change their order and remove them. | Must | API tests: a fifth favorite is refused; the new order is kept after a reorder; a removed film disappears from the lobby |
| FR-07.3 | T-07 | D-01, D-02, D-03 | The system shall let a user change their display name (1–50 characters) and bio (at most 300 characters). Both texts shall pass the content filter (FR-15.1) before they are stored. | Should | API tests: valid values are saved; a text that is too long is refused with the reason; a text blocked by the filter is not saved |
| FR-07.4 | T-07 | D-01, D-02, D-03 | The system shall let a user upload a profile photo in JPEG, PNG or WebP format of at most 5 MB, store it in Supabase Storage, and replace or remove it. A profile without a photo shall show a default image. | Must | API tests: a valid photo is stored and shown; another file type or a larger file is refused; after removal the default image is shown. Client compression is checked by NFR-16 |
| FR-07.5 | T-07 | D-01, D-02, D-03 | The system shall show a "Coming Soon" wall on the profile with the films on the user's watchlist (FR-08.6) that are not yet released in Turkey, ordered by their Turkish release date (T-06). | Should | With a seeded watchlist, the wall shows only unreleased films in date order, and a film leaves the wall after its release date |
| FR-07.6 | T-07 | D-01, D-02, D-03 | The system shall show the films a user logged as watched (T-08) as poster shelves that can be sorted by watch date, rating or release year and filtered by the year watched. | Must | With a seeded diary, each watched film is on the shelves once, and every sort and filter gives the expected order |
| FR-07.7 | T-07 | D-01, D-02, D-03 | The system shall let a user create custom lists with a title (1–100 characters) and an optional description, add and remove films, change their order and delete a list. | Must | API tests for create, add, remove, reorder and delete; adding the same film to a list twice is refused |
| FR-07.8 | T-07 | D-01, D-02, D-03 | The system shall let a visitor open another user's cinema from a username, search, a review, a chat room or a match, and shall show its lobby, shelves, lists and "Coming Soon" wall only as the owner's privacy levels and blocks allow (FR-02.4, FR-02.6). | Must | Table test: for every privacy level and visitor (guest, user, match, blocked user) each profile section is shown or hidden as FR-02.4 requires; a hidden profile answers "not found" (FR-02.5) |
| FR-07.9 | T-07 | D-01, D-02 | The web and mobile apps shall provide the cinema lobby, "Coming Soon" wall, shelves and custom list screens for the user's own cinema and for visited cinemas. The web app shall show the lobby and shelves with the themed animations of the design system. | Must | E2E tests on the web (360 px and desktop) and on Android and iOS: edit the favorites, create a list, visit another cinema |


#### 2.1.8 T-08 — Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-08.1 | T-08 | D-01, D-02, D-03 | The system shall let a user log a film as watched with a watch date (today by default, never in the future) and, optionally, a rating, a review and a "rewatch" mark. The same film can be logged more than once. | Must | API tests: a valid log is saved; a future date is refused; a second log of the same film is saved as a separate entry |
| FR-08.2 | T-08 | D-01, D-02, D-03 | The system shall let a user rate a film from 0.5 to 5 stars in half-star steps and keep one current rating for each user and film, which the user can change or remove. These ratings are the input of T-09 and T-10. | Must | API tests: a value outside the range or not a multiple of 0.5 is refused; a new rating replaces the older one |
| FR-08.3 | T-08 | D-01, D-02, D-03 | The system shall let a user write a review of at most 5000 characters for a diary entry and mark it as containing spoilers. The review shall pass the content filter (FR-15.1) before it is stored. A spoiler review shall stay hidden until the reader chooses to show it. | Must | API tests: a review that is too long is refused; a review blocked by the filter is not saved. E2E test: a spoiler review stays hidden until "Show" is selected |
| FR-08.4 | T-08 | D-01, D-02, D-03 | The system shall let a user edit and delete their own diary entries, ratings and reviews, and shall update the shelves (FR-07.6) and statistics (FR-08.8) after the change. | Must | API tests: the owner can edit and delete an entry; another user's request to do so answers "not found"; the shelves and statistics change after an edit or delete |
| FR-08.5 | T-08 | D-01, D-02, D-03 | The system shall show a user's diary as a list of entries ordered by watch date (newest first) that can be filtered by year and month. Visitors see the diary only as the owner's diary privacy level allows (FR-02.3, FR-02.4). | Must | API test with a seeded diary: the order and filters give the expected entries; the privacy table test of FR-07.8 also covers the diary |
| FR-08.6 | T-08 | D-01, D-02, D-03 | The system shall let a user add a film to their watchlist and remove it, and shall remove a film from the watchlist automatically when the user logs it as watched. | Must | API tests: add and remove; after the film is logged it is no longer on the watchlist |
| FR-08.7 | T-08 | D-01, D-02, D-03 | The system shall show on each film page (T-05) the film's average Solaris rating and the reviews the viewer is allowed to see, newest first. Reviews of blocked users and removed reviews (FR-15.6) shall not be shown. | Should | With seeded reviews, the average matches the ratings, and private, blocked and removed reviews are missing from the list |
| FR-08.8 | T-08 | D-01, D-03 | The system shall show a user their statistics for a chosen year: the number of films and hours watched, films per month, the rating distribution, and the most-watched genres and directors. | Should | Use-case test with a seeded diary: every figure matches the value calculated by hand |
| FR-08.9 | T-08 | D-01, D-02 | The web app shall provide diary, log and review, watchlist and yearly statistics screens. The mobile app shall provide diary, log and review, and watchlist screens, and shall open the statistics page of the web app (the statistics screen is web only, WBS-8.3). | Must | E2E tests on the web and on Android and iOS: log a film with a rating and a review, edit it, add and remove a watchlist film; on the web, open the statistics |


#### 2.1.9 T-09 — Taste Matching

<!-- Owner: Yavuz Selim Kara -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-09.1 | T-09 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-09.2 | T-09 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.10 T-10 — Recommendations

<!-- Owner: Yavuz Selim Kara -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-10.1 | T-10 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-10.2 | T-10 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.11 T-11 — Chat Rooms & Private Messages

<!-- Owner: Taha Çali -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-11.1 | T-11 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-11.2 | T-11 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.12 T-12 — Notifications

<!-- Owner: Taha Çali -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-12.1 | T-12 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-12.2 | T-12 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.13 T-13 — Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-13.1 | T-13 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-13.2 | T-13 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.14 T-14 — Film Events

<!-- Owner: Ali Eren Çiftçi -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-14.1 | T-14 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-14.2 | T-14 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.15 T-15 — Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-15.1 | T-15 | D-01, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-15.2 | T-15 | D-01, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


**Functional requirement notes:**
[State relevant business rules, input/output expectations, or dependencies that clarify the requirements. Give each additional behavior its own requirement ID if it needs independent verification.]

### 2.2 Non-functional Requirements

<!-- Owner: Emre Yazıcı (collects the NFRs; each member sends the NFRs of their own features) -->

Describe the **quality attributes** and system-wide constraints relevant to the project. Where possible, state measurable conditions and how they will be evaluated; do not invent thresholds that the team has not agreed upon.

| Requirement ID | Quality attribute | Non-functional requirement (natural language) | Applies to | Verification / measurement |
|---|---|---|---|---|
| NFR-01 | Security | The system shall [enforce a specific access or data-protection rule]. | [Whole system / FR-##] | [Security check or test] |
| NFR-02 | Performance | The system shall [complete an operation within a defined limit under stated conditions]. | [Whole system / FR-##] | [Measured test and target] |
| NFR-03 | Usability | The system shall [satisfy a specific usability or accessibility criterion]. | [Target user type(s)] | [Usability/accessibility evaluation] |
| NFR-04 | Reliability | The system shall [handle a defined failure or availability condition]. | [Whole system / FR-##] | [Failure-recovery or reliability test] |
| NFR-05 | Maintainability | The system shall [meet an additional verifiable quality requirement]. | [Scope] | [Verification method] |

**Non-functional requirement notes / assumptions:**
[Define ambiguous terms, supported environments, external constraints, and any conditions under which requirements must hold.]

---

## 3. Use Cases

### 3.1 User Types

<!-- Owner: Yavuz Selim Kara -->

List every relevant **user profile or external actor** of the software.

| User type ID | User type / actor | Description and responsibilities | Goals / typical actions | Related requirement ID(s) |
|---|---|---|---|---|
| UT-01 | [User type 1] | [Who this user is and their role] | [Actions/goals] | [FR-##] |
| UT-02 | [User type 2] | [Who this user is and their role] | [Actions/goals] | [FR-##] |
| UT-03 | [External system or additional role, if applicable] | [How it interacts with the software] | [Actions/goals] | [FR-##] |

**Access or role distinctions:**
[Explain differences in permissions, knowledge, frequency of use, or other role-specific needs, if relevant.]

### 3.2 User Scenarios

Write a **short narrative for each scenario** above. Describe the persona's situation, intention, actions, the system's response, and the resulting outcome. These are readable stories; the formal, step-by-step specifications belong in Section 3.4.

#### Personas

<!-- Owner: Yavuz Selim Kara -->

| Persona ID | Persona name | User type ID | Short description |
|---|---|---|---|
| P-01 | [Persona name] | UT-01 | [Background and goals] |
| P-02 | [Persona name] | UT-02 | [Background and goals] |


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


#### SC-07.1 — Opening the doors of a new cinema (T-07 Cinema Profile)

<!-- Owner: Ahmet Enes Çiğdem -->

**Persona:** P-01 — Deniz
**Related requirements:** FR-07.1, FR-07.2, FR-07.4, FR-07.5, FR-07.6, FR-07.7, FR-07.8, FR-07.9

Deniz has logged about forty films but their profile still shows an empty lobby, and a new film twin wants to see Deniz's taste. Deniz opens their own cinema on the web app, uploads a photo from the phone gallery and picks four favorite films for the lobby, dragging them into the right order. The system shows the posters on the lobby wall and the watched films on the shelves. Deniz creates a custom list called "Rainy Sunday films" and adds six films to it. Two films from Deniz's watchlist that are not released in Turkey yet appear on the "Coming Soon" wall. Then Deniz opens the cinema of the new match from the match list, sorts their shelves by rating and opens their lists; one section that the match keeps private is not shown. The scenario ends when Deniz adds a film from the match's list to their own watchlist.


#### SC-08.1 — Logging the film of the night (T-08 Watch Diary & Reviews)

<!-- Owner: Ahmet Enes Çiğdem -->

**Persona:** P-01 — Deniz
**Related requirements:** FR-08.1, FR-08.2, FR-08.3, FR-08.4, FR-08.6, FR-08.8, FR-08.9

Deniz has just left a cinema after a film that was on their watchlist and wants to write down their thoughts before they fade. Deniz opens the film in the mobile app and selects "Log". The system fills in today's date. Deniz gives the film 4.5 stars, writes a short review about the ending and marks it as a spoiler. The system checks the review, saves the diary entry and removes the film from the watchlist. On the film page, other users see Deniz's review hidden behind a spoiler warning. The next day Deniz notices a typo and edits the review. At the end of the year Deniz opens the statistics on the web app and sees how many films and hours they watched, their busiest month and their most-watched director. The scenario ends when Deniz shares the link of their statistics page with a friend.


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
| US-01.2 | SC-01.1 | WBS-1.2 | As a [user type], [I want to ... so that ...]. | [FR-01.#] |
| US-01.3 | SC-01.1 | WBS-1.3 | As a [user type], [I want to ... so that ...]. | [FR-01.#] |

##### T-02 — Authorization & Security

<!-- Owner: Emre Yazıcı -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-02.1 | SC-02.1 | WBS-2.1 | As a [user type], [I want to ... so that ...]. | [FR-02.#] |
| US-02.2 | SC-02.1 | WBS-2.2 | As a [user type], [I want to ... so that ...]. | [FR-02.#] |
| US-02.3 | SC-02.1 | WBS-2.3 | As a [user type], [I want to ... so that ...]. | [FR-02.#] |

##### T-03 — Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-03.1 | SC-03.1 | WBS-3.1 | As a [user type], [I want to ... so that ...]. | [FR-03.#] |
| US-03.2 | SC-03.1 | WBS-3.2 | As a [user type], [I want to ... so that ...]. | [FR-03.#] |
| US-03.3 | SC-03.1 | WBS-3.3 | As a [user type], [I want to ... so that ...]. | [FR-03.#] |

##### T-04 — Admin Panel

<!-- Owner: Emre Yazıcı -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-04.1 | SC-04.1 | WBS-4.1 | As a [user type], [I want to ... so that ...]. | [FR-04.#] |
| US-04.2 | SC-04.1 | WBS-4.2 | As a [user type], [I want to ... so that ...]. | [FR-04.#] |

##### T-05 — Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-05.1 | SC-05.1 | WBS-5.1 | As a [user type], [I want to ... so that ...]. | [FR-05.#] |
| US-05.2 | SC-05.1 | WBS-5.2 | As a [user type], [I want to ... so that ...]. | [FR-05.#] |
| US-05.3 | SC-05.1 | WBS-5.3 | As a [user type], [I want to ... so that ...]. | [FR-05.#] |
| US-05.4 | SC-05.1 | WBS-5.4 | As a [user type], [I want to ... so that ...]. | [FR-05.#] |

##### T-06 — Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-06.1 | SC-06.1 | WBS-6.1 | As a [user type], [I want to ... so that ...]. | [FR-06.#] |
| US-06.2 | SC-06.1 | WBS-6.2 | As a [user type], [I want to ... so that ...]. | [FR-06.#] |
| US-06.3 | SC-06.1 | WBS-6.3 | As a [user type], [I want to ... so that ...]. | [FR-06.#] |

##### T-07 — Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-07.1 | SC-07.1 | WBS-7.1 | As a registered user, I want my favorites, shelves, lists and profile photo to be saved and shown to visitors only as my privacy settings allow, so that my cinema looks the same wherever it is opened and stays under my control. | FR-07.1–FR-07.8 |
| US-07.2 | SC-07.1 | WBS-7.2 | As a registered user, I want to arrange my cinema lobby, "Coming Soon" wall, shelves and lists and visit other users' cinemas in the web app, so that I can show my taste and discover the taste of others. | FR-07.1, FR-07.2, FR-07.5, FR-07.6, FR-07.7, FR-07.8, FR-07.9 |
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
| US-09.1 | SC-09.1 | WBS-9.1 | As a [user type], [I want to ... so that ...]. | [FR-09.#] |
| US-09.2 | SC-09.1 | WBS-9.2 | As a [user type], [I want to ... so that ...]. | [FR-09.#] |
| US-09.3 | SC-09.1 | WBS-9.3 | As a [user type], [I want to ... so that ...]. | [FR-09.#] |

##### T-10 — Recommendations

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-10.1 | SC-10.1 | WBS-10.1 | As a [user type], [I want to ... so that ...]. | [FR-10.#] |
| US-10.2 | SC-10.1 | WBS-10.2 | As a [user type], [I want to ... so that ...]. | [FR-10.#] |
| US-10.3 | SC-10.1 | WBS-10.3 | As a [user type], [I want to ... so that ...]. | [FR-10.#] |

##### T-11 — Chat Rooms & Private Messages

<!-- Owner: Taha Çali -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-11.1 | SC-11.1 | WBS-11.1 | As a [user type], [I want to ... so that ...]. | [FR-11.#] |
| US-11.2 | SC-11.1 | WBS-11.2 | As a [user type], [I want to ... so that ...]. | [FR-11.#] |
| US-11.3 | SC-11.1 | WBS-11.3 | As a [user type], [I want to ... so that ...]. | [FR-11.#] |

##### T-12 — Notifications

<!-- Owner: Taha Çali -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-12.1 | SC-12.1 | WBS-12.1 | As a [user type], [I want to ... so that ...]. | [FR-12.#] |
| US-12.2 | SC-12.1 | WBS-12.2 | As a [user type], [I want to ... so that ...]. | [FR-12.#] |
| US-12.3 | SC-12.1 | WBS-12.3 | As a [user type], [I want to ... so that ...]. | [FR-12.#] |

##### T-13 — Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-13.1 | SC-13.1 | WBS-13.1 | As a [user type], [I want to ... so that ...]. | [FR-13.#] |
| US-13.2 | SC-13.1 | WBS-13.2 | As a [user type], [I want to ... so that ...]. | [FR-13.#] |
| US-13.3 | SC-13.1 | WBS-13.3 | As a [user type], [I want to ... so that ...]. | [FR-13.#] |

##### T-14 — Film Events

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-14.1 | SC-14.1 | WBS-14.1 | As a [user type], [I want to ... so that ...]. | [FR-14.#] |
| US-14.2 | SC-14.1 | WBS-14.2 | As a [user type], [I want to ... so that ...]. | [FR-14.#] |
| US-14.3 | SC-14.1 | WBS-14.3 | As a [user type], [I want to ... so that ...]. | [FR-14.#] |

##### T-15 — Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-15.1 | SC-15.1 | WBS-15.1 | As a [user type], [I want to ... so that ...]. | [FR-15.#] |
| US-15.2 | SC-15.1 | WBS-15.2 | As a [user type], [I want to ... so that ...]. | [FR-15.#] |

##### T-16 — Setup, Infrastructure & Release

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| — | — | WBS-16.1 | [Core DB schema: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-16.2 | [CI/CD & staging: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-16.3 | [Web app shell: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-16.4 | [Flutter app shell: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-16.5 | [Design system: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-16.6 | [WebSocket base & room contract: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-16.7 | [Production deployment: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-16.8 | [Mobile release builds: explanation of why this technical activity does not require a user story] | — |

##### T-17 — Testing & Integration

<!-- Owner: Ahmet Enes Çiğdem -->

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
| — | — | WBS-18.2 | Requirement reports: this document and the Requirement Analysis report describe the system for the course (D-06). They add no system behavior. | — |
| — | — | WBS-18.3 | Software Design Report: it documents the architecture, database and UI design for the team and the instructors (D-06). It adds no system behavior. | — |
| — | — | WBS-18.4 | Software Test Report: it collects the test plans and results of every feature (D-06). It reports on the user stories but adds none. | — |
| — | — | WBS-18.5 | API docs & README: the API documentation (generated from the backend code, NFR-25) and the setup guide are for developers who run and integrate the system, not for its end users. | — |
| — | — | WBS-18.6 | Demo & presentation prep: the demo script, rehearsal and slides prepare the course presentation. They are not part of the software. | — |

### 3.3 Use Case Diagrams

Include **one diagram for the entire system** and **additional diagrams for each major software functionality**. Show actors, system boundaries, and use cases; ensure naming agrees with Sections 2 and 3.4.

#### 3.3.1 Whole-System Use Case Diagram

<!-- Owner: Yavuz Selim Kara (each member sends the use cases of their own features) -->

```mermaid
flowchart LR
    Actor1["User type 1"]
    Actor2["User type 2"]

    subgraph System["Solaris / system boundary"]
        UC01(["UC-01.1: Feature 1"])
        UC02(["UC-02.1: Feature 2"])
    end

    Actor1 --> UC01
    Actor2 --> UC02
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
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-01 / FR-01.1 / UC-01.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.3 Functionality-Specific Use Case Diagram — T-02 Authorization & Security

<!-- Owner: Emre Yazıcı -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Authorization & Security / system boundary"]
        UC1(["UC-02.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-02 / FR-02.1 / UC-02.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.4 Functionality-Specific Use Case Diagram — T-03 Verified Accounts

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Verified Accounts / system boundary"]
        UC1(["UC-03.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-03 / FR-03.1 / UC-03.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.5 Functionality-Specific Use Case Diagram — T-04 Admin Panel

<!-- Owner: Emre Yazıcı -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Admin Panel / system boundary"]
        UC1(["UC-04.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-04 / FR-04.1 / UC-04.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.6 Functionality-Specific Use Case Diagram — T-05 Film Database & Where to Watch

<!-- Owner: Mehmet Akif Dündar -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Film Database & Where to Watch / system boundary"]
        UC1(["UC-05.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-05 / FR-05.1 / UC-05.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.7 Functionality-Specific Use Case Diagram — T-06 Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Upcoming Releases / system boundary"]
        UC1(["UC-06.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-06 / FR-06.1 / UC-06.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.8 Functionality-Specific Use Case Diagram — T-07 Cinema Profile

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
flowchart LR
    U["UT-01 Registered user"]
    V["UT-01 Visiting user (or guest)"]

    subgraph System["Cinema Profile / system boundary"]
        UC1(["UC-07.1: Build my cinema profile"])
        Fav(["Choose favorite films"])
        Photo(["Upload a profile photo"])
        Lists(["Manage custom lists"])
        UC2(["UC-07.2: Visit another user's cinema"])
        Shelves(["Browse the shelves"])
        Priv(["Apply privacy levels and blocks (T-02)"])
    end

    U --> UC1
    Fav -.->|«extend»| UC1
    Photo -.->|«extend»| UC1
    Lists -.->|«extend»| UC1
    V --> UC2
    UC2 -.->|«include»| Priv
    Shelves -.->|«extend»| UC2
```

**Functionality covered:** T-07 / FR-07.1–FR-07.9 / UC-07.1, UC-07.2
**Diagram notes:** The owner builds their cinema (UC-07.1); choosing favorites, uploading a photo and managing lists are optional steps of it. Any user, or a guest for a public profile, can visit another cinema (UC-07.2). Every visit always applies the owner's privacy levels and blocks from T-02, so that use case is included. The shelves and the "Coming Soon" wall are built automatically from the diary and the watchlist (T-08), so the owner does not fill them by hand. Supabase Storage is part of the system, so it is not shown as an actor.


#### 3.3.9 Functionality-Specific Use Case Diagram — T-08 Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
flowchart LR
    U["UT-01 Registered user"]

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
**Diagram notes:** The main use case is logging a watched film (UC-08.1). A rating and a review are optional parts of a log. Every review is checked by the content filter of T-15 before it is stored. Logging a film also removes it from the watchlist. Managing the watchlist, browsing the diary, editing an entry and viewing the yearly statistics are separate goals of the same user; the statistics screen is web only.


#### 3.3.10 Functionality-Specific Use Case Diagram — T-09 Taste Matching

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Taste Matching / system boundary"]
        UC1(["UC-09.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-09 / FR-09.1 / UC-09.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.11 Functionality-Specific Use Case Diagram — T-10 Recommendations

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Recommendations / system boundary"]
        UC1(["UC-10.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-10 / FR-10.1 / UC-10.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.12 Functionality-Specific Use Case Diagram — T-11 Chat Rooms & Private Messages

<!-- Owner: Taha Çali -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Chat Rooms & Private Messages / system boundary"]
        UC1(["UC-11.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-11 / FR-11.1 / UC-11.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.13 Functionality-Specific Use Case Diagram — T-12 Notifications

<!-- Owner: Taha Çali -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Notifications / system boundary"]
        UC1(["UC-12.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-12 / FR-12.1 / UC-12.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.14 Functionality-Specific Use Case Diagram — T-13 Movie Nights

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Movie Nights / system boundary"]
        UC1(["UC-13.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-13 / FR-13.1 / UC-13.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.15 Functionality-Specific Use Case Diagram — T-14 Film Events

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Film Events / system boundary"]
        UC1(["UC-14.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-14 / FR-14.1 / UC-14.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.16 Functionality-Specific Use Case Diagram — T-15 Content Moderation

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Content Moderation / system boundary"]
        UC1(["UC-15.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-15 / FR-15.1 / UC-15.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


### 3.4 Use Cases

Write **at least one detailed use case for each feature/functional requirement from the Project Plan**, including **alternative flows**. One use case may reference multiple requirements if they form a single user goal, but no planned feature should be left undocumented. Use matching IDs across tables, diagrams, and use case descriptions.

#### 3.4.1 Use Case Coverage Matrix

<!-- Owner: Ahmet Enes Çiğdem (filled after all feature sections are merged) -->

| Project Plan task ID | Functional requirement ID(s) | Use case ID(s) | Scenario ID(s) |
|---|---|---|---|
| T-01 | FR-01.1, [FR-##] | UC-01.1 | SC-01.1 |
| T-02 | FR-02.1, [FR-##] | UC-02.1 | SC-02.1 |
| T-03 | FR-03.1–FR-03.6 | UC-03.1, UC-03.2 | SC-03.1 |
| T-04 | FR-04.1, [FR-##] | UC-04.1 | SC-04.1 |
| T-05 | FR-05.1, [FR-##] | UC-05.1 | SC-05.1 |
| T-06 | FR-06.1, [FR-##] | UC-06.1 | SC-06.1 |
| T-07 | FR-07.1–FR-07.9 | UC-07.1, UC-07.2 | SC-07.1 |
| T-08 | FR-08.1–FR-08.9 | UC-08.1 | SC-08.1 |
| T-09 | FR-09.1, [FR-##] | UC-09.1 | SC-09.1 |
| T-10 | FR-10.1–FR-10.4 | UC-10.1, UC-10.2 | SC-10.1, SC-13.1 |
| T-11 | FR-11.1, [FR-##] | UC-11.1 | SC-11.1 |
| T-12 | FR-12.1, [FR-##] | UC-12.1 | SC-12.1 |
| T-13 | FR-13.1, [FR-##] | UC-13.1 | SC-13.1 |
| T-14 | FR-14.1, [FR-##] | UC-14.1 | SC-14.1 |
| T-15 | FR-15.1, [FR-##] | UC-15.1 | SC-15.1 |
| T-16, T-17, T-18 | — | — | — |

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]


#### 3.4.8 UC-07.1 — Build my cinema profile (T-07 Cinema Profile)

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-07.1 |
| **Use case name** | Build my cinema profile |
| **Goal / Purpose** | The user sets up their profile as their own cinema, so that visitors see their taste at a glance |
| **Actor(s)** | UT-01 — Registered user |
| **Related Project Plan task(s)** | T-07 |
| **Related functional requirement(s)** | FR-07.1, FR-07.2, FR-07.3, FR-07.4, FR-07.6, FR-07.7, FR-07.9 |

**Pre-condition(s):**
The user is logged in and is not suspended.

**Main success flow:**

1. **Actor:** Opens their own cinema and selects "Edit lobby".
2. **System:** Shows the current profile photo, display name, bio and the four favorite slots.
3. **Actor:** Selects a new profile photo.
4. **System:** Compresses the photo on the device (NFR-16), checks its type and size, stores it and shows it in the lobby.
5. **Actor:** Searches for a film, puts it into a free favorite slot and drags the favorites into a new order.
6. **System:** Saves the favorites in the chosen order and shows their posters on the lobby wall.
7. **Actor:** Creates a custom list with a title and a description and adds films to it.
8. **System:** Checks the texts with the content filter (FR-15.1), saves the list and shows it among the profile's lists.
9. **System:** Shows the updated lobby with the shelves of watched films built from the diary.

**Alternative flows:**

- **A1 — All four favorite slots are full (branches from step 5):**
  1. The system asks the actor which favorite the new film replaces.
  2. The actor chooses one, and the flow returns to step 6.
- **A2 — The actor removes the photo (branches from step 3):**
  1. The actor selects "Remove photo".
  2. The system deletes the stored photo and shows the default image. The flow continues at step 5.
- **A3 — The diary is empty (branches from step 9):**
  1. The actor has not logged any film yet.
  2. The system shows empty shelves with a link to log a film (UC-08.1). The flow ends.

**Exception / error flows (if applicable):**

- **E1 — Invalid photo (occurs at step 4):** The file is not JPEG, PNG or WebP, or it is larger than 5 MB. The system refuses it with the reason and keeps the previous photo.
- **E2 — Text blocked by the content filter (occurs at step 8):** The system shows the reason and saves nothing. The actor can change the text and save again.
- **E3 — Storage is unavailable (occurs at step 4):** The system shows an error and asks the actor to try again later. The previous photo is kept.

**Post-condition(s):**
The profile shows the new photo, the favorites in the chosen order and the new list, and visitors see them as the actor's privacy levels allow.

##### UC-07.2 — Visit another user's cinema

| Field | Description |
|---|---|
| **Use case ID** | UC-07.2 |
| **Use case name** | Visit another user's cinema |
| **Goal / Purpose** | The visitor explores another user's taste through their lobby, shelves, lists and "Coming Soon" wall |
| **Actor(s)** | UT-01 — Registered user (visitor); a guest can visit public profiles |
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
6. **Actor:** Opens a custom list or the "Coming Soon" wall.
7. **System:** Shows the films of the list or the wall.

**Alternative flows:**

- **A1 — The visitor is a guest (branches from step 2):**
  1. The system shows only the sections whose level is public.
  2. Actions that need an account (match request, report, adding a film to a watchlist) ask the guest to log in. The flow continues at step 3.
- **A2 — The visitor is a match (branches from step 2):**
  1. The system also shows the sections whose level is "matches only". The flow continues at step 3.

**Exception / error flows (if applicable):**

- **E1 — The profile is hidden (occurs at step 2):** The profile is private, one of the users blocked the other, or the owner is suspended. The system answers "not found" (FR-02.5) and the flow ends.

**Post-condition(s):**
The visitor has seen only the content the owner's privacy levels allow, and nothing about the visit is changed in the owner's cinema.


#### 3.4.9 UC-08.1 — Log and review a film (T-08 Watch Diary & Reviews)

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-08.1 |
| **Use case name** | Log and review a film |
| **Goal / Purpose** | The user records that they watched a film, with a rating and a review, so that their diary, shelves, statistics, matches and recommendations stay up to date |
| **Actor(s)** | UT-01 — Registered user |
| **Related Project Plan task(s)** | T-08 |
| **Related functional requirement(s)** | FR-08.1, FR-08.2, FR-08.3, FR-08.4, FR-08.6, FR-08.9 |

**Pre-condition(s):**
The user is logged in and is not suspended, and the film exists in the film database (T-05).

**Main success flow:**

1. **Actor:** Opens the film page and selects "Log".
2. **System:** Shows the log form with today's date, the rating stars, a review field, and the "spoiler" and "rewatch" marks.
3. **Actor:** Sets the watch date, gives a rating, writes a review, marks it as a spoiler and submits the form.
4. **System:** Checks the date, the rating and the review length, and checks the review with the content filter (FR-15.1).
5. **System:** Saves the diary entry, sets the actor's current rating of the film, stores the review and removes the film from the actor's watchlist if it was there.
6. **System:** Confirms the log, shows the entry at the top of the diary and adds the film to the shelves. The review appears on the film page behind a spoiler warning, as the actor's privacy levels allow.

**Alternative flows:**

- **A1 — Log without a rating or review (branches from step 3):**
  1. The actor submits only the watch date.
  2. The system saves the entry without a rating or review. The flow continues at step 5.
- **A2 — The film was logged before (branches from step 2):**
  1. The system pre-selects the "rewatch" mark.
  2. A new entry is saved at step 5, and the new rating replaces the older rating (FR-08.2). The flow continues at step 3.
- **A3 — The actor edits or deletes an entry later (branches from step 6):**
  1. The actor opens the entry from the diary and changes or deletes it.
  2. The system saves the change and updates the shelves and statistics (FR-08.4). The flow ends.

**Exception / error flows (if applicable):**

- **E1 — Invalid date or rating (occurs at step 4):** The date is in the future or the rating is not a valid half-star value. The system refuses the log with the reason and keeps the form filled in.
- **E2 — Review blocked by the content filter (occurs at step 4):** The system shows the reason and saves nothing. The actor can change the review and submit again. In flag-only mode (FR-15.2) the review is saved and added to the moderator queue instead.
- **E3 — Connection lost (occurs at step 5):** The app shows an error and keeps the form content, so the actor can submit it again.

**Post-condition(s):**
The diary has the new entry, the actor's current rating of the film is the new rating, the film is not on the watchlist, and the statistics of that year include the film.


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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]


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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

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
[Describe the observable conditions under which this use case is considered successfully implemented.]

**Main success flow:**

1. **Actor:** [Starts the task by performing an action.]
2. **System:** [Responds with the relevant information or functionality.]
3. **Actor:** [Provides input or selects an option.]
4. **System:** [Validates/processes the input and performs the expected behavior.]
5. **System:** [Confirms the result or presents the completed outcome.]

**Alternative flows:**

- **A1 — [Alternative path title] (branches from step [N]):**
  1. [Explain the condition that causes this alternative.]
  2. [Describe actor/system interactions on this path.]
  3. [State whether the flow returns to main step [N] or ends with a different outcome.]
- **A2 — [Second alternative path title] (branches from step [N]):**
  1. [Explain the alternative condition and the resulting behavior.]
  2. [Specify the next step or termination condition.]

**Exception / error flows (if applicable):**

- **E1 — [Error condition] (occurs at step [N]):** [Describe the system response, user feedback, recovery action, and final state.]

**Post-condition(s):**
[Describe the observable conditions under which this use case is considered successfully implemented.]
