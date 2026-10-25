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
| **Document version** | 1.0 |

---

## 1. Introduction

### 1.1 Scope

**Project overview:**  
Film lovers log films on platforms like Letterboxd, but these platforms do not help them meet people with similar taste or watch films together. Solaris is a social film platform for film enthusiasts, students and friend groups. Every user's profile is their own small cinema. Users log and review films, are matched with people who share their taste, talk in chat rooms, and plan online Movie Nights and in-person Film Events together. Solaris is delivered as a web app (React) and a mobile app (Flutter) on a shared Rust backend.

**In scope:**
- Cinema Profile: lobby with favorite film posters, "Coming Soon" wall, shelves of watched films, custom lists, visiting other cinemas, profile photo upload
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
- None.

**Out of scope:**
- Streaming, hosting or synchronized playback of films
- Cinema showtimes and ticket sales (only external links are shared)
- Video or voice calls
- User-submitted film metadata outside of TMDB
- Advertisements

**Assumptions and constraints:**
- **Time:** development runs from 2026-10-26 to the codebase deadline on 2026-12-25 (8.7 weeks). Four course reports are due in this period.
- **Team:** six students, available on average about 0.85 FTE.
- **Ownership:** each member owns their features end to end. They design the feature's UI/UX and build its backend, web and mobile parts, including the unit and integration tests of each part. The shared design system is built by the whole team. A feature counts as done only when all three parts and their tests are finished. The order is API → web → mobile, and the mobile part follows the web part within two weeks.
- **Technology:**
  - Backend: Rust (Axum). No team member has used Rust before, so every backend estimate includes a learning overhead.
  - Database and storage: PostgreSQL and Storage on Supabase
  - Web: React, Vite, TypeScript, Tailwind CSS, Motion
  - Mobile: Flutter
  - Data: TMDB API
- **Budget:** none. Only free tiers are used (Supabase, cloud VM, TMDB).
- **AI tools:** Claude / Claude Code and ChatGPT are used for code, documentation and UI design. Their effect is included in the estimates.

### 1.2 Deliverables

| Deliverable ID | Deliverable name | Description / contents | Acceptance criterion |
|---|---|---|---|
| D-01 | Web application | React + TypeScript app with all user-facing screens, plus the admin and moderation screens | Every in-scope feature can be used in the browser on desktop and mobile widths |
| D-02 | Mobile application | Flutter app for iOS and Android with all user-facing features | Every user-facing feature works on an Android and an iOS device or emulator |
| D-03 | Backend API | Rust (Axum) REST API and WebSocket server, including the recommendation / matching engine and the moderation filter | All endpoints are documented and pass their tests; role, privacy and block rules are enforced on the server |
| D-04 | Database & data pipeline | Supabase PostgreSQL schema and migrations, TMDB import and sync, Supabase Storage for images | Migrations run from scratch; the seed film catalogue is imported and searchable |
| D-05 | Test suite & CI/CD | Unit, integration and E2E tests; GitHub Actions pipeline; staging deployment | Every pull request runs the pipeline; staging matches the main branch |
| D-06 | Documentation | Course reports, API documentation, README | Each report is submitted on time; the project runs locally by following the README |

### 1.3 Functional Requirements / Tasks

| Task ID | Functional requirement / task | Description | Related deliverable ID(s) |
|---|---|---|---|
| T-01 | Authentication | Registration, login, Google sign-in, password reset, access and refresh tokens | D-01, D-02, D-03 |
| T-02 | Authorization & Security | Roles, privacy levels, blocking, reporting, rate limiting, OWASP protection | D-01, D-02, D-03 |
| T-03 | Verified Accounts | Blue tick application; admin approval, rejection and revocation; verified users can open public rooms | D-01, D-02, D-03 |
| T-04 | Admin Panel | User and role management, direct suspension, verification requests, platform statistics (web only) | D-01, D-03 |
| T-05 | Film Database & Where to Watch | TMDB import and sync; film, director and actor pages; search and filters; platform icons that link to a search on the platform | D-01, D-02, D-03, D-04 |
| T-06 | Upcoming Releases | "Coming Soon" page, Turkish release dates, release reminders for watchlist films | D-01, D-02, D-03, D-04 |
| T-07 | Cinema Profile | Lobby, "Coming Soon" wall, shelves, custom lists, visiting other cinemas, profile photo upload | D-01, D-02, D-03 |
| T-08 | Watch Diary & Reviews | Logging, ratings, reviews, watchlist, yearly statistics | D-01, D-02, D-03 |
| T-09 | Taste Matching | Similarity score, film twin, shared favorites, mutual approval | D-01, D-02, D-03 |
| T-10 | Recommendations | Personalized, "also liked" and group recommendations | D-01, D-02, D-03 |
| T-11 | Chat Rooms & Private Messages | Public and private rooms, invite codes, 100-member limit, room moderators, spoiler tags, private messages | D-01, D-02, D-03 |
| T-12 | Notifications | In-app notifications for every social and reminder event | D-01, D-02, D-03 |
| T-13 | Movie Nights | Group film suggestions, swipe voting, start countdown, live chat in the room | D-01, D-02, D-03 |
| T-14 | Film Events | Screening option (film, date, time, venue), festival and ticket links, ticket card and home-screen reminder | D-01, D-02, D-03 |
| T-15 | Content Moderation | Spam and profanity filter, link checking, moderator queue, removal and suspension (web only) | D-01, D-03 |
| T-16 | Setup & Infrastructure | DB schema, CI/CD and staging, web and Flutter app shells, design system, WebSocket base | D-01, D-02, D-03, D-04, D-05 |
| T-17 | Testing & Integration | Test strategy, E2E tests, final integration and demo preparation | D-05 |
| T-18 | Project Management & Documentation | Project management, course reports, API docs and README | D-06 |

### 1.4 Non-functional Issues

| Quality attribute | Requirement / concern | How it will be assessed |
|---|---|---|
| Security | <ul><li>Passwords are hashed.</li><li>Access tokens are short-lived and refresh tokens rotate.</li><li>Roles, privacy, block rules and private-room access are checked on the server.</li><li>Rate limiting is applied.</li><li>OWASP Top 10 protections are in place.</li><li>No secrets are shared with AI tools.</li></ul> | <ul><li>Tests for role, privacy and block rules</li><li>OWASP checklist review</li><li>Dependency scanning in CI</li></ul> |
| Performance | <ul><li>API p95 response time under 300 ms.</li><li>Recommendations in under 1 s.</li><li>Chat messages delivered in under 500 ms.</li><li>Profile photos compressed before upload.</li></ul> | Load test on staging |
| Usability | <ul><li>Consistent cinema theme on web and mobile.</li><li>Works from 360 px wide screens up to desktop.</li><li>WCAG AA color contrast.</li></ul> | Lighthouse score and a short usability test with students |
| Reliability | <ul><li>Film pages work from the cache when TMDB is down.</li><li>Recommendations fall back to popular films.</li><li>Chat messages are stored before they are delivered.</li></ul> | Integration tests with TMDB turned off |
| Maintainability | <ul><li>One owner per feature.</li><li>Every PR is reviewed and passes CI (including Rust clippy and tests).</li><li>The API contract is documented.</li></ul> | GitHub Actions results and branch protection |

---

## 2. Project Plan — Work Breakdown Structure (WBS)

**T = Tiny · S = Small · M = Medium · L = Large · XL = Extra-large**

| WBS activity ID | Parent task ID | Activity / subtask | Description / completion condition | Size (T/S/M/L/XL) |
|---|---|---|---|---|
| WBS-1.1 | T-01 | Auth backend | Users table, register, login, Google sign-in, reset, tokens. Done when the API tests pass | M |
| WBS-1.2 | T-01 | Auth web | Login, register and reset screens. Done when they are connected to the API | S |
| WBS-1.3 | T-01 | Auth mobile | Same screens in Flutter, with secure token storage | S |
| WBS-2.1 | T-02 | Authorization backend | Roles, privacy levels, blocking, reporting, rate limiting. Done when the rule tests pass | L |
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
| WBS-7.2 | T-07 | Profile web | Cinema lobby, "Coming Soon" wall and shelves with animations | M |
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
| WBS-12.1 | T-12 | Notifications backend | Notification storage and real-time push | S |
| WBS-12.2 | T-12 | Notifications web | Notification center | S |
| WBS-12.3 | T-12 | Notifications mobile | Notification center in Flutter | S |
| WBS-13.1 | T-13 | Movie Night backend | Creation in a room or from a DM, candidates, swipe-vote logic, countdown | M |
| WBS-13.2 | T-13 | Movie Night web | Candidate cards, swipe voting, countdown, live chat during the film | M |
| WBS-13.3 | T-13 | Movie Night mobile | Same flow in Flutter | M |
| WBS-14.1 | T-14 | Film Event backend | Screening option, festival and ticket links, participants, ticket card | S |
| WBS-14.2 | T-14 | Film Event web | Event card in the room, ticket card, home-screen reminder | S |
| WBS-14.3 | T-14 | Film Event mobile | Same in Flutter | S |
| WBS-15.1 | T-15 | Moderation backend | Rust spam and profanity filter, link checking, moderator queue API | M |
| WBS-15.2 | T-15 | Moderation web | Moderator queue with remove and suspend actions | S |
| WBS-16.1 | T-16 | Core DB schema | Shared tables (films, people, credits, ratings, rooms) and sqlx migrations on Supabase | M |
| WBS-16.2 | T-16 | CI/CD & staging | GitHub Actions for Rust, React and Flutter; staging deployment | M |
| WBS-16.3 | T-16 | Web app shell | React routing, API client, layout | S |
| WBS-16.4 | T-16 | Flutter app shell | Flutter project replacing the Expo scaffold; navigation, API client, theme | S |
| WBS-16.5 | T-16 | Design system | Cinema theme for web and Flutter: colors, typography, poster and shelf components; designed by the whole team | M |
| WBS-16.6 | T-16 | WebSocket base & room contract | Axum WebSocket server with token authentication and room subscriptions; room API contract shared with Movie Night and Film Event | M |
| WBS-17.1 | T-17 | Test strategy | Shared test plan, conventions and tooling for Rust, React and Flutter | S |
| WBS-17.2 | T-17 | E2E tests | Each member writes and runs the E2E tests of their own flows on web and mobile; results go into the Test Report | M |
| WBS-17.3 | T-17 | Integration & demo prep | Final integration, bug fixing, demo data and demo script | L |
| WBS-18.1 | T-18 | Project management | Weekly sync, progress tracking, report coordination | M |
| WBS-18.2 | T-18 | Requirement reports | Requirement Specification and Requirement Analysis reports | L |
| WBS-18.3 | T-18 | Software Design Report | Architecture, DB and UI design | M |
| WBS-18.4 | T-18 | Software Test Report | Joint report; each member writes the test plan and results of their own features | S |
| WBS-18.5 | T-18 | API docs & README | API documentation and setup guide | S |

**WBS decomposition notes:**  
- Each feature task is split into **backend → web → mobile**, built by the same owner. Admin and moderation have no mobile part.
- Every feature activity includes the UI/UX design of its screens and its own unit and integration tests, both done by the owner. An activity is complete only when its tests pass in CI. T-17 adds only the shared test strategy, the cross-feature E2E tests and the final integration.
- T-16 is done in the first weeks, because every feature builds on it.
- **Main dependencies:**
  - WebSocket base → Chat backend → Chat web → Movie Night web
  - Core schema → TMDB import → Film API
  - Matching engine → Recommendations → Movie Night candidates

> **Course guideline note:** User stories for these subtasks will be written in the separate requirements document; this project plan defines and sizes the subtasks.

---

## 3. Estimates

Backend activities written in Rust include a 25% learning overhead (marked **+R**).

| WBS activity ID | Size | Estimated effort (man-weeks) | Basis / assumptions |
|---|---|---|---|
| WBS-1.1 | M | 1.0 | Standard auth plus Google OAuth (+R) |
| WBS-1.2 | S | 0.4 | Three forms |
| WBS-1.3 | S | 0.4 | Same forms in Flutter |
| WBS-2.1 | L | 2.0 | Rules touch every feature (+R) |
| WBS-2.2 | S | 0.4 | Settings screens |
| WBS-2.3 | S | 0.4 | Settings screens |
| WBS-3.1 | S | 0.5 | Simple application flow (+R) |
| WBS-3.2 | S | 0.4 | Form and badge |
| WBS-3.3 | T | 0.2 | Form and badge |
| WBS-4.1 | S | 0.5 | Mostly existing data (+R) |
| WBS-4.2 | M | 0.8 | Several admin tables |
| WBS-5.1 | M | 1.0 | Throttled TMDB import (+R) |
| WBS-5.2 | M | 1.0 | Search indexes and provider links (+R) |
| WBS-5.3 | M | 0.8 | Three page types |
| WBS-5.4 | M | 0.8 | Three page types in Flutter |
| WBS-6.1 | S | 0.5 | Reuses the TMDB import (+R) |
| WBS-6.2 | S | 0.4 | One page |
| WBS-6.3 | S | 0.4 | One screen |
| WBS-7.1 | M | 1.0 | Lists and file upload (+R) |
| WBS-7.2 | M | 0.8 | Custom themed UI |
| WBS-7.3 | M | 0.8 | Custom themed UI |
| WBS-8.1 | M | 1.0 | CRUD plus statistics queries (+R) |
| WBS-8.2 | M | 0.8 | Four screens |
| WBS-8.3 | S | 0.4 | Statistics screen is web only |
| WBS-9.1 | L | 2.0 | New Rust engine (+R) |
| WBS-9.2 | S | 0.4 | Two screens |
| WBS-9.3 | S | 0.4 | Two screens |
| WBS-10.1 | M | 1.0 | Reuses the engine from WBS-9.1 (+R) |
| WBS-10.2 | S | 0.4 | Widgets |
| WBS-10.3 | S | 0.4 | Widgets |
| WBS-11.1 | L | 2.0 | Largest real-time feature (+R) |
| WBS-11.2 | M | 0.8 | Real-time UI |
| WBS-11.3 | M | 0.8 | Real-time UI |
| WBS-12.1 | S | 0.5 | Uses the WebSocket base (+R) |
| WBS-12.2 | S | 0.4 | One dropdown and list |
| WBS-12.3 | S | 0.4 | One screen |
| WBS-13.1 | M | 1.0 | Voting logic plus room integration (+R) |
| WBS-13.2 | M | 0.8 | Swipe interaction |
| WBS-13.3 | M | 0.8 | Swipe interaction |
| WBS-14.1 | S | 0.5 | Simple event model (+R) |
| WBS-14.2 | S | 0.4 | Cards |
| WBS-14.3 | S | 0.4 | Cards |
| WBS-15.1 | M | 1.0 | Turkish and English word lists (+R) |
| WBS-15.2 | S | 0.4 | One queue screen |
| WBS-16.1 | M | 0.8 | Shared by every feature |
| WBS-16.2 | M | 0.8 | Three toolchains; partly ready on develop |
| WBS-16.3 | S | 0.4 | Scaffold exists on develop |
| WBS-16.4 | S | 0.4 | New Flutter scaffold |
| WBS-16.5 | M | 0.8 | Two platforms, whole team, about 0.13 man-weeks each |
| WBS-16.6 | M | 1.0 | Auth handshake and room pub/sub (+R) |
| WBS-17.1 | S | 0.4 | Tool setup, whole team |
| WBS-17.2 | M | 0.8 | Playwright and Flutter integration tests, about 0.13 man-weeks each |
| WBS-17.3 | L | 1.6 | Whole team, about 0.27 man-weeks each |
| WBS-18.1 | M | 0.8 | About 0.1 FTE over the project |
| WBS-18.2 | L | 1.6 | Two reports, whole team |
| WBS-18.3 | M | 0.8 | Whole team |
| WBS-18.4 | S | 0.4 | Compiled from test results, whole team |
| WBS-18.5 | S | 0.4 | Swagger docs are partly generated |
| **Total** | — | **42.5** | — |

**Estimation method:**  
Each feature estimate includes the owner's UI/UX design and unit and integration tests. Sizes were converted to man-weeks with a fixed scale. The base values (T = 0.25, S = 0.5, M = 1, L = 2, XL = 3) were reduced by 20% because the team uses AI coding assistants:

| Size | T | S | M | L | XL |
|---|---|---|---|---|---|
| Man-weeks | 0.2 | 0.4 | 0.8 | 1.6 | 2.4 |

No team member has used Rust before. Every backend activity written in Rust therefore gets a **25% learning overhead** on top of the scale (S 0.4 → 0.5, M 0.8 → 1.0, L 1.6 → 2.0). This adds 3.5 man-weeks in total.

**Capacity:** 6 members × 8.7 weeks × 0.85 FTE ≈ 44.4 man-weeks, against 42.5 planned. This leaves a 1.9 man-week buffer.

**Effort versus duration:** If an activity requires **2 man-weeks** and **2 fully allocated team members** can work in parallel, its estimated duration is **1 week** (assuming no other constraints). In this plan, duration = effort ÷ allocation (Section 4.2).

---

## 4. Resources

### 4.1 Team Structure and Member Roles

Each member designs the UI/UX of their own features, builds their backend, web and mobile parts, and writes and checks their tests. The design system, testing activities and the Test Report are shared by the whole team.

| Member | Student ID | Role(s) | Main responsibilities |
|---|---|---|---|
| Yavuz Selim Kara | 150220032 | Product Owner · Owner of Taste Matching, Recommendations & Verified Accounts | <ul><li>T-09, T-10 (Rust engine), T-03</li><li>Feature approval</li></ul> |
| Emre Yazıcı | 150220063 | Owner of Identity, Security & Admin | <ul><li>T-01, T-02, T-04</li><li>Security review of every feature</li></ul> |
| Taha Çali | 150220050 | Owner of Chat Rooms & Notifications | <ul><li>T-11, T-12</li><li>WebSocket base and room API contract</li><li>API docs and README</li></ul> |
| Mehmet Akif Dündar | 150220015 | Owner of Film Database & Upcoming Releases | <ul><li>T-05, T-06</li><li>DB schema, backups, CI/CD, deployment</li></ul> |
| Ahmet Enes Çiğdem | 150220079 | Project Manager · Owner of Cinema Profile & Watch Diary | <ul><li>T-07, T-08</li><li>Project management</li><li>Web app shell</li></ul> |
| Ali Eren Çiftçi | 150220022 | Owner of Movie Nights, Film Events & Moderation | <ul><li>T-13, T-14, T-15</li><li>Flutter app shell</li></ul> |

### 4.2 Member-to-Activity Assignment

| WBS activity ID | Assigned member | Responsibility | Allocation to activity (FTE) |
|---|---|---|---|
| WBS-1.1 | Emre Yazıcı | Auth API | 0.5 |
| WBS-1.2 | Emre Yazıcı | Auth web screens | 0.4 |
| WBS-1.3 | Emre Yazıcı | Auth mobile screens | 0.4 |
| WBS-2.1 | Emre Yazıcı | Authorization API and rules | 0.5 |
| WBS-2.2 | Emre Yazıcı | Privacy, block and report web screens | 0.4 |
| WBS-2.3 | Emre Yazıcı | Privacy, block and report mobile screens | 0.4 |
| WBS-4.1 | Emre Yazıcı | Admin API | 0.25 |
| WBS-4.2 | Emre Yazıcı | Admin web screens | 0.4 |
| WBS-3.1 | Yavuz Selim Kara | Verification API | 0.5 |
| WBS-3.2 | Yavuz Selim Kara | Verification web | 0.4 |
| WBS-3.3 | Yavuz Selim Kara | Verification mobile | 0.2 |
| WBS-9.1 | Yavuz Selim Kara | Rust matching engine and API | 0.67 |
| WBS-9.2 | Yavuz Selim Kara | Matching web | 0.4 |
| WBS-9.3 | Yavuz Selim Kara | Matching mobile | 0.4 |
| WBS-10.1 | Yavuz Selim Kara | Recommendation API (incl. group) | 0.5 |
| WBS-10.2 | Yavuz Selim Kara | Recommendation web | 0.4 |
| WBS-10.3 | Yavuz Selim Kara | Recommendation mobile | 0.4 |
| WBS-5.1 | Mehmet Akif Dündar | TMDB import and sync | 0.5 |
| WBS-5.2 | Mehmet Akif Dündar | Film, search and provider API | 0.5 |
| WBS-5.3 | Mehmet Akif Dündar | Film web pages | 0.8 |
| WBS-5.4 | Mehmet Akif Dündar | Film mobile screens | 0.4 |
| WBS-6.1 | Mehmet Akif Dündar | Upcoming releases API and reminder job | 0.25 |
| WBS-6.2 | Mehmet Akif Dündar | "Coming Soon" web page | 0.4 |
| WBS-6.3 | Mehmet Akif Dündar | "Coming Soon" mobile screen | 0.4 |
| WBS-16.1 | Mehmet Akif Dündar | Core schema and migrations | 0.8 |
| WBS-16.2 | Mehmet Akif Dündar | CI/CD and staging | 0.2 |
| WBS-7.1 | Ahmet Enes Çiğdem | Profile API and photo upload | 0.5 |
| WBS-7.2 | Ahmet Enes Çiğdem | Cinema lobby web | 0.4 |
| WBS-7.3 | Ahmet Enes Çiğdem | Cinema lobby mobile | 0.8 |
| WBS-8.1 | Ahmet Enes Çiğdem | Diary API | 0.33 |
| WBS-8.2 | Ahmet Enes Çiğdem | Diary web | 0.8 |
| WBS-8.3 | Ahmet Enes Çiğdem | Diary mobile | 0.4 |
| WBS-16.3 | Ahmet Enes Çiğdem | Web app shell | 0.4 |
| WBS-18.1 | Ahmet Enes Çiğdem | Project management | 0.09 |
| WBS-11.1 | Taha Çali | Chat API | 0.78 |
| WBS-11.2 | Taha Çali | Chat web | 0.8 |
| WBS-11.3 | Taha Çali | Chat mobile | 0.8 |
| WBS-12.1 | Taha Çali | Notification service | 0.88 |
| WBS-12.2 | Taha Çali | Notification center web | 0.93 |
| WBS-12.3 | Taha Çali | Notification center mobile | 0.4 |
| WBS-16.6 | Taha Çali | WebSocket base and room contract | 0.7 |
| WBS-18.5 | Taha Çali | API docs and README | 0.4 |
| WBS-13.1 | Ali Eren Çiftçi | Movie Night API | 0.33 |
| WBS-13.2 | Ali Eren Çiftçi | Movie Night web | 0.8 |
| WBS-13.3 | Ali Eren Çiftçi | Movie Night mobile | 0.8 |
| WBS-14.1 | Ali Eren Çiftçi | Film Event API | 0.5 |
| WBS-14.2 | Ali Eren Çiftçi | Film Event web | 0.4 |
| WBS-14.3 | Ali Eren Çiftçi | Film Event mobile | 0.4 |
| WBS-15.1 | Ali Eren Çiftçi | Rust filter and moderation API | 0.5 |
| WBS-15.2 | Ali Eren Çiftçi | Moderator queue web | 0.4 |
| WBS-16.4 | Ali Eren Çiftçi | Flutter app shell | 0.4 |
| WBS-16.5 | All members | Design system for web and mobile | 0.07 each |
| WBS-17.1 | All members | Test conventions and tooling for own area | 0.07 each |
| WBS-17.2 | All members | E2E tests of own flows | 0.13 each |
| WBS-17.3 | All members | Integration of own features, demo prep | 0.38 each |
| WBS-18.2 | All members | Requirement reports for own features | 0.07 each |
| WBS-18.3 | All members | Design report for own features | 0.07 each |
| WBS-18.4 | All members | Test Report section for own features | 0.03 each |

**Total effort per member:**

| Member | Own activities (man-weeks) | Share of team activities (man-weeks) | Total (man-weeks) | Share of total |
|---|---|---|---|---|
| Mehmet Akif Dündar | 6.5 | 1.07 | 7.57 | 17.8% |
| Taha Çali | 6.3 | 1.07 | 7.37 | 17.3% |
| Ahmet Enes Çiğdem | 6.0 | 1.07 | 7.07 | 16.6% |
| Emre Yazıcı | 5.9 | 1.07 | 6.97 | 16.4% |
| Yavuz Selim Kara | 5.7 | 1.07 | 6.77 | 15.9% |
| Ali Eren Çiftçi | 5.7 | 1.07 | 6.77 | 15.9% |
| **Total** | **36.1** | **6.4** | **42.5** | **100%** |

**Availability or allocation constraints:**  
- All members are part-time students. The plan keeps every member at or below about 1.0 FTE in any week, with an average of about 0.85 FTE.
- Report deadline weeks add documentation work (WBS-18.x).
- Ahmet Enes carries project management on top of two features. Yavuz Selim, Ali Eren and Ahmet Enes have free time in week 8, which is the backup capacity.

---

## 5. Schedule

| Week | W1 | W2 | W3 | W4 | W5 | W6 | W7 | W8 | W9 |
|---|---|---|---|---|---|---|---|---|---|
| Starts | 10-26 | 11-02 | 11-09 | 11-16 | 11-23 | 11-30 | 12-07 | 12-14 | 12-21 (5 days) |

### 5.1 PERT Chart — Activity Sequence

```mermaid
flowchart LR
    S((Start)) --> DB["WBS-16.1<br/>Core DB schema<br/>W1"]
    S --> SH["WBS-16.3 / 16.4 / 16.5<br/>App shells, design system<br/>W1–W2"]
    S --> WS["WBS-16.6<br/>WebSocket base & room contract<br/>1.4w"]
    S --> TS["WBS-17.1<br/>Test strategy<br/>W2"]
    S --> CI["WBS-16.2<br/>CI/CD & staging<br/>W2–W5"]
    S --> DOC["WBS-18.1–18.5<br/>PM & documentation"]

    S --> AU["WBS-1.1–1.3<br/>Authentication<br/>W1–W4"]
    AU --> AZ["WBS-2.1–2.3<br/>Authorization<br/>W3–W8"]
    AU --> VA["WBS-3.1–3.3<br/>Verified Accounts<br/>W6–W8"]
    AU --> AD["WBS-4.1–4.2<br/>Admin Panel<br/>W5–W8"]
    VA -. "4.2" .-> AD

    DB --> TM["WBS-5.1<br/>TMDB import<br/>W2–W3"]
    TM --> FD["WBS-5.2–5.4<br/>Film API, web, mobile<br/>W4–W8"]
    TM --> UR["WBS-6.1–6.3<br/>Upcoming Releases<br/>W4–W8"]
    DB --> PR["WBS-7.1–7.3<br/>Cinema Profile<br/>W2–W7"]
    DB --> DI["WBS-8.1–8.3<br/>Watch Diary<br/>W3–W8"]

    S --> ME["WBS-9.1<br/>Matching engine<br/>W1–W3"]
    ME --> MA["WBS-9.2–9.3<br/>Matching web & mobile<br/>W4–W5"]
    ME --> RE["WBS-10.1–10.3<br/>Recommendations<br/>W4–W7"]

    WS --> CB["WBS-11.1<br/>Chat backend<br/>2.6w"]
    CB --> CW["WBS-11.2<br/>Chat web<br/>1w"]
    CW --> CM["WBS-11.3<br/>Chat mobile<br/>W6"]
    CB --> NO["WBS-12.1–12.3<br/>Notifications<br/>W7–W8"]
    WS --> MB["WBS-13.1<br/>Movie Night backend<br/>W3–W5"]
    MB --> MW["WBS-13.2<br/>Movie Night web<br/>1w"]
    CW --> MW
    RE --> MW
    MW --> MM["WBS-13.3<br/>Movie Night mobile<br/>1w"]
    WS --> FE["WBS-14.1–14.3<br/>Film Events<br/>W3–W5"]
    S --> MO["WBS-15.1–15.2<br/>Moderation<br/>W1–W8"]

    MM --> E2E["WBS-17.2<br/>E2E tests<br/>1w"]
    TS --> E2E
    CI --> E2E
    E2E --> INT["WBS-17.3<br/>Integration & demo prep<br/>0.7w"]
    AZ --> INT
    VA --> INT
    AD --> INT
    FD --> INT
    UR --> INT
    PR --> INT
    DI --> INT
    MA --> INT
    CM --> INT
    NO --> INT
    FE --> INT
    MO --> INT
    INT --> F((Finish<br/>2026-12-25))
    DOC --> F

    classDef critical fill:#ffe1e1,stroke:#d33,stroke-width:3px;
    class WS,CB,CW,MW,MM,E2E,INT critical;
```

**PERT notes (activity durations and dependencies):**  
- Duration = effort ÷ allocation. For example, WBS-11.1 is 2.0 man-weeks at 0.78 FTE, which takes about 2.6 weeks.
- Every web activity depends on the web app shell (WBS-16.3). Every mobile activity depends on the Flutter shell (WBS-16.4). All UI activities use the design system (WBS-16.5). These edges are left out of the chart to keep it readable.
- The users table is created at the start of WBS-1.1, and all features use it.
- Movie Night and Film Event backends are built against the room API contract from WBS-16.6. They do not wait for the full chat backend.
- The matching engine starts with seeded ratings and switches to real diary data when WBS-8.1 is ready.

### 5.2 Critical Path and Total Project Duration

**Critical path (in activity order):**  
`WBS-16.6 → WBS-11.1 → WBS-11.2 → WBS-13.2 → WBS-13.3 → WBS-17.2 → WBS-17.3`

| Critical-path activity ID | Duration (weeks) | Reason it is critical |
|---|---|---|
| WBS-16.6 | 1.4 | Chat cannot start without the WebSocket base |
| WBS-11.1 | 2.6 | Largest Rust activity; Movie Nights and Film Events live inside chat rooms |
| WBS-11.2 | 1 | Movie Night web reuses the chat room screen for its live chat |
| WBS-13.2 | 1 | The mobile part follows the web part |
| WBS-13.3 | 1 | Last feature activity before E2E testing |
| WBS-17.2 | 1 | The main flows must pass before final integration |
| WBS-17.3 | 0.7 | Ends on the codebase deadline |

**Total project schedule:** **8.7 weeks**, from **2026-10-26** to **2026-12-25**.

**Critical-path explanation:**  
- The critical path is the longest chain of dependent activities in the PERT network, and its activities have zero slack.
- It runs through the real-time chain WebSocket → Chat → Movie Night, so any delay there moves the deadline.
- These activities also end without slack and are watched as near-critical:
  - WBS-10.1 and WBS-13.1, which must be finished before Movie Night web starts
  - The activities that finish in week 8, before WBS-17.3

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
    Software Test             :milestone, 2026-12-21, 0d
    Codebase                  :milestone, 2026-12-25, 0d

    section Emre
    WBS-1.1 Auth backend      :2026-10-26, 14d
    WBS-1.2 Auth web          :2026-11-09, 7d
    WBS-2.1 Authz backend     :2026-11-09, 28d
    WBS-1.3 Auth mobile       :2026-11-16, 7d
    WBS-4.1 Admin backend     :2026-11-23, 14d
    WBS-2.2 Authz web         :2026-12-07, 7d
    WBS-4.2 Admin web         :2026-12-07, 14d
    WBS-2.3 Authz mobile      :2026-12-14, 7d

    section Yavuz
    WBS-9.1 Matching engine   :2026-10-26, 21d
    WBS-9.2 Matching web      :2026-11-16, 7d
    WBS-10.1 Recs backend     :2026-11-16, 14d
    WBS-9.3 Matching mobile   :2026-11-23, 7d
    WBS-10.2 Recs web         :2026-11-30, 7d
    WBS-3.1 Verified backend  :2026-11-30, 7d
    WBS-10.3 Recs mobile      :2026-12-07, 7d
    WBS-3.2 Verified web      :2026-12-07, 7d
    WBS-3.3 Verified mobile   :2026-12-14, 7d

    section Mehmet
    WBS-16.1 DB schema        :2026-10-26, 7d
    WBS-5.1 TMDB import       :2026-11-02, 14d
    WBS-16.2 CI/CD & staging  :2026-11-02, 28d
    WBS-5.2 Film API          :2026-11-16, 14d
    WBS-6.1 Upcoming backend  :2026-11-16, 14d
    WBS-5.3 Film web          :2026-11-30, 7d
    WBS-5.4 Film mobile       :2026-12-07, 14d
    WBS-6.2 Upcoming web      :2026-12-07, 7d
    WBS-6.3 Upcoming mobile   :2026-12-14, 7d

    section Ahmet
    WBS-16.3 Web shell        :2026-10-26, 7d
    WBS-7.1 Profile backend   :2026-11-02, 14d
    WBS-8.1 Diary backend     :2026-11-09, 21d
    WBS-7.2 Profile web       :2026-11-16, 14d
    WBS-8.2 Diary web         :2026-11-30, 7d
    WBS-7.3 Profile mobile    :2026-12-07, 7d
    WBS-8.3 Diary mobile      :2026-12-14, 7d
    WBS-18.1 Project management :2026-10-26, 61d

    section Taha
    WBS-16.6 WebSocket base   :crit, 2026-10-26, 10d
    WBS-11.1 Chat backend     :crit, 2026-11-05, 18d
    WBS-11.2 Chat web         :crit, 2026-11-23, 7d
    WBS-11.3 Chat mobile      :2026-11-30, 7d
    WBS-12.1 Notif backend    :2026-12-07, 4d
    WBS-12.2 Notif web        :2026-12-11, 3d
    WBS-12.3 Notif mobile     :2026-12-14, 7d
    WBS-18.5 API docs & README :2026-12-14, 7d

    section Ali Eren
    WBS-16.4 Flutter shell    :2026-10-26, 7d
    WBS-15.1 Moderation backend :2026-10-26, 14d
    WBS-13.1 Movie Night backend :2026-11-09, 21d
    WBS-14.1 Film Event backend :2026-11-09, 7d
    WBS-14.2 Film Event web   :2026-11-16, 7d
    WBS-14.3 Film Event mobile :2026-11-23, 7d
    WBS-13.2 Movie Night web  :crit, 2026-11-30, 7d
    WBS-13.3 Movie Night mobile :crit, 2026-12-07, 7d
    WBS-15.2 Moderation web   :2026-12-14, 7d

    section Whole team
    WBS-16.5 Design system    :2026-10-26, 14d
    WBS-17.1 Test strategy    :2026-11-02, 7d
    WBS-18.2 Requirement reports :2026-10-26, 28d
    WBS-18.3 Design report    :2026-11-23, 14d
    WBS-18.4 Test Report      :2026-12-07, 14d
    WBS-17.2 E2E tests        :crit, 2026-12-14, 7d
    WBS-17.3 Integration & demo prep :crit, 2026-12-21, 5d
```

**Schedule consistency check:**  
- **Effort and duration match:** for every activity, effort = allocation × duration. For example, WBS-2.1: 0.5 FTE × 4 weeks = 2.0 man-weeks.
- **Dependencies hold:** every activity starts after its predecessors in Section 5.1.
- **Mobile timing holds:** every mobile activity starts within two weeks of the end of its web activity.
- **Load stays within limits:** no member goes above about 1.0 FTE in any week.
- **Totals agree:** Section 3 and Section 4.2 both total 42.5 man-weeks.
- **Reports on time:** each report activity ends before its milestone.
- **Critical path fits:** it ends on 2026-12-25.

---

## 6. Risks

### 6.1 Risk Impact / Probability Chart

| Risk ID | Risk description | Probability (1–5) | Impact (1–5) | Risk score (P × I) | Affected WBS activity ID(s) |
|---|---|---|---|---|---|
| R-01 | Supabase free-tier limits are exceeded, the project pauses after inactivity, or backups are unavailable | 2 | 3 | 6 | WBS-16.1, WBS-7.1 |
| R-02 | TMDB rate limits, outage or missing Turkish provider data | 2 | 4 | 8 | WBS-5.1, WBS-5.2, WBS-6.1 |
| R-03 | A security or privacy flaw (blocking, privacy levels, private-room access) | 2 | 5 | 10 | WBS-1.1, WBS-2.1, WBS-11.1 |
| R-04 | The moderation filter misjudges Turkish text, or harmful links are shared | 3 | 2 | 6 | WBS-15.1, WBS-14.1 |
| R-05 | Too few ratings, so matching and recommendations perform poorly in the demo (cold start) | 3 | 3 | 9 | WBS-9.1, WBS-10.1 |
| R-06 | Uneven workload (Mehmet Akif and Taha carry the highest load; Ahmet Enes also carries PM) | 3 | 3 | 9 | WBS-5.x, WBS-11.x, WBS-18.1 |
| R-07 | A chat delay blocks Movie Nights and Film Events (critical path) | 3 | 4 | 12 | WBS-16.6, WBS-11.1, WBS-11.2, WBS-13.x, WBS-14.x |
| R-08 | Flutter is new to some members, which slows down the mobile parts | 4 | 3 | 12 | WBS-16.4, all mobile activities |
| R-09 | No member has used Rust before; borrow checker, async code and compile errors slow down all backend work | 4 | 4 | 16 | All backend activities (WBS-x.1, WBS-5.2, WBS-15.1, WBS-16.6) |
| R-10 | Schedule slips because of report deadlines and other courses | 4 | 4 | 16 | All; mainly WBS-17.3, WBS-18.x |

| Impact ↓ / Probability → | 1 (Very low) | 2 (Low) | 3 (Medium) | 4 (High) | 5 (Very high) |
|---|---|---|---|---|---|
| **1 — Very low** | — | — | — | — | — |
| **2 — Low** | — | — | R-04 | — | — |
| **3 — Medium** | — | R-01 | R-05, R-06 | R-08 | — |
| **4 — High** | — | R-02 | R-07 | R-09, R-10 | — |
| **5 — Very high** | — | R-03 | — | — | — |

### 6.2 Risk Mitigation / Aversion Plan

| Risk ID | Related WBS activity ID(s) | Mitigation / avoidance strategy | Responsible member | Contingency if risk occurs |
|---|---|---|---|---|
| R-01 | WBS-16.1, WBS-7.1 | <ul><li>Compress images before upload.</li><li>Serve posters from the TMDB CDN.</li><li>Take scheduled `pg_dump` backups.</li><li>Keep the project active before the demo.</li></ul> | Mehmet Akif Dündar | Restore from backup into a new Supabase project or a local PostgreSQL |
| R-02 | WBS-5.1, WBS-5.2, WBS-6.1 | <ul><li>Cache all TMDB data in the DB.</li><li>Throttle the import.</li><li>Keep a seed dump.</li></ul> | Mehmet Akif Dündar | Serve from the cache; hide "Where to watch" when there is no data |
| R-03 | WBS-1.1, WBS-2.1, WBS-11.1 | <ul><li>Central permission checks.</li><li>Tests for every rule.</li><li>Security review of each feature.</li></ul> | Emre Yazıcı | Hotfix, revoke tokens, temporarily disable the feature |
| R-04 | WBS-15.1, WBS-14.1 | <ul><li>Labelled test set.</li><li>Moderator queue as a second check.</li><li>HTTPS-only links.</li></ul> | Ali Eren Çiftçi | Switch the filter to flag-only mode |
| R-05 | WBS-9.1, WBS-10.1 | <ul><li>Seed demo users with ratings.</li><li>Popular-films fallback.</li></ul> | Yavuz Selim Kara | Show popular and top-rated films instead |
| R-06 | WBS-5.x, WBS-11.x, WBS-18.1 | <ul><li>Weekly progress check.</li><li>Members with free time in week 8 (Yavuz Selim, Ali Eren, Ahmet Enes) act as backup.</li></ul> | Ahmet Enes Çiğdem | Move late web or mobile activities to a backup member |
| R-07 | WBS-16.6, WBS-11.1, WBS-11.2, WBS-13.x, WBS-14.x | <ul><li>The room API contract is part of WBS-16.6.</li><li>Ali Eren develops against the contract until the chat backend is ready.</li></ul> | Taha Çali | Ali Eren helps with the chat backend; Movie Night chat falls back to the basic room screen |
| R-08 | WBS-16.4, mobile activities | <ul><li>The Flutter shell and shared components are ready in week 1.</li><li>Mobile parts start after the web part, when the screens and the API are already settled.</li></ul> | Ali Eren Çiftçi | Members with free capacity (Section 4.2) take over late mobile activities |
| R-09 | All backend activities | <ul><li>A 25% learning overhead is included in every Rust estimate (Section 3).</li><li>The Axum base (WBS-16.6) gives a common project structure and example endpoints that every owner follows.</li><li>Clippy and tests run in CI.</li><li>AI assistants help with Rust syntax and compiler errors.</li></ul> | Taha Çali | Use the 1.9 man-week buffer; keep backend code simple, with fewer custom abstractions; the Product Owner decides which parts are reduced |
| R-10 | All; mainly WBS-17.3, WBS-18.x | <ul><li>Report work is planned as activities.</li><li>1.9 man-week buffer.</li><li>Weekly critical-path check.</li><li>AI tools are used for routine work.</li></ul> | Ahmet Enes Çiğdem | The Product Owner decides which parts are reduced |
