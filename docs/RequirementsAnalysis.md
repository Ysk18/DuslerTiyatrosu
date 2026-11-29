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
