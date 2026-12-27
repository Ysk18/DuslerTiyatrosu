# Software Engineering — Test Specification

<!--
Team workflow (not rendered):
- Create your own branch from docs/test-spec (docs/test-spec--<part>) and open a PR into docs/test-spec.
  One teammate reviews and approves it before it is merged.
- Edit only the blocks marked "Owner: <your name>". Every feature group has its own subsection, so merges do not conflict.
- Your blocks: 2.3.1.x, 2.3.2.x, 2.4.1.x, 2.4.2.x and 4.2.x of your feature group, and the part of Section 3 with your name
  (its results go into 4.3).
- IDs. FR-##.#, NFR-## and UC-##.#: docs/RequirementsAnalysis.md. CMP-##: Section 2.2. The new ones:
    EC-<task>.<n>     equivalence class   (EC-01.1 belongs to T-01)
    BB-<task>.<n>     black box test case (BB-01.1)
    UNIT-<CMP>.<n>    one unit test file; ALREADY numbered in docs/testing/test-list/{backend,web,mobile}.md
    IT-<n>            one integration test file; ALREADY numbered in docs/testing/test-list/integration.md
    ST-, PT-, LT-, UAT-<n>   security, performance, load and user acceptance tests (Section 3)
    RUN-<n>           a run listed in Section 4.1; add your own run there only if you ran something new.
- Section 4 holds observed results only. "Passed" needs evidence (a run ID); anything you did not run is "Not run".
  RUN-01 is the CI run of main: it covers every UNIT and IT file.
- @pending acceptance scenarios have never been part of a normal run: write "Not run", or run them and add the run.
- Word limit: the whole document has at most 7500 words, tables included (penalty above it). Budget: about 800 words for all
  the blocks of one member together, Section 3 included. The appendices in docs/testing/test-list/ are not part of the document.
- Send in your PR description, for the tables that collect everyone's rows (4.1, change log):
  your number of BB / ST / PT / LT cases by status, the path coverage row of each of your use cases, your failures, your change log row.
- Submission (course guide): PR from docs/test-spec into main, release test-spec-v1.0 with target docs/test-spec (not main)
  by the deadline, then add the TA as a reviewer (after a teammate's approval).
-->

## Cover Page

<!-- Owner: Ahmet Enes Çiğdem -->

Only one person from each group should submit this report. Under each heading or subheading, explain every item shown in its tables, charts, and diagrams.

| Field | Details |
|---|---|
| **Course** | BLG 411E Software Engineering |
| **Report name** | Test Specification |
| **Project title** | Solaris |
| **Group name / number** | Düşler Tiyatrosu |
| **Group members** | Yavuz Selim Kara — 150220032, Ahmet Enes Çiğdem — 150220079, Ali Eren Çiftçi — 150220022, Emre Yazıcı — 150220063, Taha Çali — 150220050, Mehmet Akif Dündar — 150220015 |
| **Instructor** | Prof. Dr. Tolga Ovatman, Assoc. Prof. Dr. Ayşe Tosun Kühn |
| **Submission date** | [YYYY-MM-DD] |
| **Document version** | 1.0 |

---

## Change Log

<!-- Owner: Ahmet Enes Çiğdem (filled from the PR descriptions after the blocks are merged) -->

| Version | Date | Author(s) | Section(s) affected | Change type | Description of change |
|---|---|---|---|---|---|
| [Version] | [YYYY-MM-DD] | [Name(s)] | [Section number and title] | [Added / Removed / Updated] | [What changed and why] |

---

## 1. Introduction

<!-- Owner: Ahmet Enes Çiğdem -->

[Introduce the project briefly, explain the purpose of this document and the following sections.]

---

## 2. Test Plan

### 2.1 Testing Strategy

<!-- Owner: Ahmet Enes Çiğdem -->

**Selected strategy:** [Strategy]

**Rationale:** [Why it fits the architecture]

| Stage | Components or behaviors under test | Environment and test data | Entry condition | Completion criterion |
|---|---|---|---|---|
| Unit | | | | |
| Integration | | | | |
| System | | | | |

[Execution order, reset of the test data, tests repeated after changes. Integration tests: IT-## with the areas they connect.]

### 2.2 Test Subjects

<!-- Owner: Ahmet Enes Çiğdem -->

[Explain the table: what is tested, what is not and why.]

| Feature group | Tasks | Use cases | Components | Unit tests | Owner |
|---|---|---|---|---|---|
| Identity, authorization and admin | T-01, T-02, T-04 | UC-01.1, UC-02.1, UC-04.1 | CMP-05 | UNIT-05.* | Emre Yazıcı |
| Verified accounts, film twins and recommendations | T-03, T-09, T-10 | UC-03.1, UC-09.1, UC-10.1 | CMP-04, CMP-06, CMP-11 | UNIT-04.*, UNIT-06.*, UNIT-11.* | Yavuz Selim Kara |
| Film catalogue and upcoming releases | T-05, T-06 | UC-05.1, UC-06.1 | CMP-03, CMP-07 | UNIT-03.*, UNIT-07.* | Mehmet Akif Dündar |
| Cinema profile and watch diary | T-07, T-08 | UC-07.1, UC-08.1 | CMP-01, CMP-09 | UNIT-01.*, UNIT-09.* | Ahmet Enes Çiğdem |
| Chat and notifications | T-11, T-12 | UC-11.1, UC-12.1 | CMP-08, CMP-12, CMP-13 | UNIT-08.*, UNIT-12.*, UNIT-13.* | Taha Çali |
| Movie Nights, Film Events and moderation | T-13, T-14, T-15 | UC-13.1, UC-14.1, UC-15.1 | CMP-02, CMP-10, CMP-14 | UNIT-02.*, UNIT-10.*, UNIT-14.* | Ali Eren Çiftçi |

### 2.3 Black Box Testing

#### 2.3.1 Equivalence Partitioning

Classes come from the rules of the Requirements Analysis. Every class has an ID (`EC-<task>.<n>`); limits are tested at and just past the boundary.

##### 2.3.1.1 T-01, T-02, T-04 — Identity, authorization and admin

<!-- Owner: Emre Yazıcı -->

| Input (rule) | Valid classes | Invalid classes |
|---|---|---|
| [Input (FR-##.#)] | [EC-##.# values] | [EC-##.# values] |

[Partition boundaries.]

##### 2.3.1.2 T-03, T-09, T-10 — Verified accounts, film twins and recommendations

<!-- Owner: Yavuz Selim Kara -->

| Input (rule) | Valid classes | Invalid classes |
|---|---|---|
| [Input (FR-##.#)] | [EC-##.# values] | [EC-##.# values] |

[Partition boundaries.]

##### 2.3.1.3 T-05, T-06 — Film catalogue and upcoming releases

<!-- Owner: Mehmet Akif Dündar -->

| Input (rule) | Valid classes | Invalid classes |
|---|---|---|
| [Input (FR-##.#)] | [EC-##.# values] | [EC-##.# values] |

[Partition boundaries.]

##### 2.3.1.4 T-07, T-08 — Cinema profile and watch diary

<!-- Owner: Ahmet Enes Çiğdem -->

| Input (rule) | Valid classes | Invalid classes |
|---|---|---|
| [Input (FR-##.#)] | [EC-##.# values] | [EC-##.# values] |

[Partition boundaries.]

##### 2.3.1.5 T-11, T-12 — Chat and notifications

<!-- Owner: Taha Çali -->

| Input (rule) | Valid classes | Invalid classes |
|---|---|---|
| [Input (FR-##.#)] | [EC-##.# values] | [EC-##.# values] |

[Partition boundaries.]

##### 2.3.1.6 T-13, T-14, T-15 — Movie Nights, Film Events and moderation

<!-- Owner: Ali Eren Çiftçi -->

| Input (rule) | Valid classes | Invalid classes |
|---|---|---|
| Night times (FR-13.1) | EC-13.1: now < deadline < start ≤ 180 days | EC-13.2: start past or over 180 days; EC-13.3: deadline past or not before the start |
| Night title (FR-13.1) | EC-13.4: 0–80 characters | EC-13.5: 81, or an insecure link |
| Reader (FR-13.11, FR-14.7) | EC-13.6: room member | EC-13.7: non-member |
| Candidate (FR-13.4) | EC-13.8: catalogue film, ≤10 on the list | EC-13.9: the 11th; duplicate; unknown film |
| Vote (FR-13.5) | EC-13.10: participant, before the deadline | EC-13.11: non-participant; other film; at the deadline |
| Votes (FR-13.7) | EC-13.12: one leader; EC-13.13: tie; EC-13.14: no yes | — |
| Event date (FR-14.1) | EC-14.1: future, ≤365 days | EC-14.2: past or later |
| Venue (FR-14.1) | EC-14.3: name 1–100, address 1–200 characters | EC-14.4: blank; 101; 201 |
| Event film, place (FR-14.1) | EC-14.5: catalogue film, in a room | EC-14.6: unknown film; private conversation |
| Event links (FR-15.3) | EC-14.7: HTTPS; EC-14.8: none | EC-14.9: HTTP, or not a link |
| Going, ticket (FR-14.3, FR-14.4) | EC-14.10: before the start | EC-14.11: after it; ticket without going |
| Posted text (FR-15.1) | EC-15.1: clean; EC-15.2: Flag word | EC-15.3: Block word |
| Link in a text (FR-15.3) | EC-15.4: HTTPS | EC-15.5: not HTTPS; EC-15.6: blocked domain or subdomain |
| Decision (FR-15.6, FR-15.7) | EC-15.7: dismiss; remove with a reason; suspend 1–30 days | EC-15.8: no reason; 0 or 31 days; EC-15.9: already decided |
| Role (FR-15.10) | EC-15.10: Moderator, Admin | EC-15.11: guest, User |
| List entry (FR-15.9) | EC-15.12: 1–4 words, ≤60 characters; a domain | EC-15.13: 5 words; 61 characters; already listed; not a domain |

A limit itself is valid, one step more is not; at the deadline itself, voting is closed.

#### 2.3.2 Black Box Test Cases

Use cases and flows (main, A1, E1) are those of Requirements Analysis Section 3.4. "Run by" names the automated test that executes the case.

##### 2.3.2.1 T-01, T-02, T-04 — Identity, authorization and admin

<!-- Owner: Emre Yazıcı -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| [BB-##.#] | [UC-01.1, UC-02.1, UC-04.1: main / A1 / E1] | [EC-##.#] | [Input] | [Expected response or state] | [Scenario, IT-## or UNIT-##.#] |

##### 2.3.2.2 T-03, T-09, T-10 — Verified accounts, film twins and recommendations

<!-- Owner: Yavuz Selim Kara -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| [BB-##.#] | [UC-03.1, UC-09.1, UC-10.1: main / A1 / E1] | [EC-##.#] | [Input] | [Expected response or state] | [Scenario, IT-## or UNIT-##.#] |

##### 2.3.2.3 T-05, T-06 — Film catalogue and upcoming releases

<!-- Owner: Mehmet Akif Dündar -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| [BB-##.#] | [UC-05.1, UC-06.1: main / A1 / E1] | [EC-##.#] | [Input] | [Expected response or state] | [Scenario, IT-## or UNIT-##.#] |

##### 2.3.2.4 T-07, T-08 — Cinema profile and watch diary

<!-- Owner: Ahmet Enes Çiğdem -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| [BB-##.#] | [UC-07.1, UC-08.1: main / A1 / E1] | [EC-##.#] | [Input] | [Expected response or state] | [Scenario, IT-## or UNIT-##.#] |

##### 2.3.2.5 T-11, T-12 — Chat and notifications

<!-- Owner: Taha Çali -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| [BB-##.#] | [UC-11.1, UC-12.1: main / A1 / E1] | [EC-##.#] | [Input] | [Expected response or state] | [Scenario, IT-## or UNIT-##.#] |

##### 2.3.2.6 T-13, T-14, T-15 — Movie Nights, Film Events and moderation

<!-- Owner: Ali Eren Çiftçi -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| BB-13.1 | UC-13.1 main | EC-13.1, EC-13.4, EC-13.6, EC-13.8 | Create a night; a member joins, adds a film | Card in the room; both take part | IT-48, UNIT-14.10 |
| BB-13.2 | UC-13.1 main | EC-13.1, EC-13.10 | Create, vote, join and leave on the web | Night follows | `movie-night.feature` |
| BB-13.3 | UC-13.1 A1 | EC-13.1 | Night from a match conversation | Both take part at once | UNIT-14.10 |
| BB-13.4 | UC-13.1 E1 | EC-13.2, EC-13.3, EC-13.5 | Each invalid time; start at 180 days; title of 81 | Only the 180 days accepted | UNIT-14.10 |
| BB-13.5 | FR-13.11 | EC-13.7 | Non-member opens, joins, votes, cancels | `NotFound` each time | UNIT-14.10 |
| BB-13.6 | FR-13.4, FR-13.5 | EC-13.8, EC-13.9, EC-13.11 | 10th film; each invalid film and vote | 10th added, others refused | UNIT-14.10 |
| BB-13.7 | FR-13.6, FR-13.7 | EC-13.12 | A second before the deadline; at it | Still voting; most yes votes win | UNIT-14.6 |
| BB-13.8 | FR-13.7 | EC-13.13, EC-13.14 | Tie; no yes vote | Better group score wins; waits for a pick, cancelled at the start | UNIT-14.6 |
| BB-13.9 | FR-13.8 | EC-13.12 | Open a decided night | Countdown, where to watch | `movie-night.feature` |
| BB-14.1 | UC-14.1 main | EC-14.1, EC-14.3, EC-14.5, EC-14.7 | Film, date, venue, ticket link | Event page with the link | `film-event.feature` |
| BB-14.2 | UC-14.1 A1 | EC-14.8 | No links | Event created | UNIT-14.8 |
| BB-14.3 | UC-14.1 E1 | EC-14.9 | `http://` ticket link; "not a link" | Refused; no event | UNIT-14.4 |
| BB-14.4 | FR-14.1 | EC-14.2, EC-14.4, EC-14.6 | Each invalid value | Refused | UNIT-14.1, UNIT-14.4 |
| BB-14.5 | FR-14.3, FR-14.4 | EC-14.10 | Going, ticket, then Home | Ticket card on Home | `film-event.feature` |
| BB-14.6 | FR-14.3, FR-14.4, FR-14.7 | EC-13.7, EC-14.11 | Ticket without going; join after the start; non-member | Refused; `NotFound` | UNIT-14.4 |
| BB-15.1 | UC-15.1 main | EC-15.1, EC-15.4 | Clean review; HTTPS link | Stored; nothing queued | IT-07, UNIT-10.1, UNIT-10.8 |
| BB-15.2 | UC-15.1 A1 | EC-15.2 | Flag word in a review; in a bio | Shown and queued | IT-07, `queue.feature` |
| BB-15.3 | UC-15.1 E1 | EC-15.5 | `http://` link in a review, list and bio | `422`; nothing stored | IT-07 |
| BB-15.4 | UC-15.1 E1 | EC-15.3, EC-15.6 | Block word, also as "İSTANBUL" and "ILIK"; blocked subdomain | Refused | UNIT-10.1, UNIT-10.11 |
| BB-15.5 | FR-15.2 | EC-15.3 | Block word in flag-only mode | Accepted and queued | UNIT-10.11 |
| BB-15.6 | FR-15.6, FR-15.7 | EC-15.7–15.9 | Remove; decide again; each invalid decision | Hidden, author told; others refused | UNIT-10.1, UNIT-10.4 |
| BB-15.7 | FR-15.10 | EC-15.10, EC-15.11 | Queue as each role | `200` for staff; `401`; `403` | IT-32 |
| BB-15.8 | FR-15.9 | EC-15.12, EC-15.13 | Add and remove a word and a domain; each invalid entry | Lists follow; others refused | `word-lists.feature`, `blocked-domains.feature`, UNIT-10.1 |

### 2.4 White Box Testing

#### 2.4.1 Source Code Structure

The modules and functions under test, by component (`CMP-##`, Design Specification Section 2.2).

##### 2.4.1.1 CMP-05

<!-- Owner: Emre Yazıcı -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| [CMP-##] | [File or folder] | [Functions] | [Branches, limits, states] |

##### 2.4.1.2 CMP-04, CMP-06, CMP-11

<!-- Owner: Yavuz Selim Kara -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| [CMP-##] | [File or folder] | [Functions] | [Branches, limits, states] |

##### 2.4.1.3 CMP-03, CMP-07

<!-- Owner: Mehmet Akif Dündar -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| [CMP-##] | [File or folder] | [Functions] | [Branches, limits, states] |

##### 2.4.1.4 CMP-01, CMP-09

<!-- Owner: Ahmet Enes Çiğdem -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| [CMP-##] | [File or folder] | [Functions] | [Branches, limits, states] |

##### 2.4.1.5 CMP-08, CMP-12, CMP-13

<!-- Owner: Taha Çali -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| [CMP-##] | [File or folder] | [Functions] | [Branches, limits, states] |

##### 2.4.1.6 CMP-02, CMP-10, CMP-14

<!-- Owner: Ali Eren Çiftçi -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| CMP-02 | `app`, `core` | `buildRouter`, `AuthInterceptor`, `LiveConnection` | Login redirect, one token refresh, reconnecting |
| CMP-02 | `design`, `features`, `safety` | One widget for each screen | Loading, empty, error and hidden states |
| CMP-10 | `domain.rs` | `Filter::check`, `check_link`, `word_key`, `parse_domain`, `check_decision` | Whole words, Turkish letters, hidden hosts, limits |
| CMP-10 | `service.rs` | `screen`, `report`, `decide`, `restore`, `scan_linked_content` | One item for each content, one decision, roles |
| CMP-14 | `domain.rs` | `check_night_times`, `leaders`, `break_tie`, `due_step`, `plan_refresh` | Times, winner, state changes |
| CMP-14 | `service/` | `create_night`, `vote`, `run_due`, `create_event`, `set_ticket` | Membership, limits, each job step once |

#### 2.4.2 Unit Tests and Required Mocks

A unit test ID is one test file. The appendices list **every unit test** by name under its ID: [backend](testing/test-list/backend.md), [web](testing/test-list/web.md) and [mobile](testing/test-list/mobile.md). The tables below group the IDs by the source they exercise.

##### 2.4.2.1 CMP-05

<!-- Owner: Emre Yazıcı -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| [from UNIT-05.*] | [Module] | [Behaviour] | [Mock, or none] |

[Why each dependency is replaced, and how the code under test is isolated.]

##### 2.4.2.2 CMP-04, CMP-06, CMP-11

<!-- Owner: Yavuz Selim Kara -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| [from UNIT-04.*, UNIT-06.*, UNIT-11.*] | [Module] | [Behaviour] | [Mock, or none] |

[Why each dependency is replaced, and how the code under test is isolated.]

##### 2.4.2.3 CMP-03, CMP-07

<!-- Owner: Mehmet Akif Dündar -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| [from UNIT-03.*, UNIT-07.*] | [Module] | [Behaviour] | [Mock, or none] |

[Why each dependency is replaced, and how the code under test is isolated.]

##### 2.4.2.4 CMP-01, CMP-09

<!-- Owner: Ahmet Enes Çiğdem -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| [from UNIT-01.*, UNIT-09.*] | [Module] | [Behaviour] | [Mock, or none] |

[Why each dependency is replaced, and how the code under test is isolated.]

##### 2.4.2.5 CMP-08, CMP-12, CMP-13

<!-- Owner: Taha Çali -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| [from UNIT-08.*, UNIT-12.*, UNIT-13.*] | [Module] | [Behaviour] | [Mock, or none] |

[Why each dependency is replaced, and how the code under test is isolated.]

##### 2.4.2.6 CMP-02, CMP-10, CMP-14

<!-- Owner: Ali Eren Çiftçi -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| UNIT-02.1–02.17 | `app`, `core` | Routes, session, API client, live connection | `FakeAdapter`, `FakeSocket`, `FakeRefresher`, `MemoryTokenStore` |
| UNIT-02.18–02.27, 02.74, 02.75 | `design`, `theme`, `tool` | Shared widgets, tokens | None |
| UNIT-02.28–02.73 | `features`, `safety` | Every screen and its states | `FakeAdapter`, `FakeGoogle` |
| UNIT-10.1 | `moderation` domain | Filter, links, entries, decisions | None: pure functions |
| UNIT-10.2, 10.4–10.11 | `moderation` service | Queue, decisions, history, lists, link scan | `FakeSource`, `FakeProfileCards` |
| UNIT-14.1 | `screenings` domain | Times, winner, reminders | None: pure functions |
| UNIT-14.2, 14.12 | `screenings` people | Photos | `BoundedPhotos`, `FakePhotos` |
| UNIT-14.4, 14.6–14.11, 14.13–14.16, 14.18, 14.19 | `screenings` service | Nights, events, jobs, notices, rights | `FakeFilms`, `FixedClock` |
| UNIT-10.3, 14.3, 14.5, 14.17 | Stores, real recommender | Counts, suggestions, constraints | None |

The app tests replace only the network, Google and the phone's storage. `FakeSource` stands for the areas owning reported content, `FakeFilms` for the recommender, so a test chooses the scores or a failure. `FixedClock` passes a deadline without waiting.

#### 2.4.3 Testing Tools

<!-- Owner: Ahmet Enes Çiğdem -->

[Tools, versions and commands.]

---

## 3. Additional Tests (Plan)

### 3.1 Security Testing

<!-- Owner: Emre Yazıcı. Input: docs/security.md and docs/security-review-2026-12.md -->

| Test ID | Requirement | Case | Tool and setup | Pass criterion |
|---|---|---|---|---|
| [ST-##] | [NFR-## / FR-##.#] | [What is tested] | [Tool, setup] | [Measurable criterion] |

### 3.2 Performance Testing

<!-- Owner: Yavuz Selim Kara. Input: NFR-13 to NFR-15, NFR-31; docs/recommender-design-choices.md (scale_check). A test that never ran is "Not run" -->

| Test ID | Requirement | Case | Tool and setup | Pass criterion |
|---|---|---|---|---|
| [PT-##] | [NFR-## / FR-##.#] | [What is tested] | [Tool, setup] | [Measurable criterion] |

### 3.3 Load/Stress Testing

<!-- Owner: Mehmet Akif Dündar. Input: request limits, search load, connection pools (IT-15, IT-20, IT-46, crates/catalog/tests/search_load.rs) -->

| Test ID | Requirement | Case | Tool and setup | Pass criterion |
|---|---|---|---|---|
| [LT-##] | [NFR-## / FR-##.#] | [What is tested] | [Tool, setup] | [Measurable criterion] |

### 3.4 User Acceptance Testing

<!-- Owner: Ahmet Enes Çiğdem -->

| Test ID | Requirement | Case | Tool and setup | Pass criterion |
|---|---|---|---|---|
| [UAT-##] | [NFR-## / FR-##.#] | [What is tested] | [Tool, setup] | [Measurable criterion] |

---

## 4. Test Results

### 4.1 Implementation Summary and Test Coverage

<!-- Owner: Ahmet Enes Çiğdem (totals and coverage filled from the PR descriptions after the blocks are merged) -->

**Build:** [Commit]  
**Test environment:** [Platform, versions, data set]  
**Execution period and tester(s):** [Dates and names]

| Run ID | Build | Date | What ran | Evidence |
|---|---|---|---|---|
| RUN-01 | `main` `25a66d73` | 2026-12-24 | All unit and integration tests, linters, contract checks | [CI run](https://github.com/Ysk18/DuslerTiyatrosu/actions/runs/51666012844) |

| Test group | Planned | Implemented | Passed | Failed | Blocked | Not run |
|---|---:|---:|---:|---:|---:|---:|
| Integration | [#] | [#] | [#] | [#] | [#] | [#] |
| Black box | [#] | [#] | [#] | [#] | [#] | [#] |
| Unit | [#] | [#] | [#] | [#] | [#] | [#] |
| Additional tests | [#] | [#] | [#] | [#] | [#] | [#] |
| **Total** | [#] | [#] | [#] | [#] | [#] | [#] |

#### Use Case Path Coverage

[Definition of the paths, calculation and uncovered paths.]

| Use case | Main | A1 | E1 | Covered by |
|---|---|---|---|---|
| UC-01.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-02.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-03.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-04.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-05.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-06.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-07.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-08.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-09.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-10.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-11.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-12.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-13.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-14.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-15.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |

### 4.2 Test Execution Results

Expected results are those of Section 2.3.2; run IDs are those of Section 4.1. Unit and integration test IDs are listed only when they failed or did not run: the others passed in RUN-01, and the appendices of Section 2.4.2 name each test with its result.

#### 4.2.1 T-01, T-02, T-04 — Identity, authorization and admin

<!-- Owner: Emre Yazıcı -->

| Run ID | Test ID | Actual result | Status | Evidence / defect ID |
|---|---|---|---|---|
| [RUN-##] | [BB-##.#] | [Observed response or state] | [Passed / Failed / Blocked / Not run] | [Test, screenshot or issue] |

#### 4.2.2 T-03, T-09, T-10 — Verified accounts, film twins and recommendations

<!-- Owner: Yavuz Selim Kara -->

| Run ID | Test ID | Actual result | Status | Evidence / defect ID |
|---|---|---|---|---|
| [RUN-##] | [BB-##.#] | [Observed response or state] | [Passed / Failed / Blocked / Not run] | [Test, screenshot or issue] |

#### 4.2.3 T-05, T-06 — Film catalogue and upcoming releases

<!-- Owner: Mehmet Akif Dündar -->

| Run ID | Test ID | Actual result | Status | Evidence / defect ID |
|---|---|---|---|---|
| [RUN-##] | [BB-##.#] | [Observed response or state] | [Passed / Failed / Blocked / Not run] | [Test, screenshot or issue] |

#### 4.2.4 T-07, T-08 — Cinema profile and watch diary

<!-- Owner: Ahmet Enes Çiğdem -->

| Run ID | Test ID | Actual result | Status | Evidence / defect ID |
|---|---|---|---|---|
| [RUN-##] | [BB-##.#] | [Observed response or state] | [Passed / Failed / Blocked / Not run] | [Test, screenshot or issue] |

#### 4.2.5 T-11, T-12 — Chat and notifications

<!-- Owner: Taha Çali -->

| Run ID | Test ID | Actual result | Status | Evidence / defect ID |
|---|---|---|---|---|
| [RUN-##] | [BB-##.#] | [Observed response or state] | [Passed / Failed / Blocked / Not run] | [Test, screenshot or issue] |

#### 4.2.6 T-13, T-14, T-15 — Movie Nights, Film Events and moderation

<!-- Owner: Ali Eren Çiftçi -->

| Run ID | Test ID | Actual result | Status | Evidence / defect ID |
|---|---|---|---|---|
| RUN-01 | BB-13.1, BB-13.3–13.8, BB-14.2–14.4, BB-14.6, BB-15.1, BB-15.3–15.7 | As expected | Passed | Tests named in Section 2.3.2.6 |
| RUN-02 | BB-13.2, BB-13.9, BB-14.1, BB-14.5 | As expected on the web | Passed | `movie-night.feature`, `film-event.feature` |
| RUN-01, RUN-02 | BB-15.2, BB-15.8 | Queued; lists followed; others refused | Passed | IT-07, UNIT-10.1, the scenarios |
| RUN-01 | UNIT-10.7, one of two tests | Marked as ignored | Not run | #478 |

23 of 23 cases passed. The ignored test marks a known gap: a removal needs a second database connection, so many at once could block each other. These scenarios are web only; UNIT-02.59–02.65 cover the app screens. This code did not change between RUN-02 and RUN-01.

#### 4.2.7 Failures, Blockers and Retests

<!-- Owner: Ahmet Enes Çiğdem (rows from the PR descriptions) -->

| Defect / issue ID | Affected test ID(s) | Observed problem and impact | Corrective action | Retest build / run | Current status |
|---|---|---|---|---|---|
| [Issue ID] | [Test IDs] | [Difference from expected behavior] | [Fix or next action] | [Build and run ID] | [Open / Resolved / Pending retest] |

[Failures, outstanding risks, tests that could not be executed.]

### 4.3 Additional Test Results

#### 4.3.1 Security

<!-- Owner: Emre Yazıcı -->

| Run ID | Test ID | Measured or observed | Criterion | Status |
|---|---|---|---|---|
| [RUN-##] | [ID] | [Value] | [From Section 3] | [Status] |

#### 4.3.2 Performance

<!-- Owner: Yavuz Selim Kara -->

| Run ID | Test ID | Measured or observed | Criterion | Status |
|---|---|---|---|---|
| [RUN-##] | [ID] | [Value] | [From Section 3] | [Status] |

#### 4.3.3 Load/Stress

<!-- Owner: Mehmet Akif Dündar -->

| Run ID | Test ID | Measured or observed | Criterion | Status |
|---|---|---|---|---|
| [RUN-##] | [ID] | [Value] | [From Section 3] | [Status] |

#### 4.3.4 User Acceptance

<!-- Owner: Ahmet Enes Çiğdem -->

| Run ID | Test ID | Measured or observed | Criterion | Status |
|---|---|---|---|---|
| [RUN-##] | [ID] | [Value] | [From Section 3] | [Status] |

**Interpretation and next steps:**

<!-- Owner: Ahmet Enes Çiğdem -->

[What the results mean and what comes next.]
