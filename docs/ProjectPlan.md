# Software Engineering — Project Plan

## Cover Page

| Field | Details |
|---|---|
| **Course** | BLG 411E - Software Engineering |
| **Report name** | Project Plan |
| **Project title** | Solaris |
| **Group name / number** | Düşler Tiyatrosu |
| **Group members** | Yavuz Selim Kara — 150220032, Ahmet Enes Çiğdem — 150220079, Ali Eren Çiftçi — 150220022, Emre Yazıcı — 150220063, Taha Çali — 150220050, Mehmet Akif Dündar — 150220015 |
| **Instructor** | Prof. Dr. Tolga Ovatman, Assoc. Prof. Dr. Ayşe Tosun Kühn |
| **Submission date** | 2026-10-26 |
| **Document version** | 1.1 (2026-11-18): T-01 and T-15 re-estimated, optional scope added, e-mail service added as a dependency and a risk, after the review of the Requirements Specification; the "Coming Soon" wall removed from the Cinema Profile (the watchlist is shown on the profile instead, and its unreleased films are marked "Coming soon" with their release date). Here the Plan differs from the Charter (submitted on 2026-10-11), which lists the wall as a difference from Letterboxd: the general "Coming Soon" page (T-06) already lists every upcoming release, so the profile shows the films the user plans to see instead. The profile keeps its cinema identity through the lobby's poster wall and the shelves. Updated on 2026-11-25: the spoiler rules agreed on #59 are added (WBS-11.4 and WBS-15.3, 1.35 man-weeks), three Could requirements join the optional scope, and the real date of the early version of WBS-1.1 is recorded. |

---

## 1. Introduction

### 1.1 Scope

**Project overview:**  
Film lovers log films on platforms like Letterboxd, but these platforms do not help them meet people with similar taste or watch films together. Solaris is a social film platform for film enthusiasts, students and friend groups. Every user's profile is their own small cinema. Users log and review films, are matched with people who share their taste, talk in chat rooms, and plan online Movie Nights and in-person Film Events together. Solaris is delivered as a web app (React) and a mobile app (Flutter) on a shared Rust backend.

**In scope:**
- Cinema Profile: lobby with favorite film posters, shelves of watched films, custom lists, the watchlist, visiting other cinemas, profile photo upload
- Taste Matching: similarity score, "find your film twin", shared favorites, "loved by them, not seen by you", mutual approval before messaging
- Chat Rooms:
  - user-created public rooms (verified users only) and private rooms (invite code)
  - up to 100 members per room, room moderators
  - spoiler tagging
  - private messages between matches
- Movie Nights: online, group film suggestions, swipe voting, start countdown, live chat in the room
- Film Events: in person, for a film in theaters or at a festival; festival and ticket links, ticket card shown on the home screen as a reminder
- Verified Accounts: blue tick application, admin approval and revocation
- Recommendations: personalized, "also liked", group recommendations for Movie Nights
- Authorization & Security: User / Moderator / Admin roles, privacy levels, blocking, reporting, rate limiting, OWASP Top 10 protection
- Upcoming Releases: "Coming Soon" page, Turkish release dates, release reminders
- Authentication: registration and login, Google sign-in, password reset, access and refresh tokens
- Film Database: TMDB import, film, director and actor pages, search and filtering, "Where to watch" platform links (Turkey by default, changeable)
- Watch Diary & Reviews: logging, ratings, reviews, watchlist, yearly statistics
- Content Moderation: spam and profanity filter, checking shared links, moderator review queue, content removal and suspension
- Notifications: in-app notifications for matches, messages, invitations, votes, reminders
- Admin Panel (web only): user and role management, direct suspension, verification requests, platform statistics
- Every user-facing feature works in desktop and mobile browsers and in the iOS / Android app

**Optional scope:**  
These features are specified in the Requirements Specification with the priority **Could**. They are not part of the estimates in Section 3. Their owner builds them only after all of their Must and Should work is merged and if they can finish them before the feature freeze (2026-12-10); otherwise they are dropped and the schedule does not change.
- Passkey login on the web (FR-01.16, T-01)
- Deleting notifications older than 90 days (FR-12.8, T-12)
- "Participants only" live chat during a Movie Night (FR-13.14, T-13 with T-11)
- A personal film clock for each participant of a live Movie Night (FR-13.15, T-13)
- Spoilers revealed by film position in a live Movie Night's chat (FR-11.18, T-11 with T-13)

**Out of scope:**
- Streaming, hosting or synchronized playback of films
- Cinema showtimes and ticket sales (only external links are shared)
- Video or voice calls
- User-submitted film metadata outside of TMDB
- Advertisements

**Assumptions and constraints:**
- **Time:**
  - Development and testing run from 2026-10-26 to 2026-12-11 (7 weeks). Feature work is frozen on 2026-12-10; the final regression test runs on 2026-12-10 and 2026-12-11.
  - The last two weeks before the codebase deadline (2026-12-14 to 2026-12-25) are a **buffer**. Only the Software Test Report, demo and presentation preparation, and bug fixes are done in them.
  - Four course reports are due in this period.
- **Team:** six students. During development, the planned load is on average 0.88–1.09 FTE per member (Section 4.2).
- **Ownership:** each member owns their features end to end. They design the feature's UI/UX and build its backend, web and mobile parts. The shared design system is built by the whole team. The order is API → web → mobile, and the mobile part follows the web part within two weeks.
- **Test-first:**
  - For every activity, the owner writes the tests before the code, based on the acceptance criteria: unit and API tests, and E2E scenarios for user flows.
  - A pull request is merged only when it contains these tests, they pass in CI and the PR is reviewed.
  - A feature counts as done only when all three parts and their tests are finished.
  - Cross-feature integration testing is done by Ahmet Enes Çiğdem, who is also the quality owner.
- **Technology:**
  - Backend: Rust (Axum). No team member has used Rust before, so every backend estimate includes a learning overhead.
  - Database and storage: PostgreSQL and Storage on Supabase
  - Web: React, Vite, TypeScript, Tailwind CSS, Motion
  - Mobile: Flutter
  - Data: TMDB API
  - E-mail: an external e-mail service over SMTP sends the account e-mails (verification, password reset and security notices). Staging uses a project Gmail account until the project has a domain; production then uses Resend. Development and tests use a local mail catcher, so they do not depend on the service (ADR 0014).
- **Budget:** none. Only free tiers are used (Supabase, cloud VM, TMDB, e-mail service).
- **AI tools:** Claude / Claude Code and ChatGPT are used for code, documentation and UI design. Their effect is included in the estimates.

### 1.2 Deliverables

| Deliverable ID | Deliverable name | Description / contents | Acceptance criterion |
|---|---|---|---|
| D-01 | Web application | React + TypeScript app with all user-facing screens, plus the admin and moderation screens | Every in-scope feature can be used in the browser on desktop and mobile widths |
| D-02 | Mobile application | Flutter app for iOS and Android with all user-facing features, plus release builds | Every user-facing feature works on Android and iOS test devices with the release build |
| D-03 | Backend API | Rust (Axum) REST API and WebSocket server, including the recommendation / matching engine and the moderation filter | All endpoints are documented and pass their tests; role, privacy and block rules are enforced on the server |
| D-04 | Database & data pipeline | Supabase PostgreSQL schema and migrations, TMDB import and sync, Supabase Storage for images, test and demo data | Migrations run from scratch; the seed film catalogue is imported and searchable; test and demo data load with one command |
| D-05 | Test suite, CI/CD & deployment | Unit and API tests written test-first, cross-feature integration tests, E2E tests; GitHub Actions pipeline from week 1; staging and production deployment | Every pull request runs the pipeline and is merged only with passing tests; the final regression passes on web, Android and iOS by 2026-12-11; production runs the main branch |
| D-06 | Documentation & demo | Course reports, API documentation, README, demo script and presentation | Each report is submitted on time; the project runs locally by following the README; the demo runs on production |

### 1.3 Functional Requirements / Tasks

| Task ID | Functional requirement / task | Description | Related deliverable ID(s) |
|---|---|---|---|
| T-01 | Authentication | Registration, login, Google sign-in, password reset, access and refresh tokens | D-01, D-02, D-03 |
| T-02 | Authorization & Security | Roles, privacy levels, blocking, reporting, rate limiting, OWASP protection | D-01, D-02, D-03 |
| T-03 | Verified Accounts | Blue tick application; admin approval, rejection and revocation; verified users can open public rooms | D-01, D-02, D-03 |
| T-04 | Admin Panel | User and role management, direct suspension, verification requests, platform statistics (web only) | D-01, D-03 |
| T-05 | Film Database & Where to Watch | TMDB import and sync; film, director and actor pages; search and filters; platform icons that link to a search on the platform | D-01, D-02, D-03, D-04 |
| T-06 | Upcoming Releases | "Coming Soon" page, Turkish release dates, release reminders for watchlist films | D-01, D-02, D-03, D-04 |
| T-07 | Cinema Profile | Lobby, shelves, custom lists, the watchlist on the profile, visiting other cinemas, profile photo upload | D-01, D-02, D-03 |
| T-08 | Watch Diary & Reviews | Logging, ratings, reviews, watchlist, yearly statistics | D-01, D-02, D-03 |
| T-09 | Taste Matching | Similarity score, film twin, shared favorites, mutual approval | D-01, D-02, D-03 |
| T-10 | Recommendations | Personalized, "also liked" and group recommendations | D-01, D-02, D-03 |
| T-11 | Chat Rooms & Private Messages | Public and private rooms, invite codes, 100-member limit, room moderators, spoiler tags, private messages | D-01, D-02, D-03 |
| T-12 | Notifications | In-app notifications for every social and reminder event | D-01, D-02, D-03 |
| T-13 | Movie Nights | Group film suggestions, swipe voting, start countdown, live chat in the room | D-01, D-02, D-03 |
| T-14 | Film Events | Screening option (film, date, time, venue), festival and ticket links, ticket card and home-screen reminder | D-01, D-02, D-03 |
| T-15 | Content Moderation | Spam and profanity filter, link checking, moderator queue, removal and suspension (web only) | D-01, D-03 |
| T-16 | Setup, Infrastructure & Release | DB schema, CI/CD and staging, web and Flutter app shells, design system, WebSocket base, production deployment, mobile release builds | D-01, D-02, D-03, D-04, D-05 |
| T-17 | Testing & Integration | Test-first strategy, E2E tests, cross-feature integration testing, test and demo data | D-04, D-05 |
| T-18 | Project Management & Documentation | Project management, course reports, API docs and README, demo and presentation preparation | D-06 |

### 1.4 Non-functional Issues

| Quality attribute | Requirement / concern | How it will be assessed |
|---|---|---|
| Security | <ul><li>Passwords are hashed.</li><li>Access tokens are short-lived and refresh tokens rotate.</li><li>Roles, privacy, block rules and private-room access are checked on the server.</li><li>Rate limiting is applied.</li><li>OWASP Top 10 protections are in place.</li><li>No secrets are shared with AI tools.</li></ul> | <ul><li>Tests for role, privacy and block rules</li><li>OWASP checklist review</li><li>Dependency scanning in CI</li></ul> |
| Performance | <ul><li>API p95 response time under 300 ms.</li><li>Recommendations in under 1 s.</li><li>Chat messages delivered in under 500 ms.</li><li>Profile photos compressed before upload.</li></ul> | Load test on staging |
| Usability | <ul><li>Consistent cinema theme on web and mobile.</li><li>Works from 360 px wide screens up to desktop.</li><li>WCAG AA color contrast.</li></ul> | Lighthouse score and a short usability test with students |
| Reliability | <ul><li>Film pages work from the cache when TMDB is down.</li><li>Recommendations fall back to popular films.</li><li>Chat messages are stored before they are delivered.</li></ul> | Integration tests with TMDB turned off |
| Maintainability | <ul><li>One owner per feature.</li><li>Test-first: tests are written before the code they check.</li><li>Every PR is reviewed and passes CI (including Rust clippy and tests).</li><li>The API contract is documented.</li></ul> | GitHub Actions results, branch protection and the quality owner's PR checks |

---

## 2. Project Plan — Work Breakdown Structure (WBS)

**T = Tiny · S = Small · M = Medium · L = Large · XL = Extra-large**

| WBS activity ID | Parent task ID | Activity / subtask | Description / completion condition | Size (T/S/M/L/XL) |
|---|---|---|---|---|
| WBS-1.1 | T-01 | Auth backend | Users table, registration with e-mail verification, login, Google sign-in, password reset and change, sessions with rotating refresh tokens, logout from all devices, account e-mails through the e-mail service. Done when the API tests, written first, pass | L |
| WBS-1.2 | T-01 | Auth web | Login, registration, e-mail verification, forgotten-password, reset and password-change screens. Done when they are connected to the API | M |
| WBS-1.3 | T-01 | Auth mobile | Same screens in Flutter, plus username and Google-account settings, with secure token storage | M |
| WBS-2.1 | T-02 | Authorization backend | Roles, privacy levels, blocking, reporting, rate limiting. Done when the rule tests, written first, pass | L |
| WBS-2.2 | T-02 | Authorization web | Privacy settings, block and report actions | S |
| WBS-2.3 | T-02 | Authorization mobile | Same screens in Flutter | S |
| WBS-3.1 | T-03 | Verified Accounts backend | Application, approval, rejection and revocation API; blue tick on profiles | S |
| WBS-3.2 | T-03 | Verified Accounts web | Application form and blue tick badge | S |
| WBS-3.3 | T-03 | Verified Accounts mobile | Application form and badge in Flutter | T |
| WBS-4.1 | T-04 | Admin backend | User and role management, suspension, statistics API | S |
| WBS-4.2 | T-04 | Admin web | Admin screens for users, roles, verification requests and statistics | M |
| WBS-5.1 | T-05 | TMDB import & sync | Imports films, people, credits and watch providers. Done when the seed catalogue is in the DB | M |
| WBS-5.2 | T-05 | Film API | Detail pages, search, filters and "Where to watch" links with country selection | M |
| WBS-5.3 | T-05 | Film web | Film, director and actor pages, search, platform icons | M |
| WBS-5.4 | T-05 | Film mobile | Same screens in Flutter; platform icons open the platform's app | M |
| WBS-6.1 | T-06 | Upcoming backend | "Coming Soon" list, Turkish release dates, release reminder job | S |
| WBS-6.2 | T-06 | Upcoming web | "Coming Soon" page with genre filter | S |
| WBS-6.3 | T-06 | Upcoming mobile | "Coming Soon" screen in Flutter | S |
| WBS-7.1 | T-07 | Profile backend | Favorites, shelves, lists, visiting other cinemas, photo upload to Supabase Storage | M |
| WBS-7.2 | T-07 | Profile web | Cinema lobby, shelves and the watchlist, with animations | M |
| WBS-7.3 | T-07 | Profile mobile | Lobby and shelves in Flutter | M |
| WBS-8.1 | T-08 | Diary backend | Log, rating, review, watchlist and yearly statistics API | M |
| WBS-8.2 | T-08 | Diary web | Diary, review, watchlist and statistics screens | M |
| WBS-8.3 | T-08 | Diary mobile | Diary, review and watchlist screens in Flutter | S |
| WBS-9.1 | T-09 | Matching engine | Rust rating matrix and similarity engine with a periodic job, plus the matching and approval API | L |
| WBS-9.2 | T-09 | Matching web | Film twin screen, shared favorites, approval | S |
| WBS-9.3 | T-09 | Matching mobile | Same screens in Flutter | S |
| WBS-10.1 | T-10 | Recommendations backend | Personalized, "also liked" and group (Movie Night) recommendations with a popular-films fallback | M |
| WBS-10.2 | T-10 | Recommendations web | "For you" shelf and "also liked" row | S |
| WBS-10.3 | T-10 | Recommendations mobile | Same in Flutter | S |
| WBS-11.1 | T-11 | Chat backend | Rooms, invite codes, member limit, room moderators, private messages, message storage | L |
| WBS-11.2 | T-11 | Chat web | Room list, room screen, private messages, spoiler blur | M |
| WBS-11.3 | T-11 | Chat mobile | Same screens in Flutter | M |
| WBS-11.4 | T-11 | Spoiler marks | Owner and room moderators mark a message as a spoiler, with its notification (FR-11.17); each user's marks are counted with the rule of FR-15.12 (one room moderator per day, three within 30 days) and a user who reaches the limit is handed to moderation; the action on the web and mobile chat screens | M |
| WBS-12.1 | T-12 | Notifications backend | Notification storage and real-time push | S |
| WBS-12.2 | T-12 | Notifications web | Notification center | S |
| WBS-12.3 | T-12 | Notifications mobile | Notification center in Flutter | S |
| WBS-13.1 | T-13 | Movie Night backend | Creation in a room or from a DM, candidates, swipe-vote logic, countdown | M |
| WBS-13.2 | T-13 | Movie Night web | Candidate cards, swipe voting, countdown, live chat during the film | M |
| WBS-13.3 | T-13 | Movie Night mobile | Same flow in Flutter | M |
| WBS-14.1 | T-14 | Film Event backend | Screening option, festival and ticket links, participants, ticket card | S |
| WBS-14.2 | T-14 | Film Event web | Event card in the room, ticket card, home-screen reminder | S |
| WBS-14.3 | T-14 | Film Event mobile | Same in Flutter | S |
| WBS-15.1 | T-15 | Moderation backend | Rust spam and profanity filter with flag-only mode, link checking, moderator queue that groups reports and flags, removal, moderator suspensions and decision history API | L |
| WBS-15.2 | T-15 | Moderation web | Moderator queue with remove and suspend actions, decision history, and screens for the word lists and the blocked-domain list | M |
| WBS-15.3 | T-15 | Spoiler queue items | A user handed over by WBS-11.4 opens a queue item, or joins the open one, with the marked messages and who marked them; shown on the moderator queue screen (FR-15.12) | S |
| WBS-16.1 | T-16 | Core DB schema | Shared tables (films, people, credits, ratings, rooms) and sqlx migrations on Supabase | M |
| WBS-16.2 | T-16 | CI/CD & staging | GitHub Actions running lint and tests for Rust, React and Flutter from the end of week 1; staging deployment by week 3 | M |
| WBS-16.3 | T-16 | Web app shell | React routing, API client, layout, test setup | S |
| WBS-16.4 | T-16 | Flutter app shell | Flutter project replacing the Expo scaffold; navigation, API client, theme, test setup | S |
| WBS-16.5 | T-16 | Design system | Cinema theme for web and Flutter: colors, typography, poster and shelf components; designed by the whole team | M |
| WBS-16.6 | T-16 | WebSocket base & room contract | Axum WebSocket server with token authentication and room subscriptions; room API contract shared with Movie Night and Film Event | M |
| WBS-16.7 | T-16 | Production deployment | Production stack on the VM with Docker Compose and Caddy (HTTPS), using the staging setup. Done when the main branch runs in production | T |
| WBS-16.8 | T-16 | Mobile release builds | Signed Android APK and iOS build installed on the test devices for the demo | T |
| WBS-17.1 | T-17 | Test-first strategy | Written by 2026-11-12, before the feature code it covers: test-first rules, definition of done, test levels and tools for Rust, React and Flutter. Led by the quality owner | S |
| WBS-17.2 | T-17 | E2E tests | Each member writes the E2E scenarios of their own flows before the screens and runs them as each part is merged. The full suite runs on web, Android and iOS after the feature freeze (2026-12-10). Results go into the Test Report | M |
| WBS-17.3 | T-17 | Integration testing | Cross-feature integration tests written from the API contracts before the features are merged, run on staging as features land, and a final regression on all three platforms on 2026-12-10 and 2026-12-11 | M |
| WBS-17.4 | T-17 | Test & demo data | Seed users, ratings, diaries, rooms, Movie Nights and Film Events, used by the tests from week 2 and by the demo | S |
| WBS-18.1 | T-18 | Project management | Weekly sync, progress tracking, report coordination | M |
| WBS-18.2 | T-18 | Requirement reports | Requirement Specification and Requirement Analysis reports | L |
| WBS-18.3 | T-18 | Software Design Report | Architecture, DB and UI design | M |
| WBS-18.4 | T-18 | Software Test Report | Joint report; each member writes the test plan and results of their own features | S |
| WBS-18.5 | T-18 | API docs & README | API documentation and setup guide | S |
| WBS-18.6 | T-18 | Demo & presentation prep | Demo script on production, rehearsal, presentation slides | M |

**WBS decomposition notes:**  
- Each feature task is split into **backend → web → mobile**, built by the same owner. Admin and moderation have no mobile part.
- Every feature activity includes the UI/UX design of its screens and its own tests, both done by the owner. The tests are written first.
- An activity is complete only when its tests pass in CI. CI runs from the end of week 1 (WBS-16.2), so this rule applies from the first feature pull request.
- T-17 adds the shared test-first strategy, the E2E suite, the cross-feature integration testing and the test data.
- T-16 is done in the first weeks, because every feature builds on it. Its release activities (WBS-16.7, WBS-16.8) run after the feature freeze.
- **Main dependencies:**
  - Core schema → TMDB import → Film API → Film web → Film mobile
  - WebSocket base → Chat backend → Chat web → Movie Night web
  - Matching engine → Recommendations → Movie Night candidates
  - E-mail service (external) → Auth backend (WBS-1.1): registration and password reset cannot be finished without it. It is an external dependency, like TMDB (risk R-13).

> **Course guideline note:** User stories for these subtasks will be written in the separate requirements document; this project plan defines and sizes the subtasks.

---

## 3. Estimates

Backend activities written in Rust include a 25% learning overhead (marked **+R**).

| WBS activity ID | Size | Estimated effort (man-weeks) | Basis / assumptions |
|---|---|---|---|
| WBS-1.1 | L | 1.8 | Re-estimated (v1.1): e-mail verification, account e-mails, rotating refresh tokens with reuse detection, logout from all devices, password and username change and Google account linking on top of standard auth and Google OAuth (+R) |
| WBS-1.2 | M | 0.72 | Re-estimated (v1.1): six screens instead of three forms |
| WBS-1.3 | M | 0.72 | Re-estimated (v1.1): six screens and the account settings in Flutter |
| WBS-2.1 | L | 1.8 | Rules touch every feature (+R) |
| WBS-2.2 | S | 0.36 | Settings screens |
| WBS-2.3 | S | 0.36 | Settings screens |
| WBS-3.1 | S | 0.45 | Simple application flow (+R) |
| WBS-3.2 | S | 0.36 | Form and badge |
| WBS-3.3 | T | 0.18 | Form and badge |
| WBS-4.1 | S | 0.45 | Mostly existing data (+R) |
| WBS-4.2 | M | 0.72 | Several admin tables |
| WBS-5.1 | M | 0.9 | Throttled TMDB import (+R) |
| WBS-5.2 | M | 0.9 | Search indexes and provider links (+R) |
| WBS-5.3 | M | 0.72 | Three page types |
| WBS-5.4 | M | 0.72 | Three page types in Flutter |
| WBS-6.1 | S | 0.45 | Reuses the TMDB import (+R) |
| WBS-6.2 | S | 0.36 | One page |
| WBS-6.3 | S | 0.36 | One screen |
| WBS-7.1 | M | 0.9 | Lists and file upload (+R) |
| WBS-7.2 | M | 0.72 | Custom themed UI |
| WBS-7.3 | M | 0.72 | Custom themed UI |
| WBS-8.1 | M | 0.9 | CRUD plus statistics queries (+R) |
| WBS-8.2 | M | 0.72 | Four screens |
| WBS-8.3 | S | 0.36 | Statistics screen is web only |
| WBS-9.1 | L | 1.8 | New Rust engine (+R) |
| WBS-9.2 | S | 0.36 | Two screens |
| WBS-9.3 | S | 0.36 | Two screens |
| WBS-10.1 | M | 0.9 | Reuses the engine from WBS-9.1 (+R) |
| WBS-10.2 | S | 0.36 | Widgets |
| WBS-10.3 | S | 0.36 | Widgets |
| WBS-11.1 | L | 1.8 | Largest real-time feature (+R) |
| WBS-11.2 | M | 0.72 | Real-time UI |
| WBS-11.3 | M | 0.72 | Real-time UI |
| WBS-11.4 | M | 0.9 | Added in v1.1 (#59): FR-11.17 with its notification (S, 0.45) and the chat part of FR-15.12 (about 0.45), screens and tests included (+R) |
| WBS-12.1 | S | 0.45 | Uses the WebSocket base (+R) |
| WBS-12.2 | S | 0.36 | One dropdown and list |
| WBS-12.3 | S | 0.36 | One screen |
| WBS-13.1 | M | 0.9 | Voting logic plus room integration (+R) |
| WBS-13.2 | M | 0.72 | Swipe interaction |
| WBS-13.3 | M | 0.72 | Swipe interaction |
| WBS-14.1 | S | 0.45 | Simple event model (+R) |
| WBS-14.2 | S | 0.36 | Cards |
| WBS-14.3 | S | 0.36 | Cards |
| WBS-15.1 | L | 1.8 | Re-estimated (v1.1): flag-only mode, a queue that groups reports and flags, re-checking content for newly blocked domains, moderator suspensions, decision history and editable word lists on top of the Turkish and English word lists (+R) |
| WBS-15.2 | M | 0.72 | Re-estimated (v1.1): queue, decision history and list-management screens |
| WBS-15.3 | S | 0.45 | Added in v1.1 (#59): the moderation part of FR-15.12; the dismiss and suspend actions already exist (FR-15.7) (+R) |
| WBS-16.1 | M | 0.72 | Shared by every feature |
| WBS-16.2 | M | 0.72 | Three toolchains; partly ready on develop |
| WBS-16.3 | S | 0.36 | Scaffold exists on develop |
| WBS-16.4 | S | 0.36 | New Flutter scaffold |
| WBS-16.5 | M | 0.72 | Two platforms, whole team, 0.12 man-weeks each |
| WBS-16.6 | M | 0.9 | Auth handshake and room pub/sub (+R) |
| WBS-16.7 | T | 0.18 | Same Compose stack as staging |
| WBS-16.8 | T | 0.18 | Flutter build and signing setup |
| WBS-17.1 | S | 0.36 | Rules and tooling, whole team, 0.06 man-weeks each |
| WBS-17.2 | M | 0.72 | Playwright and Flutter integration tests, 0.12 man-weeks each |
| WBS-17.3 | M | 0.72 | One member over six weeks, about 0.12 FTE |
| WBS-17.4 | S | 0.36 | Seed scripts reused by tests and the demo |
| WBS-18.1 | M | 0.72 | About 0.08 FTE over the project |
| WBS-18.2 | L | 1.44 | Two reports, whole team |
| WBS-18.3 | M | 0.72 | Whole team |
| WBS-18.4 | S | 0.36 | Compiled from test results, whole team |
| WBS-18.5 | S | 0.36 | Swagger docs are partly generated |
| WBS-18.6 | M | 0.72 | Whole team, 0.12 man-weeks each |
| **Total** | — | **43.20** | — |

**Estimation method:**  
Each feature estimate includes the owner's UI/UX design and tests. Sizes were converted to man-weeks with a fixed scale. The base values (T = 0.25, S = 0.5, M = 1, L = 2, XL = 3) were reduced by 28%:
- The team uses AI coding assistants.
- Test-first development reduces rework, because errors are found when the code is written.

| Size | T | S | M | L | XL |
|---|---|---|---|---|---|
| Man-weeks | 0.18 | 0.36 | 0.72 | 1.44 | 2.16 |

No team member has used Rust before. Every backend activity written in Rust therefore gets a **25% learning overhead** on top of the scale (S 0.36 → 0.45, M 0.72 → 0.9, L 1.44 → 1.8). This adds 3.78 man-weeks in total.

**Capacity:**
- **Development and testing (W1–W7, 2026-10-26 to 2026-12-11):** 41.96 man-weeks are planned. This is an average of about 1.00 FTE per member over 7 weeks.
- **Buffer (W8–W9, 2026-12-14 to 2026-12-25):** 1.24 man-weeks are planned (Test Report, demo and presentation preparation, project management). At 0.85 FTE, about 9 man-weeks remain for bug fixes and for any work that slips.

**Re-estimate in version 1.1:**  
The Requirements Specification made T-01 and T-15 larger than the tasks this plan first estimated, so five activities were re-estimated:
- WBS-1.1 M → L: e-mail verification, account e-mails, rotating refresh tokens with reuse detection, logout from all devices, password and username change and Google account linking (FR-01.1–FR-01.15).
- WBS-1.2 S → M: six screens and the account settings instead of three forms (FR-01.17).
- WBS-1.3 S → M: the same screens and settings in Flutter (FR-01.17, FR-01.18).
- WBS-15.1 M → L: flag-only mode, a queue that groups reports and flags, re-checking content for newly blocked domains, moderator suspensions, decision history and editable word lists (FR-15.1–FR-15.10).
- WBS-15.2 S → M: decision history and list-management screens next to the queue (FR-15.11).

Requirements with the priority Could are optional scope (Section 1.1) and are not estimated. The re-estimate adds 2.88 man-weeks (38.97 → 41.85). The work already planned in weeks 1–3 does not change; the extra work is planned from 2026-11-16 (Section 5.3).

**Spoiler rules in version 1.1 (#59, 2026-11-25):**
The Requirements Specification added two Should requirements for spoilers in chat. They are new activities, sized on #59:
- WBS-11.4 (M, 0.9): marking a message as a spoiler with its notification (FR-11.17, S, 0.45) and the chat part of FR-15.12 (about 0.45): storing who marked each message, counting the marks with the one-moderator-per-day rule and the 30-day window, and handing a user who reaches three marks to moderation.
- WBS-15.3 (S, 0.45): the moderation part of FR-15.12: the queue item with the marked messages and who marked them.

FR-15.12 is split between the chat and moderation owners, because the marks are created in chat. FR-11.18, FR-13.14 and FR-13.15 are Could and join the optional scope. The Should items add 1.35 man-weeks (41.85 → 43.20); both activities are planned from 2026-11-23 (Section 5.3).

**Effort versus duration:** If an activity requires **2 man-weeks** and **2 fully allocated team members** can work in parallel, its estimated duration is **1 week** (assuming no other constraints). In this plan, duration = effort ÷ allocation (Section 4.2).

---

## 4. Resources

### 4.1 Team Structure and Member Roles

Each member designs the UI/UX of their own features, builds their backend, web and mobile parts, and writes their tests before the code. The design system, the test-first strategy, the E2E tests and the Test Report are shared by the whole team. Cross-feature integration testing belongs to the quality owner.

| Member | Student ID | Role(s) | Main responsibilities |
|---|---|---|---|
| Yavuz Selim Kara | 150220032 | Product Owner · Owner of Taste Matching, Recommendations & Verified Accounts | <ul><li>T-09, T-10 (Rust engine), T-03</li><li>Test and demo data</li><li>Feature approval</li></ul> |
| Emre Yazıcı | 150220063 | Owner of Identity, Security & Admin | <ul><li>T-01, T-02, T-04</li><li>Security review of every feature</li></ul> |
| Taha Çali | 150220050 | Owner of Chat Rooms & Notifications | <ul><li>T-11, T-12</li><li>WebSocket base and room API contract</li><li>API docs and README</li></ul> |
| Mehmet Akif Dündar | 150220015 | Owner of Film Database & Upcoming Releases | <ul><li>T-05, T-06</li><li>DB schema, backups, CI/CD, staging and production deployment</li></ul> |
| Ahmet Enes Çiğdem | 150220079 | Project Manager · Quality Owner · Owner of Cinema Profile & Watch Diary | <ul><li>T-07, T-08</li><li>Project management</li><li>Test-first strategy and checks, cross-feature integration testing</li><li>Web app shell</li></ul> |
| Ali Eren Çiftçi | 150220022 | Owner of Movie Nights, Film Events & Moderation | <ul><li>T-13, T-14, T-15</li><li>Flutter app shell and mobile release builds</li></ul> |

### 4.2 Member-to-Activity Assignment

| WBS activity ID | Assigned member | Responsibility | Allocation to activity (FTE) |
|---|---|---|---|
| WBS-1.1 | Emre Yazıcı | Auth API | 0.32 until 11-13, then 0.25 |
| WBS-1.2 | Emre Yazıcı | Auth web screens | 0.23 until 11-13, then 0.36 |
| WBS-1.3 | Emre Yazıcı | Auth mobile screens | 0.33 |
| WBS-2.1 | Emre Yazıcı | Authorization API and rules | 0.5 |
| WBS-2.2 | Emre Yazıcı | Privacy, block and report web screens | 0.6 |
| WBS-2.3 | Emre Yazıcı | Privacy, block and report mobile screens | 0.36 |
| WBS-4.1 | Emre Yazıcı | Admin API | 0.56 |
| WBS-4.2 | Emre Yazıcı | Admin web screens | 0.28 |
| WBS-3.1 | Yavuz Selim Kara | Verification API | 0.32 |
| WBS-3.2 | Yavuz Selim Kara | Verification web | 0.45 |
| WBS-3.3 | Yavuz Selim Kara | Verification mobile | 0.3 |
| WBS-9.1 | Yavuz Selim Kara | Rust matching engine and API | 0.64 |
| WBS-9.2 | Yavuz Selim Kara | Matching web | 0.26 |
| WBS-9.3 | Yavuz Selim Kara | Matching mobile | 0.45 |
| WBS-10.1 | Yavuz Selim Kara | Recommendation API (incl. group) | 0.64 |
| WBS-10.2 | Yavuz Selim Kara | Recommendation web | 0.45 |
| WBS-10.3 | Yavuz Selim Kara | Recommendation mobile | 0.36 |
| WBS-17.4 | Yavuz Selim Kara | Test and demo data | 0.13 |
| WBS-5.1 | Mehmet Akif Dündar | TMDB import and sync | 0.64 |
| WBS-5.2 | Mehmet Akif Dündar | Film, search and provider API | 0.64 |
| WBS-5.3 | Mehmet Akif Dündar | Film web pages | 0.51 |
| WBS-5.4 | Mehmet Akif Dündar | Film mobile screens | 0.9 |
| WBS-6.1 | Mehmet Akif Dündar | Upcoming releases API and reminder job | 0.37 |
| WBS-6.2 | Mehmet Akif Dündar | "Coming Soon" web page | 0.45 |
| WBS-6.3 | Mehmet Akif Dündar | "Coming Soon" mobile screen | 0.3 |
| WBS-16.1 | Mehmet Akif Dündar | Core schema and migrations | 0.26 |
| WBS-16.2 | Mehmet Akif Dündar | CI/CD and staging | 0.24 |
| WBS-16.7 | Mehmet Akif Dündar | Production deployment | 0.45 |
| WBS-7.1 | Ahmet Enes Çiğdem | Profile API and photo upload | 0.38 |
| WBS-7.2 | Ahmet Enes Çiğdem | Cinema lobby web | 0.72 |
| WBS-7.3 | Ahmet Enes Çiğdem | Cinema lobby mobile | 0.45 |
| WBS-8.1 | Ahmet Enes Çiğdem | Diary API | 0.35 |
| WBS-8.2 | Ahmet Enes Çiğdem | Diary web | 0.51 |
| WBS-8.3 | Ahmet Enes Çiğdem | Diary mobile | 0.36 |
| WBS-16.3 | Ahmet Enes Çiğdem | Web app shell | 0.13 |
| WBS-17.3 | Ahmet Enes Çiğdem | Cross-feature integration testing | 0.12 |
| WBS-18.1 | Ahmet Enes Çiğdem | Project management | 0.08 |
| WBS-11.1 | Taha Çali | Chat API | 0.69 |
| WBS-11.2 | Taha Çali | Chat web | 0.9 |
| WBS-11.3 | Taha Çali | Chat mobile | 0.9 |
| WBS-11.4 | Taha Çali | Spoiler marks and their count | 0.35 |
| WBS-12.1 | Taha Çali | Notification service | 0.75 |
| WBS-12.2 | Taha Çali | Notification center web | 0.6 |
| WBS-12.3 | Taha Çali | Notification center mobile | 0.9 |
| WBS-16.6 | Taha Çali | WebSocket base and room contract | 0.32 |
| WBS-18.5 | Taha Çali | API docs and README | 0.36 |
| WBS-13.1 | Ali Eren Çiftçi | Movie Night API | 0.37 |
| WBS-13.2 | Ali Eren Çiftçi | Movie Night web | 0.9 |
| WBS-13.3 | Ali Eren Çiftçi | Movie Night mobile | 0.72 |
| WBS-14.1 | Ali Eren Çiftçi | Film Event API | 0.28 |
| WBS-14.2 | Ali Eren Çiftçi | Film Event web | 0.6 |
| WBS-14.3 | Ali Eren Çiftçi | Film Event mobile | 0.45 |
| WBS-15.1 | Ali Eren Çiftçi | Rust filter and moderation API | 0.32 until 11-13, then 0.25 |
| WBS-15.2 | Ali Eren Çiftçi | Moderator queue web | 0.28 |
| WBS-15.3 | Ali Eren Çiftçi | Spoiler queue items | 0.17 |
| WBS-16.4 | Ali Eren Çiftçi | Flutter app shell | 0.13 |
| WBS-16.8 | Ali Eren Çiftçi | Mobile release builds | 0.45 |
| WBS-16.5 | All members | Design system for web and mobile | 0.04 each |
| WBS-17.1 | All members | Test-first rules and tooling for own area (led by Ahmet Enes) | 0.02 each |
| WBS-17.2 | All members | E2E tests of own flows | 0.02 each |
| WBS-18.2 | All members | Requirement reports for own features | 0.06 each |
| WBS-18.3 | All members | Design report for own features | 0.06 each |
| WBS-18.4 | All members | Test Report section for own features | 0.06 each |
| WBS-18.6 | All members | Demo of own features, presentation | 0.06 each |

**Total effort per member:**

| Member | Own activities (man-weeks) | Share of team activities (man-weeks) | Total (man-weeks) | Share of total |
|---|---|---|---|---|
| Ali Eren Çiftçi | 7.02 | 0.84 | 7.86 | 18.2% |
| Emre Yazıcı | 6.93 | 0.84 | 7.77 | 18.0% |
| Taha Çali | 6.57 | 0.84 | 7.41 | 17.2% |
| Ahmet Enes Çiğdem | 6.12 | 0.84 | 6.96 | 16.1% |
| Mehmet Akif Dündar | 6.03 | 0.84 | 6.87 | 15.9% |
| Yavuz Selim Kara | 5.49 | 0.84 | 6.33 | 14.6% |
| **Total** | **38.16** | **5.04** | **43.20** | **100%** |

**Availability or allocation constraints:**  
- All members are part-time students.
- In W1–W7, the average planned load per member is 0.88–1.09 FTE.
- After the re-estimate and the spoiler rules of version 1.1, Emre, Ali Eren and Taha carry the extra work themselves. From 2026-11-16 to the feature freeze, Emre's load is about 1.4 FTE (highest week 1.49 FTE, week 4) and Ali Eren's about 1.4 FTE (highest week 1.57 FTE, week 6). Taha's load is about 1.4 FTE in weeks 5 and 6 (highest week 1.42 FTE, week 5). To spread Emre's load, WBS-4.2 starts on 2026-11-23, after WBS-3.1 is finished. The team accepts this load as a known risk (R-06); the other members stay at or below 1.10 FTE in every week.
- Yavuz is the first backup for Emre's, Ali Eren's and Taha's work (R-06): his load stays at or below 1.06 FTE and drops to 0.21 FTE in week 7. Backup work he takes on is added to his load when the risk contingency is used.
- In the buffer weeks, the planned load is about 0.1–0.2 FTE. The rest is kept free for bug fixes and slips.
- Report deadline weeks add documentation work (WBS-18.x).
- Ahmet Enes carries project management and integration testing on top of two features. Ali Eren (7.86 man-weeks) and Emre (7.77) have the highest total loads after version 1.1.

---

## 5. Schedule

| Week | W1 | W2 | W3 | W4 | W5 | W6 | W7 | W8 | W9 |
|---|---|---|---|---|---|---|---|---|---|
| Starts | 10-26 | 11-02 | 11-09 | 11-16 | 11-23 | 11-30 | 12-07 | 12-14 | 12-21 |
| Phase | Development & testing | Development & testing | Development & testing | Development & testing | Development & testing | Development & testing | Freeze 12-10, final regression | Buffer | Buffer |

### 5.1 PERT Chart — Activity Sequence

```mermaid
flowchart LR
    S((Start)) --> DB["WBS-16.1<br/>Core DB schema<br/>W1–W3"]
    S --> SH["WBS-16.3 / 16.4 / 16.5<br/>App shells, design system<br/>W1–W3"]
    S --> WS["WBS-16.6<br/>WebSocket base & room contract<br/>W1–W3"]
    S --> TS["WBS-17.1<br/>Test-first strategy<br/>W1–W3"]
    S --> CI["WBS-16.2<br/>CI/CD & staging<br/>W1–W3"]
    S --> TD["WBS-17.4<br/>Test & demo data<br/>W1–W3"]
    S --> DOC["WBS-18.1–18.3<br/>PM & reports"]

    S --> AU["WBS-1.1–1.3<br/>Authentication<br/>W1–W7"]
    AU --> AZ["WBS-2.1–2.3<br/>Authorization<br/>W2–W7"]
    AU --> VA["WBS-3.1–3.3<br/>Verified Accounts<br/>W2–W7"]
    AU --> AD["WBS-4.1–4.2<br/>Admin Panel<br/>W4–W7"]
    VA -. "4.2" .-> AD

    DB --> TM["WBS-5.1<br/>TMDB import<br/>W2–W3"]
    TM --> FA["WBS-5.2<br/>Film API<br/>W4–W5"]
    FA --> FW["WBS-5.3<br/>Film web<br/>W5–W6"]
    FW --> FM["WBS-5.4<br/>Film mobile<br/>W6–W7"]
    TM --> UR["WBS-6.1–6.3<br/>Upcoming Releases<br/>W4–W7"]
    S --> PR["WBS-7.1–7.3<br/>Cinema Profile<br/>W1–W7"]
    DB --> DI["WBS-8.1–8.3<br/>Watch Diary<br/>W2–W7"]

    S --> ME["WBS-9.1<br/>Matching engine<br/>W1–W3"]
    ME --> MA["WBS-9.2–9.3<br/>Matching web & mobile<br/>W4–W6"]
    ME --> RE["WBS-10.1–10.3<br/>Recommendations<br/>W4–W7"]

    WS --> CB["WBS-11.1<br/>Chat backend<br/>2.6w"]
    CB --> CW["WBS-11.2<br/>Chat web<br/>0.8w"]
    CW --> CM["WBS-11.3<br/>Chat mobile<br/>W6"]
    WS --> NO["WBS-12.1–12.3<br/>Notifications<br/>W5–W7"]
    WS --> MB["WBS-13.1<br/>Movie Night backend<br/>W2–W5"]
    MB --> MW["WBS-13.2<br/>Movie Night web<br/>0.8w"]
    CW --> MW
    RE --> MW
    MW --> MM["WBS-13.3<br/>Movie Night mobile<br/>1w"]
    WS --> FE["WBS-14.1–14.3<br/>Film Events<br/>W2–W5"]
    S --> MO["WBS-15.1–15.2<br/>Moderation<br/>W1–W7"]
    CB --> SM["WBS-11.4<br/>Spoiler marks<br/>W5–W7"]
    MO --> SQ["WBS-15.3<br/>Spoiler queue items<br/>W5–W7"]

    FM --> FRZ{{"Feature freeze<br/>2026-12-10"}}
    AZ --> FRZ
    VA --> FRZ
    AD --> FRZ
    UR --> FRZ
    PR --> FRZ
    DI --> FRZ
    MA --> FRZ
    CM --> FRZ
    NO --> FRZ
    MM --> FRZ
    FE --> FRZ
    MO --> FRZ
    SM --> FRZ
    SQ --> FRZ
    TS --> FRZ
    CI --> FRZ
    TD --> FRZ

    FRZ --> REG["WBS-17.2 / 17.3<br/>Final E2E & integration regression<br/>0.4w"]
    FRZ --> REL["WBS-16.7 / 16.8 / 18.5<br/>Production, mobile builds, API docs<br/>W7"]
    REG --> DONE((Development done<br/>2026-12-11))
    REL --> DONE
    DOC --> DONE
    DONE --> BUF["Buffer W8–W9<br/>WBS-18.4 Test Report<br/>WBS-18.6 Demo & presentation<br/>bug fixes"]
    BUF --> F((Codebase<br/>2026-12-25))

    classDef critical fill:#ffe1e1,stroke:#d33,stroke-width:3px;
    class WS,CB,CW,MW,MM,FRZ,REG,DONE critical;
```

**PERT notes (activity durations and dependencies):**  
- Duration = effort ÷ allocation. For example, WBS-11.1 is 1.8 man-weeks at 0.69 FTE, which takes about 2.6 weeks.
- Every web activity depends on the web app shell (WBS-16.3). Every mobile activity depends on the Flutter shell (WBS-16.4). All UI activities use the design system (WBS-16.5). Every feature's tests follow the test-first strategy (WBS-17.1) and run in CI (WBS-16.2). These edges are left out of the chart to keep it readable.
- The users table is created at the start of WBS-1.1, and all features use it. WBS-2.1, WBS-3.1 and WBS-4.1 depend only on the early version of WBS-1.1 (users table and login endpoint), so the extra T-01 work of version 1.1 runs next to them and does not delay them. Status on 2026-11-25: this early version reached `develop` on 2026-11-19 (#69), planned for 2026-11-03 and three days after the limit of 2026-11-16. So WBS-3.1 and WBS-4.2 move by three days and the contingency of R-06 applies; WBS-3.1 (the verification backend) reached `develop` on 2026-11-24 (#66). The Gantt chart keeps the planned dates.
- WBS-1.1 and WBS-15.1 have a second Gantt bar from 2026-11-16 for the work added by the re-estimate; WBS-1.2 has a second bar when the e-mail verification and reset endpoints are ready.
- The setup activities deliver a first usable version before they are finished. Their successors depend on that version:

| Setup activity | Early version | Date | Activities that start on it |
|---|---|---|---|
| WBS-16.3 Web app shell | Routing and API client running | 2026-11-02 | WBS-1.2 |
| WBS-1.1 Auth backend | Users table and login endpoint | 2026-11-03 (reached `develop` on 2026-11-19) | WBS-1.2, WBS-2.1, WBS-3.1 |
| WBS-16.6 WebSocket base | Token handshake and room API contract | 2026-11-03 | WBS-11.1, WBS-13.1, WBS-14.1 |
| WBS-16.1 Core DB schema | First migration (films, people, credits) | 2026-11-04 | WBS-5.1, WBS-8.1 |
- Movie Night and Film Event backends are built against the room API contract from WBS-16.6. They do not wait for the full chat backend.
- WBS-11.4 and WBS-15.3 are built at the same time against the hand-over from chat to moderation specified on #79.
- The matching engine starts with the seeded ratings from WBS-17.4 and switches to real diary data when WBS-8.1 is ready.
- Integration testing (WBS-17.3) runs from week 2 to the end of week 7. Its tests are written from the API contracts before the features are merged.

### 5.2 Critical Path and Total Project Duration

**Critical path (in activity order):**  
`WBS-16.6 (room contract) → WBS-11.1 → WBS-11.2 → WBS-13.2 → WBS-13.3 → Feature freeze → WBS-17.2 / WBS-17.3 final regression`

| Critical-path activity ID | Duration (weeks) | Reason it is critical |
|---|---|---|
| WBS-16.6 (room contract) | 1.2 | Chat cannot start without the WebSocket handshake and room contract; the full WebSocket base is due on 2026-11-12 |
| WBS-11.1 | 2.6 | Largest Rust activity; Movie Nights and Film Events live inside chat rooms |
| WBS-11.2 | 0.8 | Movie Night web reuses the chat room screen for its live chat |
| WBS-13.2 | 0.8 | The mobile part follows the web part |
| WBS-13.3 | 1 | Last activity of the chain; ends on 2026-12-08 |
| WBS-17.2 / WBS-17.3 (final regression) | 0.4 | The full E2E and integration regression must pass on all three platforms before 2026-12-11 |

**Total project schedule:**
- **Development and testing:** **7 weeks**, from **2026-10-26** to **2026-12-11**.
- **Buffer:** **2 weeks**, from **2026-12-14** to the codebase deadline on **2026-12-25**.

**Critical-path explanation:**  
- The critical path is the longest chain of dependent activities in the PERT network, and its activities have zero slack.
- It runs through the real-time chain WebSocket → Chat → Movie Night. It ends on 2026-12-08, which leaves 0.2 weeks before the fixed feature freeze.
- Two other chains have the same length and are watched in the same way:
  - WBS-1.1 (users table) → WBS-2.1 → WBS-2.2 → WBS-2.3 (Authorization). The re-estimate of WBS-1.1 does not lengthen this chain, because WBS-2.1 starts on the early version of WBS-1.1. The rest of WBS-1.1 and WBS-1.3 end on 2026-12-09, so T-01 also has no float before the freeze. If the chain slips, the optional scope of T-01 (passkeys) is dropped first, then the risk contingency of R-06 applies.
  - WBS-16.1 (first migration) → WBS-5.1 → WBS-5.2 → WBS-5.3 → WBS-5.4 (Film Database)
- WBS-9.1 → WBS-10.1 → WBS-13.2 is near-critical, because Movie Night web also needs the group recommendations.
- A slip on the critical path is first absorbed by the buffer weeks. The codebase deadline moves only if more than two weeks are lost.

### 5.3 Gantt Chart — Project Timeline

```mermaid
gantt
    title Solaris — Development Schedule
    dateFormat YYYY-MM-DD
    axisFormat %d %b

    section Milestones
    Requirement Specification :milestone, 2026-11-02, 0d
    Requirement Analysis      :milestone, 2026-11-23, 0d
    Software Design           :milestone, 2026-12-07, 0d
    Feature freeze            :milestone, 2026-12-10, 0d
    Development done          :milestone, 2026-12-11, 0d
    Software Test             :milestone, 2026-12-21, 0d
    Codebase                  :milestone, 2026-12-25, 0d

    section Emre
    WBS-1.1 Auth backend      :2026-10-26, 2026-11-13
    WBS-1.2 Auth web          :2026-11-03, 2026-11-13
    WBS-2.1 Authz backend     :2026-11-03, 2026-11-27
    WBS-1.1 Auth backend (e-mail, sessions) :2026-11-16, 2026-12-10
    WBS-4.1 Admin backend     :2026-11-16, 2026-11-20
    WBS-1.2 Auth web (verification, reset) :2026-11-18, 2026-11-25
    WBS-2.2 Authz web         :2026-11-27, 2026-12-02
    WBS-4.2 Admin web         :2026-11-23, 2026-12-10
    WBS-2.3 Authz mobile      :2026-12-02, 2026-12-09
    WBS-1.3 Auth mobile       :2026-11-25, 2026-12-10

    section Yavuz
    WBS-9.1 Matching engine   :2026-10-26, 2026-11-13
    WBS-17.4 Test & demo data :2026-10-26, 2026-11-13
    WBS-3.1 Verified backend  :2026-11-05, 2026-11-16
    WBS-10.1 Recs backend     :2026-11-16, 2026-11-25
    WBS-9.2 Matching web      :2026-11-16, 2026-11-25
    WBS-9.3 Matching mobile   :2026-11-25, 2026-12-01
    WBS-10.2 Recs web         :2026-11-25, 2026-12-01
    WBS-3.2 Verified web      :2026-11-30, 2026-12-04
    WBS-10.3 Recs mobile      :2026-12-01, 2026-12-08
    WBS-3.3 Verified mobile   :2026-12-04, 2026-12-09

    section Mehmet
    WBS-16.1 DB schema        :2026-10-26, 2026-11-13
    WBS-16.2 CI/CD & staging  :2026-10-26, 2026-11-16
    WBS-5.1 TMDB import       :2026-11-04, 2026-11-13
    WBS-5.2 Film API          :2026-11-16, 2026-11-25
    WBS-6.1 Upcoming backend  :2026-11-16, 2026-11-24
    WBS-6.2 Upcoming web      :2026-11-24, 2026-11-30
    WBS-5.3 Film web          :2026-11-25, 2026-12-04
    WBS-6.3 Upcoming mobile   :2026-11-30, 2026-12-08
    WBS-5.4 Film mobile       :2026-12-04, 2026-12-10
    WBS-16.7 Production       :2026-12-10, 2026-12-14

    section Ahmet
    WBS-16.3 Web shell        :2026-10-26, 2026-11-13
    WBS-7.1 Profile backend   :2026-10-28, 2026-11-13
    WBS-8.1 Diary backend     :2026-11-04, 2026-11-23
    WBS-7.2 Profile web       :2026-11-18, 2026-11-25
    WBS-8.2 Diary web         :2026-11-23, 2026-12-02
    WBS-7.3 Profile mobile    :2026-11-30, 2026-12-10
    WBS-8.3 Diary mobile      :2026-12-03, 2026-12-10
    WBS-17.3 Integration testing :2026-11-02, 2026-12-14
    WBS-18.1 Project management :2026-10-26, 2026-12-26

    section Taha
    WBS-16.6 WebSocket base   :crit, 2026-10-26, 2026-11-13
    WBS-11.1 Chat backend     :crit, 2026-11-03, 2026-11-20
    WBS-11.2 Chat web         :crit, 2026-11-20, 2026-11-26
    WBS-12.1 Notif backend    :2026-11-24, 2026-11-27
    WBS-11.3 Chat mobile      :2026-11-30, 2026-12-04
    WBS-11.4 Spoiler marks    :2026-11-23, 2026-12-10
    WBS-12.2 Notif web        :2026-12-03, 2026-12-08
    WBS-12.3 Notif mobile     :2026-12-08, 2026-12-10
    WBS-18.5 API docs & README :2026-12-07, 2026-12-14

    section Ali Eren
    WBS-16.4 Flutter shell    :2026-10-26, 2026-11-13
    WBS-15.1 Moderation backend :2026-10-26, 2026-11-13
    WBS-15.1 Moderation backend (queue, suspensions, history) :2026-11-16, 2026-12-10
    WBS-14.1 Film Event backend :2026-11-03, 2026-11-13
    WBS-13.1 Movie Night backend :2026-11-06, 2026-11-24
    WBS-14.2 Film Event web   :2026-11-16, 2026-11-19
    WBS-14.3 Film Event mobile :2026-11-19, 2026-11-25
    WBS-15.2 Moderation web   :2026-11-23, 2026-12-10
    WBS-15.3 Spoiler queue items :2026-11-23, 2026-12-10
    WBS-13.2 Movie Night web  :crit, 2026-11-26, 2026-12-02
    WBS-13.3 Movie Night mobile :crit, 2026-12-02, 2026-12-09
    WBS-16.8 Mobile builds    :2026-12-10, 2026-12-14

    section Whole team
    WBS-16.5 Design system    :2026-10-26, 2026-11-13
    WBS-17.1 Test-first strategy :2026-10-26, 2026-11-13
    WBS-18.2 Requirement reports :2026-10-26, 2026-11-23
    WBS-17.2 E2E tests        :2026-11-02, 2026-12-14
    WBS-18.3 Design report    :2026-11-23, 2026-12-07
    Final regression          :crit, 2026-12-10, 2026-12-12

    section Buffer
    WBS-18.4 Test Report      :2026-12-14, 2026-12-21
    WBS-18.6 Demo & presentation :2026-12-14, 2026-12-26
    Bug fixes and slips       :2026-12-14, 2026-12-26
```

**Schedule consistency check:**  
- **Effort and duration match:** for every activity, effort = allocation × duration. For example, WBS-2.1: 0.56 FTE × 3.2 weeks = 1.8 man-weeks.
- **Dependencies hold:** every activity starts after its predecessors in Section 5.1, or after their early versions listed in the PERT notes.
- **Mobile timing holds:** every mobile activity starts within two weeks of the end of its web activity.
- **Feature freeze holds:** every feature activity ends by 2026-12-09. After the freeze, only the final regression, release and documentation activities run.
- **Load is known:** the average load per member in W1–W7 is 0.88–1.09 FTE. Emre (up to 1.49 FTE), Ali Eren (up to 1.57 FTE) and Taha (up to 1.42 FTE) are above 1.10 FTE in weeks 4–6 because of the re-estimate and the spoiler rules; this is accepted as risk R-06. Every other member stays at or below 1.10 FTE.
- **Totals agree:** Section 3 and Section 4.2 both total 43.20 man-weeks.
- **Reports on time:** each report activity ends before its milestone.
- **Buffer is kept:** development and testing end on 2026-12-11, two weeks before the codebase deadline.

---

## 6. Risks

### 6.1 Risk Impact / Probability Chart

| Risk ID | Risk description | Probability (1–5) | Impact (1–5) | Risk score (P × I) | Affected WBS activity ID(s) |
|---|---|---|---|---|---|
| R-01 | Supabase free-tier limits are exceeded, the project pauses after inactivity, or backups are unavailable | 2 | 3 | 6 | WBS-16.1, WBS-7.1 |
| R-02 | TMDB rate limits, outage or missing Turkish provider data | 2 | 4 | 8 | WBS-5.1, WBS-5.2, WBS-6.1 |
| R-03 | A security or privacy flaw (blocking, privacy levels, private-room access) | 2 | 5 | 10 | WBS-1.1, WBS-2.1, WBS-11.1 |
| R-04 | The moderation filter misjudges Turkish text, or harmful links are shared | 3 | 2 | 6 | WBS-15.1, WBS-14.1 |
| R-05 | Too few ratings, so matching and recommendations perform poorly in the demo (cold start) | 3 | 3 | 9 | WBS-9.1, WBS-10.1, WBS-17.4 |
| R-06 | Uneven workload (Emre, Ali Eren and Taha run at about 1.4–1.6 FTE in weeks 4–6 after the re-estimate and the spoiler rules; Ahmet Enes carries PM and integration testing; Mehmet Akif has high weekly loads) | 4 | 3 | 12 | WBS-1.x, WBS-15.1, WBS-15.3, WBS-11.4, WBS-5.x, WBS-7.x, WBS-8.x, WBS-17.3, WBS-18.1 |
| R-07 | A chat delay blocks Movie Nights and Film Events (critical path) | 3 | 4 | 12 | WBS-16.6, WBS-11.1, WBS-11.2, WBS-13.x, WBS-14.x |
| R-08 | Flutter is new to some members, which slows down the mobile parts | 4 | 3 | 12 | WBS-16.4, all mobile activities |
| R-09 | No member has used Rust before; borrow checker, async code and compile errors slow down all backend work | 4 | 4 | 16 | All backend activities (WBS-x.1, WBS-5.2, WBS-15.1, WBS-16.6) |
| R-10 | Schedule slips because of report deadlines and other courses | 4 | 4 | 16 | All; mainly WBS-17.2, WBS-17.3, WBS-18.x |
| R-11 | The estimates are optimistic (28% reduction for AI tools and test-first), so the actual effort is higher | 3 | 4 | 12 | All feature activities |
| R-12 | Test-first is skipped under time pressure, so bugs are found late in the final regression | 3 | 3 | 9 | All feature activities, WBS-17.2, WBS-17.3 |
| R-13 | The e-mail service is unavailable, its daily sending limit is reached, its mails land in spam, or the domain for production mail is not ready, so users cannot verify their account or reset their password | 2 | 4 | 8 | WBS-1.1, WBS-16.2, WBS-16.7 |

| Impact ↓ / Probability → | 1 (Very low) | 2 (Low) | 3 (Medium) | 4 (High) | 5 (Very high) |
|---|---|---|---|---|---|
| **1 — Very low** | — | — | — | — | — |
| **2 — Low** | — | — | R-04 | — | — |
| **3 — Medium** | — | R-01 | R-05, R-12 | R-06, R-08 | — |
| **4 — High** | — | R-02, R-13 | R-07, R-11 | R-09, R-10 | — |
| **5 — Very high** | — | R-03 | — | — | — |

### 6.2 Risk Mitigation / Aversion Plan

| Risk ID | Related WBS activity ID(s) | Mitigation / avoidance strategy | Responsible member | Contingency if risk occurs |
|---|---|---|---|---|
| R-01 | WBS-16.1, WBS-7.1 | <ul><li>Compress images before upload.</li><li>Serve posters from the TMDB CDN.</li><li>Take scheduled `pg_dump` backups.</li><li>Keep the project active before the demo.</li></ul> | Mehmet Akif Dündar | Restore from backup into a new Supabase project or a local PostgreSQL |
| R-02 | WBS-5.1, WBS-5.2, WBS-6.1 | <ul><li>Cache all TMDB data in the DB.</li><li>Throttle the import.</li><li>Keep a seed dump.</li></ul> | Mehmet Akif Dündar | Serve from the cache; hide "Where to watch" when there is no data |
| R-03 | WBS-1.1, WBS-2.1, WBS-11.1 | <ul><li>Central permission checks.</li><li>Tests for every rule, written before the code.</li><li>Security review of each feature.</li></ul> | Emre Yazıcı | Hotfix, revoke tokens, temporarily disable the feature |
| R-04 | WBS-15.1, WBS-14.1 | <ul><li>Labelled test set.</li><li>Moderator queue as a second check.</li><li>HTTPS-only links.</li></ul> | Ali Eren Çiftçi | Switch the filter to flag-only mode |
| R-05 | WBS-9.1, WBS-10.1, WBS-17.4 | <ul><li>Seed demo users with ratings (WBS-17.4).</li><li>Popular-films fallback.</li></ul> | Yavuz Selim Kara | Show popular and top-rated films instead |
| R-06 | WBS-1.x, WBS-15.1, WBS-15.3, WBS-11.4, WBS-5.x, WBS-7.x, WBS-8.x, WBS-17.3, WBS-18.1 | <ul><li>Weekly progress check, with Emre's, Ali Eren's and Taha's activities checked first.</li><li>Optional scope (Section 1.1) is not started while an owner is behind.</li><li>Yavuz, whose load is the lowest, is the first backup.</li></ul> | Ahmet Enes Çiğdem | Move late web or mobile activities to a backup member |
| R-07 | WBS-16.6, WBS-11.1, WBS-11.2, WBS-13.x, WBS-14.x | <ul><li>The room API contract is delivered on 2026-11-03 as part of WBS-16.6.</li><li>Ali Eren develops against the contract until the chat backend is ready.</li><li>Weekly critical-path check.</li></ul> | Taha Çali | Ali Eren helps with the chat backend; Movie Night chat falls back to the basic room screen; the buffer weeks absorb the delay |
| R-08 | WBS-16.4, mobile activities | <ul><li>The Flutter shell and shared components are ready in week 1.</li><li>Mobile parts start after the web part, when the screens and the API are already settled.</li></ul> | Ali Eren Çiftçi | Members with free capacity (Section 4.2) take over late mobile activities |
| R-09 | All backend activities | <ul><li>A 25% learning overhead is included in every Rust estimate (Section 3).</li><li>The Axum base (WBS-16.6) gives a common project structure and example endpoints that every owner follows.</li><li>Clippy and tests run in CI.</li><li>AI assistants help with Rust syntax and compiler errors.</li></ul> | Taha Çali | Use the buffer weeks; keep backend code simple, with fewer custom abstractions; the Product Owner decides which parts are reduced |
| R-10 | All; mainly WBS-17.2, WBS-17.3, WBS-18.x | <ul><li>Report work is planned as activities.</li><li>Two buffer weeks before the codebase deadline.</li><li>Weekly critical-path check.</li><li>AI tools are used for routine work.</li></ul> | Ahmet Enes Çiğdem | The Product Owner decides which parts are reduced |
| R-11 | All feature activities | <ul><li>Weekly comparison of planned and actual effort.</li><li>Two buffer weeks (about 9 man-weeks) are kept free.</li></ul> | Ahmet Enes Çiğdem | Use the buffer weeks; the Product Owner decides which parts are reduced |
| R-12 | All feature activities, WBS-17.2, WBS-17.3 | <ul><li>Tests are part of the definition of done (WBS-17.1).</li><li>A pull request without tests written first is not merged.</li><li>The quality owner checks this in reviews.</li></ul> | Ahmet Enes Çiğdem | Bugs found in the final regression are fixed in the buffer weeks |
| R-13 | WBS-1.1, WBS-16.2, WBS-16.7 | <ul><li>The e-mail service is set only by configuration (SMTP), so the provider can be changed without code changes.</li><li>Development and tests use a local mail catcher, not the real service.</li><li>Rate limits keep the number of mails low (FR-02.9).</li><li>The domain and its mail records are set up before the production deployment.</li><li>The provider choice and its configuration follow ADR 0014.</li></ul> | Emre Yazıcı | Switch to another SMTP provider; users request a new link; the demo uses seeded verified accounts |
