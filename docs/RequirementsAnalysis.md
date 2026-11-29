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

**Persona:** P-05 — Kadraj Film Club
**Related requirements:** FR-03.1, FR-03.2, FR-03.3, FR-03.4, FR-03.6

The Kadraj Film Club wants to open a public room where anyone can join its screening discussions, but only verified users can open public rooms. The club officer opens the verification form in the web app, chooses "film club" as the account type, describes the club in a few sentences and adds the `https` link of the club's website. The system checks the fields, saves the application as pending and shows its status in the account settings; while it is pending, the form cannot be sent again. Selin (P-02) reviews the application in the admin panel and approves it. The next time the club officer opens the app, the application shows "approved", and a blue tick appears next to the club's name wherever it is shown: on its profile, in chat rooms and in other users' film twin lists. The scenario ends when the club creates its first public room.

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

**Persona:** P-04 — Deniz
**Related requirements:** FR-09.1, FR-09.2, FR-09.3, FR-09.4, FR-09.5, FR-09.6

Deniz has rated about forty films and wants to find someone with a similar taste to talk about films with. Deniz opens the "Find your film twin" screen in the mobile app. The system lists the users with the highest similarity scores, best first; each card shows the user's name with a blue tick if they are verified, the match percentage, the posters of a few shared favorites and how many favorites they share. Users Deniz has blocked, and users who keep their ratings out of film twins, are not on the list. Deniz opens the first suggestion and sees the films they both put among their favorites, and a list of films the other user loved that Deniz has not seen yet. Deniz sends a match request, and the card now shows "Request sent". The other user finds the request under "Requests" and accepts it; both users see "You're matched" and find each other under "Matches". The scenario ends when Deniz sends the first private message to the new match.

#### SC-10.1 — Picking a film for the evening (T-10 Recommendations)

<!-- Owner: Yavuz Selim Kara -->

**Persona:** P-04 — Deniz
**Related requirements:** FR-10.1, FR-10.2, FR-10.4

On a Friday evening, Deniz wants to pick a film to watch. Deniz opens the "For you" shelf in the web app. The system lists films Deniz has neither rated nor logged in the diary, ranked by how much Deniz is predicted to like them, based on Deniz's ratings and the ratings of users with a similar taste. Deniz opens one of the films and scrolls to "People who liked this also liked", which shows the films most often liked by the users who liked this one. Deniz adds one of them to the watchlist. The scenario ends when Deniz chooses a film from the shelf for the evening. (A friend who has just joined and rated only a few films sees the popular films on the same shelf, with a note to rate more films.)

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

##### T-02 — Authorization & Security

<!-- Owner: Emre Yazıcı -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-02.1 | SC-02.1 | WBS-2.1 | As a [user type], [I want to ... so that ...]. | [FR-02.#] |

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

[Embed the screen mock-up here: design frame `M-CHAT-10` (T-11, T-12), saved as `images/requirements-analysis/ui-08-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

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
