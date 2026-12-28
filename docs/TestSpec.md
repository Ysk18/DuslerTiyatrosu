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

Solaris is a social film platform where every profile is a small cinema: users log and review films, find film twins, chat, and plan Movie Nights and Film Events, on the web and on mobile.

This document plans the tests of Solaris and reports their results. Section 2 gives the strategy, the test subjects, and the black box and white box tests; Section 3 the security, performance, load and acceptance tests; Section 4 the results and the use case path coverage. Requirement and use case IDs come from the Requirements Analysis (version 2.1), component IDs from the Design Specification.

---

## 2. Test Plan

### 2.1 Testing Strategy

<!-- Owner: Ahmet Enes Çiğdem -->

**Selected strategy:** bottom-up integration, with tests written before the code.

**Rationale:** the backend crates form layers, and a crate may depend only on lower ones. Lower crates are therefore finished and tested first, and higher crates are tested on the real lower crates instead of stubs. Only what a layer needs from above or outside is replaced.

| Stage | Components or behaviors under test | Environment and test data | Entry condition | Completion criterion |
|---|---|---|---|---|
| Unit | Rules, use cases of one crate, screens (CMP-01–CMP-14) | `cargo test`, Vitest, `flutter test`; an empty PostgreSQL 17 database for each use case test; fake API for screens | The code compiles and passes the linters | All tests pass in CI |
| Integration | Areas together, through the HTTP API and WebSocket (IT-01–IT-56) | The whole API on a fresh database; e-mail, Google and photo storage replaced | Unit tests of the areas pass | All pass; hidden data answers `404` |
| System | User flows in the real web and Android apps | Production web build, Android 14 emulator, demo data | CI is green | All scenarios that are not `@pending` pass |

Every pull request runs the unit and integration stages, so any change or defect fix repeats them all. A fix comes with its own test. The system stage runs on a release candidate; `yarn db:reset` reloads the demo data before each run, and the failed scenarios are repeated after a fix.

IT-01 to IT-10 connect several areas; each step is an HTTP call, as a client sends it:

| Test ID | Areas connected | Behaviour checked |
|---|---|---|
| IT-01, IT-05 | Identity → all | A deleted account (password or Google) leaves no data in any area |
| IT-02 | Identity → moderation, profile, realtime | Suspension and role changes work from the next request |
| IT-03 | Identity → profile | Blocks, private sections and suspension hide content |
| IT-04 | Profile, catalog, notification | Unknown films store nothing; a watchlisted release sends one reminder |
| IT-06 | Identity → all | Private profiles, unverified accounts, renames, refused deletions |
| IT-07 | Profile → moderation | Refused text stores nothing; reports reach the queue |
| IT-08, IT-10 | Profile → recommender | New ratings change recommendations and film twins |
| IT-09 | Chat → moderation | Spoiler marks hide a message and reach the queue |

IT-11 to IT-56 check the routes of one area and the wiring of the API. The [appendix](testing/test-list/integration.md) names all 394 integration tests.

### 2.2 Test Subjects

<!-- Owner: Ahmet Enes Çiğdem -->

The table gives the parts of Solaris under test and who tests them. Generated code (API types, Dart client) is not tested itself; CI checks that it matches the contract. TMDB, Google and the e-mail provider are outside the scope: tests replace them.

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
| Display name (FR-07.3) | EC-07.1: 1–50 characters; EC-07.2: blank, shows the username | EC-07.3: over 50; EC-07.4: line break or control character; EC-07.5: blocked text |
| Bio (FR-07.3) | EC-07.6: 0–300 characters | EC-07.7: over 300; EC-07.8: blocked text |
| Photo (FR-07.4) | EC-07.9: still JPEG, PNG or WebP, ≤5 MB, sides ≤4096 px | EC-07.10: other type; EC-07.11: over 5 MB; EC-07.12: unreadable; EC-07.13: animated; EC-07.14: side over 4096 px |
| Favorites (FR-07.2) | EC-07.15: 0–4 different films | EC-07.16: 5 films; EC-07.17: a film twice; EC-07.18: unknown film |
| List (FR-07.7) | EC-07.19: title 1–100, description 0–1000 characters | EC-07.20: blank title; EC-07.21: text too long; EC-07.22: blocked text |
| List size (FR-07.7) | EC-07.23: ≤100 lists, ≤500 different films | EC-07.24: one more; EC-07.25: a film twice |
| Viewer (FR-07.8) | EC-07.26: may see the cinema | EC-07.27: private, blocked or unknown |
| Rating (FR-08.2) | EC-08.1: 0.5–5 in half steps; EC-08.2: none | EC-08.3: under 0.5; EC-08.4: over 5; EC-08.5: between half steps |
| Watch date (FR-08.1) | EC-08.6: up to tomorrow (UTC) | EC-08.7: later; EC-08.8: not a real `YYYY-MM-DD` day |
| Film (FR-08.1) | EC-08.9: released, in the catalogue | EC-08.10: none; EC-08.11: unknown; EC-08.12: unreleased |
| Review (FR-08.3) | EC-08.13: 1–5000 characters; EC-08.14: none | EC-08.15: blank; EC-08.16: over 5000; EC-08.17: blocked text |
| Entry (FR-08.4) | EC-08.18: own | EC-08.19: another user's |
| Diary month (FR-08.5) | EC-08.20: 1–12 with a year | EC-08.21: 0, 13 or no year |
| Logs in a day | EC-08.22: ≤200 | EC-08.23: the 201st |

Texts are trimmed first and counted in characters, not bytes, so "ğ" counts once. "Tomorrow" is valid because a user east of UTC can already be on the next day.

##### 2.3.1.5 T-11, T-12 — Chat and notifications

<!-- Owner: Taha Çali -->

| Input (rule) | Valid classes | Invalid classes |
|---|---|---|
| Message (FR-11.8) | EC-11.1: 1–2,000 characters | EC-11.2: blank; EC-11.3: 2,001; EC-11.4: blocked text |
| Sending rate (FR-11.8) | EC-11.5: ≤30 messages a minute | EC-11.6: the 31st |
| Sender, reader (FR-11.8, FR-11.9) | EC-11.7: member | EC-11.8: non-member, left or removed |
| Author in the history (FR-11.9) | EC-11.9: visible to the reader | EC-11.10: blocked or suspended |
| Spoiler tag (FR-11.11) | EC-11.11: none, or a catalogue film | EC-11.12: unknown film |
| Room texts (FR-11.1) | EC-11.13: name 3–50, description 0–300 characters | EC-11.14: name of 2 or 51; description of 301; insecure link |
| Room kind (FR-11.1) | EC-11.15: private; public by a verified user | EC-11.16: public by an unverified user |
| Members (FR-11.4) | EC-11.17: ≤100 | EC-11.18: the 101st |
| Invite code (FR-11.3) | EC-11.19: active, under 7 days, any letter case | EC-11.20: wrong, expired or revoked; EC-11.21: a try after 10 wrong codes in an hour |
| Live connection (FR-11.13) | EC-11.22: unused ticket; ≤5 connections | EC-11.23: missing, used or ended ticket; EC-11.24: suspended user; EC-11.25: 6th connection |
| Actor of an event (FR-12.5) | EC-12.1: not blocked, not suspended | EC-12.2: blocked either way; EC-12.3: suspended |
| Event delivery (FR-12.6, FR-12.7) | EC-12.4: first delivery; EC-12.5: message while its conversation's notice is unread | EC-12.6: the same event again |
| Recipient (FR-12.3) | EC-12.7: online; EC-12.8: offline | — |
| Page (FR-12.4) | EC-12.9: 1–1,000 | EC-12.10: 0, 1,001 or not a number |
| Notification opened (FR-12.4) | EC-12.11: own | EC-12.12: another user's, unknown or malformed id |

Texts are counted in characters after trimming. Hidden and unknown things both answer `NotFound`, so they form one class.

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
| BB-07.1 | UC-07.1 main | EC-07.1, EC-07.6 | Name of 50 "ğ", bio of 300 "ş" | Both saved | UNIT-09.5 |
| BB-07.2 | UC-07.1 E1 | EC-07.3, EC-07.4, EC-07.7 | Name of 51; name with a line break; bio of 301 | Refused; old texts stay | UNIT-09.5 |
| BB-07.3 | UC-07.1 E1 | EC-07.5, EC-07.8 | Blocked word in the name, then in the bio | Refused; nothing saved | UNIT-09.5 |
| BB-07.4 | UC-07.1 main | EC-07.2 | Empty name | The cinema shows the username | UNIT-01.68 |
| BB-07.5 | UC-07.1 main | EC-07.9 | PNG with hidden text | Photo shown; hidden text removed | IT-43 |
| BB-07.6 | UC-07.1 E1 | EC-07.10, EC-07.11 | GIF; file of 5 MB + 1 byte | `422` with the reason; no photo | IT-43 |
| BB-07.7 | UC-07.1 E1 | EC-07.12–07.14 | Cut-off, animated and 4097 px images | Refused | UNIT-09.2 |
| BB-07.8 | UC-07.1 main | EC-07.15 | Choose two favorites, reorder, remove | Lobby follows | `favorites.feature` |
| BB-07.9 | UC-07.1 A1 | EC-07.16 | A fifth favorite | Asks which one to replace; the API refuses five | UNIT-01.68, UNIT-09.9 |
| BB-07.10 | UC-07.1 E1 | EC-07.17, EC-07.18 | A film twice; an unknown film | Refused | UNIT-09.9 |
| BB-07.11 | UC-07.1 main | EC-07.19 | Create, fill, reorder, rename, delete a list | List page follows | `lists.feature` |
| BB-07.12 | UC-07.1 E1 | EC-07.20–07.22 | Blank title; 101; description of 1001; blocked word | Refused; no list | UNIT-09.12 |
| BB-07.13 | UC-07.1 E1 | EC-07.23–07.25 | 101st list; 501st film; a film twice | Refused | UNIT-09.12 |
| BB-07.14 | UC-07.2 | EC-07.26 | Guest opens a public cinema | Lobby without owner actions | `visiting.feature` |
| BB-07.15 | UC-07.2 | EC-07.27 | Guest opens a private and an unknown cinema | "Cinema not found" for both | `visiting.feature` |
| BB-07.16 | UC-07.1 main | EC-07.1, EC-07.6 | Edit name and bio in the Android app | Saved; leaving with changes asks | `about.feature` |
| BB-08.1 | UC-08.1 main | EC-08.1, EC-08.6, EC-08.9 | Film, today, 4 stars | Entry with 4 stars in the diary | `log-film.feature` |
| BB-08.2 | UC-08.1 main | EC-08.9 | Log a film of the watchlist | Off the watchlist | IT-43 |
| BB-08.3 | UC-08.1 A1 | EC-08.2, EC-08.14 | Log without rating and review | Saved; earlier rating stays | UNIT-09.7 |
| BB-08.4 | UC-08.1 main | EC-08.1 | All ten values 0.5–5 | Accepted | UNIT-09.16 |
| BB-08.5 | UC-08.1 E1 | EC-08.3–08.5 | 0; 5.5; 0.25; 3.3 | Refused; nothing saved | UNIT-09.16 |
| BB-08.6 | UC-08.1 E1 | EC-08.6, EC-08.7 | Tomorrow; in two days | First saved, second refused | UNIT-09.7 |
| BB-08.7 | UC-08.1 E1 | EC-08.8, EC-08.12 | "2026-02-30"; "01.11.2026"; unreleased film | Refused | UNIT-09.7 |
| BB-08.8 | UC-08.1 E1 | EC-08.10, EC-08.11 | Save without a film; unknown film | Form asks for a film; `NotFound` | `log-film.feature`, UNIT-09.7 |
| BB-08.9 | UC-08.1 main | EC-08.13 | Review of 5000 characters | Saved | UNIT-09.17 |
| BB-08.10 | UC-08.1 E1 | EC-08.15–08.17 | Blank; 5001; blocked word | Refused; no review | UNIT-09.17 |
| BB-08.11 | FR-08.4 | EC-08.18 | Change a rating; change and delete a review | Diary follows | `edit-diary.feature` |
| BB-08.12 | FR-08.4 | EC-08.19 | Write or delete another user's review | `NotFound`; review stays | UNIT-09.17 |
| BB-08.13 | FR-08.3 | EC-08.13 | Another reader opens a spoiler review | Hidden until "Show spoiler" | `reviews.feature` |
| BB-08.14 | FR-08.5 | EC-08.20, EC-08.21 | Valid month; months 0 and 13; month without a year | First filters; others refused | UNIT-09.7 |
| BB-08.15 | FR-08.1 | EC-08.22, EC-08.23 | 200th and 201st log of a day | First saved, second refused with a wait | UNIT-09.7 |
| BB-08.16 | UC-08.2 | EC-08.1 | Open the statistics after a log | Figures, charts and earlier years | `year-stats.feature` |
| BB-08.17 | UC-08.1 main | EC-08.1, EC-08.13 | Log and review in the Android app | Shown on the film page | `log-film.feature` |

Each invalid value is sent with otherwise valid data, so only one rule can refuse it. Files ending in `.feature` are scenarios in the real apps; the other cases call the service or the API.

##### 2.3.2.5 T-11, T-12 — Chat and notifications

<!-- Owner: Taha Çali -->

| Test ID | Use case / flow | Classes | Input | Expected result | Run by |
|---|---|---|---|---|---|
| BB-11.1 | UC-11.1 main | EC-11.1, EC-11.7, EC-11.17 | Find a public room, join, write | Message shown in the room | `rooms.feature` |
| BB-11.2 | UC-11.1 main | EC-11.1, EC-11.22 | 1 and 2,000 characters | Stored, then on every member's socket | UNIT-13.11, IT-56 |
| BB-11.3 | UC-11.1 A1 | EC-11.11 | Message tagged as a spoiler | Hidden until "Show spoiler" | `messages.feature` |
| BB-11.4 | UC-11.1 E1 | EC-11.2–11.4, EC-11.12 | Blank; 2,001; blocked word; unknown film | Refused; nothing stored or sent | UNIT-13.11 |
| BB-11.5 | UC-11.1 E1 | EC-11.5, EC-11.6 | 30th and 31st message in a minute | 31st refused | UNIT-13.9 |
| BB-11.6 | FR-11.8, FR-11.9 | EC-11.8–11.10 | Stranger sends; 55 messages, one blocked author | `NotFound`; pages of 50 without that author | UNIT-13.11, UNIT-13.3 |
| BB-11.7 | FR-11.1 | EC-11.13–11.15 | Valid private room; names of 2 and 51; description of 301 | First created, others refused | UNIT-13.1, UNIT-13.18 |
| BB-11.8 | FR-11.1 | EC-11.16 | Unverified user picks "Public" | Private chosen, "Get verified" shown | `rooms.feature` |
| BB-11.9 | FR-11.4 | EC-11.17, EC-11.18 | 100th and 101st member, also at once | 101st refused | UNIT-13.18 |
| BB-11.10 | FR-11.3 | EC-11.19–11.21 | Valid code; wrong, expired, revoked code; 11th try | Joins; "invalid"; `429` | `rooms.feature`, UNIT-13.8, IT-22 |
| BB-11.11 | FR-11.13 | EC-11.22–11.25 | New, used ticket; suspended user; 6th socket | Opens; `401`; `403`; oldest closed | IT-56 |
| BB-11.12 | FR-11.12 | EC-11.1 | Message to a match, web and app | Conversation shows it | `messages.feature` |
| BB-12.1 | UC-12.1 main | EC-12.1, EC-12.4, EC-12.7 | Private message to an online user | One notice; bell count rises live | UNIT-12.4, IT-56 |
| BB-12.2 | UC-12.1 A1 | EC-12.8 | Recipient offline | Unread in the list later | UNIT-12.4 |
| BB-12.3 | UC-12.1 E1 | EC-12.2, EC-12.3 | Blocked or suspended actor | No notification | UNIT-12.3, UNIT-12.4 |
| BB-12.4 | FR-12.6, FR-12.7 | EC-12.5, EC-12.6 | Same event twice; two unread messages | One notice; one combined notice | UNIT-12.4 |
| BB-12.5 | FR-12.4 | EC-12.9–12.12 | Pages 1, 0, 1,001, "first"; open own, other's, unknown | 20 newest; `422`; read; `NotFound` | IT-39, UNIT-12.4 |
| BB-12.6 | FR-12.9 | EC-12.1 | Bell, then a notice, web and app | Unread count; room opens | `notifications.feature` |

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
| CMP-05 | `domain.rs`, `policy.rs` | `check_username`, `password_strength`, `access`, `ensure_can_view` | Limits, access order |
| CMP-05 | `service/` | `register`, `verify_email`, `login`, `refresh` | Link, session states |
| CMP-05 | `admin/` | `change_role`, `suspend` | Role re-read under lock |
| CMP-05 | `tokens.rs`, `rate_limit.rs` | `verify_access_token`, `check` | Signature, expiry, time window |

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
| CMP-03 | `services/api/src/limits.rs`, `ws.rs` | `apply`, `is_search`, `is_upload`, `pump_with` | Budgets, sizes, time limits, stalled clients |
| CMP-07 | `crates/catalog/src/domain.rs` | `film_search`, `search_patterns`, `pick_turkish_release`, `platform_links` | Limits of Section 2.3.1.3, dates, platforms |
| CMP-07 | `crates/catalog/src/service.rs` | `search_films`, `film_page`, `publish_release_reminders` | Three searches at once, TMDB outage, one announcement |
| CMP-07 | `crates/catalog/src/jobs.rs` | `initial_import`, `upcoming_sync`, `upcoming_cleanup` | Failed films, what is kept or removed |

##### 2.4.1.4 CMP-01, CMP-09

<!-- Owner: Ahmet Enes Çiğdem -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| CMP-01 | `api/client.ts`, `api/live.ts` | `api`, `useLive`, `useLiveStatus` | One token refresh for parallel `401`s, errors, reconnecting |
| CMP-01 | `app`, `auth` | `appRoutes`, `routeTitle`, `safeNext`, `loginPath` | Login guard, titles, safe return address |
| CMP-01 | `design` | `Dialog`, `DateTimeField`, `RatingInput`, `Toast` | Keyboard, focus, states |
| CMP-01 | `features`, `notifications`, `safety` | One page for each screen | Loading, empty, error and hidden states |
| CMP-09 | `domain.rs` | `Stars::new`, `check_date_format`, `about_texts`, `list_texts`, `move_film` | Limits and formats of Section 2.3.1.4 |
| CMP-09 | `domain/photo.rs` | `check_photo` | Type from the bytes, size, metadata removal |
| CMP-09 | `domain/stats.rs` | `year_stats`, `top_rated` | Counting with rewatches, ranking |
| CMP-09 | `service.rs`, `store.rs` | `log_film`, `write_review`, `set_favorites`, `visible_diary`, `film_reviews` | Transactions, ownership, privacy, limits |
| CMP-09 | `photos` | `S3PhotoStore`, `MemoryPhotoStore` | Signed requests, storage failures |

##### 2.4.1.5 CMP-08, CMP-12, CMP-13

<!-- Owner: Taha Çali -->

| Component | Module | Main functions | Logic to verify |
|---|---|---|---|
| CMP-08 | `realtime/src/hub.rs` | `connect`, `activate`, `join_room`, `publish`, `handle_event` | Topics, 5 connections, slow clients, closing on suspension and logout |
| CMP-12 | `notification/src/domain.rs` | `parts`, `subject`, `valid_page` | Text of each of the 23 kinds, cut texts, pages |
| CMP-12 | `notification/src/service.rs` | `handle_event`, `list`, `mark_read`, `mark_all_read`, `delete_older_than` | Blocks, suspension, one notice per event, combining, live counter |
| CMP-13 | `chat/src/domain.rs` | `message_text`, `room_name`, `invite_code`, `next_owner`, `reaches_mark_threshold` | Limits of Section 2.3.1.5, heir order, spoiler mark counting |
| CMP-13 | `chat/src/service/` | `send`, `history`, `join_with_code`, `leave_room`, `mark_spoiler` | Membership, roles, blocks, rate limits, store before delivery |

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
| UNIT-04.1–04.4, 06.1, 11.1–11.12 | `kernel`, verification domain, engine | Rules on known inputs | None: pure |
| UNIT-06.2 | verification service | Applications, decisions, events | `FakeCards` |
| UNIT-11.13–11.21 | jobs, service, store | Refits, matches, recommendations | Fake `RatingsSource`, `PopularFilms` |

Service tests keep the real database and identity; only the ports to `profile` and `catalog` are replaced, so a test sets its ratings or turns the engine off.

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
| UNIT-01.1–01.3 | `api` | Requests, token refresh, live updates | Fake `fetch`, `FakeSocket` |
| UNIT-01.4–01.19 | `app`, `auth` | Shell, routes, titles, login return, Google sign-in | Fake API, `FakeSocket`, Google script |
| UNIT-01.20–01.45 | `design` | Shared components and tokens | None, or fake timers |
| UNIT-01.46–01.66, 01.75–01.93 | `features` of the other areas | Their screens and states | Fake API |
| UNIT-01.67–01.74 | `features/profile` | Cinema, photo, diary, lists, statistics | Fake API |
| UNIT-01.94–01.99 | `notifications`, `safety`, `test` | Notification texts, block and report dialogs | Fake API |
| UNIT-09.1–09.3 | `domain` | Rules, photo parser, statistics | None: pure functions |
| UNIT-09.4, 09.14 | `photos/s3.rs` | Signing, answers, clean-up | Fake S3 server (WireMock) |
| UNIT-09.5, 09.9, 09.12, 09.13 | `service.rs` | Name and bio, favorites, lists, photo | `FakeScreen`, `MemoryPhotoStore` |
| UNIT-09.7, 09.16, 09.17, 09.25 | `service.rs` | Diary, ratings, reviews, watchlist | `FakeScreen` |
| UNIT-09.6, 09.8, 09.10, 09.11, 09.15, 09.18–09.24 | `service.rs`, `store.rs` | Film reviews, shelves, statistics, visiting, foreign keys | `FakeScreen`, `Matches` |

The web tests replace the server, so a screen can be shown any answer, also failures. The profile tests keep the real database, identity and catalog, because SQL and privacy rules are part of the logic. They replace what profile only knows as an interface: the text filter (`TextScreen`), the photo storage (`PhotoStore`) and the matches of the recommender.

##### 2.4.2.5 CMP-08, CMP-12, CMP-13

<!-- Owner: Taha Çali -->

| Test IDs | Source artifact | What they verify | Mocks |
|---|---|---|---|
| UNIT-08.1, 08.2 | `realtime` | Frames, topics, connection limit, closing | None: in memory, no database |
| UNIT-12.1, 12.2 | `notification` domain | Texts, pages, film target | None: pure functions |
| UNIT-12.3–12.5 | `notification` service | Blocks, one notice per event, lists, reminders | `FakeSubjects`, `FakePhotos`, `FakeWatchers` |
| UNIT-13.1 | `chat` domain | Limits, invite codes, heirs, spoiler marks | None: pure functions |
| UNIT-13.2–13.21 | `chat` service and store | Rooms, members, messages, invites, blocks, limits, heirs, reports | `FakePhotos` (13.13), a failing deletion step (13.2) |

Service tests keep the real database, identity, moderation and hub, since SQL, access rules and live delivery are the logic. Only ports to other areas are replaced. Chat screens are tested under CMP-01 and CMP-02 (UNIT-01.46–01.51, UNIT-02.28–02.34).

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

| Tool | Use | Command |
|---|---|---|
| Rust test harness, `sqlx::test`, WireMock | Backend unit and integration tests | `cargo test` |
| Vitest 5.1, Testing Library, jsdom | Web unit tests | `yarn workspace @solaris/web test` |
| Flutter test (Flutter 3.47.9) | Mobile unit tests | `flutter test` in `apps/mobile` |
| Cucumber 8.0, Selenium 4.53, Appium | Scenarios in Chrome and on Android | `./mvnw test -pl projects/solaris -am` in `tests/acceptance` |
| GitHub Actions | All of them except the live scenarios, on every pull request | `.github/workflows/ci.yml` |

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
| LT-01 | NFR-10, NFR-40 | One address over its budget | IT-46; 3 requests, 2 searches | `429`; other addresses served |
| LT-02 | NFR-40 | 20 slow searches at once | UNIT-07.11; 10 connections | 3 run, 17 refused, another query within 1 s |
| LT-03 | NFR-41 | TMDB fetches over the budget | UNIT-07.4, IT-46 | No extra call; stored data shown |
| LT-04 | NFR-07 | Too large or slow bodies | IT-46; simulated clock | `413` over 64 KiB; `503` after 30 s (photo 120 s) |
| LT-05 | FR-05.1, NFR-07 | API and import share the database | IT-15, IT-20 | Under 15 connections; queries end at 30 s |
| LT-06 | NFR-13 | Rising number of virtual users until errors | Node.js script; local copy, 100,000 made-up films | 95% within 300 ms |

LT-01 to LT-05 use small numbers, so they run in CI. The real budgets: 1,200 requests and 600 searches a minute per address.

### 3.4 User Acceptance Testing

<!-- Owner: Ahmet Enes Çiğdem -->

The acceptance criteria are written as Gherkin scenarios, readable without knowing the code, and run in the real apps with the demo data.

| Test ID | Requirement | Case | Tool and setup | Pass criterion |
|---|---|---|---|---|
| UAT-01 | All web flows | 139 desktop scenarios | Selenium, Chrome 159, production build | All pass, except `@pending` |
| UAT-02 | NFR-18 | 2 scenarios at 390 px width | Selenium, 390×844 window | All pass |
| UAT-03 | All app flows | 55 scenarios on Android | Appium, Android 14 emulator | All pass, except `@pending` |
| UAT-04 | NFR-20 | The app scenarios on iOS | Appium, iOS simulator on macOS | All pass, except `@pending` |

`@pending` marks a scenario that is written but not yet part of the normal run.

---

## 4. Test Results

### 4.1 Implementation Summary and Test Coverage

<!-- Owner: Ahmet Enes Çiğdem (totals and coverage filled from the PR descriptions after the blocks are merged) -->

**Build:** `main` at `25a66d73`; the live scenarios ran on the earlier builds named in the table.  
**Test environment:** CI: Ubuntu, Rust 1.101, PostgreSQL 17, Flutter 3.47.9. Scenarios: Linux, Chrome 159, Android 14 emulator, freshly loaded demo data, no TMDB token.  
**Execution period and tester(s):** 2026-12-24; GitHub Actions (RUN-01), Ahmet Enes Çiğdem (RUN-02 to RUN-05).

| Run ID | Build | Date | What ran | Result |
|---|---|---|---|---|
| RUN-01 | `main` `25a66d73` | 2026-12-24 | All unit and integration tests ([CI run](https://github.com/Ysk18/DuslerTiyatrosu/actions/runs/51666012844)) | 5,006 passed, 4 ignored |
| RUN-02 | `develop` `95b968ac` | 2026-12-24 | Web scenarios, desktop | 135 passed, 1 failed |
| RUN-03 | `develop` `95b968ac` | 2026-12-24 | Web scenarios, phone width | 2 passed |
| RUN-04 | `develop` `cd36de6b` | 2026-12-24 | Web scenarios of chat and diary, after #512 | 18 passed |
| RUN-05 | `develop` `95b968ac` | 2026-12-24 | Android scenarios | 42 passed, 2 failed |

| Test group | Planned | Implemented | Passed | Failed | Blocked | Not run |
|---|---:|---:|---:|---:|---:|---:|
| Integration | 56 | 56 | 56 | 0 | 0 | 0 |
| Black box | [#] | [#] | [#] | [#] | [#] | [#] |
| Unit | 351 | 351 | 351 | 0 | 0 | 0 |
| Additional tests | [#] | [#] | [#] | [#] | [#] | [#] |
| **Total** | [#] | [#] | [#] | [#] | [#] | [#] |

#### Use Case Path Coverage

Integration and unit IDs are test files: 56 files with 394 tests, and 351 files with 4,616 tests. Four of these tests are marked as ignored: two measurements, a helper, and one for issue #478 (a removal that needs a second database connection).

**Coverage method:** use case path coverage. Each detailed use case of the Requirements Analysis has three paths: the main flow, the alternative A1 and the exception E1. A path is its steps from the first one to its end; steps shared with the main flow are repeated, and a repeated step does not make a new path. 15 use cases give 45 paths. The other use cases have no written flows, so they are not counted.

**Calculation:** [Paths covered] ÷ 45 × 100 = [Coverage]%

| Use case | Main | A1 | E1 | Covered by |
|---|---|---|---|---|
| UC-01.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-02.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-03.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-04.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-05.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-06.1 | [Yes / No] | [Yes / No] | [Yes / No] | [BB-##.#] |
| UC-07.1 | Yes | Yes | Yes | BB-07.8, BB-07.9, BB-07.6 |
| UC-08.1 | Yes | Yes | Yes | BB-08.1, BB-08.3, BB-08.6 |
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
| RUN-01 | BB-03.2, BB-03.3, BB-03.5, BB-09.2, BB-09.6, BB-10.4 | As expected | Passed | Section 2.3.2.2 |
| RUN-01, RUN-02, RUN-05 | BB-03.1, BB-09.1, BB-09.3, BB-10.1, BB-10.2 | As expected, web and Android | Passed | Section 2.3.2.2 |
| RUN-01, RUN-02 | BB-03.4, BB-09.4, BB-09.5, BB-10.3 | As expected on web | Passed | Section 2.3.2.2 |

15 of 15 passed; iOS not run (UAT-04).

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
| RUN-01 | BB-07.1 | Both saved | Passed | UNIT-09.5 |
| RUN-01 | BB-07.2 | All three refused, texts unchanged | Passed | UNIT-09.5 |
| RUN-01 | BB-07.3 | Refused, nothing stored | Passed | UNIT-09.5 |
| RUN-01 | BB-07.4 | Username shown | Passed | UNIT-01.68 |
| RUN-01 | BB-07.5 | Served without the text | Passed | IT-43 |
| RUN-01 | BB-07.6 | `422` with the reason, no photo | Passed | IT-43 |
| RUN-01 | BB-07.7 | All refused; 4096 px accepted | Passed | UNIT-09.2 |
| RUN-02, RUN-05 | BB-07.8 | Lobby followed on both platforms | Passed | `favorites.feature` |
| RUN-01 | BB-07.9 | Asked; five refused, four kept | Passed | UNIT-01.68, UNIT-09.9 |
| RUN-01 | BB-07.10 | Both refused | Passed | UNIT-09.9 |
| RUN-02, RUN-05 | BB-07.11 | List followed on both platforms | Passed | `lists.feature` |
| RUN-01 | BB-07.12 | All refused, no list stored | Passed | UNIT-09.12 |
| RUN-01 | BB-07.13 | All refused | Passed | UNIT-09.12 |
| RUN-02 | BB-07.14 | Lobby shown | Passed | `visiting.feature` |
| RUN-02 | BB-07.15 | Same message for both | Passed | `visiting.feature` |
| — | BB-07.16 | — | Not run | `@pending` scenario |
| RUN-02 | BB-08.1 | Entry shown with 4 stars | Passed | `log-film.feature` |
| RUN-01 | BB-08.2 | Watchlist empty after the log | Passed | IT-43 |
| RUN-01 | BB-08.3 | Saved, rating unchanged | Passed | UNIT-09.7 |
| RUN-01 | BB-08.4 | All accepted | Passed | UNIT-09.16 |
| RUN-01 | BB-08.5 | All refused, no rating | Passed | UNIT-09.16 |
| RUN-01 | BB-08.6 | First saved, second refused | Passed | UNIT-09.7 |
| RUN-01 | BB-08.7 | All refused | Passed | UNIT-09.7 |
| RUN-01, RUN-02 | BB-08.8 | Form asked and stayed; unknown film refused | Passed | `log-film.feature`, UNIT-09.7 |
| RUN-01 | BB-08.9 | Saved | Passed | UNIT-09.17 |
| RUN-01 | BB-08.10 | All refused, no review stored | Passed | UNIT-09.17 |
| RUN-02 | BB-08.11 | Diary followed | Passed | `edit-diary.feature` |
| RUN-01 | BB-08.12 | `NotFound`, review unchanged | Passed | UNIT-09.17 |
| RUN-02 | BB-08.13 | Hidden, then shown | Passed | `reviews.feature` |
| RUN-01 | BB-08.14 | Filtered; others refused | Passed | UNIT-09.7 |
| RUN-01 | BB-08.15 | 200th saved, 201st refused | Passed | UNIT-09.7 |
| RUN-02 | BB-08.16 | All shown | Passed | `year-stats.feature` |
| — | BB-08.17 | — | Not run | `@pending` scenario |

31 of 33 cases passed. The two cases that did not run are Android scenarios still marked `@pending`; unit tests of the same app screens (UNIT-02.*) passed in RUN-01. The profile code did not change between the builds of RUN-02 and RUN-01.

#### 4.2.5 T-11, T-12 — Chat and notifications

<!-- Owner: Taha Çali -->

| Run ID | Test ID | Actual result | Status | Evidence / defect ID |
|---|---|---|---|---|
| RUN-01 | BB-11.2, BB-11.4–11.7, BB-11.9, BB-11.11, BB-12.1–12.5 | As expected | Passed | Tests named in Section 2.3.2.5 |
| RUN-02 | BB-11.1 | Message shown | Passed | `rooms.feature` |
| RUN-02, RUN-05 | BB-11.3, BB-11.12, BB-12.6 | As expected on web and Android | Passed | `messages.feature`, `notifications.feature` |
| RUN-02, RUN-04 | BB-11.8 | Failed in RUN-02 (outdated scenario), passed after #512 | Passed | #512 |
| RUN-01, RUN-02, RUN-05 | BB-11.10 | Joined on both platforms; others refused; `429` | Passed | `rooms.feature`, UNIT-13.8, IT-22 |

18 of 18 cases passed; iOS was not run (UAT-04). Chat changes after RUN-02 to RUN-05 (#518, #519) passed in RUN-01; no scenario uses them.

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
| #515 | UAT-03 | A message covered the Save button of the next screen for six seconds, so a second save of a username or password did nothing; no data was lost | Messages stay above docked buttons (#517) | Not repeated yet | Pending retest |
| #512 (pull request) | UAT-01 | The room scenario expected a choice that unverified accounts no longer have; the app was right | Scenario corrected | `cd36de6b`, RUN-04 | Resolved |

[Failures of the other groups, outstanding risks.]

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
| RUN-02, RUN-04 | UAT-01 | 137 of 137 passed, the corrected one in RUN-04; 2 `@pending` | All pass | Passed |
| RUN-03 | UAT-02 | 2 of 2 passed | All pass | Passed |
| RUN-05 | UAT-03 | 42 of 44 passed; 11 `@pending` | All pass | Failed (#515) |
| — | UAT-04 | No macOS computer in the test environment | All pass | Not run |

**Interpretation and next steps:**

<!-- Owner: Ahmet Enes Çiğdem (security, performance and load added after the blocks are merged) -->

The web flows meet their acceptance criteria. The app is accepted only after the two failed scenarios are repeated on a build with #517. Next, the `@pending` scenarios join the normal run, and the app scenarios run on iOS, which has not been tested with them.

[Interpretation of the security, performance and load results.]
