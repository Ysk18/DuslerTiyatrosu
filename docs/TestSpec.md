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
| Search text (FR-05.5) | EC-05.1: 3–100 characters, also a typo; EC-05.2: 1–2; EC-05.3: none | EC-05.4: 101 |
| Filters (FR-05.6) | EC-05.5: genre, years 1870–2100, director, actor | EC-05.6: text or outside the range; EC-05.7: years reversed |
| Page (FR-05.5, FR-06.2) | EC-05.8: 1–50 | EC-05.9: 0 or 51 |
| Film or person (FR-05.3, FR-05.4) | EC-05.10: in the catalogue | EC-05.11: unknown, negative or text |
| Country (FR-05.10) | EC-05.12: none (Turkey); EC-05.13: two capitals | EC-05.14: other forms |
| Platforms (FR-05.7, FR-05.11) | EC-05.15: some; EC-05.16: none | — |
| Details (FR-05.14) | EC-05.17: stored; EC-05.18: fetched on opening | EC-05.19: TMDB fails or is slow |
| Release date (FR-06.2–FR-06.5) | EC-06.1: today or later; EC-06.2: worldwide only | EC-06.3: past |
| Genre (FR-06.4) | EC-06.4: one | EC-06.5: 0, two or text |
| Bookmark (FR-06.6) | EC-06.6: logged in | EC-06.7: guest |
| Reminder (FR-06.7, FR-06.8) | EC-06.8: released today; EC-06.9: date moved | EC-06.10: already announced; EC-06.11: Turkish date still ahead |
| Daily import (FR-06.1) | EC-06.12: first 50 films | EC-06.13: the 51st; EC-06.14: list unavailable |

One character finds whole titles, two find word starts, more are found anywhere. "Today" is the day in Istanbul.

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
| [BB-##.#] | [UC-03.1, UC-09.1, UC-10.1: main / A1 / E1] | [EC-##.#] | [Input] | [Expected response or state] | [Scenario, IT-## or UNIT-##.#] |

##### 2.3.2.3 T-05, T-06 — Film catalogue and upcoming releases

<!-- Owner: Mehmet Akif Dündar -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| BB-05.1 | UC-05.1 main | EC-05.1, EC-05.10 | Search a film, open it, then its director | Both pages, TMDB credit | `search.feature`, `film-page.feature` |
| BB-05.2 | UC-05.1 main | EC-05.12, EC-05.15, EC-05.17 | Platform in Turkey | Link searches the title there | IT-19, UNIT-01.53 |
| BB-05.3 | UC-05.1 A1 | EC-05.13, EC-05.16 | Country without platforms | None listed; web says "Not streaming" | UNIT-07.4, UNIT-01.53 |
| BB-05.4 | UC-05.1 E1 | EC-05.19 | TMDB answers `500`, or late | Stored film without details, "Try again" | UNIT-07.4, UNIT-01.53 |
| BB-05.5 | FR-05.5 | EC-05.1 | "Incepton"; "zzqxv" | Inception; "no results" | `search.feature` |
| BB-05.6 | FR-05.5 | EC-05.1–05.4 | "m"; "up"; no text; 100; 101 characters | "M"; word starts; most popular first; accepted; refused | UNIT-07.1, UNIT-07.4 |
| BB-05.7 | FR-05.6 | EC-05.5–05.7 | Each filter; "action"; 1869; 2015–2010 | Matching films; others refused | UNIT-07.1, UNIT-07.4 |
| BB-05.8 | FR-05.5 | EC-05.8, EC-05.9 | 45 films, pages 3, 0, 51 | 5 films; refused | UNIT-07.4 |
| BB-05.9 | FR-05.3 | EC-05.11 | Unknown id, -1, "abc" | `404`, "Nothing here" | IT-19, `film-page.feature` |
| BB-05.10 | FR-05.10 | EC-05.13, EC-05.14 | "DE"; "tr", "TUR", "1A" | German platforms; refused | UNIT-07.4 |
| BB-05.11 | FR-05.14 | EC-05.18 | Open a film twice | Details, one TMDB request | UNIT-07.4 |
| BB-05.12 | FR-05.9 | EC-05.15 | Tap each platform in the Android app | Its app or website opens | Manual |
| BB-06.1 | UC-06.1 main | EC-06.1, EC-06.6, EC-06.8 | Bookmark a film; release day comes | On the watchlist; only that user reminded | `coming-soon.feature`, IT-04 |
| BB-06.2 | UC-06.1 A1 | EC-06.9 | Date moves from the 10th to the 13th | Announced on the 13th | UNIT-07.10 |
| BB-06.3 | UC-06.1 E1 | EC-06.7 | Guest bookmarks | Asked to log in | `coming-soon.feature` |
| BB-06.4 | FR-06.2–FR-06.5 | EC-06.1–06.3 | Films of yesterday, today, next week; worldwide date | Today first, no past film; "Worldwide date" | IT-19, `coming-soon.feature` |
| BB-06.5 | FR-06.4 | EC-06.4, EC-06.5, EC-05.9 | Genre 27; "28,27"; page 51 | Its films; refused | UNIT-07.14 |
| BB-06.6 | FR-06.8 | EC-06.10, EC-06.11 | Job runs twice; Turkish date later | One announcement; none yet | UNIT-07.10 |
| BB-06.7 | FR-06.1 | EC-06.12–06.14 | 100 films offered; list fails next day | 50 kept; old list stays | UNIT-07.16 |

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
| [CMP-##] | [File or folder] | [Functions] | [Branches, limits, states] |

##### 2.4.1.3 CMP-03, CMP-07

<!-- Owner: Mehmet Akif Dündar -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| CMP-03 | `services/api/src/limits.rs`, `ws.rs` | `apply`, `is_search`, `is_upload`, `pump_with` | Budgets, sizes, time limits, stalled clients |
| CMP-07 | `crates/catalog/src/domain.rs` | `film_search`, `search_patterns`, `pick_turkish_release`, `platform_links` | Limits of Section 2.3.1.3, dates, platforms |
| CMP-07 | `crates/catalog/src/service.rs` | `search_films`, `film_page`, `publish_release_reminders` | Three searches at once, TMDB outage, one announcement |
| CMP-07 | `crates/catalog/src/jobs.rs` | `initial_import`, `upcoming_sync`, `upcoming_cleanup` | Failed films, what is kept or removed |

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
| [from UNIT-04.*, UNIT-06.*, UNIT-11.*] | [Module] | [Behaviour] | [Mock, or none] |

[Why each dependency is replaced, and how the code under test is isolated.]

##### 2.4.2.3 CMP-03, CMP-07

<!-- Owner: Mehmet Akif Dündar -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| UNIT-03.1–03.4 | `services/api` | Route kinds, script integrity, demo accounts, stalled client | `Stalled` socket (03.4) |
| UNIT-07.1, 07.2 | `domain`, `tmdb` | Rules, waiting time, hidden token | None: pure functions |
| UNIT-07.4–07.6, 07.16 | `service`, `jobs` | Search, pages, imports | Fake TMDB (WireMock) |
| UNIT-07.3, 07.7–07.15 | `service`, `jobs` | Clean-up, data for other areas, reminders, lists | None: real database |

TMDB is faked so that tests do not depend on it, and so that it can fail or answer late. The database is real, since search and clean-up are SQL.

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
| [PT-##] | [NFR-## / FR-##.#] | [What is tested] | [Tool, setup] | [Measurable criterion] |

### 3.3 Load/Stress Testing

<!-- Owner: Mehmet Akif Dündar. Input: request limits, search load, connection pools (IT-15, IT-20, IT-46, crates/catalog/tests/search_load.rs) -->

| Test ID | Requirement | Case | Tool and setup | Pass criterion |
|---|---|---|---|---|
| LT-01 | NFR-10, NFR-40 | One address over its budget | IT-46; 3 requests, 2 searches | `429`; other addresses served |
| LT-02 | NFR-40 | 20 slow searches at once | UNIT-07.11; 10 connections | 3 run, 17 refused, another query within 1 s |
| LT-03 | NFR-41 | TMDB fetches over the budget | UNIT-07.4, IT-46 | No extra call; stored data shown |
| LT-04 | NFR-07 | Too large or slow bodies | IT-46; simulated clock | `413` over 64 KiB; `503` after 30 s (photo 120 s) |
| LT-05 | FR-05.1, NFR-07 | API and import share the database | IT-15, IT-20 | Under 15 connections; queries end at 30 s |
| LT-06 | NFR-13 | Rising number of virtual users until errors | Node.js script; local copy, 100,000 made-up films | 95% within 300 ms |

LT-01 to LT-05 use small numbers, so they run in CI. The real budgets: 1,200 requests and 600 searches a minute per address.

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
| RUN-01 | BB-05.2–05.4, BB-05.6–05.8, BB-05.10, BB-05.11, BB-06.2, BB-06.5–06.7 | As expected | Passed | Tests of Section 2.3.2.3 |
| RUN-02, RUN-05 | BB-05.1, BB-05.5 | As expected on web and Android (typo and TMDB credit: web only) | Passed | `search.feature`, `film-page.feature` |
| RUN-07 | BB-05.12 | Every platform's app opened | Passed | Manual check on Android, 2026-12-24 |
| RUN-02 | BB-06.3 | Login asked | Passed | `coming-soon.feature` |
| RUN-01, RUN-02 | BB-05.9, BB-06.1, BB-06.4 | As expected | Passed | IT-04, IT-19, scenarios |

19 of 19 cases passed. iOS was not run (UAT-04).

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
| [RUN-##] | [ID] | [Value] | [From Section 3] | [Status] |

#### 4.3.3 Load/Stress

<!-- Owner: Mehmet Akif Dündar -->

| Run ID | Test ID | Measured or observed | Criterion | Status |
|---|---|---|---|---|
| RUN-01 | LT-01 | 4th request, 3rd search refused | `429` | Passed |
| RUN-01 | LT-02 | 3 ran, 17 refused, other answered | 3, 17, 1 s | Passed |
| RUN-01 | LT-03 | One call, stored title shown | No extra call | Passed |
| RUN-01 | LT-04 | `413`; `503` at 30 s and 120 s | Same | Passed |
| RUN-01 | LT-05 | 10 + 4 connections; 30 s | Under 15; 30 s | Passed |
| RUN-06 | LT-06 | 100–400 users: 95% within 107 ms, no errors | 300 ms | Passed |
| RUN-06 | LT-06 | 500 users: 615–704 ms, no errors; 1,000 users: 2,048 ms, 16% refused (`429`) | 300 ms | Failed |

RUN-06 (2026-12-27, `main` `25a66d73`): each user opened a page about every five seconds; the API and the database had two processor cores each. Search is the bottleneck: up to 2,000 users only searches were refused, and 95% of film pages took at most 67 ms. The live server was not measured.

#### 4.3.4 User Acceptance

<!-- Owner: Ahmet Enes Çiğdem -->

| Run ID | Test ID | Measured or observed | Criterion | Status |
|---|---|---|---|---|
| [RUN-##] | [ID] | [Value] | [From Section 3] | [Status] |

**Interpretation and next steps:**

<!-- Owner: Ahmet Enes Çiğdem -->

[What the results mean and what comes next.]
