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
| FR-05.1 | T-05 | D-03, D-04 | The system shall import films, people (directors and actors), credits, genres and watch providers from the TMDB API into its own database, keep the import within TMDB's rate limits, and record the result of each import run. | Must | After the seed import, the seed catalogue is in the database and can be searched; each run is recorded with its start and end time, the number of imported records and its errors; an importer test with a mocked TMDB that answers "too many requests" slows down and retries. |
| FR-05.2 | T-05 | D-03, D-04 | The system shall refresh the imported films, people and watch providers from TMDB once a night and add the films that are new on TMDB. | Must | Integration test with a mocked TMDB: after a sync run, a changed film title is updated and a new film is in the catalogue. |
| FR-05.3 | T-05 | D-01, D-02, D-03 | The system shall show, for each film, a film page with its poster, title, original title, release year, runtime, genres, overview, director(s) and main cast, together with the TMDB attribution. | Must | E2E test on web and mobile: the page of a seeded film shows every field with the values in the database; director and cast names link to their person pages. |
| FR-05.4 | T-05 | D-01, D-02, D-03 | The system shall show, for each director or actor, a person page with their photo, short biography and filmography, grouped by role (director, actor) and ordered by release year. | Must | The page of a seeded person lists every film in their credits in year order, and each film links to its film page. |
| FR-05.5 | T-05 | D-01, D-02, D-03 | The system shall let a user search the catalogue by film title and by person name, and return the matching films and people. | Must | API tests: a full title, a part of a title and a person's name return the expected films and people; a query with no match returns an empty result. |
| FR-05.6 | T-05 | D-01, D-02, D-03 | The system shall let a user filter films by genre, release year (a single year or a range), director and actor, and combine these filters with a search. | Must | API table test: each filter, and a combination of filters with a search query, return only the films that meet all of them. |
| FR-05.7 | T-05 | D-01, D-02, D-03 | The system shall show on each film page a "Where to watch" section that lists the platforms where the film is available in the user's selected country, grouped as stream, rent and buy, with each platform's icon and the JustWatch attribution. | Must | For a seeded film with provider data, the listed platforms and groups match the database for the selected country. |
| FR-05.8 | T-05 | D-01, D-03 | The system shall open, when a user selects a platform icon on the web app, the platform's website on a search for the film's title in a new browser tab. | Must | E2E test: selecting the icon opens the expected platform address with the film title in the search. |
| FR-05.9 | T-05 | D-02, D-03 | The system shall open, when a user selects a platform icon in the mobile app, the platform's app on a search for the film where the platform supports it, and otherwise the platform's website on a search for the film. | Must | Test on the Android and iOS test devices, with and without the platform's app installed. |
| FR-05.10 | T-05 | D-01, D-02, D-03 | The system shall show "Where to watch" for Turkey by default and let a registered user change their country in their settings; the chosen country shall be used on every film page on web and mobile. | Must | A new user sees the Turkish platforms; after changing the country, the same film shows that country's platforms on web and mobile, also after logging out and in again. |
| FR-05.11 | T-05 | D-01, D-02, D-03 | The system shall hide the "Where to watch" section when there is no provider data for the film in the selected country. | Must | A seeded film without provider data for the selected country shows no "Where to watch" section and no error. |
| FR-05.12 | T-05 | D-03 | The system shall give the other features (cinema profile, watch diary, recommendations, Movie Nights) the title, release year and poster of a list of films in a single request, so they do not read the film tables themselves. | Should | Service test: a list of film IDs returns one summary for each film in the catalogue and leaves out unknown IDs. |


#### 2.1.6 T-06 — Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

| Requirement ID | Related task ID(s) | Related deliverable ID(s) | Functional requirement (natural language) | Priority | Verification / acceptance condition |
|---|---|---|---|---|---|
| FR-06.1 | T-06 | D-03, D-04 | The system shall import the upcoming films (films whose release date has not passed) from TMDB together with their Turkish release dates, as part of the nightly sync (FR-05.2). | Must | Sync test with a mocked TMDB: upcoming films and their Turkish release dates are stored, and a changed release date is updated. |
| FR-06.2 | T-06 | D-01, D-02, D-03 | The system shall show a "Coming Soon" page that lists the upcoming films ordered by release date, nearest first, each with its poster, title, release date and genres. | Must | E2E test on web and mobile with seeded data: only films with a future release date are listed, in date order. |
| FR-06.3 | T-06 | D-01, D-02, D-03 | The system shall show the Turkish release date of a film when it is known, and otherwise the film's primary release date, marked as not being the Turkish date. | Must | Two seeded films, one with and one without a Turkish release date, show the correct date and label. |
| FR-06.4 | T-06 | D-01, D-02, D-03 | The system shall let a user filter the "Coming Soon" page by genre. | Must | API and E2E tests: with a genre selected, only films of that genre are listed. |
| FR-06.5 | T-06 | D-01, D-02, D-03 | The system shall remove a film from the "Coming Soon" page once its release date has passed. | Must | Test with a fixed clock: the film is listed on its release day and is no longer listed the day after. |
| FR-06.6 | T-06, T-08 | D-01, D-02, D-03 | The system shall let a registered user add an upcoming film to their watchlist (T-08) from the "Coming Soon" page. | Should | E2E test: after the user adds a film from the "Coming Soon" page, the film is in their watchlist. |
| FR-06.7 | T-06, T-12 | D-03 | The system shall, once a day, create a release reminder for every user who has on their watchlist a film released that day (its Turkish release date, or its primary release date when there is no Turkish date), and deliver it as an in-app notification (T-12). | Must | Job test with a fixed clock: each user with the film on their watchlist gets one reminder; users without it get none. |
| FR-06.8 | T-06 | D-03 | The system shall create at most one release reminder per user and film, and shall use the new date when a film's release date changes before the reminder is created. | Must | Running the job twice on the same day creates one reminder; after a release date is moved, the reminder is created on the new date. |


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

- **T-05 and T-06 (Film Database, Upcoming Releases):** TMDB is the only source of film data; users cannot add or edit film metadata (out of scope). Films and people keep their TMDB IDs, so the other features refer to them by these IDs. Search and filters cover only the films already imported; a film added on TMDB appears after the next nightly sync. The countries a user can choose for "Where to watch" are the countries for which TMDB provides watch-provider data. The watchlist belongs to T-08 and the delivery of notifications to T-12; T-06 only decides when a release reminder is due.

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
| NFR-27 | Security | The TMDB API key shall be used only by the backend; it shall never be sent to, or built into, the web or mobile app. | T-05, T-06 | Search of the built web bundle and the mobile app for the key; review of the API responses. |
| NFR-28 | Legal compliance | Film and person pages shall show the TMDB attribution, and the "Where to watch" section shall show the JustWatch attribution, as the terms of use of these services require. | FR-05.3, FR-05.4, FR-05.7 | E2E check of the attributions on web and mobile; review against the TMDB terms of use. |
| NFR-29 | Resource use | Posters and person photos shall be loaded from TMDB's image service and shall not be stored in Solaris's database or file storage. | T-05, T-06 | Review of the database schema and of Supabase Storage; image addresses on the pages point to TMDB's image service. |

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


#### SC-05.1 — Ada finds a film and where to watch it (T-05 Film Database & Where to Watch)

<!-- Owner: Mehmet Akif Dündar -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-05.3, FR-05.4, FR-05.5, FR-05.6, FR-05.7, FR-05.9, FR-05.10, FR-05.11

After a class, a friend tells Ada about a Korean director whose films she has never seen. On the bus home, she opens the mobile app and types the director's name into the search. The system lists the director among the people and shows the films with that name in their title. Ada opens the director's page and sees the photo, a short biography and the filmography ordered by year. She filters the list to dramas released after 2015 and opens one of the films. The film page shows the poster, the overview, the runtime and the cast, and a "Where to watch" section for Turkey with the platforms grouped as stream, rent and buy. The film is on a streaming platform she already pays for. She taps the platform's icon, and the platform's app opens on a search for the film. A month later Ada spends a semester in Germany. She changes her country in the settings, and the film pages now show the German platforms; for a film that has no platform in Germany, the "Where to watch" section is not shown. The scenario ends when Ada starts a film in the platform's app.


#### SC-06.1 — Ada waits for a new release (T-06 Upcoming Releases)

<!-- Owner: Mehmet Akif Dündar -->

**Persona:** P-01 — Ada Yılmaz
**Related requirements:** FR-06.1, FR-06.2, FR-06.3, FR-06.4, FR-06.6, FR-06.7, FR-06.8

Ada likes horror films and wants to know which ones are coming to cinemas in Turkey this season. She opens the "Coming Soon" page in the web app and selects the horror genre. The system lists the upcoming horror films, nearest release date first, each with its poster and its Turkish release date; one film has no Turkish date yet, so its worldwide date is shown with a label. Ada adds a film releasing next month to her watchlist directly from the page. Two weeks later the distributor moves the film's release one week later, and the nightly sync updates the date. On the new release day, Ada receives an in-app notification that the film is out in Turkey. The scenario ends when she opens the film page from the notification and starts planning a Film Event with her friends.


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
| US-05.1 | SC-05.1 | WBS-5.1 | As a registered user, I want the film catalogue to contain the films, directors and actors I look for, kept up to date every night, so that the information I see is complete and current. | FR-05.1, FR-05.2 |
| US-05.2 | SC-05.1 | WBS-5.2 | As a registered user, I want to search and filter films and see where a film is available in my country so that I can find a film and know where to watch it. | FR-05.5, FR-05.6, FR-05.7, FR-05.10, FR-05.11, FR-05.12 |
| US-05.3 | SC-05.1 | WBS-5.3 | As a registered user, I want film, director and actor pages and platform icons that open a search on the platform's website in the web app so that I can explore films and start watching them from my computer. | FR-05.3, FR-05.4, FR-05.5, FR-05.6, FR-05.7, FR-05.8 |
| US-05.4 | SC-05.1 | WBS-5.4 | As a registered user, I want the same pages in the mobile app, with platform icons that open the platform's app, so that I can find a film and start it on my phone. | FR-05.3, FR-05.4, FR-05.5, FR-05.6, FR-05.7, FR-05.9 |

##### T-06 — Upcoming Releases

<!-- Owner: Mehmet Akif Dündar -->

| User story ID | Scenario ID | Project Plan WBS activity ID | User story | Related requirement ID(s) |
|---|---|---|---|---|
| US-06.1 | SC-06.1 | WBS-6.1 | As a registered user, I want to be reminded on the day a film on my watchlist is released in Turkey so that I do not miss it in cinemas. | FR-06.1, FR-06.7, FR-06.8 |
| US-06.2 | SC-06.1 | WBS-6.2 | As a registered user, I want a "Coming Soon" page with Turkish release dates and a genre filter in the web app so that I can plan which new films to see. | FR-06.2, FR-06.3, FR-06.4, FR-06.5, FR-06.6 |
| US-06.3 | SC-06.1 | WBS-6.3 | As a registered user, I want the "Coming Soon" screen in the mobile app so that I can check upcoming releases and add them to my watchlist on my phone. | FR-06.2, FR-06.3, FR-06.4, FR-06.5, FR-06.6 |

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
| — | — | WBS-16.1 | Core DB schema: the shared tables and migrations are internal storage that every feature builds on. A user never works with the schema directly; its effects are covered by the stories of the features that use it. | — |
| — | — | WBS-16.2 | CI/CD & staging: the pipeline and the staging server are used only by the team to run the tests and check the features before release. They give no function to users; they support the maintainability NFRs. | — |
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
```

**Functionality covered:** T-05 / FR-05.1–FR-05.12 / UC-05.1
**Diagram notes:** Film, director and actor pages are public, so both guests and registered users can search and browse the catalogue (UC-05.1); only a registered user can change the country, and guests always see Turkey. Filtering and opening a director or actor page are optional steps. Viewing a film page always includes its "Where to watch" section for the user's country (hidden when there is no data), and the user may open the film on a platform's website or app. The user can change the country in the settings. "Sync the catalogue" is run by the nightly job inside the system and reads from the TMDB API, which is an external system; it is not started by a user. The film summaries given to other features (FR-05.12) are an internal service and are not shown.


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
    end

    TMDB["UT-08 TMDB API"]

    Guest --> UC1
    U --> UC1
    Genre -.->|«extend»| UC1
    Watch -.->|«extend»| UC1
    U --> Remind
    Sync --- TMDB
```

**Functionality covered:** T-06 / FR-06.1–FR-06.8 / UC-06.1
**Diagram notes:** The "Coming Soon" page is public, so guests and registered users can open it (UC-06.1) and filter it by genre. Only a registered user can add a film to the watchlist, which belongs to the watch diary (T-08). For films on the watchlist, the user later receives a release reminder on the release day; the reminder is created by a daily job and delivered through the notifications feature (T-12). The upcoming films and their Turkish release dates come from the TMDB API through the nightly sync, which is not started by a user.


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
| T-03 | FR-03.1, [FR-##] | UC-03.1 | SC-03.1 |
| T-04 | FR-04.1, [FR-##] | UC-04.1 | SC-04.1 |
| T-05 | FR-05.1–FR-05.12 | UC-05.1 | SC-05.1 |
| T-06 | FR-06.1–FR-06.8 | UC-06.1 | SC-06.1 |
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


#### 3.4.6 UC-05.1 — Browse and search films (T-05 Film Database & Where to Watch)

<!-- Owner: Mehmet Akif Dündar -->

| Field | Description |
|---|---|
| **Use case ID** | UC-05.1 |
| **Use case name** | Browse and search films |
| **Goal / Purpose** | The user finds a film by searching and filtering the catalogue, reads about it and its people, and learns where it can be watched in their country, so that they can start watching it |
| **Actor(s)** | UT-02 — Registered user (primary); UT-01 — Guest (browsing only); UT-08 — TMDB API (secondary, through the nightly sync) |
| **Related Project Plan task(s)** | T-05; uses T-01 (the logged-in user's country setting) |
| **Related functional requirement(s)** | FR-05.1, FR-05.2, FR-05.3, FR-05.4, FR-05.5, FR-05.6, FR-05.7, FR-05.8, FR-05.9, FR-05.10, FR-05.11 |

**Pre-condition(s):**
The film catalogue has been imported from TMDB (FR-05.1). Film, director and actor pages are public, so the user does not need to be logged in; a logged-in user's country comes from their settings (Turkey by default), and a guest always gets Turkey.

**Main success flow:**

1. **Actor:** Enters a film title or a person's name into the search.
2. **System:** Lists the matching films (poster, title, year) and the matching people from its own database.
3. **Actor:** Optionally selects filters (genre, release year or year range, director, actor).
4. **System:** Shows only the films that match the search and all selected filters.
5. **Actor:** Selects a film.
6. **System:** Shows the film page: poster, title, original title, release year, runtime, genres, overview, director(s) and main cast, with the TMDB attribution.
7. **System:** Shows the "Where to watch" section for the user's country, with the platforms grouped as stream, rent and buy, each with its icon, and the JustWatch attribution.
8. **Actor:** Selects a platform's icon.
9. **System:** On the web, opens the platform's website on a search for the film in a new tab; in the mobile app, opens the platform's app on a search for the film.

**Alternative flows:**

- **A1 — The user opens a director or actor page (branches from step 2 or step 6):**
  1. The user selects a person in the search results or in the film's credits.
  2. The system shows the person page: photo, short biography and the filmography grouped by role and ordered by release year.
  3. The user selects a film in the filmography, and the flow continues at step 6.
- **A2 — No match (branches from step 2 or step 4):**
  1. No film or person matches the search and the filters.
  2. The system shows an empty result with a message and keeps the search and the filters, so the user can change them.
  3. The flow returns to step 1 or step 3.
- **A3 — No provider data for the country (branches from step 7):**
  1. The film has no platform in the user's country.
  2. The system does not show the "Where to watch" section.
  3. The flow ends with the film page shown.
- **A4 — The user changes the country (branches from step 7):**
  1. The user opens the settings and selects another country.
  2. The system saves the country for the user and shows the platforms of the new country on every film page, on web and mobile.
  3. The flow returns to step 7. A guest who tries to change the country is asked to log in first.
- **A5 — The platform's app is not installed or has no search (branches from step 9, mobile only):**
  1. The platform's app cannot be opened on a search for the film.
  2. The system opens the platform's website on a search for the film instead.
  3. The flow ends.

**Exception / error flows (if applicable):**

- **E1 — TMDB is unavailable (any step):** The system answers every request from its own database and never calls TMDB during a user request, so the user sees the cached data without an error (NFR-21). The data is refreshed by the next successful nightly sync.
- **E2 — Unknown film or person (occurs at step 6 or A1.2):** The requested film or person is not in the catalogue (for example, an old link). The system shows a "not found" page with a link back to the search.

**Post-condition(s):**
The user has seen the film's details and the platforms where it is available in their country, and, if they selected a platform, the platform's website or app is open on a search for the film. The catalogue data is not changed by the user.


#### 3.4.7 UC-06.1 — Follow upcoming releases (T-06 Upcoming Releases)

<!-- Owner: Mehmet Akif Dündar -->

| Field | Description |
|---|---|
| **Use case ID** | UC-06.1 |
| **Use case name** | Follow upcoming releases |
| **Goal / Purpose** | The user sees which films are coming soon in Turkey, keeps the ones they want on their watchlist and is reminded when they are released, so that they do not miss them |
| **Actor(s)** | UT-02 — Registered user (primary); UT-01 — Guest (viewing the page only); UT-08 — TMDB API (secondary, through the nightly sync) |
| **Related Project Plan task(s)** | T-06; uses T-05 (film data), T-08 (watchlist), T-12 (notifications) |
| **Related functional requirement(s)** | FR-06.1, FR-06.2, FR-06.3, FR-06.4, FR-06.5, FR-06.6, FR-06.7, FR-06.8 |

**Pre-condition(s):**
The upcoming films and their Turkish release dates have been imported by the nightly sync (FR-06.1). The "Coming Soon" page is public; adding to the watchlist and receiving reminders (steps 5–8) need a logged-in user.

**Main success flow:**

1. **Actor:** Opens the "Coming Soon" page.
2. **System:** Lists the films whose release date has not passed, nearest first, each with its poster, title, genres and its Turkish release date.
3. **Actor:** Selects a genre.
4. **System:** Shows only the upcoming films of that genre.
5. **Actor:** Adds a film to the watchlist.
6. **System:** Saves the film in the user's watchlist (T-08) and marks it as added on the page.
7. **System:** On the film's release day, the daily job creates one release reminder for the user.
8. **System:** Delivers the reminder as an in-app notification (T-12), which links to the film page.

**Alternative flows:**

- **A1 — No Turkish release date (branches from step 2):**
  1. A film has no Turkish release date in TMDB.
  2. The system shows the film's primary release date with a label that it is not the Turkish date, and uses this date for ordering and for the reminder.
  3. The flow continues at step 3.
- **A2 — The release date changes (branches between step 6 and step 7):**
  1. The nightly sync receives a new release date for the film from TMDB.
  2. The system updates the date on the "Coming Soon" page and creates the reminder on the new date instead.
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

**Exception / error flows (if applicable):**

- **E1 — TMDB is unavailable during the sync (occurs before step 1):** The sync run is recorded as failed, and the page keeps showing the data of the last successful sync. Reminders are still created from the stored release dates.
- **E2 — The job runs twice on the same day (occurs at step 7):** The system finds the existing reminder for the user and film and does not create a second one (FR-06.8).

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
