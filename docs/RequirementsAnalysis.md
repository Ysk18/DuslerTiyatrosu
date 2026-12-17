# Software Engineering — Requirements Analysis

## Cover Page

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

| Version | Date | Author(s) | Section(s) affected | Change type | Description of change |
|---|---|---|---|---|---|
| 1.0 | 2026-11-08 | All members | All sections | Added | Requirements Specification. |
| 1.1 | 2026-11-28 | All members | 2, 3 | Updated | Review fixes (#38). |
| 2.0 | 2026-11-29 | All members | All sections | Added / Updated | Requirements Analysis: built behaviour, Sections 4–5 (#102–#115). |
| 2.0 | 2026-11-29 | Ahmet Enes Çiğdem | All sections | Updated | Shortened; UC-08.2, UT-09 and Level 0 flows added. |

---

## 1. Introduction

Solaris is a social film platform where every profile is a small cinema: users log and review films, find film twins, chat, and plan Movie Nights and Film Events, on web and mobile.

This document is version 2.0 of the Requirements Specification. Section 2 lists the functional and non-functional requirements; Section 3 the users, scenarios, user stories, use case diagrams and use cases; Section 4 the main screens; Section 5 the data model, data exchanges and data flow diagrams.

---

## 2. System Requirements

### 2.1 Functional Requirements

Each requirement reads "The system shall …" and links its Project Plan task and deliverables. Priority follows MoSCoW; Could requirements are the optional scope. Verification: U unit test, C use-case test with a database, A API test, E end-to-end test on web and mobile, M manual check.

#### 2.1.1 T-01 — Authentication

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-01.1 | T-01 | D-01–D-03 | Register guests by e-mail, username and password. | Must | A |
| FR-01.2 | T-01 | D-01–D-03 | Accept passwords of 10–128 characters scoring 3 of 4. | Must | U/A |
| FR-01.3 | T-01 | D-01–D-03 | Require unique, unreserved usernames of 3–30 allowed characters. | Must | U/A |
| FR-01.4 | T-01 | D-01–D-03 | Require e-mail verification by a 24-hour single-use link. | Must | A |
| FR-01.5 | T-01 | D-03 | Delete accounts still unverified after 7 days. | Should | C |
| FR-01.6 | T-01 | D-03 | Answer duplicate registrations like new ones; notify the owner. | Must | A |
| FR-01.7 | T-01 | D-01–D-03 | Log in verified users; one error for wrong credentials. | Must | A |
| FR-01.8 | T-01 | D-01–D-03 | Sign in with Google, linking same-address accounts. | Must | A |
| FR-01.9 | T-01 | D-01–D-03 | Use 15-minute access tokens and rotating refresh tokens. | Must | C |
| FR-01.10 | T-01 | D-03 | End the session when a used refresh token returns. | Must | C |
| FR-01.11 | T-01 | D-01–D-03 | Log out of one or all devices. | Must | A |
| FR-01.12 | T-01 | D-01–D-03 | Reset passwords by a 30-minute single-use link. | Must | A |
| FR-01.13 | T-01 | D-01–D-03 | Change passwords, ending other sessions. | Should | A |
| FR-01.14 | T-01 | D-01–D-03 | Change the username under FR-01.3. | Should | A |
| FR-01.15 | T-01 | D-01–D-03 | Link and unlink Google while a password exists. | Should | A |
| FR-01.16 | T-01 | D-01, D-03 | Log in with passkeys on the web. | Could | A |
| FR-01.17 | T-01 | D-01, D-02 | Provide authentication screens with failure reasons. | Must | E |
| FR-01.18 | T-01 | D-02 | Keep mobile tokens only in secure storage. | Must | C |
| FR-01.19 | T-01 | D-01–D-03 | Delete an account immediately after confirmation. | Should | C |
| FR-01.20 | T-01 | D-02, D-03 | Open web-only pages from mobile with a 60-second code. | Should | A/E |

#### 2.1.2 T-02 — Authorization & Security

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-02.1 | T-02 | D-03 | Give every account one role: User, Moderator or Admin. | Must | C |
| FR-02.2 | T-02 | D-03 | Check login, role and suspension on every protected request. | Must | A |
| FR-02.3 | T-02 | D-01–D-03 | Set public, matches-only or private per profile and section. | Must | A |
| FR-02.4 | T-02 | D-03 | Apply the stricter of section and profile level. | Must | C |
| FR-02.5 | T-02 | D-03 | Answer "not found" for anything hidden. | Must | C |
| FR-02.6 | T-02 | D-01–D-03 | Hide blocked users from each other everywhere. | Must | C |
| FR-02.7 | T-02 | D-01–D-03 | List blocked users and allow unblocking. | Should | A |
| FR-02.8 | T-02 | D-01–D-03 | Report users and content with a reason. | Must | A |
| FR-02.9 | T-02 | D-03 | Rate-limit account routes per address and account. | Must | C |
| FR-02.10 | T-02 | D-01–D-03 | Refuse suspended users and hide their content. | Must | A |
| FR-02.11 | T-02 | D-01, D-02 | Provide privacy, block and report screens. | Must | E |
| FR-02.12 | T-02 | D-01–D-03 | Let users keep their ratings out of twins. | Should | C |

#### 2.1.3 T-03 — Verified Accounts

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-03.1 | T-03 | D-01–D-03 | Apply for verification with type, description and HTTPS link. | Must | A |
| FR-03.2 | T-03 | D-01–D-03 | Show applicants their latest application status and rejection reason. | Should | C |
| FR-03.3 | T-03 | D-01, D-03 | Approve or reject applications, never one's own. | Must | A |
| FR-03.4 | T-03 | D-01–D-03 | Show a blue tick beside verified names. | Must | A |
| FR-03.5 | T-03 | D-01, D-03 | Revoke blue ticks; users may reapply. | Must | C |
| FR-03.6 | T-03 | D-03 | Allow only verified users to create public chat rooms. | Must | A |

#### 2.1.4 T-04 — Admin Panel

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-04.1 | T-04 | D-01, D-03 | Allow only Admins into the admin panel. | Must | C |
| FR-04.2 | T-04 | D-01, D-03 | List and search users with role and status. | Must | A |
| FR-04.3 | T-04 | D-01, D-03 | Let Admins change other users' roles, effective next request. | Must | A |
| FR-04.4 | T-04 | D-01, D-03 | Suspend users, optionally until a date; lift suspensions. | Must | A |
| FR-04.5 | T-04 | D-01, D-03 | Show each user's staff action history. | Should | A |
| FR-04.6 | T-04 | D-01, D-03 | Let Admins handle blue tick applications and revocations. | Must | A/E |
| FR-04.7 | T-04 | D-01, D-03 | Show Admins platform totals. | Must | A |
| FR-04.8 | T-04 | D-01 | Offer the admin panel only in the web application. | Must | A/M |
| FR-04.9 | T-04 | D-03 | Let the operator appoint the first Admin. | Must | C |

#### 2.1.5 T-05 — Film Database & Where to Watch

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-05.1 | T-05 | D-03, D-04 | Import TMDB data within its rate limits. | Must | C |
| FR-05.2 | T-05 | D-03, D-04 | Add new releases and update vote counts nightly. | Must | C |
| FR-05.3 | T-05 | D-01–D-03 | Show film pages with details, cast and attribution. | Must | C/E |
| FR-05.4 | T-05 | D-01–D-03 | Show person pages with filmographies. | Must | A |
| FR-05.5 | T-05 | D-01–D-03 | Search films and people, tolerating typos. | Must | A |
| FR-05.6 | T-05 | D-01–D-03 | Filter films by genre, year, director and actor. | Must | A |
| FR-05.7 | T-05 | D-01–D-03 | Show "Where to watch" for five platforms per country. | Must | C |
| FR-05.8 | T-05 | D-01, D-03 | Open the platform's website search on the web. | Must | U/E |
| FR-05.9 | T-05 | D-02, D-03 | Open the platform's app on mobile, else website. | Must | C |
| FR-05.10 | T-05 | D-01–D-03 | Default to Turkey; users choose a country. | Must | C |
| FR-05.11 | T-05 | D-01–D-03 | Hide "Where to watch" without platforms. | Must | C |
| FR-05.12 | T-05 | D-01–D-03 | Give other features film summaries. | Should | A |
| FR-05.13 | T-05 | D-03, D-04 | Keep films with 20 votes, Turkish films with 3. | Must | C |
| FR-05.14 | T-05 | D-03, D-04 | Keep details of the 10,000 most popular films. | Must | C |
| FR-05.15 | T-05, T-10 | D-03 | Provide popular released films as the recommendation fallback. | Should | A |

#### 2.1.6 T-06 — Upcoming Releases

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-06.1 | T-06 | D-03, D-04 | Import up to 100 upcoming films daily. | Must | C |
| FR-06.2 | T-06 | D-01–D-03 | Show "Coming Soon", nearest first, 20 per page. | Must | A/E |
| FR-06.3 | T-06 | D-01–D-03 | Show the Turkish release date, else worldwide. | Must | C |
| FR-06.4 | T-06 | D-01–D-03 | Filter "Coming Soon" by one genre. | Must | A/E |
| FR-06.5 | T-06 | D-01–D-03 | List films until their Turkish release day. | Must | C |
| FR-06.6 | T-06, T-08 | D-01–D-03 | Add upcoming films to the watchlist. | Should | E |
| FR-06.7 | T-06, T-12 | D-03 | Remind watchlist users on release day. | Must | C/E |
| FR-06.8 | T-06 | D-03 | Announce each release once. | Must | C |
| FR-06.9 | T-06 | D-03, D-04 | Remove import-only films that are no longer needed. | Should | C |

#### 2.1.7 T-07 — Cinema Profile

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-07.1 | T-07 | D-01–D-03 | Show each profile as a lobby with four favorites. | Must | C/E |
| FR-07.2 | T-07 | D-01–D-03 | Choose and order four favorite films. | Must | A |
| FR-07.3 | T-07 | D-01–D-03 | Set a filtered display name (1–50) and bio (≤300). | Should | A |
| FR-07.4 | T-07 | D-01–D-03 | Accept JPEG, PNG or WebP photos ≤5 MB, metadata removed. | Must | A/M |
| FR-07.5 | T-07 | D-01–D-03 | Show the watchlist on the profile. | Should | C |
| FR-07.6 | T-07 | D-01–D-03 | Show watched films as sortable, filterable poster shelves. | Must | C |
| FR-07.7 | T-07 | D-01–D-03 | Create filtered custom film lists. | Must | A |
| FR-07.8 | T-07 | D-01–D-03 | Show other cinemas only as privacy and blocks allow. | Must | C |
| FR-07.9 | T-07 | D-01, D-02 | Provide the cinema screens on web and mobile. | Must | E |

#### 2.1.8 T-08 — Watch Diary & Reviews

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-08.1 | T-08 | D-01–D-03 | Log a watched film with date, optional rating, review, rewatch. | Must | A |
| FR-08.2 | T-08 | D-01–D-03 | Keep one 0.5–5 star rating per film. | Must | A |
| FR-08.3 | T-08 | D-01–D-03 | Write one filtered review per entry, optionally marked spoiler. | Must | A/E |
| FR-08.4 | T-08 | D-01–D-03 | Edit and delete own entries, ratings and reviews. | Must | A |
| FR-08.5 | T-08 | D-01–D-03 | Show the diary newest first, filtered by month. | Must | A |
| FR-08.6 | T-08 | D-01–D-03 | Keep a watchlist; logging a film removes it. | Must | A |
| FR-08.7 | T-08 | D-01–D-03 | Show a film's average rating and visible reviews. | Should | C |
| FR-08.8 | T-08 | D-01, D-03 | Show yearly film, hour, rating, genre statistics. | Should | C |
| FR-08.9 | T-08 | D-01, D-02 | Provide diary screens; statistics web only. | Must | E |

#### 2.1.9 T-09 — Taste Matching

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-09.1 | T-09 | D-03 | Compute taste similarity, rebuilt at most hourly. | Must | U |
| FR-09.2 | T-09 | D-01–D-03 | Show up to 20 film twins after 10 ratings. | Must | C |
| FR-09.3 | T-09 | D-01–D-03 | Show a twin's shared favorites and unseen films. | Must | C |
| FR-09.4 | T-09 | D-01–D-03 | Match only after an approved request. | Must | C |
| FR-09.5 | T-09 | D-03 | Allow private messages only between matched users. | Must | A |
| FR-09.6 | T-09 | D-01–D-03 | Exclude blocked, suspended and opted-out users. | Must | C |

#### 2.1.10 T-10 — Recommendations

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-10.1 | T-10 | D-01–D-03 | Recommend up to 20 unseen films. | Must | C |
| FR-10.2 | T-10 | D-01–D-03 | Show "also liked" films on film pages. | Must | C |
| FR-10.3 | T-10 | D-03 | Rank Movie Night candidates that suit all participants. | Must | C |
| FR-10.4 | T-10 | D-01–D-03 | Show popular films when personal recommendations are unavailable. | Must | A |

#### 2.1.11 T-11 — Chat Rooms & Private Messages

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-11.1 | T-11 | D-01–D-03 | Create private rooms; verified users also public ones. | Must | C |
| FR-11.2 | T-11 | D-01–D-03 | List, search and join public rooms. | Must | C |
| FR-11.3 | T-11 | D-01–D-03 | Join private rooms with 7-day invite codes. | Must | C |
| FR-11.4 | T-11 | D-03 | Limit rooms to 100 members. | Must | A |
| FR-11.5 | T-11 | D-01–D-03 | Leave rooms; owners and room moderators remove members. | Must | C |
| FR-11.6 | T-11 | D-01–D-03 | Let owners edit rooms and appoint room moderators. | Must | C |
| FR-11.7 | T-11 | D-01–D-03 | Pass ownership on; close empty rooms. | Should | C |
| FR-11.8 | T-11 | D-01–D-03 | Send filtered messages of 1–2,000 characters. | Must | A |
| FR-11.9 | T-11 | D-01–D-03 | Show history in pages of 50, hiding blocked authors. | Must | A |
| FR-11.10 | T-11 | D-01–D-03 | Delete own messages; moderators delete any. | Should | C |
| FR-11.11 | T-11, T-05 | D-01–D-03 | Tag messages as spoilers, hidden until revealed. | Must | A |
| FR-11.12 | T-11, T-09 | D-01–D-03 | Give matched users one private conversation. | Must | C |
| FR-11.13 | T-11, T-16 | D-01–D-03 | Deliver live updates over a ticket-authenticated connection. | Must | C |
| FR-11.14 | T-11 | D-01–D-03 | Show unread message counts per room and conversation. | Should | A |
| FR-11.15 | T-11, T-13, T-14 | D-01–D-03 | Show night and event cards in the timeline. | Must | C |
| FR-11.16 | T-11 | D-01, D-02 | Provide the chat screens on web and mobile. | Must | E |
| FR-11.17 | T-11, T-15 | D-01–D-03 | Let room moderators mark messages as spoilers. | Should | C |
| FR-11.18 | T-11, T-13 | D-01–D-03 | Hide spoilers by film position during live nights. | Could | U/A/E |

#### 2.1.12 T-12 — Notifications

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-12.1 | T-12 | D-03 | Notify users of events that concern them. | Must | C |
| FR-12.2 | T-12 | D-03 | Give notifications a type, text, time, actor, target. | Must | A |
| FR-12.3 | T-12 | D-01–D-03 | Store notifications, then deliver them live. | Must | C |
| FR-12.4 | T-12 | D-01–D-03 | List notifications, 20 per page, with mark-as-read. | Must | A |
| FR-12.5 | T-12 | D-03 | Create no notifications from blocked or suspended users. | Must | C |
| FR-12.6 | T-12 | D-03 | Create one notification per recipient and event. | Must | C |
| FR-12.7 | T-12 | D-03 | Combine unread message notifications per conversation. | Should | C |
| FR-12.8 | T-12 | D-03 | Delete notifications older than 90 days. | Could | C |
| FR-12.9 | T-12 | D-01, D-02 | Provide a live notification bell and list. | Must | E |

#### 2.1.13 T-13 — Movie Nights

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-13.1 | T-13 | D-01–D-03 | Create room Movie Nights up to 180 days ahead. | Must | C |
| FR-13.2 | T-13 | D-01–D-03 | Create a Movie Night with a match. | Must | C |
| FR-13.3 | T-13 | D-01–D-03 | Join and leave nights until the voting deadline. | Must | C |
| FR-13.4 | T-13 | D-01–D-03 | Suggest up to five group-suited candidates. | Must | C |
| FR-13.5 | T-13 | D-01–D-03 | Record yes or no swipes per candidate. | Must | U/A |
| FR-13.6 | T-13 | D-01–D-03 | Close voting at the deadline. | Must | C |
| FR-13.7 | T-13 | D-01–D-03 | Pick the most-voted film; ties by group score, then first added. | Must | U/C |
| FR-13.8 | T-13 | D-01–D-03 | Show the winner, countdown and platforms. | Must | A/E |
| FR-13.9 | T-13 | D-01–D-03 | Keep the night live for the film's runtime. | Must | C |
| FR-13.10 | T-13 | D-01–D-03 | Let organisers reschedule or cancel nights. | Should | C |
| FR-13.11 | T-13 | D-01–D-03 | Show nights only to their room or conversation. | Must | C |
| FR-13.12 | T-13 | D-01–D-03 | Notify about created nights, deadlines, results and start. | Should | C |
| FR-13.13 | T-13 | D-01, D-02 | Provide Movie Night screens. | Must | E |
| FR-13.14 | T-13, T-11 | D-01–D-03 | Allow participants-only live chat during a night. | Could | C |
| FR-13.15 | T-13 | D-01–D-03 | Give participants a personal film clock. | Could | U/A |
| FR-13.16 | T-13, T-11 | D-01–D-03 | Remove leaving members from coming nights. | Must | C |
| FR-13.17 | T-13, T-11 | D-01–D-03 | Push night changes to open room screens. | Should | C |

#### 2.1.14 T-14 — Film Events

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-14.1 | T-14 | D-01–D-03 | Create room Film Events with film, venue, date. | Must | C/A |
| FR-14.2 | T-14 | D-01–D-03 | Show the event card with details and participants. | Must | A/E |
| FR-14.3 | T-14 | D-01–D-03 | Join and leave events until they start. | Must | C |
| FR-14.4 | T-14 | D-01–D-03 | Mark tickets and show ticket cards on Home. | Must | C |
| FR-14.5 | T-14 | D-01–D-03 | Remind participants 24 hours before the event. | Should | C |
| FR-14.6 | T-14 | D-01–D-03 | Let organisers change or cancel events. | Should | C |
| FR-14.7 | T-14 | D-01–D-03 | Show events only to room members. | Must | C |
| FR-14.8 | T-14 | D-01, D-02 | Provide Film Event screens. | Must | E |
| FR-14.9 | T-14, T-11 | D-01–D-03 | Remove leaving members from coming events. | Must | C |
| FR-14.10 | T-14, T-11 | D-01–D-03 | Push event changes to open room screens. | Should | C |

#### 2.1.15 T-15 — Content Moderation

| ID | Task(s) | Deliverable(s) | Requirement | Priority | Verification |
|---|---|---|---|---|---|
| FR-15.1 | T-15 | D-03 | Check text against Turkish and English word lists. | Must | U/A |
| FR-15.2 | T-15 | D-01, D-03 | Let Admins switch the filter to flag-only mode. | Should | C |
| FR-15.3 | T-15 | D-03 | Accept only HTTPS links; block listed domains. | Must | U/A |
| FR-15.4 | T-15 | D-03 | Queue stored links to newly blocked domains. | Should | C |
| FR-15.5 | T-15 | D-01, D-03 | Show staff a queue of reports and flags. | Must | A |
| FR-15.6 | T-15 | D-01, D-03 | Dismiss items or remove content with a reason. | Must | C |
| FR-15.7 | T-15 | D-01, D-03 | Let Moderators suspend authors up to 30 days. | Must | C |
| FR-15.8 | T-15 | D-01, D-03 | Record decisions and show their history. | Should | A |
| FR-15.9 | T-15 | D-01, D-03 | Let staff edit word and domain lists. | Should | C |
| FR-15.10 | T-15 | D-01, D-03 | Allow only Moderators and Admins to use moderation. | Must | C |
| FR-15.11 | T-15 | D-01 | Provide the web moderation screens. | Must | E |
| FR-15.12 | T-15, T-11 | D-01, D-03 | Queue users with repeated spoiler marks. | Should | C |

### 2.2 Non-functional Requirements

Thresholds come from the Project Plan (Section 1.4); security measures and tests are in `docs/security.md`.

| ID | Attribute | Requirement | Applies to | Verification (test) |
|---|---|---|---|---|
| NFR-01 | Security | Store passwords only as salted memory-hard hashes (OWASP parameters). | FR-01.1, FR-01.7 | Unit |
| NFR-02 | Security | Make tokens random 256-bit values, stored only hashed. | FR-01.4, FR-01.9 | Unit |
| NFR-03 | Security | Check all access rules on the server in one policy. | FR-02.1–FR-02.6 | Table |
| NFR-04 | Security | Never reveal whether an e-mail address has an account. | FR-01.6, FR-01.12 | API |
| NFR-05 | Security | Keep web refresh tokens in HttpOnly strict cookies, access tokens in memory. | FR-01.9 | HTTP |
| NFR-06 | Security | Use HTTPS everywhere; accept the refresh cookie only from Solaris. | Whole system | Config |
| NFR-07 | Security | Protect against the OWASP Top 10 (2021), listed in the register. | Whole system | Checklist |
| NFR-08 | Security | Keep secrets out of the repository and AI tools; refuse to start without them. | Whole system | Scan |
| NFR-09 | Security | Log no passwords, tokens or authentication bodies; return no internal errors. | Whole system | Log |
| NFR-10 | Security | Rate-limit by the proxy-set client address. | FR-02.9 | HTTP |
| NFR-11 | Security | Detect vulnerable dependencies in CI. | Whole system | CI |
| NFR-12 | Privacy | Store only needed personal data; no IP addresses. | Whole system | Schema |
| NFR-13 | Performance | Answer 95% of API requests within 300 ms. | Whole system | Load |
| NFR-14 | Performance | Return recommendations within 1 second. | T-10 | Load |
| NFR-15 | Performance | Deliver chat messages within 500 ms. | T-11 | Load |
| NFR-16 | Performance | Compress profile photos on the client before upload. | T-07 | Upload |
| NFR-17 | Usability | Use one cinema theme on web and mobile. | D-01, D-02 | Design |
| NFR-18 | Usability | Support web screens from 360 px wide. | D-01 | E2E |
| NFR-19 | Usability | Meet WCAG AA colour contrast. | D-01, D-02 | Lighthouse |
| NFR-20 | Portability | Run every user feature on browsers, iOS and Android; staff screens and statistics web only. | D-01, D-02 | Regression |
| NFR-21 | Reliability | Keep search and stored film pages working without TMDB. | T-05 | Integration |
| NFR-22 | Reliability | Show popular films when recommendations fail. | T-10 | Integration |
| NFR-23 | Reliability | Store chat messages before delivering them. | T-11 | Integration |
| NFR-24 | Maintainability | Develop test-first; merge only reviewed, passing pull requests. | Whole system | CI |
| NFR-25 | Maintainability | Generate the OpenAPI contract and client types; CI fails when outdated. | D-01, D-03 | CI |
| NFR-26 | Maintainability | Let each area access only its own database schema. | D-03, D-04 | CI |
| NFR-27 | Security | Use the TMDB token only in backend headers. | T-05, T-06 | Bundle |
| NFR-28 | Legal | Show the TMDB and JustWatch attributions. | FR-05.3, FR-05.7 | E2E |
| NFR-29 | Resource use | Load posters from TMDB; never store them. | T-05, T-06 | Schema |
| NFR-30 | Reliability | Store notifications before delivering them. | T-12 | Integration |
| NFR-31 | Performance | Filter a 2,000-character text within 10 ms (p95). | FR-15.1, FR-15.3 | Benchmark |
| NFR-32 | Reliability | Store each vote once before counting it. | FR-13.5 | Use-case |
| NFR-33 | Reliability | Run scheduled night and event steps exactly once, also after restarts. | FR-13.6, FR-14.5 | Job |
| NFR-34 | Usability | Enter and show night and event times in each user's time zone. | FR-13.1, FR-14.1 | Unit/E2E |
| NFR-35 | Usability | Allow voting with buttons and keyboard. | FR-13.5 | E2E |
| NFR-36 | Maintainability | Test the filter on labelled Turkish and English examples in CI. | FR-15.1 | CI |
| NFR-37 | Reliability | Send account e-mails through an external service; answer requests when it fails. | FR-01.1, FR-01.12 | Integration |
| NFR-38 | Security | Answer malformed requests with one fixed validation error. | Whole system | HTTP |
| NFR-39 | Reliability | Delete an account's data in every area at once, or none. | FR-01.19 | Use-case |
| NFR-40 | Security | Rate-limit public catalogue routes per IP address before staging opens. | T-05, T-06 | HTTP |
| NFR-41 | Resource use | Limit user-triggered TMDB calls to 5 seconds and 30 per minute. | FR-05.4, FR-05.14 | Catalogue |
| NFR-42 | Security | Allow 5 real-time connections per user; close silent or oversized ones. | FR-11.13 | WebSocket |

Load tests run on staging; per-route limits are in `docs/security.md`.

---

## 3. Use Cases

### 3.1 User Types

| ID | User type / actor | Description | Goals / typical actions | Related requirements |
|---|---|---|---|---|
| UT-01 | Guest | Visitor not logged in | Register, browse films and public cinemas | FR-01.1–FR-01.8, FR-05.1–FR-05.15, FR-06.1–FR-06.5, FR-07.8, FR-10.2 |
| UT-02 | Registered user | Film fan with an account | Log films, match, chat, plan nights | FR-01.9–FR-01.20, FR-02.3–FR-02.12, all of T-07–T-14 |
| UT-03 | Verified user | Registered user with a blue tick | Also open public rooms | FR-03.4–FR-03.6 |
| UT-04 | Moderator | Platform Moderator role | Work the queue, suspend, edit lists | FR-15.1–FR-15.12 |
| UT-05 | Admin | Platform Admin role | Manage users, roles, blue ticks | FR-03.3, FR-03.5, FR-04.1–FR-04.8 |
| UT-06 | Google Sign-In | External identity provider | Authenticate Google users | FR-01.8, FR-01.15 |
| UT-07 | E-mail service | External SMTP delivery | Send account e-mails | FR-01.1, FR-01.12 |
| UT-08 | TMDB API | External film data | Supply films, people, dates, providers | FR-05.1, FR-06.1 |
| UT-09 | Operator | Person running the server | Appoint the first Admin | FR-04.9 |

**Access or role distinctions:** User, Moderator and Admin are platform roles; room owner and room moderator exist per room. Staff screens are web only. The database and file storage are stores, not actors.

### 3.2 User Scenarios

#### Personas

Every persona starts as a guest; external actors have none.

| ID | Name | User type | Goals and context | Needs or constraints |
|---|---|---|---|---|
| P-01 | Ada Yılmaz | UT-02 | Film student; logs everything, organises class film nights | Uses laptop and phone; diary for matches only |
| P-02 | Selin Aksoy | UT-05 | Platform administrator | Web admin panel; short rejection reasons |
| P-03 | Cem Demir | UT-04 | Volunteer moderator checking the queue daily | Content with context; recorded actions |
| P-04 | Deniz | UT-02 | Student watching several films weekly, seeking similar tastes | Mostly mobile; decides in seconds |
| P-05 | Kadraj Film Club | UT-03 | Student club running screenings | Blue tick for a public room |

#### Scenario Narratives

Each narrative gives a persona's situation, actions, the system's response and the outcome; 3.4 gives the formal steps.

**SC-01.1 — Ada joins Solaris** · P-01 · FR-01.1–FR-01.4, FR-01.7–FR-01.9, FR-01.17, FR-01.18  
Ada's weak password is refused; she verifies her e-mail, and Google sign-in on her phone opens the same account.

**SC-01.2 — Ada recovers her account** · P-01 · FR-01.11, FR-01.12, FR-02.9  
After failed logins, Ada resets her password by e-mail; her lost phone is logged out.

**SC-01.3 — Deniz leaves Solaris** · P-04 · FR-01.19, FR-11.7  
Deniz deletes the account; a room moderator inherits Deniz's room, and the username becomes free.

**SC-02.1 — Ada protects her diary** · P-01 · FR-02.3–FR-02.7, FR-02.11, FR-02.12  
Ada shows her diary to matches only and blocks a harasser; each becomes "not found" to the other.

**SC-02.2 — Ada reports spam** · P-01 · FR-02.8, FR-02.11  
Ada reports a betting-site review; it reaches the moderators anonymously.

**SC-03.1 — A club gets the blue tick** · P-05 · FR-03.1–FR-03.4, FR-03.6  
Kadraj applies, Selin approves, and the club opens a public room.

**SC-04.1 — Selin suspends a spammer** · P-02 · FR-02.10, FR-04.1–FR-04.5  
Selin suspends a spammer for seven days and makes Cem a Moderator; both are recorded.

**SC-04.2 — Selin handles applications** · P-02 · FR-04.1, FR-04.6, FR-04.7  
Selin approves one application, rejects another and reads the statistics.

**SC-05.1 — Ada finds where to watch** · P-01 · FR-05.3–FR-05.7, FR-05.9–FR-05.11, FR-05.14  
A misspelled search finds the director; a platform icon opens the film in its app.

**SC-06.1 — Ada waits for a release** · P-01 · FR-06.1–FR-06.4, FR-06.6–FR-06.8  
Ada bookmarks an upcoming horror film; after its date moves, she is reminded on the new day.

**SC-07.1 — Deniz opens a cinema** · P-04 · FR-07.1, FR-07.2, FR-07.4–FR-07.9  
Deniz adds a photo, favorites and a list; a match's private section stays hidden.

**SC-08.1 — Logging a film after the cinema** · P-04 · FR-08.1–FR-08.4, FR-08.6, FR-08.8, FR-08.9  
Deniz logs a film with a spoiler review; at year end Deniz shares the statistics.

**SC-09.1 — Finding a film twin** · P-04 · FR-09.1–FR-09.6  
Deniz sends a twin a request; once accepted, they can message.

**SC-10.1 — Picking an evening film** · P-04 · FR-10.1, FR-10.2, FR-10.4  
Deniz picks from "For you"; a newcomer sees popular films instead.

**SC-11.1 — Kadraj opens a public room** · P-05, P-04 · FR-11.1, FR-11.2, FR-11.4, FR-11.6, FR-11.8, FR-11.10, FR-11.11, FR-11.13, FR-11.16, FR-11.17  
Deniz joins and tags a spoiler; a room moderator marks another.

**SC-11.2 — Deniz's private room** · P-04 · FR-11.1, FR-11.3, FR-11.9, FR-11.12–FR-11.14, FR-11.16, FR-13.2  
Classmates join by invite code; Deniz plans a Movie Night with a twin.

**SC-12.1 — Catching up on notifications** · P-04 · FR-12.1–FR-12.5, FR-12.7, FR-12.9  
Three messages arrive as one notification; a blocked user causes none.

**SC-13.1 — A Friday Movie Night** · P-01 · FR-10.3, FR-11.15, FR-11.18, FR-13.1, FR-13.3–FR-13.9, FR-13.12–FR-13.15, FR-13.17  
Ada plans a night with group suggestions; a film wins, and the live chat hides spoilers by film clock.

**SC-14.1 — A festival screening** · P-01 · FR-14.1–FR-14.5, FR-14.8, FR-14.10, FR-15.3  
An `http://` link is refused; friends join, and everyone is reminded.

**SC-15.1 — Cem clears the queue** · P-03 · FR-02.8, FR-15.1, FR-15.3–FR-15.9, FR-15.11, FR-15.12  
Cem removes spam, suspends its author, blocks a phishing domain and reviews repeated spoilers.

#### User Stories Linked to the Project Plan

One story per user-facing WBS activity of the Project Plan (Section 2), with its scenario and requirements; internal activities are explained in the last rows.

| ID | Scenario | WBS | User story | Requirements |
|---|---|---|---|---|
| US-01.1 | SC-01.1 | WBS-1.1 | As a guest, I want my own verified account. | FR-01.1–FR-01.6 |
| US-01.2 | SC-01.1 | WBS-1.1 | As a user, I want Google sign-in. | FR-01.8, FR-01.15 |
| US-01.3 | SC-01.1 | WBS-1.1 | As a user, I want to stay logged in safely. | FR-01.7, FR-01.9, FR-01.10 |
| US-01.4 | SC-01.2 | WBS-1.1 | As a user, I want password reset and global logout. | FR-01.11–FR-01.13 |
| US-01.5 | SC-01.1 | WBS-1.2 | As a web user, I want sign-in pages with passkeys and username changes. | FR-01.14, FR-01.16, FR-01.17 |
| US-01.6 | SC-01.1 | WBS-1.3 | As a mobile user, I want secure persistent login. | FR-01.17, FR-01.18, FR-01.20 |
| US-01.7 | SC-01.3 | WBS-1.1 | As a user, I want to delete my account. | FR-01.19 |
| US-02.1 | SC-02.1 | WBS-2.1 | As a user, I want privacy enforced everywhere. | FR-02.1–FR-02.7, FR-02.10 |
| US-02.2 | SC-02.2 | WBS-2.1 | As a user, I want to report abuse. | FR-02.8 |
| US-02.3 | SC-01.2 | WBS-2.1 | As a user, I want password guessing slowed. | FR-02.9 |
| US-02.4 | SC-02.1 | WBS-2.2 | As a web user, I want privacy controls. | FR-02.11 |
| US-02.5 | SC-02.1 | WBS-2.3 | As a mobile user, I want privacy controls. | FR-02.11 |
| US-02.6 | SC-02.1 | WBS-2.1 | As a user, I want to opt out of twins. | FR-02.12 |
| US-03.1 | SC-03.1 | WBS-3.1 | As an admin, I want to decide blue ticks. | FR-03.3, FR-03.5, FR-03.6 |
| US-03.2 | SC-03.1 | WBS-3.2 | As a club, I want to apply on the web. | FR-03.1, FR-03.2, FR-03.4 |
| US-03.3 | SC-03.1 | WBS-3.3 | As a critic, I want to apply on mobile. | FR-03.1, FR-03.2, FR-03.4 |
| US-04.1 | SC-04.1 | WBS-4.1 | As an admin, I want to suspend abusers. | FR-04.1, FR-04.4, FR-04.5 |
| US-04.2 | SC-04.1 | WBS-4.1 | As an admin, I want to change roles. | FR-04.2, FR-04.3, FR-04.5 |
| US-04.3 | SC-04.2 | WBS-4.1 | As an admin, I want platform statistics. | FR-04.7 |
| US-04.4 | SC-04.1 | WBS-4.2 | As an admin, I want one web panel. | FR-04.2–FR-04.8 |
| US-05.1 | SC-05.1 | WBS-5.1 | As a user, I want a complete catalogue. | FR-05.1, FR-05.2, FR-05.13, FR-05.14 |
| US-05.2 | SC-05.1 | WBS-5.2 | As a user, I want search and local platforms. | FR-05.5–FR-05.7, FR-05.10–FR-05.12, FR-05.15 |
| US-05.3 | SC-05.1 | WBS-5.3 | As a web user, I want film and person pages. | FR-05.3–FR-05.8 |
| US-05.4 | SC-05.1 | WBS-5.4 | As a mobile user, I want them opening platform apps. | FR-05.3–FR-05.7, FR-05.9 |
| US-06.1 | SC-06.1 | WBS-6.1 | As a user, I want release reminders. | FR-06.1, FR-06.7–FR-06.9 |
| US-06.2 | SC-06.1 | WBS-6.2 | As a web user, I want "Coming Soon". | FR-06.2–FR-06.6 |
| US-06.3 | SC-06.1 | WBS-6.3 | As a mobile user, I want "Coming Soon". | FR-06.2–FR-06.6 |
| US-07.1 | SC-07.1 | WBS-7.1 | As a user, I want my cinema shown as privacy allows. | FR-07.1–FR-07.8 |
| US-07.2 | SC-07.1 | WBS-7.2 | As a web user, I want to arrange and visit cinemas. | FR-07.1, FR-07.2, FR-07.4–FR-07.9 |
| US-07.3 | SC-07.1 | WBS-7.3 | As a mobile user, I want my cinema on mobile. | FR-07.1, FR-07.2, FR-07.4, FR-07.6–FR-07.9 |
| US-08.1 | SC-08.1 | WBS-8.1 | As a user, I want my diary and year stored. | FR-08.1–FR-08.8 |
| US-08.2 | SC-08.1 | WBS-8.2 | As a web user, I want diary and statistics screens. | FR-08.1–FR-08.9 |
| US-08.3 | SC-08.1 | WBS-8.3 | As a mobile user, I want quick logging. | FR-08.1–FR-08.6, FR-08.9 |
| US-09.1 | SC-09.1 | WBS-9.1 | As a user, I want fair taste matching. | FR-09.1, FR-09.4–FR-09.6 |
| US-09.2 | SC-09.1 | WBS-9.2 | As a web user, I want twins and requests. | FR-09.2–FR-09.4 |
| US-09.3 | SC-09.1 | WBS-9.3 | As a mobile user, I want twins and requests. | FR-09.2–FR-09.4 |
| US-10.1 | SC-10.1 | WBS-10.1 | As a user, I want taste-based recommendations. | FR-10.1, FR-10.2, FR-10.4 |
| US-10.2 | SC-10.1 | WBS-10.2 | As a web user, I want "For you". | FR-10.1, FR-10.2, FR-10.4 |
| US-10.3 | SC-10.1 | WBS-10.3 | As a mobile user, I want "For you". | FR-10.1, FR-10.2, FR-10.4 |
| US-10.4 | SC-13.1 | WBS-10.1 | As a participant, I want group-suited candidates. | FR-10.3 |
| US-11.1 | SC-11.1 | WBS-11.1 | As a verified club, I want a public room. | FR-11.1, FR-11.2, FR-11.4 |
| US-11.2 | SC-11.2 | WBS-11.1 | As a user, I want an invite-only room. | FR-11.1, FR-11.3, FR-11.4 |
| US-11.3 | SC-11.1 | WBS-11.1 | As an owner, I want room moderators. | FR-11.5–FR-11.7, FR-11.10 |
| US-11.4 | SC-11.2 | WBS-11.1, WBS-16.6 | As a member, I want instant messages. | FR-11.8, FR-11.9, FR-11.13, FR-11.14 |
| US-11.5 | SC-11.1 | WBS-11.1 | As a member, I want hidden spoilers. | FR-11.11 |
| US-11.6 | SC-11.2 | WBS-11.1 | As a matched user, I want private messages. | FR-11.12 |
| US-11.7 | SC-13.1 | WBS-11.1 | As a member, I want plans in the timeline. | FR-11.15 |
| US-11.8 | SC-11.1 | WBS-11.2 | As a web user, I want chat screens. | FR-11.16 |
| US-11.9 | SC-11.2 | WBS-11.3 | As a mobile user, I want chat screens. | FR-11.16 |
| US-11.10 | SC-11.1 | WBS-11.4 | As a room moderator, I want to mark spoilers. | FR-11.17 |
| US-11.11 | SC-13.1 | WBS-11.1 | As a live participant, I want position-aware spoilers. | FR-11.18 |
| US-12.1 | SC-12.1 | WBS-12.1 | As a user, I want relevant notifications. | FR-12.1–FR-12.3, FR-12.6–FR-12.8 |
| US-12.2 | SC-12.1 | WBS-12.1 | As a user, I want none from blocked users. | FR-12.5 |
| US-12.3 | SC-12.1 | WBS-12.2 | As a web user, I want a notification bell. | FR-12.4, FR-12.9 |
| US-12.4 | SC-12.1 | WBS-12.3 | As a mobile user, I want a notification center. | FR-12.4, FR-12.9 |
| US-13.1 | SC-13.1 | WBS-13.1 | As a member, I want to plan a Movie Night. | FR-13.1, FR-13.3, FR-13.10, FR-13.11, FR-13.16 |
| US-13.2 | SC-11.2 | WBS-13.1 | As a user, I want a night with my match. | FR-13.2, FR-13.11 |
| US-13.3 | SC-13.1 | WBS-13.1 | As a participant, I want group suggestions. | FR-13.4 |
| US-13.4 | SC-13.1 | WBS-13.1 | As a participant, I want fair voting. | FR-13.5–FR-13.7, FR-13.12 |
| US-13.5 | SC-13.1 | WBS-13.1 | As a participant, I want a countdown and links. | FR-13.8, FR-13.9, FR-13.12 |
| US-13.6 | SC-13.1 | WBS-13.2 | As a web user, I want clickable voting. | FR-13.13, FR-13.17 |
| US-13.7 | SC-13.1 | WBS-13.3 | As a mobile user, I want swipe voting. | FR-13.13, FR-13.17 |
| US-13.8 | SC-13.1 | WBS-13.1 | As a creator, I want participants-only chat. | FR-13.14 |
| US-13.9 | SC-13.1 | WBS-13.1 | As a participant, I want a film clock. | FR-13.15 |
| US-14.1 | SC-14.1 | WBS-14.1 | As a member, I want to create Film Events. | FR-14.1, FR-14.2, FR-14.6, FR-14.7, FR-14.9 |
| US-14.2 | SC-14.1 | WBS-14.1 | As a member, I want to mark going and tickets. | FR-14.3, FR-14.4 |
| US-14.3 | SC-14.1 | WBS-14.1 | As a participant, I want ticket cards and reminders. | FR-14.4, FR-14.5 |
| US-14.4 | SC-14.1 | WBS-14.2 | As a web user, I want event cards. | FR-14.8, FR-14.10 |
| US-14.5 | SC-14.1 | WBS-14.3 | As a mobile user, I want event cards. | FR-14.8, FR-14.10 |
| US-15.1 | SC-15.1 | WBS-15.1 | As a user, I want abuse stopped early. | FR-15.1, FR-15.3 |
| US-15.2 | SC-15.1 | WBS-15.1 | As a moderator, I want one queue. | FR-15.4, FR-15.5, FR-15.10 |
| US-15.3 | SC-15.1 | WBS-15.1 | As a moderator, I want recorded decisions. | FR-15.6–FR-15.8 |
| US-15.4 | SC-15.1 | WBS-15.1 | As staff, I want tunable filter lists. | FR-15.2, FR-15.9 |
| US-15.5 | SC-15.1 | WBS-15.2 | As a moderator, I want web moderation screens. | FR-15.11 |
| US-15.6 | SC-15.1 | WBS-15.3 | As a moderator, I want repeated spoilers queued. | FR-15.12 |
| — | — | WBS-16.1–WBS-16.8 | Internal infrastructure and releases; no user goal. | — |
| — | — | WBS-17.1–WBS-17.4 | Internal testing; verifies the stories above. | — |
| — | — | WBS-18.1–WBS-18.6 | Internal management and documentation. | — |

### 3.3 Use Case Diagrams

Actors stand outside the Solaris system boundary; use cases, rounded, stay inside it. The inner box is the feature; use cases of other features carry their task ID.

#### 3.3.1 Whole-System Use Case Diagram

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    U["UT-02 Registered user"]
    V["UT-03 Verified user"]
    Mod["UT-04 Moderator"]
    Adm["UT-05 Admin"]
    Op["UT-09 Operator"]

    subgraph System["Solaris / system boundary"]
        UC01(["UC-01.1: Register and verify an account"])
        UC02(["UC-02.1: Set privacy levels"])
        UC03(["UC-03.1: Apply for a verified account"])
        UC04(["UC-04.1: Change a user's role"])
        UC045(["UC-04.5: Appoint the first Admin"])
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
    Op --> UC045
    UC01 --- G
    UC01 --- Mail
    UC05 --- TMDB
    UC06 --- TMDB
```

**Whole-system diagram notes:** Every feature's main use case; external systems never start one.

#### 3.3.2 T-01 Authentication

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    User["UT-02 Registered user"]
    Google["UT-06 Google Sign-In<br/>(external system)"]
    Mail["UT-07 E-mail service<br/>(external system)"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-01 Authentication"]
            UC011(["UC-01.1: Register and verify an account"])
            UC012(["UC-01.2: Log in"])
            UC013(["UC-01.3: Reset a forgotten password"])
            UC014(["UC-01.4: Stay logged in and log out"])
            UC015(["UC-01.5: Manage sign-in settings"])
            UC016(["UC-01.6: Delete my account"])
            GoogleIn(["Continue with Google"])
            Passkey(["Log in with a passkey (Could)"])
            SendMail(["Send account e-mail"])
        end
        Limit(["Apply rate limits<br/>(T-02)"])
    end

    Guest --> UC011
    Guest --> UC012
    Guest --> UC013
    User --> UC014
    User --> UC015
    User --> UC016

    GoogleIn -.->|«extend»| UC011
    GoogleIn -.->|«extend»| UC012
    Passkey -.->|«extend»| UC012
    UC011 -.->|«include»| SendMail
    UC013 -.->|«include»| SendMail
    UC011 -.->|«include»| Limit
    UC012 -.->|«include»| Limit
    UC013 -.->|«include»| Limit

    GoogleIn --- Google
    SendMail --- Mail
```

**Functionality covered:** T-01 / FR-01.1–FR-01.20 / UC-01.1–UC-01.6  
**Diagram notes:** Guests register, log in or reset passwords; registered users manage sessions, settings and deletion.

#### 3.3.3 T-02 Authorization & Security

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    User["UT-02 Registered user"]
    Mod["UT-04 Moderator"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-02 Authorization & Security"]
            UC021(["UC-02.1: Set privacy levels"])
            UC022(["UC-02.2: View another user's content"])
            UC023(["UC-02.3: Block or unblock a user"])
            UC024(["UC-02.4: Report a user or content"])
            Check(["Check access rules<br/>(role, privacy, block, suspension)"])
        end
        Queue(["UC-15.2: Review the moderator queue<br/>(T-15)"])
    end

    User --> UC021
    User --> UC022
    Guest --> UC022
    User --> UC023
    User --> UC024
    Mod --> UC022
    Mod --> Queue

    UC022 -.->|«include»| Check
```

**Functionality covered:** T-02 / FR-02.1–FR-02.12 / UC-02.1–UC-02.4  
**Diagram notes:** Users set privacy, block and report; every view passes the access check.

#### 3.3.4 T-03 Verified Accounts

```mermaid
flowchart LR
    U["UT-02 Registered user"]
    V["UT-03 Verified user"]
    Adm["UT-05 Admin"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-03 Verified Accounts"]
            UC1(["UC-03.1: Apply for a verified account"])
            Status(["View application status"])
            UC2(["UC-03.2: Revoke a blue tick"])
        end
        Review(["UC-04.3: Review verification requests<br/>(T-04)"])
        Public(["Create a public chat room<br/>(UC-11.2, T-11)"])
    end

    U --> UC1
    U --> Status
    Adm --> Review
    Adm --> UC2
    V --> Public
```

**Functionality covered:** T-03 / FR-03.1–FR-03.6 / UC-03.1, UC-03.2  
**Diagram notes:** Users apply; admins approve, reject or revoke.

#### 3.3.5 T-04 Admin Panel

```mermaid
flowchart LR
    Admin["UT-05 Admin"]
    Op["UT-09 Operator"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-04 Admin Panel"]
            UC041(["UC-04.1: Change a user's role"])
            UC042(["UC-04.2: Suspend or unsuspend a user"])
            UC043(["UC-04.3: Review verification requests"])
            UC044(["UC-04.4: View platform statistics"])
            UC045(["UC-04.5: Appoint the first Admin<br/>(server command)"])
            Find(["Find a user"])
            Audit(["Record in the user's history"])
        end
    end

    Admin --> UC041
    Admin --> UC042
    Admin --> UC043
    Admin --> UC044
    Op --> UC045
    UC045 -.->|«include»| Audit

    UC041 -.->|«include»| Find
    UC042 -.->|«include»| Find
    UC041 -.->|«include»| Audit
    UC042 -.->|«include»| Audit
```

**Functionality covered:** T-04 / FR-04.1–FR-04.9 / UC-04.1–UC-04.5  
**Diagram notes:** Admin-only web use cases; role changes and suspensions start from finding a user. The operator appoints the first Admin by a server command (FR-04.9).

#### 3.3.6 T-05 Film Database & Where to Watch

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    U["UT-02 Registered user"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-05 Film Database & Where to Watch"]
            UC1(["UC-05.1: Browse and search films"])
            Filter(["Filter films by genre, year, director, actor"])
            Film(["View a film page"])
            Person(["View a director or actor page"])
            Where(["See where to watch"])
            Open(["Open the film on a platform"])
            Country(["Change the country"])
            Sync(["Sync the catalogue"])
        end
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
**Diagram notes:** Guests and users browse the catalogue; TMDB supplies the data.

#### 3.3.7 T-06 Upcoming Releases

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    U["UT-02 Registered user"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-06 Upcoming Releases"]
            UC1(["UC-06.1: Follow upcoming releases"])
            Genre(["Filter by genre"])
            Sync(["Sync upcoming films and Turkish release dates"])
            Clean(["Remove unused upcoming films"])
        end
        Watch(["Add a film to the watchlist<br/>(T-08)"])
        Remind(["Receive a release reminder<br/>(UC-12.1, T-12)"])
    end

    TMDB["UT-08 TMDB API"]

    Guest --> UC1
    U --> UC1
    Genre -.->|«extend»| UC1
    Watch -.->|«extend»| UC1
    U --> Remind
    Sync -.->|«include»| Clean
    Sync --- TMDB
```

**Functionality covered:** T-06 / FR-06.1–FR-06.9 / UC-06.1  
**Diagram notes:** Anyone opens "Coming Soon"; users add films to the watchlist and get reminders. Each daily sync ends by removing unused films (FR-06.9).

#### 3.3.8 T-07 Cinema Profile

```mermaid
flowchart LR
    U["UT-02 Registered user"]
    V["UT-02 Registered user (visitor)<br/>or UT-01 Guest"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-07 Cinema Profile"]
            UC1(["UC-07.1: Build my cinema profile"])
            Bio(["Edit display name and bio"])
            Fav(["Choose favorite films"])
            Photo(["Crop and upload a profile photo"])
            Lists(["Manage custom lists"])
            UC2(["UC-07.2: Visit another user's cinema"])
            Shelves(["Browse the shelves"])
        end
        Filter(["UC-15.1: Check content when it is posted<br/>(T-15)"])
        Priv(["Apply privacy levels and blocks<br/>(T-02)"])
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
**Diagram notes:** The owner builds the cinema; visitors see it as privacy allows.

#### 3.3.9 T-08 Watch Diary & Reviews

```mermaid
flowchart LR
    U["UT-02 Registered user"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-08 Watch Diary & Reviews"]
            UC1(["UC-08.1: Log and review a film"])
            Rate(["Rate the film"])
            Review(["Write a review"])
            Edit(["Edit or delete a diary entry"])
            Watch(["Manage the watchlist"])
            Diary(["Browse the diary"])
            Stats(["UC-08.2: View yearly statistics (web)"])
        end
        Filter(["UC-15.1: Check content when it is posted<br/>(T-15)"])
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

**Functionality covered:** T-08 / FR-08.1–FR-08.9 / UC-08.1, UC-08.2  
**Diagram notes:** Rating and review extend a log; reviews pass the content filter.

#### 3.3.10 T-09 Taste Matching

```mermaid
flowchart LR
    U["UT-02 Registered user"]
    O["UT-02 Other registered user"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-09 Taste Matching"]
            UC1(["UC-09.1: Find a film twin"])
            Detail(["View a twin's shared favorites and unseen films"])
            Request(["Send a match request"])
            Withdraw(["Withdraw a match request"])
            Approve(["Approve or decline a match request"])
            Matches(["View my matches"])
        end
        Message(["UC-11.5: Send a private message to a match<br/>(T-11)"])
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
**Diagram notes:** Users open twins and exchange match requests.

#### 3.3.11 T-10 Recommendations

```mermaid
flowchart LR
    Guest["UT-01 Guest"]
    U["UT-02 Registered user"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-10 Recommendations"]
            UC1(["UC-10.1: Get film recommendations"])
            Also(["View 'also liked' films"])
            Popular(["Show popular films"])
            UC2(["UC-10.2: Get group recommendations"])
        end
        Night(["UC-13.1: Plan a Movie Night<br/>(T-13)"])
    end

    U --> UC1
    U --> Also
    Guest --> Also
    Popular -.->|«extend»| UC1
    U --> Night
    Night -.->|«include»| UC2
```

**Functionality covered:** T-10 / FR-10.1–FR-10.4 / UC-10.1, UC-10.2  
**Diagram notes:** Personal and group recommendations need login; guests see "also liked" films.

#### 3.3.12 T-11 Chat Rooms & Private Messages

```mermaid
flowchart LR
    U["UT-02 Registered user<br/>(room member or match)"]
    V["UT-03 Verified user"]
    O["UT-02 Registered user<br/>(room owner or room moderator)"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-11 Chat Rooms & Private Messages"]
            UC111(["UC-11.1: Chat in a room"])
            UC112(["UC-11.2: Create a chat room"])
            UC113(["UC-11.3: Join a chat room"])
            UC114(["UC-11.4: Manage room members and moderators"])
            UC115(["UC-11.5: Send a private message to a match"])
            Live(["Deliver in real time"])
            Spoiler(["Tag or reveal a spoiler"])
            Preview(["Preview a public room"])
            Code(["Enter an invite code"])
            Invites(["Manage invite codes"])
            Mark(["Mark a message as a spoiler"])
        end
        Filter(["UC-15.1: Check content when it is posted<br/>(T-15)"])
        Access(["Check access rules<br/>(T-02)"])
        Match(["Check the match<br/>(T-09)"])
        Notify(["Send a notification<br/>(UC-12.1, T-12)"])
        Report(["UC-02.4: Report a user or content<br/>(T-02)"])
    end

    U --> UC111
    U --> UC112
    U --> UC113
    U --> UC115
    V --> UC112
    O --> UC114

    UC111 -.->|«include»| Filter
    UC111 -.->|«include»| Live
    UC115 -.->|«include»| Filter
    UC115 -.->|«include»| Live
    UC115 -.->|«include»| Match
    UC115 -.->|«include»| Notify
    UC112 -.->|«include»| Filter
    UC113 -.->|«include»| Access
    UC114 -.->|«include»| Notify
    Spoiler -.->|«extend»| UC111
    Spoiler -.->|«extend»| UC115
    Preview -.->|«extend»| UC113
    Code -.->|«extend»| UC113
    Invites -.->|«extend»| UC114
    Mark -.->|«extend»| UC114
    Report -.->|«extend»| UC111
```

**Functionality covered:** T-11 / FR-11.1–FR-11.18 / UC-11.1–UC-11.5  
**Diagram notes:** Users chat and create private rooms; verified users also create public rooms.

#### 3.3.13 T-12 Notifications

```mermaid
flowchart LR
    U["UT-02 Registered user"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-12 Notifications"]
            UC121(["UC-12.1: Receive a notification"])
            UC122(["UC-12.2: Read and manage notifications"])
            Live(["Deliver in real time"])
            Combine(["Combine message notifications"])
            Open(["Open the target"])
            MarkAll(["Mark all as read"])
        end
        Access(["Check access rules: blocks, suspension<br/>(T-02)"])
    end

    U --> UC121
    U --> UC122

    UC121 -.->|«include»| Access
    UC121 -.->|«include»| Live
    Combine -.->|«extend»| UC121
    UC122 -.->|«include»| Open
    UC122 -.->|«include»| Live
    MarkAll -.->|«extend»| UC122
```

**Functionality covered:** T-12 / FR-12.1–FR-12.9 / UC-12.1, UC-12.2  
**Diagram notes:** Other features trigger notifications; users read and manage them.

#### 3.3.14 T-13 Movie Nights

```mermaid
flowchart LR
    User["UT-02 Registered user<br/>(room member or match)"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-13 Movie Nights"]
            UC131(["UC-13.1: Plan a Movie Night"])
            UC132(["UC-13.2: Vote on candidates"])
            UC133(["UC-13.3: Watch together"])
            Suggest(["Get group suggestions"])
            Change(["Change or cancel the night"])
            Pick(["Pick the film when nobody voted yes"])
            Only(["Let only participants write<br/>(optional)"])
            Clock(["Follow the film with a clock<br/>(optional)"])
        end
        Recs(["UC-10.2: Get group recommendations<br/>(T-10)"])
        Chat(["UC-11.1: Chat in a room<br/>(T-11)"])
    end

    User --> UC131
    User --> UC132
    User --> UC133

    UC131 -.->|«include»| Suggest
    Suggest -.->|«include»| Recs
    Change -.->|«extend»| UC131
    Pick -.->|«extend»| UC132
    UC133 -.->|«include»| Chat
    Only -.->|«extend»| UC133
    Clock -.->|«extend»| UC133
```

**Functionality covered:** T-13 / FR-13.1–FR-13.17 / UC-13.1–UC-13.3  
**Diagram notes:** Room members or matches plan, vote and watch together.

#### 3.3.15 T-14 Film Events

```mermaid
flowchart LR
    User["UT-02 Registered user<br/>(room member)"]
    Org["UT-02 Registered user<br/>(event creator or room moderator)"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-14 Film Events"]
            UC141(["UC-14.1: Organize a Film Event"])
            UC142(["UC-14.2: Join an event and keep a ticket card"])
            UC143(["UC-14.3: Change or cancel a Film Event"])
            Film(["Choose a film"])
            Links(["Check the texts and links"])
        end
        Catalog(["UC-05.1: Browse and search films<br/>(T-05)"])
    end

    User --> UC141
    User --> UC142
    Org --> UC143

    UC141 -.->|«include»| Film
    Film -.->|«include»| Catalog
    UC141 -.->|«include»| Links
    UC143 -.->|«include»| Links
```

**Functionality covered:** T-14 / FR-14.1–FR-14.10 / UC-14.1–UC-14.3  
**Diagram notes:** Room members organise and join events; the creator or a room moderator changes or cancels them (UC-14.3).

#### 3.3.16 T-15 Content Moderation

```mermaid
flowchart LR
    User["UT-02 Registered user"]
    Mod["UT-04 Moderator"]
    Admin["UT-05 Admin"]

    subgraph System["Solaris / system boundary"]
        subgraph Feature["T-15 Content Moderation (screens web only)"]
            UC151(["UC-15.1: Check content when it is posted"])
            UC152(["UC-15.2: Review the moderator queue"])
            UC153(["UC-15.3: Manage the filter lists"])
            Record(["Record the decision"])
        end
        Report(["UC-02.4: Report a user or content<br/>(T-02)"])
        Suspend(["Suspend the author<br/>(T-02, FR-02.10)"])
    end

    User --> UC151
    User --> Report
    Mod --> UC152
    Mod --> UC153
    Admin --> UC152
    Admin --> UC153

    UC152 -.->|«include»| Record
    Suspend -.->|«extend»| UC152
```

**Functionality covered:** T-15 / FR-15.1–FR-15.12 / UC-15.1–UC-15.3  
**Diagram notes:** Posted text passes the filter; staff work the queue and lists.

### 3.4 Use Cases

Each feature has one detailed use case (3.4.2–3.4.16); the further use cases, named in the 3.3 diagrams, are defined by their requirements.

#### 3.4.1 Use Case Coverage Matrix

| Project Plan task ID | Functional requirement ID(s) | Use case ID(s) | Scenario ID(s) |
|---|---|---|---|
| T-01 | FR-01.1–FR-01.20 | UC-01.1–UC-01.6 | SC-01.1–SC-01.3 |
| T-02 | FR-02.1–FR-02.12 | UC-02.1–UC-02.4 | SC-02.1–SC-02.2 |
| T-03 | FR-03.1–FR-03.6 | UC-03.1–UC-03.2 | SC-03.1 |
| T-04 | FR-04.1–FR-04.9 | UC-04.1–UC-04.5 | SC-04.1–SC-04.2 |
| T-05 | FR-05.1–FR-05.15 | UC-05.1 | SC-05.1 |
| T-06 | FR-06.1–FR-06.9 | UC-06.1 | SC-06.1 |
| T-07 | FR-07.1–FR-07.9 | UC-07.1–UC-07.2 | SC-07.1 |
| T-08 | FR-08.1–FR-08.9 | UC-08.1–UC-08.2 | SC-08.1 |
| T-09 | FR-09.1–FR-09.6 | UC-09.1 | SC-09.1 |
| T-10 | FR-10.1–FR-10.4 | UC-10.1–UC-10.2 | SC-10.1 |
| T-11 | FR-11.1–FR-11.18 | UC-11.1–UC-11.5 | SC-11.1–SC-11.2 |
| T-12 | FR-12.1–FR-12.9 | UC-12.1–UC-12.2 | SC-12.1 |
| T-13 | FR-13.1–FR-13.17 | UC-13.1–UC-13.3 | SC-13.1 |
| T-14 | FR-14.1–FR-14.10 | UC-14.1–UC-14.3 | SC-14.1 |
| T-15 | FR-15.1–FR-15.12 | UC-15.1–UC-15.3 | SC-15.1 |
| T-16 | — | — | — |
| T-17 | — | — | — |
| T-18 | — | — | — |

Could: FR-01.16, FR-11.18, FR-12.8, FR-13.14, FR-13.15. T-16–T-18 have no user-facing behaviour; FR-05.12 and FR-05.15 have no user goal.

#### 3.4.2 UC-01.1 — Register and verify an account

**Goal:** an own account with a proven address. **Actors:** UT-01 Guest; UT-07 E-mail service. **Task / requirements:** T-01 / FR-01.1–FR-01.6, FR-01.8, FR-01.17; also FR-02.9.  
**Pre-condition:** the guest is logged out.  
**Main flow:** 1. Actor submits e-mail, username and password. 2. System checks the rules, creates an unverified account and e-mails a link. 3. Actor opens the link. 4. System verifies the address.  
**Alternative flow:** A1 (step 2): invalid input shows the reason; return to 1.  
**Exception:** E1 (step 4): an expired link offers a new one.  
**Post-condition:** a verified User account exists.

#### 3.4.3 UC-02.1 — Set privacy levels

**Goal:** control who sees what. **Actor:** UT-02 Registered user. **Task / requirements:** T-02 / FR-02.3, FR-02.4, FR-02.11, FR-02.12.  
**Pre-condition:** the user is logged in.  
**Main flow:** 1. Actor opens privacy settings. 2. System shows profile and section levels. 3. Actor changes a level. 4. System saves and applies it.  
**Alternative flow:** A1 (step 3): turning off "Use my ratings for film twins" leaves twin lists.  
**Exception:** E1 (step 4): saving fails; the old level stays.  
**Post-condition:** viewers get the new levels.

#### 3.4.4 UC-03.1 — Apply for a verified account

**Goal:** earn the blue tick. **Actor:** UT-02 Registered user. **Task / requirements:** T-03 / FR-03.1, FR-03.2.  
**Pre-condition:** the user is logged in and unverified.  
**Main flow:** 1. Actor opens the form. 2. System asks for type, description and link. 3. Actor submits. 4. System stores a pending application.  
**Alternative flow:** A1 (step 1): a pending application shows its status instead.  
**Exception:** E1 (step 4): invalid fields are named.  
**Post-condition:** the application awaits an admin (UC-04.3).

#### 3.4.5 UC-04.1 — Change a user's role

**Goal:** give or remove staff rights. **Actor:** UT-05 Admin. **Task / requirements:** T-04 / FR-04.1–FR-04.3, FR-04.5, FR-04.8; also FR-02.1, FR-02.2.  
**Pre-condition:** the admin is logged in on the web.  
**Main flow:** 1. Actor searches users. 2. System lists matches. 3. Actor picks a role and confirms. 4. System saves and records it.  
**Alternative flow:** A1 (step 3): cancelling changes nothing.  
**Exception:** E1 (step 4): an own role change is refused.  
**Post-condition:** the role applies from the next request.

#### 3.4.6 UC-05.1 — Browse and search films

**Goal:** find a film and where to watch it. **Actors:** UT-02 Registered user; UT-01 Guest; UT-08 TMDB API. **Task / requirements:** T-05 / FR-05.1–FR-05.11, FR-05.13, FR-05.14; also FR-08.7.  
**Pre-condition:** the catalogue is available.  
**Main flow:** 1. Actor searches and filters. 2. System lists matches. 3. Actor opens a film. 4. System shows details, reviews and platforms. 5. Actor taps a platform, which opens its search.  
**Alternative flow:** A1 (step 4): no platform hides the section.  
**Exception:** E1 (step 4): without TMDB, stored data is shown.  
**Post-condition:** the user knows where to watch.

#### 3.4.7 UC-06.1 — Follow upcoming releases

**Goal:** be reminded on release day. **Actors:** UT-02 Registered user; UT-01 Guest; UT-08 TMDB API. **Task / requirements:** T-06 / FR-06.1–FR-06.9.  
**Pre-condition:** the daily import has run.  
**Main flow:** 1. Actor opens "Coming Soon". 2. System lists films, nearest first. 3. Actor bookmarks one. 4. System adds it to the watchlist. 5. On release day, System reminds the user once.  
**Alternative flow:** A1 (step 5): a moved date moves the reminder.  
**Exception:** E1 (step 3): guests are asked to log in.  
**Post-condition:** one reminder was sent.

#### 3.4.8 UC-07.1 — Build my cinema profile

**Goal:** show one's taste. **Actor:** UT-02 Registered user. **Task / requirements:** T-07 / FR-07.1–FR-07.4, FR-07.6, FR-07.7, FR-07.9.  
**Pre-condition:** the user is logged in.  
**Main flow:** 1. Actor edits the cinema. 2. Actor changes texts, photo, favorites and lists. 3. System checks, filters and saves them. 4. System shows the lobby and shelves.  
**Alternative flow:** A1 (step 2): with four favorites, one must be replaced.  
**Exception:** E1 (step 3): an invalid photo or blocked text saves nothing.  
**Post-condition:** visitors see the cinema as privacy allows.

#### 3.4.9 UC-08.1 — Log and review a film

**Goal:** record a watched film. **Actor:** UT-02 Registered user. **Task / requirements:** T-08 / FR-08.1–FR-08.4, FR-08.6, FR-08.9.  
**Pre-condition:** the user is logged in.  
**Main flow:** 1. Actor selects "Log". 2. Actor sets date, stars and review. 3. System validates and filters. 4. System saves the entry and removes the film from the watchlist.  
**Alternative flow:** A1 (step 2): rating and review may be omitted.  
**Exception:** E1 (step 3): a future date or blocked review saves nothing.  
**Post-condition:** the entry is in the diary.

#### 3.4.10 UC-09.1 — Find a film twin

**Goal:** meet similar tastes. **Actors:** UT-02 Registered user; the other user (secondary). **Task / requirements:** T-09 / FR-09.1–FR-09.6.  
**Pre-condition:** the user has 10 ratings.  
**Main flow:** 1. Actor opens twins. 2. System lists up to 20. 3. Actor sends a request. 4. Other user accepts. 5. System creates the match.  
**Alternative flow:** A1 (step 4): a decline stays hidden from the sender.  
**Exception:** E1 (step 4): a block cancels the request.  
**Post-condition:** both users can message.

#### 3.4.11 UC-10.1 — Get film recommendations

**Goal:** choose the next film. **Actor:** UT-02 Registered user. **Task / requirements:** T-10 / FR-10.1, FR-10.2, FR-10.4.  
**Pre-condition:** the user is logged in.  
**Main flow:** 1. Actor opens "For you". 2. System ranks unseen films. 3. Actor opens one. 4. System shows "also liked".  
**Alternative flow:** A1 (step 2): too few ratings shows popular films.  
**Exception:** E1 (step 2): an unavailable engine shows popular films.  
**Post-condition:** the user picked a film.

#### 3.4.12 UC-11.1 — Chat in a room

**Goal:** talk live. **Actor:** UT-02 Registered user (member). **Task / requirements:** T-11 / FR-11.8–FR-11.11, FR-11.13–FR-11.15, FR-11.18.  
**Pre-condition:** the user is a member.  
**Main flow:** 1. Actor opens the room. 2. System shows recent messages. 3. Actor sends a message. 4. System filters, stores and delivers it.  
**Alternative flow:** A1 (step 3): a spoiler tag hides it.  
**Exception:** E1 (step 4): blocked text or flooding is refused.  
**Post-condition:** members see the message.

#### 3.4.13 UC-12.1 — Receive a notification

**Goal:** learn what concerns the user. **Actor:** UT-02 Registered user. **Task / requirements:** T-12 / FR-12.1–FR-12.3, FR-12.5–FR-12.7, FR-12.9.  
**Pre-condition:** an FR-12.1 event concerns the user.  
**Main flow:** 1. System receives the event. 2. System checks blocks. 3. System stores one notification. 4. System delivers it live.  
**Alternative flow:** A1 (step 4): offline users see it later.  
**Exception:** E1 (step 2): a blocked actor causes none.  
**Post-condition:** an unread notification exists.

#### 3.4.14 UC-13.1 — Plan a Movie Night

**Goal:** agree on a film together. **Actor:** UT-02 Registered user. **Task / requirements:** T-13 / FR-13.1–FR-13.4, FR-13.10–FR-13.12, FR-13.16.  
**Pre-condition:** the user is a room member or has a match.  
**Main flow:** 1. Actor sets start, deadline and title. 2. System validates, adds suggestions and posts the card. 3. Members join and add films.  
**Alternative flow:** A1 (step 1): from a match conversation, both take part.  
**Exception:** E1 (step 2): invalid times are refused.  
**Post-condition:** the night awaits votes.

#### 3.4.15 UC-14.1 — Organize a Film Event

**Goal:** gather members for a screening. **Actor:** UT-02 Registered user. **Task / requirements:** T-14 / FR-14.1, FR-14.2, FR-14.7, FR-14.9, FR-14.10.  
**Pre-condition:** the user is a room member.  
**Main flow:** 1. Actor enters film, date, venue and links. 2. System validates them. 3. System shows the card.  
**Alternative flow:** A1 (step 1): festival and ticket links may be omitted.  
**Exception:** E1 (step 2): a non-HTTPS link is refused.  
**Post-condition:** members can join; changing or cancelling is UC-14.3 (FR-14.6).

#### 3.4.16 UC-15.1 — Check content when it is posted

**Goal:** stop abuse early. **Actor:** UT-02 Registered user. **Task / requirements:** T-15 / FR-15.1–FR-15.3.  
**Pre-condition:** the user may post there.  
**Main flow:** 1. Actor posts text. 2. System checks words and links. 3. System stores clean text.  
**Alternative flow:** A1 (step 3): doubtful text is stored and flagged.  
**Exception:** E1 (step 3): abuse is refused with the reason.  
**Post-condition:** only accepted text is stored.

---

## 4. User Interface Model

Ten screens from the design hand-off show the main workflows.

| Screen ID | Screen name | User stories | Project Plan components | Requirements / use cases |
|---|---|---|---|---|
| UI-01 | Log in (mobile) | US-01.3, US-01.6, US-02.3 | WBS-1.3, WBS-1.1 | FR-01.7, FR-01.8, FR-01.12, FR-01.18, UC-01.2 |
| UI-02 | Privacy settings (web) | US-02.1, US-02.4, US-02.6 | WBS-2.2, WBS-2.1 | FR-02.3, FR-02.11, FR-02.12, UC-02.1 |
| UI-03 | Admin user page (web) | US-04.1, US-04.2, US-04.4 | WBS-4.2, WBS-4.1 | FR-04.2–FR-04.5, UC-04.1, UC-04.2 |
| UI-04 | Film page (mobile) | US-05.2–US-05.4, US-06.3 | WBS-5.4, WBS-5.2 | FR-05.3, FR-05.7, FR-05.9, FR-06.6, UC-05.1 |
| UI-05 | My cinema (web) | US-07.1, US-07.2 | WBS-7.2, WBS-7.1 | FR-07.1–FR-07.7, UC-07.1 |
| UI-06 | Log sheet (mobile) | US-08.1, US-08.3 | WBS-8.3, WBS-8.1 | FR-08.1–FR-08.3, FR-08.6, UC-08.1 |
| UI-07 | Film twins (mobile) | US-09.2, US-09.3 | WBS-9.3, WBS-9.1 | FR-09.2–FR-09.4, UC-09.1 |
| UI-08 | Chat room and notification center (mobile) | US-11.4, US-11.5, US-11.9, US-12.4 | WBS-11.3, WBS-12.3, WBS-16.6 | FR-11.8–FR-11.11, FR-11.16, FR-12.4, UC-11.1, UC-12.2 |
| UI-09 | Swipe voting (mobile) | US-13.4, US-13.7 | WBS-13.3, WBS-13.1 | FR-13.5–FR-13.7, UC-13.2 |
| UI-10 | Moderator queue (web) | US-15.2, US-15.3, US-15.5 | WBS-15.2, WBS-15.1 | FR-15.5–FR-15.8, UC-15.2 |

### 4.1 UI-01 — Log in

![Mobile log-in screen](images/requirements-analysis/ui-01-log-in.png)

Reached from the welcome screen or after a session ends: Google, e-mail and password, reset and sign-up links; success opens Home. Errors: one "wrong e-mail or password", "not verified", "too many attempts".

### 4.2 UI-02 — Privacy settings

![Web privacy settings page](images/requirements-analysis/ui-02-privacy-settings.png)

Settings → Privacy: one radio group for the profile and each section, plus the film-twin switch. Changes save at once; a failure keeps the old level. "Preview my cinema as" is design only.

### 4.3 UI-03 — Admin user page

![Admin user page](images/requirements-analysis/ui-03-admin-user-page.png)

Opened from the user search: role, status and history, with confirmed "Change role" and "Lift suspension". Own-role changes are refused.

### 4.4 UI-04 — Film page

![Mobile film page](images/requirements-analysis/ui-04-film-page.png)

![Mobile film page, upcoming state](images/requirements-analysis/ui-04-film-page-upcoming.png)

Opened from search or shelves: details, "Log", "Watchlist", reviews and platform icons. An upcoming film shows its Turkish date and reminder.

### 4.5 UI-05 — My cinema

![Web My cinema page](images/requirements-analysis/ui-05-my-cinema.png)

The lobby with photo, bio, favorites, watchlist, shelves and lists; "Edit cinema" opens editing. Visitors see no edit controls and no hidden sections.

### 4.6 UI-06 — Log sheet

![Mobile log sheet](images/requirements-analysis/ui-06-log-sheet.png)

Opened with "Log": date, half stars, rewatch, review, Save. Success closes it; an error keeps the sheet with the reason.

### 4.7 UI-07 — Film twins

![Mobile film twins screen](images/requirements-analysis/ui-07-film-twins.png)

Twins, Requests and Matches tabs; cards show percentage, shared favorites and a request button.

### 4.8 UI-08 — Chat room and notification center

![Mobile chat room](images/requirements-analysis/ui-08-chat-room.png)

![Mobile notification center](images/requirements-analysis/ui-08-notifications.png)

The room shows messages, badges, hidden spoilers and cards; a failed send offers Retry. The bell lists notifications by day; opening one marks it read.

### 4.9 UI-09 — Swipe voting

![Mobile swipe voting](images/requirements-analysis/ui-09-swipe-voting.png)

Participants swipe or tap yes or no per candidate; after the deadline the card shows the winner.

### 4.10 UI-10 — Moderator queue

![Web moderator queue](images/requirements-analysis/ui-10-moderator-queue.png)

From the staff sidebar: filters, oldest first, Dismiss, Remove and Suspend with a reason; decided items leave.

---

## 5. Flow Diagrams

### 5.1 General Data Model

One PostgreSQL database, one schema per area; tables are `<schema>_<table>`. Crow's-foot: `||` one, `o|` zero or one, `o{` zero or more.

#### 5.1.1 Identity and moderation

```mermaid
erDiagram
    identity_users {
        uuid id PK "UUIDv7"
        citext email UK "max 254"
        citext username UK "3-30, a-z 0-9 _"
        text password_hash "argon2id; null for Google-only"
        enum role "user, moderator, admin"
        timestamptz email_verified_at "null until verified"
        text country "ISO 3166-1 alpha-2, default TR"
        timestamptz created_at
    }
    identity_sessions {
        uuid id PK "one per device login"
        uuid user_id FK
        timestamptz last_used_at
        timestamptz expires_at "login + 90 days"
        timestamptz revoked_at
    }
    identity_refresh_tokens {
        uuid id PK
        uuid session_id FK
        bytea token_hash UK "SHA-256 of the token"
        timestamptz expires_at
        timestamptz used_at "reuse ends the session"
        uuid replaced_by
    }
    identity_email_tokens {
        uuid id PK
        uuid user_id FK
        enum kind "verify_email, reset_password"
        bytea token_hash UK
        timestamptz expires_at "24 h or 30 min"
        timestamptz used_at
    }
    identity_suspensions {
        uuid id PK
        uuid user_id FK
        text reason
        uuid suspended_by FK "SET NULL, name kept"
        timestamptz starts_at
        timestamptz ends_at "null = until lifted"
        timestamptz lifted_at
        uuid lifted_by FK "SET NULL, name kept"
    }
    identity_verification_requests {
        uuid id PK
        uuid user_id FK
        text account_type "film_club, independent_cinema, festival, critic"
        text description "20-1000"
        text link "https, max 500"
        text status "pending, approved, rejected"
        uuid decided_by FK "SET NULL, name kept"
        text rejection_reason
        timestamptz revoked_at
        uuid revoked_by FK "SET NULL, name kept"
    }
    identity_privacy_settings {
        uuid user_id PK, FK "planned"
        enum profile "public, matches_only, private"
        enum diary
        enum reviews
        enum lists
        enum watchlist
        enum stats
        boolean use_ratings_for_twins "default true"
    }
    identity_blocks {
        uuid blocker PK, FK "planned"
        uuid blocked PK, FK
        timestamptz created_at
    }
    identity_oauth_identities {
        text provider PK "planned: google"
        text subject PK
        uuid user_id FK
        citext email
    }
    identity_role_changes {
        uuid id PK "planned"
        uuid user_id FK
        enum old_role
        enum new_role
        uuid changed_by FK "null = operator"
        timestamptz changed_at
    }
    moderation_queue_items {
        uuid id PK
        text kind "user, review, list, message, room, movie_night, film_event"
        uuid target_id "id in the owning area"
        uuid author_id FK "SET NULL, name kept"
        text text "copy of the content"
        timestamptz opened_at
        timestamptz updated_at "latest report or flag"
        timestamptz closed_at "one open item per target"
    }
    moderation_reports {
        uuid id PK
        uuid item_id FK
        uuid reporter_id FK "SET NULL, name kept"
        text reason "spam, harassment, hate_speech, sexual_content, spoiler, other"
        text comment "optional, max 500"
        text text "content as this reporter saw it"
    }
    moderation_flags {
        uuid id PK
        uuid item_id FK
        text_array reasons "filter results"
        text text
    }

    identity_users ||--o{ identity_sessions : "logs in with"
    identity_sessions ||--|{ identity_refresh_tokens : "rotates"
    identity_users ||--o{ identity_email_tokens : "receives"
    identity_users ||--o{ identity_suspensions : "is suspended in"
    identity_users |o--o{ identity_suspensions : "suspends (suspended_by)"
    identity_users |o--o{ identity_suspensions : "lifts (lifted_by)"
    identity_users ||--o{ identity_verification_requests : "applies with"
    identity_users |o--o{ identity_verification_requests : "decides (decided_by)"
    identity_users |o--o{ identity_verification_requests : "revokes (revoked_by)"
    identity_users ||--o| identity_privacy_settings : "sets"
    identity_users ||--o{ identity_blocks : "blocks (blocker)"
    identity_users ||--o{ identity_blocks : "is blocked (blocked)"
    identity_users ||--o{ identity_oauth_identities : "signs in with"
    identity_users ||--o{ identity_role_changes : "has role history (user_id)"
    identity_users |o--o{ identity_role_changes : "changes roles (changed_by)"
    identity_users |o--o{ moderation_queue_items : "is author of"
    moderation_queue_items ||--o{ moderation_reports : "collects"
    moderation_queue_items ||--o{ moderation_flags : "collects"
    identity_users |o--o{ moderation_reports : "files"
```

**Relationships:** a user has zero or many sessions, tokens, suspensions and applications, each owned by exactly one user; a queue item has one or many reports or flags. Deleting a user cascades.

#### 5.1.2 Film catalogue

```mermaid
erDiagram
    catalog_films {
        bigint id PK "TMDB film id"
        text title
        text original_title
        date release_date
        text poster_path "image on TMDB"
        int_array genre_ids
        real popularity
        real vote_average "0-10"
        int vote_count
    }
    catalog_genres {
        int id PK "TMDB genre id"
        text name
    }
    catalog_film_details {
        bigint film_id PK, FK
        text overview
        int runtime_minutes
        boolean permanent "kept, never evicted"
        timestamptz last_viewed_at "evicted after 30 days"
    }
    catalog_people {
        bigint id PK "TMDB person id"
        text name
        text biography
        text profile_path "image on TMDB"
        timestamptz details_fetched_at
    }
    catalog_credits {
        text id PK "TMDB credit id"
        bigint film_id FK
        bigint person_id FK
        text kind "cast, crew"
        text character
        text job "Director, ..."
        int position "billing order"
    }
    catalog_providers {
        int id PK "TMDB provider id"
        text name
        text logo_path
    }
    catalog_film_providers {
        bigint film_id PK, FK
        char country PK "ISO 3166-1 alpha-2"
        text kind PK "stream, rent, buy"
        int provider_id PK, FK
    }
    catalog_releases_tr {
        bigint film_id PK, FK
        date release_date "Turkish release"
        smallint release_type "1-6"
    }
    catalog_upcoming_films {
        bigint film_id PK, FK
        boolean listed "on Coming Soon"
        boolean added_by_sync "only these may be removed"
        date last_listed_on
    }
    catalog_release_reminders {
        bigint film_id PK, FK
        date release_date
        timestamptz published_at "reminder sent once"
    }
    catalog_import_runs {
        uuid id PK
        text kind "initial, nightly, upcoming"
        text status "running, succeeded, failed"
        timestamptz started_at
        timestamptz finished_at
        int films_upserted
        text error
    }

    catalog_films ||--o| catalog_film_details : "has details"
    catalog_film_details ||--o{ catalog_credits : "lists"
    catalog_people ||--o{ catalog_credits : "appears in"
    catalog_film_details ||--o{ catalog_film_providers : "is available on"
    catalog_providers ||--o{ catalog_film_providers : "offers"
    catalog_films ||--o| catalog_releases_tr : "is released in Turkey"
    catalog_films ||--o| catalog_upcoming_films : "is listed as upcoming"
    catalog_films ||--o| catalog_release_reminders : "is reminded"
    catalog_genres }o..o{ catalog_films : "classifies"
```

**Relationships:** a film has zero or one details row and zero or many credits and providers; referenced films are never deleted.

#### 5.1.3 Cinema profile and recommendations

```mermaid
erDiagram
    identity_users
    catalog_films
    profile_ratings {
        uuid user_id PK, FK
        bigint film_id PK, FK
        smallint half_stars "1-10 = 0.5-5 stars"
        timestamptz rated_at
    }
    profile_watchlist {
        uuid user_id PK, FK
        bigint film_id PK, FK
        timestamptz added_at
    }
    profile_diary_entries {
        uuid id PK
        uuid user_id FK
        bigint film_id FK
        date watched_on
        smallint half_stars "rating of this log"
        boolean rewatch
    }
    profile_reviews {
        uuid id PK
        uuid entry_id FK, UK "one review per entry"
        text body "1-5000"
        boolean spoiler
        timestamptz removed_at "by moderation"
    }
    profile_favorites {
        uuid user_id PK, FK
        smallint position PK "lobby order"
        bigint film_id FK "UK with user_id: once per lobby"
    }
    profile_lists {
        uuid id PK
        uuid user_id FK
        text title "1-100"
        text description "optional, max 1000"
        timestamptz removed_at
    }
    profile_list_films {
        uuid list_id PK, FK
        bigint film_id PK, FK
        int position
    }
    profile_about {
        uuid user_id PK, FK
        text display_name "1-50"
        text bio "optional, max 300"
        timestamptz updated_at
    }
    profile_photos {
        uuid user_id PK, FK
        text object_key UK "file in storage"
        text content_type "jpeg, png, webp"
        int byte_size "max 5 MB"
    }
    recommender_match_requests {
        uuid requester_id PK, FK
        uuid target_id PK, FK
        timestamptz created_at
        timestamptz declined_at
    }
    recommender_matches {
        uuid user_a PK, FK "user_a < user_b"
        uuid user_b PK, FK
        timestamptz matched_at
    }
    recommender_models {
        bigint version PK
        timestamptz fitted_at
        float mean
    }
    recommender_user_vectors {
        uuid user_id PK, FK
        bigint model_version FK
        float_array vector "taste vector"
    }
    recommender_film_vectors {
        bigint model_version PK, FK
        int position PK
        bigint film_id
        float_array direction
        int raters
    }
    recommender_also_liked {
        bigint model_version PK, FK
        bigint film_id PK
        smallint rank PK
        bigint other_film_id
        int likers
    }

    identity_users ||--o{ profile_ratings : "rates"
    catalog_films ||--o{ profile_ratings : "is rated in"
    identity_users ||--o{ profile_watchlist : "plans"
    catalog_films ||--o{ profile_watchlist : "is planned in"
    identity_users ||--o{ profile_diary_entries : "logs"
    catalog_films ||--o{ profile_diary_entries : "is logged in"
    profile_diary_entries ||--o| profile_reviews : "has"
    identity_users ||--o{ profile_favorites : "shows"
    catalog_films ||--o{ profile_favorites : "is shown in"
    identity_users ||--o{ profile_lists : "creates"
    profile_lists ||--o{ profile_list_films : "contains"
    catalog_films ||--o{ profile_list_films : "is in"
    identity_users ||--o| profile_photos : "has"
    identity_users ||--o| profile_about : "describes itself in"
    identity_users ||..o{ recommender_match_requests : "sends (requester_id)"
    identity_users ||..o{ recommender_match_requests : "receives (target_id)"
    identity_users ||..o{ recommender_matches : "is matched as user_a"
    identity_users ||..o{ recommender_matches : "is matched as user_b"
    identity_users ||..o| recommender_user_vectors : "is described by"
    recommender_models ||--o{ recommender_user_vectors : "fits"
    recommender_models ||--|{ recommender_film_vectors : "fits"
    recommender_models ||--o{ recommender_also_liked : "derives"
```

**Relationships:** a user has zero or many ratings, entries and lists, up to four favorites, zero or one photo and about row, each owned by one user; an entry has zero or one review; a match joins two users.

#### 5.1.4 Chat, Movie Nights and Film Events

```mermaid
erDiagram
    identity_users
    catalog_films
    chat_rooms {
        uuid id PK
        text kind "public, private, direct"
        text name "3-50, none for direct"
        text description "max 300"
        timestamptz closed_at
        timestamptz removed_at "by moderation"
    }
    chat_members {
        uuid room_id PK, FK
        uuid user_id PK, FK
        text role "owner, moderator, member"
        timestamptz joined_at
    }
    chat_conversations {
        uuid user_low PK, FK
        uuid user_high PK, FK
        uuid room_id FK, UK
    }
    chat_messages {
        uuid id PK
        uuid room_id FK
        uuid author_id FK
        text body "1-2000"
        text card_kind "movie_night, film_event"
        uuid card_id "night or event id"
        boolean spoiler
        bigint spoiler_film_id FK
        timestamptz deleted_at
        timestamptz removed_at
    }
    chat_invites {
        text code PK "8 characters"
        uuid room_id FK
        uuid created_by FK
        timestamptz expires_at "7 days"
        timestamptz revoked_at
    }
    chat_removals {
        uuid room_id PK, FK
        uuid user_id PK, FK
        uuid removed_by FK
    }
    chat_read_marks {
        uuid room_id PK, FK
        uuid user_id PK, FK
        timestamptz last_read_at
    }
    screenings_movie_nights {
        uuid id PK
        uuid room_id "chat room"
        uuid created_by FK "SET NULL, name kept"
        text title "optional, max 80"
        timestamptz starts_at "max 180 days ahead"
        timestamptz voting_deadline
        text state "voting, awaiting_pick, scheduled, live, ended, cancelled"
        bigint winner_film_id FK
        timestamptz ends_at "start + winner's runtime"
        text cancel_reason
        timestamptz removed_at "by moderation"
    }
    screenings_night_participants {
        uuid night_id PK, FK
        uuid user_id PK, FK
    }
    screenings_night_candidates {
        uuid night_id PK, FK
        bigint film_id PK, FK
        text source "suggested, added"
        uuid added_by FK "SET NULL, name kept"
        timestamptz added_at "last tie-break: added first"
    }
    screenings_night_votes {
        uuid night_id PK, FK
        bigint film_id PK, FK
        uuid user_id PK, FK
        boolean yes
    }
    screenings_film_events {
        uuid id PK
        uuid room_id "chat room"
        uuid created_by FK "SET NULL, name kept"
        bigint film_id FK
        timestamptz starts_at "max 365 days ahead"
        text venue_name
        text venue_address
        text festival_url "https"
        text ticket_url "https"
        text note "max 500"
        timestamptz cancelled_at
        text cancel_reason
        timestamptz removed_at "by moderation"
    }
    screenings_event_participants {
        uuid event_id PK, FK
        uuid user_id PK, FK
        boolean has_ticket
    }

    chat_rooms ||--o{ chat_members : "has"
    identity_users ||--o{ chat_members : "joins as"
    chat_rooms ||--o| chat_conversations : "is the room of"
    identity_users ||--o{ chat_conversations : "talks in as user_low"
    identity_users ||--o{ chat_conversations : "talks in as user_high"
    chat_rooms ||--o{ chat_messages : "contains"
    identity_users |o--o{ chat_messages : "writes"
    catalog_films |o--o{ chat_messages : "is spoiled in"
    chat_rooms ||--o{ chat_invites : "is joined with"
    chat_rooms ||--o{ chat_removals : "removed"
    identity_users ||--o{ chat_removals : "is removed (user_id)"
    identity_users |o--o{ chat_removals : "removes (removed_by)"
    chat_rooms ||--o{ chat_read_marks : "is read up to"
    identity_users |o--o{ chat_invites : "creates (created_by)"
    identity_users ||--o{ chat_read_marks : "reads up to"
    chat_rooms ||..o{ screenings_movie_nights : "hosts"
    chat_rooms ||..o{ screenings_film_events : "hosts"
    identity_users |o--o{ screenings_movie_nights : "creates"
    screenings_movie_nights ||--o{ screenings_night_participants : "is joined by"
    identity_users ||--o{ screenings_night_participants : "takes part as"
    screenings_movie_nights ||--o{ screenings_night_candidates : "proposes"
    catalog_films ||--o{ screenings_night_candidates : "is candidate in"
    identity_users |o--o{ screenings_night_candidates : "adds"
    screenings_night_candidates ||--o{ screenings_night_votes : "receives"
    screenings_night_participants ||--o{ screenings_night_votes : "casts"
    catalog_films |o--o{ screenings_movie_nights : "wins"
    identity_users |o--o{ screenings_film_events : "creates"
    catalog_films ||--o{ screenings_film_events : "is screened at"
    screenings_film_events ||--o{ screenings_event_participants : "is joined by"
    identity_users ||--o{ screenings_event_participants : "goes as"
```

**Relationships:** a room has one or many members and zero or many messages, nights and events; nights have candidates and votes.

#### 5.1.5 Notifications

```mermaid
erDiagram
    identity_users
    notification_notifications {
        uuid id PK
        uuid recipient_id FK
        text kind "16 kinds: match_requested ... event_reminder"
        uuid actor_id FK "who caused it"
        text target_kind "user, conversation, room, movie_night, film_event, review, list, message"
        uuid target_id "id in the owning area"
        uuid room_id "chat room, if any"
        text detail "removal reason only"
        int count "combined private messages"
        text event_key "one unread row per key"
        text source
        timestamptz created_at
        timestamptz updated_at "last change"
        timestamptz read_at
    }

    identity_users ||--o{ notification_notifications : "receives"
    identity_users |o--o{ notification_notifications : "causes"
```

**Relationships:** a notification has one recipient and zero or one causing user.

### 5.2 Important Data Considerations

| Interface or exchange | Format or mechanism | Reason | Constraints |
|---|---|---|---|
| Apps ↔ API | JSON over HTTPS REST, asynchronous calls | One contract for web and mobile | Generated OpenAPI types; one error shape |
| Live updates | One WebSocket per client, JSON frames | Push without polling | One-time ticket; stored before sent |
| Login state | JWT access token; refresh token in HttpOnly cookie or secure storage | Short-lived, revocable sessions | 15 minutes; rotation |
| App → web hand-off | 60-second single-use code in the URL fragment | No password re-entry | Used once |
| Google Sign-In | OpenID Connect ID token | No Google password reaches Solaris | Signature and audience checked |
| Account e-mails | SMTP to an external service | Reliable delivery | Links never logged |
| TMDB import | TMDB REST JSON with a backend token | Agreed film source | Rate limits; attribution |
| Profile photo | Image bytes to object storage | Files stay out of the database | Type from bytes, 5 MB |
| Database | PostgreSQL 17, schema per area, migrations only | Transactions plus ownership | CI boundary check |

Generated client types make a contract change fail CI, not an app.

### 5.3 Data Flow Diagrams

Rectangles are entities, circles processes, cylinders stores, arrows flows.

#### 5.3.1 Level 0

```mermaid
flowchart LR
    G["Guest"]
    U["Registered user<br/>(incl. verified user)"]
    M["Moderator"]
    A["Admin"]
    O["Operator"]
    GS["Google Sign-In"]
    ES["E-mail service"]
    T["TMDB API"]

    S(("0<br/>Solaris"))

    G -->|"credentials, search queries"| S
    S -->|"film and person pages, public cinemas, Coming Soon"| G
    U -->|"ratings, diary entries, reviews, lists, photo, match requests, messages, room actions, nights, events, votes, account and privacy settings, blocks, reports, applications"| S
    S -->|"tokens, account state, cinemas, diaries, statistics, film twins, recommendations, messages, live updates, night and event cards, results, notifications"| U
    M -->|"moderation decisions, word lists, blocked domains"| S
    S -->|"queue items, decision history"| M
    A -->|"role changes, suspensions, verification decisions"| S
    S -->|"user list, user history, applications, statistics"| A
    O -->|"e-mail address of the first Admin"| S
    GS -->|"ID token claims, signing keys"| S
    S -->|"account e-mails"| ES
    S -->|"film data requests"| T
    T -->|"films, people, credits, release dates, watch providers"| S
```

Solaris as one process with its eight external entities.

#### 5.3.2 Level 1

```mermaid
flowchart LR
    U["Guest / Registered user"]
    GS["Google Sign-In"]
    O["Operator"]
    A["Admin"]
    ES["E-mail service"]
    T["TMDB API"]
    M["Moderator"]

    subgraph A1[" "]
        P1(("1.0<br/>Manage identity<br/>and access"))
        D1[("D1 Identity")]
    end
    subgraph A2[" "]
        P2(("2.0<br/>Maintain the<br/>film catalogue"))
        D2[("D2 Catalog")]
    end
    subgraph A3[" "]
        P3(("3.0<br/>Keep cinemas<br/>and diaries"))
        D3[("D3 Profile")]
        D9[("D9 Photo storage")]
    end
    subgraph A4[" "]
        P4(("4.0<br/>Match tastes<br/>and recommend"))
        D4[("D4 Recommender")]
    end
    subgraph A5[" "]
        P5(("5.0<br/>Run chat rooms"))
        D5[("D5 Chat")]
    end
    subgraph A6[" "]
        P6(("6.0<br/>Plan nights<br/>and events"))
        D6[("D6 Screenings")]
    end
    subgraph A7[" "]
        P7(("7.0<br/>Moderate content"))
        D7[("D7 Moderation")]
    end
    subgraph A8[" "]
        P8(("8.0<br/>Notify users"))
        D8[("D8 Notifications")]
    end

    U -->|"credentials, account settings, privacy settings, blocks, applications"| P1
    P1 -->|"tokens, account state"| U
    GS -->|"ID token claims, signing keys"| P1
    O -->|"e-mail address of the first Admin"| P1
    A -->|"role changes, suspensions, verification decisions"| P1
    P1 -->|"user list, user history, applications, statistics"| A
    P1 -->|"account e-mails"| ES
    P1 <-->|"accounts, sessions, suspensions, privacy, blocks"| D1

    U -->|"search queries"| P2
    P2 -->|"film and person pages, Coming Soon"| U
    T -->|"films, people, credits, release dates, watch providers"| P2
    P2 -->|"film data requests"| T
    P2 <-->|"films, details, people"| D2

    U -->|"ratings, diary entries, reviews, lists, photo"| P3
    P3 -->|"cinemas, diaries, statistics"| U
    P3 <-->|"profile data"| D3
    P3 <-->|"photo files"| D9

    U -->|"match requests"| P4
    P4 -->|"film twins, recommendations"| U
    P4 <-->|"matches, model"| D4

    U -->|"messages, room actions"| P5
    P5 -->|"messages, live updates"| U
    P5 <-->|"rooms, members, messages"| D5

    U -->|"nights, events, votes"| P6
    P6 -->|"night and event cards, results"| U
    P6 <-->|"nights, votes, events"| D6

    U -->|"reports"| P7
    M -->|"moderation decisions, word lists, blocked domains"| P7
    P7 -->|"queue items, decision history"| M
    P7 <-->|"queue items, reports, flags"| D7

    P8 -->|"notifications"| U
    P8 <-->|"notifications"| D8
```

Eight processes, one per area, each with its store; external flows match Level 0.

```mermaid
flowchart LR
    P1(("1.0<br/>Manage identity<br/>and access"))
    P2(("2.0<br/>Maintain the<br/>film catalogue"))
    P3(("3.0<br/>Keep cinemas<br/>and diaries"))
    P4(("4.0<br/>Match tastes<br/>and recommend"))
    P5(("5.0<br/>Run chat rooms"))
    P6(("6.0<br/>Plan nights<br/>and events"))
    P7(("7.0<br/>Moderate content"))
    P8(("8.0<br/>Notify users"))

    P1 -->|"answers to access questions"| P3 & P4 & P5 & P6
    P1 -->|"account deletion<br/>(one transaction)"| P3 & P4 & P5 & P6 & P7 & P8
    P2 -->|"film summaries"| P3 & P4 & P6
    P3 -->|"ratings"| P4
    P4 -->|"group candidates"| P6
    P5 -->|"room membership"| P6
    P3 & P5 & P6 -->|"texts to check, content copies"| P7
    P7 -->|"removals"| P3 & P5 & P6
    P7 -->|"moderator suspensions"| P1
    P1 & P2 & P3 & P4 & P5 & P6 & P7 -.->|"events"| P8
```

Solid arrows are calls; dashed arrows are events. Account deletion reaches every area in one transaction (NFR-39).

#### 5.3.3 Level 2 — process 1.0 Manage identity and access

```mermaid
flowchart LR
    U["Guest / Registered user"]
    A["Admin"]
    O["Operator"]
    GS["Google Sign-In"]
    ES["E-mail service"]
    OP["3.0–6.0<br/>Other processes"]
    P5["5.0 Run chat rooms"]
    P7["7.0 Moderate content"]
    P8["8.0 Notify users"]

    S11(("1.1<br/>Register and<br/>verify e-mail"))
    S12(("1.2<br/>Authenticate and<br/>keep sessions"))
    S13(("1.3<br/>Recover and change<br/>credentials"))
    S14(("1.4<br/>Delete an<br/>account"))
    S15(("1.5<br/>Manage privacy<br/>and blocks"))
    S16(("1.6<br/>Decide access"))
    S17(("1.7<br/>Administer users<br/>and blue ticks"))

    D11[("D1.1 Users")]
    D12[("D1.2 Sessions and<br/>refresh tokens")]
    D13[("D1.3 E-mail tokens")]
    D14[("D1.4 Suspensions and<br/>role changes")]
    D15[("D1.5 Privacy settings<br/>and blocks")]
    D16[("D1.6 Verification<br/>requests")]
    M1[("M1 Rate-limit counters,<br/>tickets, hand-off codes<br/>(in memory)")]

    U -->|"registration details, verification link"| S11
    S11 -->|"verification e-mail, attempt notice"| ES
    S11 <-->|"new account, verified flag"| D11
    S11 <-->|"verification tokens"| D13

    U -->|"credentials, refresh token, hand-off code"| S12
    GS -->|"ID token claims, signing keys"| S12
    S12 -->|"access and refresh tokens, WebSocket ticket"| U
    D11 -->|"account and password hash"| S12
    S12 -->|"new or linked Google account"| D11
    S12 <-->|"sessions, rotated tokens"| D12
    S12 <-->|"counters, tickets, codes"| M1

    U -->|"e-mail address, reset link, new password, new username, country"| S13
    S13 -->|"reset e-mail, password-changed notice"| ES
    S13 <-->|"password hash, username, country"| D11
    S13 <-->|"reset tokens"| D13
    S13 -->|"ended sessions"| D12

    U -->|"deletion confirmation"| S14
    S14 -->|"account removed"| D11
    S14 -->|"ended sessions"| D12
    S14 -->|"user's rows removed"| D13 & D14 & D15 & D16
    S14 -->|"user's data removed"| OP
    S14 -->|"room hand-over first"| P5
    S14 -->|"user's data removed or anonymised"| P7
    S14 -->|"user's data removed, sessions revoked"| P8

    U -->|"privacy levels, twin switch, blocks"| S15
    S15 <-->|"settings, blocks"| D15

    OP -->|"access question"| S16
    S16 -->|"access decisions"| OP
    D11 -->|"role, verified e-mail"| S16
    D12 -->|"session state"| S16
    D14 -->|"active suspensions"| S16
    D15 -->|"privacy levels, blocks"| S16

    A -->|"role changes, suspensions, verification decisions"| S17
    S17 -->|"user list, user history, applications, statistics"| A
    U -->|"blue tick application"| S17
    S17 -->|"application status"| U
    O -->|"e-mail address of the first Admin"| S17
    P7 -->|"moderator suspensions"| S17
    S17 <-->|"suspensions, role changes"| D14
    S17 <-->|"applications"| D16
    S17 -->|"new role"| D11
    S17 -->|"suspension and role events"| P8
```

Process 1.0 in seven subprocesses; flows match Level 1.

