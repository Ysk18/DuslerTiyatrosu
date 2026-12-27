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
| E-mail (FR-01.1, FR-01.6) | EC-01.1: address of ≤254 characters | EC-01.2: malformed, 255; EC-01.3: already verified |
| Password (FR-01.2) | EC-01.4: 10–128 characters, score ≥3 | EC-01.5: 9, over 128; EC-01.6: guessable |
| Username (FR-01.3) | EC-01.7: 3–30 of `a-z0-9_` | EC-01.8: 2, 31, other characters; EC-01.9: reserved, taken |
| Link (FR-01.4, FR-01.12) | EC-01.10: under 24 hours (reset: 30 minutes) | EC-01.11: expired; EC-01.12: used |
| Login (FR-01.7, FR-02.10) | EC-01.13: right password | EC-01.14: wrong password, unknown address; EC-01.15: unverified; EC-01.16: suspended |
| Google token (FR-01.8) | EC-01.17: for Solaris | EC-01.18: for another app |
| Refresh token (FR-01.10) | EC-01.19: current | EC-01.20: used |
| Privacy (FR-02.3, FR-02.12) | EC-02.1: three levels; EC-02.2: twins on, off | EC-02.3: unknown level |
| Viewer (FR-02.4–02.6) | EC-02.4: allowed | EC-02.5: not allowed; EC-02.6: blocked |
| Report (FR-02.8) | EC-02.7: with reason | EC-02.8: without; own content |
| Failed logins (FR-02.9) | EC-02.9: ≤4 in 15 minutes | EC-02.10: 5 |
| Panel user (FR-04.1) | EC-04.1: Admin | EC-04.2: others |
| Role change (FR-04.3) | EC-04.3: another user | EC-04.4: oneself; EC-04.5: wrong Admin password |
| Suspension (FR-04.4) | EC-04.6: reason of 1–1,000 characters, no or future end | EC-04.7: blank, 1,001; EC-04.8: past end; EC-04.9: staff |

Failed logins count per e-mail and client address.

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
| [Input (FR-##.#)] | [EC-##.# values] | [EC-##.# values] |

[Partition boundaries.]

#### 2.3.2 Black Box Test Cases

Use cases and flows (main, A1, E1) are those of Requirements Analysis Section 3.4. "Run by" names the automated test that executes the case.

##### 2.3.2.1 T-01, T-02, T-04 — Identity, authorization and admin

<!-- Owner: Emre Yazıcı -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| BB-01.1 | UC-01.1 main | EC-01.1, EC-01.10, EC-01.12 | Register, use link twice | Verified once | IT-16 |
| BB-01.2 | UC-01.1 A1 | EC-01.2, EC-01.5, EC-01.8 | `ece@itu`, `Ece.Y`, `short` | Reason under each field | `create-account.feature` |
| BB-01.3 | UC-01.1 A1 | EC-01.1, EC-01.2, EC-01.4–01.9 | E-mail of 254, 255; username of 2, 3, 30, 31, "Admin"; password of 9, 140, `password123` | 254, 3, 30 accepted | UNIT-05.3 |
| BB-01.4 | FR-01.6 | EC-01.3, EC-01.9 | Verified address; taken name | No account; conflict | UNIT-05.35 |
| BB-01.5 | UC-01.1 E1 | EC-01.11 | Link one second too old | New link offered | UNIT-05.45, UNIT-01.62 |
| BB-01.6 | FR-01.7 | EC-01.13–01.16 | One login per class | Tokens; refused | UNIT-05.27 |
| BB-01.7 | FR-01.8 | EC-01.17, EC-01.18 | Both tokens | Account; refused | UNIT-05.23 |
| BB-01.8 | FR-01.10 | EC-01.19, EC-01.20 | Refresh twice with one token | Session ended | UNIT-05.34 |
| BB-01.9 | FR-01.12 | EC-01.10–01.12 | Reset one second before, after 30 minutes; twice | Only first works | UNIT-05.28 |
| BB-01.10 | FR-01.13, FR-01.14 | EC-01.4, EC-01.7 | Change password, username and back | Saved, web and app | `change-password.feature`, `change-username.feature` |
| BB-02.1 | UC-02.1 main | EC-02.1, EC-02.5 | Private profile, visitor preview | "Not found" | `privacy-settings.feature` |
| BB-02.2 | UC-02.1 A1 | EC-02.2 | Twins off, on | Leaves twin list, returns | `film-twins.feature` |
| BB-02.3 | UC-02.1 E1 | EC-02.1 | Saving fails | Old level stays | UNIT-01.66 |
| BB-02.4 | FR-02.3 | EC-02.3 | Level "friends" | `422` | IT-42 |
| BB-02.5 | FR-02.6 | EC-02.4, EC-02.6 | Block, unblock | Cinema hidden, shown | `block-and-report.feature` |
| BB-02.6 | FR-02.8 | EC-02.7, EC-02.8 | One report per class | Stored; `422` | IT-32 |
| BB-02.7 | FR-02.9 | EC-02.9, EC-02.10 | Right password after 5 failures | Refused | UNIT-05.27 |
| BB-04.1 | UC-04.1 main | EC-04.1, EC-04.3 | Search; make user Moderator | Listed; in history | `admin-panel.feature`, `roles-and-suspensions.feature` |
| BB-04.2 | UC-04.1 A1 | EC-04.3 | Cancel | Role stays | By hand |
| BB-04.3 | UC-04.1 E1 | EC-04.4, EC-04.5 | Own role; wrong password | Refused | UNIT-05.12 |
| BB-04.4 | FR-04.1 | EC-04.2 | User opens `/admin` | "Page not found" | `admin-panel.feature` |
| BB-04.5 | FR-04.4 | EC-04.6–04.9 | One suspension per class | Suspended; refused | UNIT-05.40 |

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
| [BB-##.#] | [UC-13.1, UC-14.1, UC-15.1: main / A1 / E1] | [EC-##.#] | [Input] | [Expected response or state] | [Scenario, IT-## or UNIT-##.#] |

### 2.4 White Box Testing

#### 2.4.1 Source Code Structure

The modules and functions under test, by component (`CMP-##`, Design Specification Section 2.2).

##### 2.4.1.1 CMP-05

<!-- Owner: Emre Yazıcı -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| CMP-05 | `domain.rs`, `policy.rs` | `check_username`, `password_strength`, `access`, `ensure_can_view` | Limits, access order |
| CMP-05 | `service/` | `register`, `verify_email`, `login`, `refresh` | Link, session states |
| CMP-05 | `admin/` | `change_role`, `suspend` | Role re-read under lock |
| CMP-05 | `tokens.rs`, `rate_limit.rs` | `verify_access_token`, `check` | Signature, expiry, time window |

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
| [CMP-##] | [File or folder] | [Functions] | [Branches, limits, states] |

#### 2.4.2 Unit Tests and Required Mocks

A unit test ID is one test file. The appendices list **every unit test** by name under its ID: [backend](testing/test-list/backend.md), [web](testing/test-list/web.md) and [mobile](testing/test-list/mobile.md). The tables below group the IDs by the source they exercise.

##### 2.4.2.1 CMP-05

<!-- Owner: Emre Yazıcı -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| UNIT-05.1–05.9, 05.18, 05.33 | `src` modules | Rules, tokens, e-mails, limits | None, or `MemoryMailer` |
| UNIT-05.10, 05.19–05.24, 05.27–05.29, 05.34–05.36, 05.38, 05.43–05.47 | `service/`, `google.rs` | Accounts, sessions, Google | `MemoryMailer`, `FixedClock`, `GoogleTestKeys`, WireMock, `FakeStep` |
| UNIT-05.16, 05.30–05.32, 05.40, 05.41 | `policy.rs`, `service/` | Privacy, blocks, suspension | `Matches`, `FixedClock` |
| UNIT-05.11–05.15, 05.25, 05.39 | `admin/`, `operator.rs` | Roles, search, history | `MemoryMailer`, `FixedClock`, fixed `StatsSource` |
| UNIT-05.17, 05.26, 05.37, 05.42 | `jobs.rs`, `store/` | Clean-up, schema | `FixedClock` |

The database is real, since locks and constraints are logic. E-mail, Google and time are replaced, so tests can read links or let them expire. Screens: UNIT-01.61–01.66, UNIT-02.42–02.53.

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
| ST-01 | NFR-01, NFR-02 | Password hashes, tokens | UNIT-05.6, UNIT-05.8 | Argon2id; 256-bit tokens; forged refused |
| ST-02 | FR-02.2, FR-04.1 | Protected routes without login; admin routes as Moderator | IT-44, IT-13 | All `401`; `403` |
| ST-03 | NFR-03 | 18 owners × 6 sections × 11 viewers | UNIT-05.31 | 1,188 correct answers |
| ST-04 | FR-02.9, NFR-10 | 31 registrations with forged address headers | IT-16 | Last: `429` |
| ST-05 | NFR-04 | Reset for known and unknown addresses | IT-16 | Same answer |
| ST-06 | NFR-05, NFR-06 | Cookie; foreign site | IT-16 | `HttpOnly`, `Secure`, `SameSite=Strict`; `401` |
| ST-07 | NFR-09 | Logs of sign-in and reset | IT-38 | No password, token, e-mail address |
| ST-08 | NFR-07 | Production proxy headers | `check-caddy-headers.sh` | CSP, HSTS, no framing |
| ST-09 | NFR-11 | Shipped dependencies, images | cargo audit, yarn npm audit, OSV-Scanner, Trivy | No known vulnerability (images: fixable high, critical) without written exception |
| ST-10 | NFR-07 | OWASP code review | [Review](security-review-2026-12.md) | No high finding open |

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
| RUN-01 | BB-01.1, BB-01.3–01.9, BB-02.3, BB-02.4, BB-02.6, BB-02.7, BB-04.3, BB-04.5 | As expected | Passed | Tests of Section 2.3.2.1 |
| RUN-02 | BB-01.2, BB-02.2, BB-02.5, BB-04.1, BB-04.4 | As expected | Passed | Same |
| RUN-05 | BB-02.1 | As expected | Passed | Same |
| RUN-02, RUN-05 | BB-01.10 | Web passed; Android did not save the change back | Failed | #515 |
| By hand on `25a66d73` | BB-04.2 | Role unchanged | Passed | Emre Yazıcı, live site, 2026-12-27 |

21 of 22 cases passed. With the fix (#517), both failed Android scenarios [passed](https://github.com/Ysk18/DuslerTiyatrosu/pull/517#issuecomment-8045259108) in a separate run on `f3c4d361`.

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
| RUN-01 | ST-01, ST-04–ST-08 | As required | Section 3.1 | Passed |
| RUN-01 | ST-02 | 136 protected, 12 admin operations refused | All | Passed |
| RUN-01 | ST-03 | 1,188 correct | 1,188 | Passed |
| [Audit](https://github.com/Ysk18/DuslerTiyatrosu/actions/runs/51666012834), [images](https://github.com/Ysk18/DuslerTiyatrosu/actions/runs/51666012860) of `25a66d73` | ST-09 | 0 found; 6 written exceptions | 0 | Passed |
| Review of `160fb382` | ST-10 | 68 findings; both high ones fixed, 5 accepted | 0 high open | Passed |

The review only read code. ST-09 leaves out development tools.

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
