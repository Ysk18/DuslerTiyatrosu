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

[Embed the screen mock-up here: design frame `M-TWINS-02` (T-09, T-10, T-03), saved as `images/requirements-analysis/ui-07-<name>.png`.]

[Explain who uses the screen, what each visible element does, how users reach and leave the screen, and how its interactions support the linked user stories and components. Describe any important feedback or error states shown.]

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
