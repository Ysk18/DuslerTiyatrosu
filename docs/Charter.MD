# Project Charter: Solaris

## 1. Project Purpose and Objectives
Solaris is a social film platform where every user's profile is designed as their own small cinema: a lobby with posters of their favorite films, a "Coming Soon" wall of upcoming releases, and shelves of watched movies, like an old video rental store. Users log and review films, explore directors and actors, follow upcoming releases, and get matched with people who share their taste. Users can create their own chat rooms and plan both online movie nights and in-person film events, such as going to a new release or a festival screening together, in a secure and privacy-aware environment.

### What makes Solaris different from Letterboxd
Letterboxd is built around logging, rating, reviewing and listing films. Solaris covers these basics too, but it is designed around **people and shared experiences**, not only around a personal film log:

* **Your profile is a cinema:** every user has a themed cinema lobby with poster walls, a "Coming Soon" wall and video-store style shelves that other users can visit. A Letterboxd profile is a standard profile page with lists.
* **Taste matching:** Solaris computes a similarity score between users and suggests a "film twin". It shows shared favorites and films one user loved that the other has not seen yet. Letterboxd has no built-in taste matching.
* **Chat rooms and private messages:** users create their own public or private chat rooms, and matched users can message each other privately. Spoilers are blurred until the reader clicks. Letterboxd offers comments only, with no chat or private messaging.
* **Watching together, online and in person:** inside a chat room, members can plan an online Movie Night, where the recommendation engine suggests films that suit the whole group and members vote by swiping. They can also plan an in-person Film Event to see a new release or a festival screening together, and the chosen screening is sent to every participant as a cinema ticket card. Letterboxd has no group planning.
* **Own recommendation engine:** personalized and group suggestions come from our own linear-algebra model built on users' ratings.
* **Privacy by design:** profiles can be public, matches only or private. Blocking hides the blocker from the blocked user everywhere on the platform.

## 2. Stakeholders & Roles
* **Product Owner:** Yavuz Selim Kara
* **Project Manager:** Ahmet Enes Çiğdem
* **Software Engineering Team:**
    * Roles are feature-based: each member owns their features end to end. They design the UI/UX of each feature, build its backend (Rust API and database), web and mobile parts, and write and check its tests. The shared cinema-themed design system for web and mobile is created by the whole team. Each member also has a cross-cutting responsibility.
    * Yavuz Selim Kara : Owner of Taste Matching, Recommendations and Verified Accounts (Rust recommendation and taste matching engine with its periodic computation job; similarity score, "find your film twin", shared favorites and mutual approval; personalized, "also liked" and Movie Night group recommendations; verified (blue tick) account applications, approval and revocation; cross-cutting: product ownership and feature approval)
    * Emre Yazıcı : Owner of Identity, Security and Admin Panel (registration, login, Google sign-in, password reset, access and refresh tokens; role-based access; profile privacy levels, blocking and reporting; rate limiting and OWASP Top 10 protection; admin panel for user and role management, direct suspension, verification requests and platform statistics; cross-cutting: security review of every feature)
    * Taha Çali : Owner of Chat Rooms and Notifications (public and private chat rooms, invite codes, room member limit, room moderators and spoiler tagging; private messages between matched users; in-app notifications, including release reminders; cross-cutting: WebSocket real-time infrastructure and the room API contract used by Movie Nights and Film Events, API documentation and README)
    * Mehmet Akif Dündar : Owner of the Film Database and Upcoming Releases (TMDB data import and sync; film, director and actor pages, search and filtering; "Where to watch" platforms and links with country selection; "Coming Soon" page, Turkish release dates and release reminders data; cross-cutting: database schema, migrations, seed data, backups and data protection, deployment, staging environment and CI/CD)
    * Ahmet Enes Çiğdem : Project Manager & Owner of Cinema Profile and Watch Diary (cinema lobby, "Coming Soon" wall, shelves, custom lists, visiting other cinemas and profile photo upload; watch diary, ratings, reviews, watchlist and yearly statistics; cross-cutting: project management and coordination of the reports, React web app shell)
    * Ali Eren Çiftçi : Owner of Movie Nights, Film Events and Content Moderation (Movie Nights with swipe voting and start countdown; Film Events with festival and ticket links and ticket cards; Rust spam and profanity filter, link checking and the moderator review queue; cross-cutting: Flutter mobile app shell)
* **GH Repo/Project URL:** https://github.com/Ysk18/DuslerTiyatrosu

## 3. Project Scope
### Project domain
Entertainment and social media. Target users are film enthusiasts, students and friend groups who want to keep track of the films they watch, discover new ones and meet people with similar taste. Possible customers include independent cinemas, film festivals and film clubs that could use the platform to reach and engage their audience.

### In-Scope
Features marked with ⭐ are the ones that set Solaris apart from Letterboxd (see Section 1).

* ⭐ Cinema Profile (personal cinema lobby with favorite film posters, a "Coming Soon" wall of upcoming releases, shelves of watched films, custom lists as shelves, visiting other users' cinemas, profile photo upload with size limits and client-side compression)
* ⭐ Taste Matching (similarity score between users, "find your film twin", shared favorites and films one user loved but the other has not seen, mutual approval required before messaging)
* ⭐ Chat Rooms (rooms are created by users, not one per film; public rooms can only be opened by verified (blue tick) users; private rooms are joined with an invite code shared with friends; up to 100 members per room; the room owner can appoint room moderators who can delete messages and remove members; spoiler tagging with blurred display; private messaging between matched users)
* ⭐ Movie Nights & Film Events (created inside a chat room, or started from a private message)
    * Movie Night (online): the recommendation engine suggests candidate films that suit the whole group; members vote by swiping left or right, and a film is chosen when everyone swipes right on it; members watch the film on their own platforms at the same time and chat live in the room, with a start countdown
    * Film Event (in person): going together to a film in theaters or at a festival; the creator posts a screening option (film, date, time, venue) to the room; for festival screenings, users can share the festival link and the ticket purchase link; release-day events can be planned for upcoming releases; the chosen film, date and place are sent to participants as a cinema ticket-styled card, which is also shown on the home screen as a reminder until the event
* ⭐ Verified Accounts (users such as film clubs, independent cinemas, festivals and critics apply for a blue tick; an admin reviews and approves the application and can later revoke the blue tick; verified users can open public chat rooms)
* ⭐ Recommendations (personalized film suggestions based on ratings, "people who liked this also liked" suggestions, group recommendations for Movie Nights)
* ⭐ Authorization & Security (role-based access: User, Moderator, Admin; profile privacy levels: public / matches only / private; blocking users so they cannot see the blocker anywhere; reporting users and content; rate limiting; protection against OWASP Top 10 vulnerabilities)
* Upcoming Releases (a "Coming Soon" page of upcoming films from TMDB with release dates, posters and genre filtering; release dates for Turkey shown when available; release reminders for films on the user's watchlist)
* Authentication (registration and login implemented in-house, Google sign-in, password reset, session management with access and refresh tokens)
* Film Database (movies, directors and actors imported from the TMDB API and cached in our own database; film, director and actor detail pages with filmographies; search and filtering by genre, year, director and actor; a "Where to watch" section on each film page listing the platforms where the film is available, with each platform's icon linking to that platform's website, or its app on mobile, opened on a search for the film; platforms are shown for Turkey by default and users can change their country in their settings)
* Watch Diary & Reviews (logging watched films, ratings, written reviews, watchlist, yearly statistics such as top genre, favorite director and total watch time)
* Content Moderation (spam and profanity filtering for messages and reviews, checking shared festival and ticket links, moderator review of reported content, removing content and suspending users)
* Notifications (in-app notifications for matches, messages, room invitations, Movie Night and Film Event invitations, votes, Movie Night and Film Event reminders, and release reminders)
* Admin Panel (web-only screens for the Admin role: listing and searching users, changing user roles, suspending and unsuspending users directly; reviewing verified account applications, approving or rejecting them, and revoking a blue tick; platform statistics such as user counts, logged films, reviews, rooms, Movie Nights, Film Events and reports)
* Responsive Design (usable on desktop and mobile browsers)
* Mobile App (iOS and Android app built with Flutter, using the same backend API as the web app; every user-facing feature above is delivered on both web and mobile, and each feature is built for the backend, web and mobile by the same team member; admin and moderation screens remain web only)

### Out-of-Scope
* Streaming, hosting or synchronized playback of film content (in a Movie Night, every member plays the film on their own platform)
* Cinema showtimes and ticket sales (Upcoming Releases shows release dates only; Film Events link to external festival and ticket sites)
* Video or voice calls between users
* User-submitted film metadata outside of TMDB
* Advertisements

## 4. Technology Stack

### Backend Stack
* Rust with Axum (REST API, authentication & authorization, real-time chat over WebSocket, business logic)
* Rust library crates (recommendation & taste matching engine, spam and profanity filtering), used directly by the API
* PostgreSQL hosted on Supabase (database; schema managed with sqlx migrations)
* Supabase Storage (profile images)
* TMDB API (film, director and actor data, upcoming releases and regional release dates, streaming availability by country through TMDB's watch providers data, which comes from JustWatch and is shown with JustWatch attribution)

### Frontend Stack
* React with Vite and TypeScript (web user interface)
* Tailwind CSS (styling, responsive design)
* Motion, formerly Framer Motion (cinema-themed animations and transitions)

### Mobile Stack
* Flutter with Dart (iOS and Android app)

### AI Stack
* Custom linear algebra based recommendation model (user–film rating matrix, user similarity and film recommendations), implemented in Rust

### AI-Assisted Development
The team uses the following AI tools during development. These tools are not part of the product.

* **Tools:**
    * Claude / Claude Code (Anthropic)
    * ChatGPT (OpenAI)
* **How they are used:**
    * **Code writing & code review:** generating boilerplate, implementing parts of features, suggesting refactors, and reviewing pull requests before a team member reviews them.
    * **Reports & documentation:** drafting and proofreading the charter, project plan, requirement, design and test reports, README files and API documentation.
    * **UI/UX design:** exploring cinema-themed design ideas, layouts, color palettes and animation concepts for the web and mobile apps.
* **Rules:**
    * Every AI-generated output is read, tested and approved by a team member before it is merged or submitted. The team member who merges it is responsible for it.
    * AI-generated code goes through the same pull request review and CI checks as any other code.
    * No secrets, API keys, passwords or personal user data are shared with AI tools.
    * The core recommendation and matching model (AI Stack) is designed by the team. AI tools may assist with its code, but not replace the design.

### Development & Infrastructure
* Monorepo containing the web app, mobile app, backend and database migrations (Yarn workspaces for the web app, a Flutter project for the mobile app, and a Cargo workspace for the backend)
* Docker based development environment (VS Code Dev Containers) so every team member works in the same Linux setup
* Caddy reverse proxy (single entry point for web, API and real-time chat)
* GitHub Actions (CI/CD)
* Deployment on a single cloud virtual machine with Docker Compose, using a free-tier cloud provider; the database and file storage run on Supabase

## 5. Project Milestones
| Deliverable                       | Deadline          |
|---                                |---                |
| Project Charter                   | 11.10.2026 23:59  |
| Project Plan                      | 25.10.2026 23:59  |
| Requirement Specification Report  | 08.11.2026 23:59  |
| Requirement Analysis Report       | 29.11.2026 23:59  |
| Software Design Report            | 13.12.2026 23:59  |
| Software Test Report              | 27.12.2026 23:59  |
| Codebase                          | 25.12.2026 23:59  |
| Demo                              | 26.12.2026 23:59  |
| Presentation                      | 28.12.2026 23:59  |
