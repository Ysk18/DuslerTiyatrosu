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
| Application (FR-03.1) | EC-03.1: description 20–500 characters, `https://` link | EC-03.2: 19 or 501; `http`, user part, blocked domain |
| Applying (FR-03.1, FR-03.2) | EC-03.3: none pending, ≤3 a day | EC-03.4: one pending; 4th in a day |
| Decision (FR-03.3, FR-03.5) | EC-03.5: Admin, other user's pending application; revocation with a reason | EC-03.6: non-Admin, own, decided; no or 501-character reason |
| Ratings (FR-09.2, FR-10.4) | EC-09.1: ≥10 | EC-09.2: 0–9 |
| Twin (FR-09.2, FR-09.6) | EC-09.3: visible, score ≥10% | EC-09.4: lower or opposite taste; blocked, suspended, opted out, self |
| Match request (FR-09.4) | EC-09.5: visible user, ≤30 a day | EC-09.6: unknown or self; 31st; declined <30 days ago; answer without a request |
| Model (FR-10.4) | EC-10.1: fitted | EC-10.2: none |
| Film (FR-10.1, FR-10.2) | EC-10.3: unwatched, ≥3 raters, known id | EC-10.4: watched, ≤2 raters; unknown id |

Boundaries are tested on both sides: 19/20 and 500/501 characters, 9/10 ratings, 2/3 raters, 3rd/4th application, 30th/31st request, a decline 29 and 31 days old.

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
| [Input (FR-##.#)] | [EC-##.# values] | [EC-##.# values] |

[Partition boundaries.]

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
| BB-03.1 | UC-03.1 main | EC-03.1, EC-03.3 | Valid form, web and app | Pending | `apply.feature`, IT-55 |
| BB-03.2 | UC-03.1 A1 | EC-03.4 | Pending; 4th in a day | Status; `429` | UNIT-06.2 |
| BB-03.3 | UC-03.1 E1 | EC-03.2 | Each invalid value | Field named, nothing stored | UNIT-06.1, IT-55 |
| BB-03.4 | FR-03.3–03.5 | EC-03.5 | Approve, reject, revoke | Tick shown, note read, tick removed | `approve.feature`, `apply.feature`, `revoke.feature` |
| BB-03.5 | FR-03.3 | EC-03.6 | Each invalid decision | Refused, unchanged | UNIT-06.2, IT-55 |
| BB-09.1 | UC-09.1 main 1–2 | EC-09.1, EC-09.3 | Open twins, then one | ≤20 by score; shared favourites | `film-twins.feature`, IT-30 |
| BB-09.2 | FR-09.1 | EC-09.1 | New ratings | Lists change before a refit | IT-10, UNIT-11.13 |
| BB-09.3 | FR-09.2 | EC-09.2, EC-09.4 | 9 ratings; opposite taste | Ratings needed; not listed | `film-twins.feature`, UNIT-11.11 |
| BB-09.4 | UC-09.1 main 3–5, A1 | EC-09.5 | Accept; decline | Match; sender sees "Request sent" | `film-twins.feature`, UNIT-11.18 |
| BB-09.5 | UC-09.1 E1 | EC-09.4 | Block, unblock | Hidden both ways, back | `film-twins.feature`, IT-10 |
| BB-09.6 | FR-09.4 | EC-09.6 | Each invalid request | Refused; `429` over the limit | IT-30, UNIT-11.18 |
| BB-10.1 | UC-10.1 main | EC-09.1, EC-10.1, EC-10.3 | Open Home | Unwatched, by prediction | `for-you.feature` |
| BB-10.2 | UC-10.1 A1, E1 | EC-09.2, EC-10.2 | 9 ratings; no model | Popular films | `for-you.feature`, UNIT-11.19 |
| BB-10.3 | UC-10.1 main 4 | EC-10.3, EC-10.4 | Film page; unknown id | List; `NotFound` | `film-page.feature`, IT-45 |
| BB-10.4 | FR-10.1, FR-10.3 | EC-10.4 | Watched film; Movie Night | Left out; group order | UNIT-11.19, UNIT-11.20 |

Each invalid value is sent alone. FR-03.6 and FR-09.5 are BB-11.8 and BB-11.6.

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
| [BB-##.#] | [UC-13.1, UC-14.1, UC-15.1: main / A1 / E1] | [EC-##.#] | [Input] | [Expected response or state] | [Scenario, IT-## or UNIT-##.#] |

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
| CMP-04 | `kernel/src/` | `Actor`, `AppError`, `JsonBody` | Roles, error bodies, refused JSON |
| CMP-06 | `identity/src/verification/` | `validate`, `apply`, `approve`, `revoke` | Limits, one pending, Admin only |
| CMP-11 | `recommender/src/domain/` | `truncated_svd`, `fold_in`, `twins`, `for_you`, `group_ranking` | Thresholds, floor, lengths, ties |
| CMP-11 | `recommender/src/service/`, `jobs.rs` | `twin_list`, `request_match`, `recompute_twins` | Visibility, request states, refit, races |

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
| [CMP-##] | [File or folder] | [Functions] | [Branches, limits, states] |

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
| UNIT-04.1–04.4, 06.1, 11.1–11.12 | `kernel`, verification domain, engine | Rules on known inputs | None: pure |
| UNIT-06.2 | verification service | Applications, decisions, events | `FakeCards` |
| UNIT-11.13–11.21 | jobs, service, store | Refits, matches, recommendations | Fake `RatingsSource`, `PopularFilms` |

Service tests keep the real database and identity; only the ports to `profile` and `catalog` are replaced, so a test sets its ratings or turns the engine off.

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
| [from UNIT-02.*, UNIT-10.*, UNIT-14.*] | [Module] | [Behaviour] | [Mock, or none] |

[Why each dependency is replaced, and how the code under test is isolated.]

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
| PT-01 | NFR-14 | "For you", 100,000 users, 10,000 films | `scale_check` E (engine), G (service and reads) | p95 < 1 s |
| PT-02 | NFR-14 | Movie Night group of 10 | `scale_check` G | p95 < 1 s |
| PT-03 | NFR-13 | One twin list, 100,000 users | `scale_check` C (engine), D (service) | p95 < 300 ms |
| PT-04 | NFR-13 | A rating folded into the lists | `scale_check` D | p95 < 300 ms |
| PT-05 | NFR-15, NFR-31 | Chat delivery; filter on 2,000 characters | No timing test exists | < 500 ms; ≤ 10 ms |

`scale_check` (`crates/recommender/examples/`) runs by hand on synthetic users in 8 taste groups; D and G use a temporary database.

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
| RUN-01 | BB-03.2, BB-03.3, BB-03.5, BB-09.2, BB-09.6, BB-10.4 | As expected | Passed | Section 2.3.2.2 |
| RUN-01, RUN-02, RUN-05 | BB-03.1, BB-09.1, BB-09.3, BB-10.1, BB-10.2 | As expected, web and Android | Passed | Section 2.3.2.2 |
| RUN-01, RUN-02 | BB-03.4, BB-09.4, BB-09.5, BB-10.3 | As expected on web | Passed | Section 2.3.2.2 |

15 of 15 passed; iOS not run (UAT-04).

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
| [RUN-##] | [BB-##.#] | [Observed response or state] | [Passed / Failed / Blocked / Not run] | [Test, screenshot or issue] |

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
| RUN-08 | PT-01 | Every film predicted: p95 22.3 ms, no reads | p95 < 1 s | Passed |
| RUN-08 | PT-03 | p95 2.5 ms; 28.7 ms at 1,000,000 users | p95 < 300 ms | Passed |
| RUN-08 | PT-02, PT-04 | D and G stop: their users have no account since the foreign keys of 2026-11-29 | — | Blocked |
| RUN-09 | PT-01, PT-02 | p95 19.2 ms and 163 ms, reads included | p95 < 1 s | Passed |
| RUN-09 | PT-03, PT-04 | p95 1.7 ms and 3.3 ms | p95 < 300 ms | Passed |
| — | PT-05 | — | — | Not run |

Every measured value is far under its limit, but the service-level figures (RUN-09) come from an older build; repeating them on `main` needs `scale_check` to create accounts first.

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
