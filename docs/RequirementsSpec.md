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

<!--
Merge notes from Yavuz Selim Kara (not rendered):
- 3.3.1 Whole-System Use Case Diagram: the use case names of the other features (UC-01.1, UC-05.1, ...) are placeholders. When each owner names their main use case in 3.4, update the same name in the whole-system diagram.
- Extra use cases: UC-03.2 (Revoke a blue tick) and UC-10.2 (Get group recommendations) were added in 3.4.4 and 3.4.11. Ahmet Enes: add them to the 3.4.1 Use Case Coverage Matrix (T-03 and T-10 rows).
- Ali Eren: US-10.4 and UC-10.2 refer to the Movie Night scenario SC-13.1 and use case UC-13.1. Keep these IDs in the T-13 sections, and use UC-10.2 for the group recommendation step of UC-13.1.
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

Introduce the project briefly, explain the purpose of this document, provide information about the following sections.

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
| FR-03.1 | T-03 | D-01, D-02, D-03 | The system shall let a registered user submit a verification application with an account type (film club, independent cinema, festival or critic), a description and a supporting link, from the web or mobile app. | Must | An application submitted on web and on mobile is stored as pending and listed in the admin panel |
| FR-03.2 | T-03 | D-01, D-02, D-03 | The system shall show the applicant the status of their application (pending, approved or rejected). | Should | The status shown to the user matches the admin's decision after an approval and after a rejection |
| FR-03.3 | T-03 | D-01, D-03 | The system shall let an admin approve or reject a pending verification application. | Must | API tests: approval makes the user verified; rejection leaves the user unverified; the same request from a non-admin is refused |
| FR-03.4 | T-03 | D-01, D-02, D-03 | The system shall display a blue tick next to a verified user's name on their profile and in chat rooms. | Must | After approval the blue tick appears on the profile and in a chat room on web and mobile |
| FR-03.5 | T-03 | D-01, D-03 | The system shall let an admin revoke a user's blue tick. | Must | After revocation the blue tick disappears on web and mobile and the user can no longer create a public room |
| FR-03.6 | T-03 | D-03 | The system shall allow only verified users to create public chat rooms. | Must | API test: a public-room request from an unverified user is refused; the same request from a verified user succeeds |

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
| FR-07.1 | T-07 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-07.2 | T-07 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.8 T-08 — Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-08.1 | T-08 | D-01, D-02, D-03 | The system shall [perform an observable action] when [actor/condition]. | [Must/Should/Could] | [How successful behavior will be checked] |
| FR-08.2 | T-08 | D-01, D-02, D-03 | The system shall [perform another action] when [actor/condition]. | [Must/Should/Could] | [Expected result or test] |


#### 2.1.9 T-09 — Taste Matching

<!-- Owner: Yavuz Selim Kara -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-09.1 | T-09 | D-03 | The system shall periodically compute a similarity score between users from their film ratings. | Must | Unit tests on known rating sets give the expected scores; scores are refreshed after each run of the job |
| FR-09.2 | T-09 | D-01, D-02, D-03 | The system shall show a user a "Find your film twin" list of the users with the highest similarity scores, together with each score. | Must | The list is ordered by score and matches the computed scores |
| FR-09.3 | T-09 | D-01, D-02, D-03 | The system shall show, for a suggested user, their shared favorite films and the films the suggested user rated highly that the viewing user has not watched. | Must | With seeded data, the films shown match the two users' ratings and diaries |
| FR-09.4 | T-09 | D-01, D-02, D-03 | The system shall create a match between two users only after one user sends a match request and the other user approves it. | Must | A match exists after approval; no match exists while the request is pending or after it is declined |
| FR-09.5 | T-09 | D-03 | The system shall allow private messages only between matched users. | Must | API test: a private message to a user who is not a match is refused |
| FR-09.6 | T-09 | D-03 | The system shall not suggest a user to someone they have blocked or have been blocked by. | Must | With a block in place, neither user appears in the other's "Find your film twin" list |

#### 2.1.10 T-10 — Recommendations

<!-- Owner: Yavuz Selim Kara -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-10.1 | T-10 | D-01, D-02, D-03 | The system shall show each user a "For you" list of films they have not logged as watched, ranked by their predicted rating, computed from their own ratings and the ratings of users with a similar taste. | Must | With seeded data, the list contains no watched films and follows the predicted ratings |
| FR-10.2 | T-10 | D-01, D-02, D-03 | The system shall show on each film page a "People who liked this also liked" list of films. | Must | The list appears on web and mobile film pages and is built from the ratings of users who rated that film highly |
| FR-10.3 | T-10 | D-03 | The system shall produce, for a Movie Night, a ranked list of candidate films that suit all of its participants. | Must | With seeded participants, the candidates are ranked by the group's predicted ratings |
| FR-10.4 | T-10 | D-01, D-02, D-03 | The system shall show popular films instead of personalized recommendations when a user has too few ratings or the recommendation engine is unavailable. | Must | A new user, and a test with the engine turned off, both receive the popular-films list |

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
| UT-01 | Registered user | A film enthusiast, student or member of a friend group with a Solaris account. Can be the owner or a moderator of the chat rooms they create or are appointed to | Log, rate and review films, build their cinema profile, find film twins, chat, plan Movie Nights and Film Events | FR-01.x, FR-02.x, FR-05.x–FR-14.x |
| UT-02 | Verified user | A registered user with a blue tick: a film club, independent cinema, festival or critic | Everything a registered user does, plus opening public chat rooms | FR-03.x, FR-11.x |
| UT-03 | Moderator | A user with the platform Moderator role | Review reported content in the moderator queue, remove content, suspend users | FR-02.x, FR-15.x |
| UT-04 | Admin | A user with the platform Admin role | Manage users and roles, suspend users, review verification applications, revoke blue ticks, view platform statistics | FR-03.x, FR-04.x |
| UT-05 | TMDB API | External film data service | Supplies films, people, credits, release dates and watch providers | FR-05.x, FR-06.x |
| UT-06 | Google sign-in | External identity provider | Authenticates users who choose to sign in with Google | FR-01.x |

**Access or role distinctions:**
- User, Moderator and Admin are the platform roles (T-02). A verified user is a registered user with a blue tick, not a separate role.
- Room owner and room moderator are roles inside a single chat room, held by registered users.
- Admin and moderation screens are available on the web app only. Every other feature is available on web and mobile.
- Profile privacy levels (public, matches only, private) and blocking limit what other users can see.

### 3.2 User Scenarios

Write a **short narrative for each scenario** above. Describe the persona's situation, intention, actions, the system's response, and the resulting outcome. These are readable stories; the formal, step-by-step specifications belong in Section 3.4.

#### Personas

<!-- Owner: Yavuz Selim Kara -->

| Persona ID | Persona name | User type ID | Short description |
|---|---|---|---|
| P-01 | Deniz | UT-01 | A university student who watches three or four films a week, logs every film and wants to meet people with a similar taste. Uses the mobile app most of the time. |
| P-02 | Kadraj Film Club | UT-02 | A student film club that organizes screenings and festival visits. A club officer manages the account and wants a public room for the club's audience. |
| P-03 | Can | UT-03 | A volunteer moderator who checks the moderator queue a few times a day on the web app. |
| P-04 | Ece | UT-04 | The platform administrator, who manages users and reviews blue tick applications in the web admin panel. |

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


#### SC-03.1 — A film club gets the blue tick (T-03 Verified Accounts)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** P-02 — Kadraj Film Club
**Related requirements:** FR-03.1, FR-03.2, FR-03.3, FR-03.4, FR-03.6

The Kadraj Film Club wants to open a public room where anyone can join its screening discussions, but only verified users can open public rooms. The club officer opens the verification form in the web app, chooses "film club" as the account type, describes the club and adds a link to the club's website. The system saves the application as pending and shows its status in the account settings. Ece (P-04) reviews the application in the admin panel and approves it. The next time the club officer opens the app, the application shows "approved", and a blue tick appears next to the club's name on its profile and in chat rooms. The scenario ends when the club creates its first public room.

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


#### SC-09.1 — Finding a film twin (T-09 Taste Matching)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** P-01 — Deniz
**Related requirements:** FR-09.1, FR-09.2, FR-09.3, FR-09.4, FR-09.5

Deniz has rated about forty films and wants to find someone with a similar taste to talk about films with. Deniz opens the "Find your film twin" screen in the mobile app. The system lists the users with the highest similarity scores, each with the score. Deniz opens the first suggestion and sees the films they both put among their favorites, and a list of films the other user loved that Deniz has not seen yet. Deniz sends a match request. The other user approves it, and both users now see each other as a match. The scenario ends when Deniz sends the first private message to the new match.

#### SC-10.1 — Picking a film for the evening (T-10 Recommendations)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** P-01 — Deniz
**Related requirements:** FR-10.1, FR-10.2, FR-10.4

On a Friday evening, Deniz wants to pick a film to watch. Deniz opens the "For you" shelf in the web app. The system lists films Deniz has not watched, ranked by how much Deniz is predicted to like them, based on Deniz's ratings and the ratings of users with a similar taste. Deniz opens one of the films and scrolls to "People who liked this also liked", which shows related films. Deniz adds one of them to the watchlist. The scenario ends when Deniz chooses a film from the shelf for the evening.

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
| US-03.1 | SC-03.1 | WBS-3.1 | As an admin, I want to approve, reject and revoke verification applications so that only real film organizations and critics carry the blue tick. | FR-03.3, FR-03.5, FR-03.6 |
| US-03.2 | SC-03.1 | WBS-3.2 | As a film club, I want to apply for a blue tick and follow my application in the web app so that I can open a public room for my audience. | FR-03.1, FR-03.2, FR-03.4 |
| US-03.3 | SC-03.1 | WBS-3.3 | As a critic using the mobile app, I want to apply for a blue tick and see the blue tick on verified accounts so that users can recognize official accounts. | FR-03.1, FR-03.4 |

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
| US-07.1 | SC-07.1 | WBS-7.1 | As a [user type], [I want to ... so that ...]. | [FR-07.#] |
| US-07.2 | SC-07.1 | WBS-7.2 | As a [user type], [I want to ... so that ...]. | [FR-07.#] |
| US-07.3 | SC-07.1 | WBS-7.3 | As a [user type], [I want to ... so that ...]. | [FR-07.#] |

##### T-08 — Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-08.1 | SC-08.1 | WBS-8.1 | As a [user type], [I want to ... so that ...]. | [FR-08.#] |
| US-08.2 | SC-08.1 | WBS-8.2 | As a [user type], [I want to ... so that ...]. | [FR-08.#] |
| US-08.3 | SC-08.1 | WBS-8.3 | As a [user type], [I want to ... so that ...]. | [FR-08.#] |

##### T-09 — Taste Matching

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-09.1 | SC-09.1 | WBS-9.1 | As a registered user, I want the system to calculate how similar my film taste is to other users' taste so that my match suggestions are meaningful. | FR-09.1, FR-09.4, FR-09.5, FR-09.6 |
| US-09.2 | SC-09.1 | WBS-9.2 | As a registered user, I want to see my film twins with our shared favorites and send a match request in the web app so that I can meet people with a similar taste. | FR-09.2, FR-09.3, FR-09.4 |
| US-09.3 | SC-09.1 | WBS-9.3 | As a registered user, I want to see my film twins and approve match requests in the mobile app so that I can match with people wherever I am. | FR-09.2, FR-09.3, FR-09.4 |

##### T-10 — Recommendations

<!-- Owner: Yavuz Selim Kara -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-10.1 | SC-10.1 | WBS-10.1 | As a registered user, I want recommendations based on my ratings and on users with a similar taste so that I find films I am likely to enjoy. | FR-10.1, FR-10.2, FR-10.4 |
| US-10.2 | SC-10.1 | WBS-10.2 | As a registered user, I want a "For you" shelf and an "also liked" list on film pages in the web app so that I can choose my next film quickly. | FR-10.1, FR-10.2 |
| US-10.3 | SC-10.1 | WBS-10.3 | As a registered user, I want the same recommendations in the mobile app so that I can choose a film on my phone. | FR-10.1, FR-10.2 |
| US-10.4 | SC-13.1 | WBS-10.1 | As a Movie Night participant, I want candidate films that suit the whole group so that we can agree on a film quickly. | FR-10.3 |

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
| — | — | WBS-17.1 | [Test-first strategy: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-17.2 | [E2E tests: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-17.3 | [Integration testing: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-17.4 | [Test & demo data: explanation of why this technical activity does not require a user story] | — |

##### T-18 — Project Management & Documentation

<!-- Owner: Ahmet Enes Çiğdem -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| — | — | WBS-18.1 | [Project management: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-18.2 | [Requirement reports: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-18.3 | [Software Design Report: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-18.4 | [Software Test Report: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-18.5 | [API docs & README: explanation of why this technical activity does not require a user story] | — |
| — | — | WBS-18.6 | [Demo & presentation prep: explanation of why this technical activity does not require a user story] | — |

### 3.3 Use Case Diagrams

Include **one diagram for the entire system** and **additional diagrams for each major software functionality**. Show actors, system boundaries, and use cases; ensure naming agrees with Sections 2 and 3.4.

#### 3.3.1 Whole-System Use Case Diagram

<!-- Owner: Yavuz Selim Kara (each member sends the use cases of their own features) -->

```mermaid
flowchart LR
    U["UT-01 Registered user"]
    V["UT-02 Verified user"]
    Mod["UT-03 Moderator"]
    Adm["UT-04 Admin"]

    subgraph System["Solaris / system boundary"]
        UC01(["UC-01.1: Register and log in"])
        UC02(["UC-02.1: Manage privacy, block and report"])
        UC03(["UC-03.1: Apply for a verified account"])
        UC04(["UC-04.1: Manage users and verification requests"])
        UC05(["UC-05.1: Browse and search films"])
        UC06(["UC-06.1: Follow upcoming releases"])
        UC07(["UC-07.1: Build and visit cinema profiles"])
        UC08(["UC-08.1: Log and review a film"])
        UC09(["UC-09.1: Find a film twin"])
        UC10(["UC-10.1: Get film recommendations"])
        UC11(["UC-11.1: Chat in rooms and private messages"])
        UC12(["UC-12.1: Receive notifications"])
        UC13(["UC-13.1: Plan a Movie Night"])
        UC14(["UC-14.1: Plan a Film Event"])
        UC15(["UC-15.1: Review reported content"])
    end

    TMDB["UT-05 TMDB API"]
    G["UT-06 Google sign-in"]

    V -->|is a| U
    U --> UC01
    U --> UC02
    U --> UC03
    U --> UC05
    U --> UC06
    U --> UC07
    U --> UC08
    U --> UC09
    U --> UC10
    U --> UC11
    U --> UC12
    U --> UC13
    U --> UC14
    V --> UC11
    Mod --> UC15
    Adm --> UC04
    Adm --> UC15
    UC01 --- G
    UC05 --- TMDB
    UC06 --- TMDB
```

**Whole-system diagram notes:**
- Every Project Plan feature task (T-01 to T-15) has one main use case in the diagram. The detailed use cases are in Section 3.4, and the feature diagrams in Sections 3.3.2–3.3.16 show their supporting use cases.
- A verified user is a registered user with a blue tick ("is a"). The extra link from the verified user to UC-11.1 stands for opening public chat rooms.
- The admin can also suspend users from the moderation queue, so the admin is linked to UC-15.1 as well as UC-04.1.
- TMDB and Google sign-in are external systems. They take part in a use case but never start one.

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
    U["UT-01 Registered user"]
    V["UT-02 Verified user"]
    Adm["UT-04 Admin"]

    subgraph System["Verified Accounts / system boundary"]
        UC1(["UC-03.1: Apply for a verified account"])
        Status(["View application status"])
        Review(["Approve or reject an application"])
        UC2(["UC-03.2: Revoke a blue tick"])
        Public(["Open a public chat room (T-11)"])
    end

    U --> UC1
    U --> Status
    Status -.->|«extend»| UC1
    Adm --> Review
    UC1 -.->|«include»| Review
    Adm --> UC2
    V --> Public
```

**Functionality covered:** T-03 / FR-03.1–FR-03.6 / UC-03.1, UC-03.2
**Diagram notes:** A registered user applies (UC-03.1) and can check the status of the application. Every application is completed by an admin's approval or rejection. After approval the user becomes a verified user, who can open public chat rooms; the room itself belongs to T-11. The admin can later revoke the blue tick (UC-03.2).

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
    Actor1["Relevant user type"]

    subgraph System["Cinema Profile / system boundary"]
        UC1(["UC-07.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-07 / FR-07.1 / UC-07.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.9 Functionality-Specific Use Case Diagram — T-08 Watch Diary & Reviews

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
flowchart LR
    Actor1["Relevant user type"]

    subgraph System["Watch Diary & Reviews / system boundary"]
        UC1(["UC-08.1: Main user goal"])
        Support(["Supporting use case, if relevant"])
    end

    Actor1 --> UC1
    UC1 -.->|«include»| Support
```

**Functionality covered:** T-08 / FR-08.1 / UC-08.1
**Diagram notes:** [Explain what is shown. Remove the illustrative `<<include>>` relationship unless it is accurate for your project.]


#### 3.3.10 Functionality-Specific Use Case Diagram — T-09 Taste Matching

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    U["UT-01 Registered user"]
    O["UT-01 Other registered user"]

    subgraph System["Taste Matching / system boundary"]
        UC1(["UC-09.1: Find a film twin"])
        Compare(["Compare shared favorites and unseen films"])
        Request(["Send a match request"])
        Approve(["Approve or decline a match request"])
        Message(["Send a private message (T-11)"])
    end

    U --> UC1
    UC1 -.->|«include»| Compare
    Request -.->|«extend»| UC1
    O --> Approve
    U --> Message
```

**Functionality covered:** T-09 / FR-09.1–FR-09.6 / UC-09.1
**Diagram notes:** The user opens the film twin list (UC-09.1), which always shows the shared favorites and unseen films of a suggestion. Sending a match request is optional. The other user approves or declines it. Private messages (T-11) are possible only after approval. The similarity scores come from a periodic job inside the system, so the job is not shown as an actor.

#### 3.3.11 Functionality-Specific Use Case Diagram — T-10 Recommendations

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart LR
    U["UT-01 Registered user"]

    subgraph System["Recommendations / system boundary"]
        UC1(["UC-10.1: Get film recommendations"])
        Also(["View 'also liked' films"])
        Popular(["Show popular films"])
        Night(["Plan a Movie Night (UC-13.1)"])
        UC2(["UC-10.2: Get group recommendations"])
    end

    U --> UC1
    U --> Also
    Popular -.->|«extend»| UC1
    U --> Night
    Night -.->|«include»| UC2
```

**Functionality covered:** T-10 / FR-10.1–FR-10.4 / UC-10.1, UC-10.2
**Diagram notes:** The user gets a personalized "For you" list (UC-10.1) and sees "also liked" films on film pages. When the user has too few ratings or the engine is unavailable, popular films are shown instead. Planning a Movie Night (T-13) always includes group recommendations (UC-10.2).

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


#### 3.4.4 UC-03.1 — Apply for a verified account (T-03 Verified Accounts)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-03.1 |
| **Use case name** | Apply for a verified account |
| **Goal / Purpose** | A film club, independent cinema, festival or critic gets the blue tick, so that users can recognize the account and it can open public chat rooms |
| **Actor(s)** | UT-01 — Registered user (primary); UT-04 — Admin (secondary) |
| **Related Project Plan task(s)** | T-03 |
| **Related functional requirement(s)** | FR-03.1, FR-03.2, FR-03.3, FR-03.4, FR-03.6 |

**Pre-condition(s):**
The user is logged in, is not verified and has no pending application.

**Main success flow:**

1. **Actor:** Opens the verification form from the account settings on web or mobile.
2. **System:** Shows the form with the account types (film club, independent cinema, festival, critic), a description field and a supporting link field.
3. **Actor:** Fills in the form and submits it.
4. **System:** Validates the fields, saves the application as pending and shows the status "pending" in the account settings.
5. **Admin:** Opens the verification requests in the admin panel and approves the application.
6. **System:** Marks the user as verified, shows the blue tick on the user's profile and in chat rooms on web and mobile, and changes the status to "approved".

**Alternative flows:**

- **A1 — The admin rejects the application (branches from step 5):**
  1. The admin rejects the application.
  2. The system sets the status to "rejected" and shows it to the user.
  3. The flow ends without a blue tick. The user can submit a new application later.
- **A2 — The user already has a pending application (branches from step 1):**
  1. The system shows the status of the pending application instead of the form.
  2. The flow ends.

**Exception / error flows (if applicable):**

- **E1 — Invalid input (occurs at step 4):** A required field is empty or the link is not a valid URL. The system marks the field, saves nothing and returns to step 3.

**Post-condition(s):**
The user has the blue tick on web and mobile and can create public chat rooms.

##### UC-03.2 — Revoke a blue tick

| Field | Description |
|---|---|
| **Use case ID** | UC-03.2 |
| **Use case name** | Revoke a blue tick |
| **Goal / Purpose** | The admin removes the blue tick from an account that should no longer be verified |
| **Actor(s)** | UT-04 — Admin |
| **Related Project Plan task(s)** | T-03, T-04 |
| **Related functional requirement(s)** | FR-03.5 |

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

**Post-condition(s):**
The user has no blue tick and can no longer create public chat rooms.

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


#### 3.4.10 UC-09.1 — Find a film twin (T-09 Taste Matching)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-09.1 |
| **Use case name** | Find a film twin |
| **Goal / Purpose** | The user finds people with a similar film taste and becomes a match with one of them, so that they can talk about films |
| **Actor(s)** | UT-01 — Registered user (primary); UT-01 — Other registered user (secondary) |
| **Related Project Plan task(s)** | T-09 |
| **Related functional requirement(s)** | FR-09.1, FR-09.2, FR-09.3, FR-09.4, FR-09.5, FR-09.6 |

**Pre-condition(s):**
The user is logged in, and the periodic job has computed similarity scores for the user.

**Main success flow:**

1. **Actor:** Opens the "Find your film twin" screen.
2. **System:** Lists the users with the highest similarity scores, with each score. Users who blocked the actor or were blocked by the actor are not listed.
3. **Actor:** Selects a suggested user.
4. **System:** Shows the similarity score, the shared favorite films and the films the suggested user rated highly that the actor has not watched. What is shown follows the suggested user's privacy level.
5. **Actor:** Sends a match request.
6. **System:** Saves the request as pending and notifies the other user.
7. **Other user:** Approves the request.
8. **System:** Creates the match, shows each user in the other's matches and allows private messages between them.

**Alternative flows:**

- **A1 — Not enough ratings (branches from step 2):**
  1. The actor has rated too few films for a similarity score.
  2. The system asks the actor to rate more films and links to the watch diary.
  3. The flow ends.
- **A2 — The other user declines (branches from step 7):**
  1. The other user declines the request.
  2. The system removes the request. No match is created, and private messages stay disabled.
  3. The flow ends.
- **A3 — The users are already matched (branches from step 4):**
  1. The system shows a "Message" action instead of "Send match request".
  2. The flow continues in the chat feature (T-11).

**Exception / error flows (if applicable):**

- **E1 — The other user blocks the actor (occurs at step 7):** The system removes the pending request, and each user disappears from the other's list. No match is created.

**Post-condition(s):**
The two users are a match and can send private messages to each other.

#### 3.4.11 UC-10.1 — Get film recommendations (T-10 Recommendations)

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-10.1 |
| **Use case name** | Get film recommendations |
| **Goal / Purpose** | The user discovers films they are likely to enjoy |
| **Actor(s)** | UT-01 — Registered user |
| **Related Project Plan task(s)** | T-10 |
| **Related functional requirement(s)** | FR-10.1, FR-10.2, FR-10.4 |

**Pre-condition(s):**
The user is logged in.

**Main success flow:**

1. **Actor:** Opens the "For you" shelf on web or mobile.
2. **System:** Finds films the actor has not logged as watched and ranks them by the actor's predicted rating.
3. **System:** Shows the films as a shelf of posters.
4. **Actor:** Opens one of the films.
5. **System:** Shows the film page with a "People who liked this also liked" list.
6. **Actor:** Adds a film to the watchlist or opens another recommended film.

**Alternative flows:**

- **A1 — Too few ratings (branches from step 2):**
  1. The actor has too few ratings for personalized recommendations.
  2. The system selects popular films instead and asks the actor to rate more films.
  3. The flow returns to step 3.
- **A2 — Starting from a film page (branches from step 1):**
  1. The actor opens any film page.
  2. The system shows the "People who liked this also liked" list.
  3. The flow continues from step 6.

**Exception / error flows (if applicable):**

- **E1 — The recommendation engine is unavailable (occurs at step 2):** The system shows popular films instead, without an error message, and the flow continues from step 3.

**Post-condition(s):**
The actor sees a list of recommended films and can open them or add them to the watchlist.

##### UC-10.2 — Get group recommendations

| Field | Description |
|---|---|
| **Use case ID** | UC-10.2 |
| **Use case name** | Get group recommendations |
| **Goal / Purpose** | The participants of a Movie Night get candidate films that suit the whole group |
| **Actor(s)** | UT-01 — Registered user (Movie Night creator) |
| **Related Project Plan task(s)** | T-10, T-13 |
| **Related functional requirement(s)** | FR-10.3, FR-10.4 |

**Pre-condition(s):**
A Movie Night has been created in a chat room or a private message, and its participants have joined (UC-13.1).

**Main success flow:**

1. **Actor:** Asks for candidate films while setting up the Movie Night.
2. **System:** Predicts each participant's rating for films the participants have not logged as watched.
3. **System:** Ranks the films by how well they suit the whole group and returns the candidate list.
4. **System:** Shows the candidates to the participants for swipe voting, which continues in UC-13.1.

**Alternative flows:**

- **A1 — The participants have too few ratings (branches from step 2):**
  1. The system fills the candidate list with popular films.
  2. The flow continues from step 4.

**Post-condition(s):**
A ranked list of candidate films is ready for swipe voting.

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
