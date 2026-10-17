# Project Charter: Solaris

## 1. Project Purpose and Objectives
Solaris is a social film platform where every user's profile is designed as their own small cinema: a lobby with posters of their favorite films and shelves of watched movies, like an old video rental store. Users log and review films, explore directors and actors, and get matched with people who share their taste. Matched users can chat, discuss films in public rooms and plan movie nights together, in a secure and privacy-aware environment.

## 2. Stakeholders & Roles
* **Product Owner:** Person 1
* **Software Engineering Team:** (roles are defined first and assigned to team members afterwards)
    * Person 1 : Project Manager & Recommendation System Developer (project management and coordination of the reports; Rust recommendation and taste matching engine with its periodic computation job; matching and recommendation APIs; watch diary, rating, review and yearly statistics APIs that feed the recommender)
    * Person 2 : Backend Developer – Identity & Security (registration, login, Google sign-in, password reset, access and refresh tokens; role-based access; profile privacy levels, blocking and reporting; rate limiting and OWASP Top 10 protection; admin APIs; QA coordination and the test report)
    * Person 3 : Backend Developer – Social & Real-time (WebSocket chat with public film rooms, private messages and spoiler tagging; notifications; movie night planning and voting; Rust spam and profanity filter and the moderator review queue)
    * Person 4 : Database Administrator & DevOps Engineer (database schema, migrations and seed data; TMDB data import; film, director and actor catalog, search and filtering APIs; backups and data protection; deployment, staging environment and CI/CD)
    * Person 5 : UI/UX Designer & Web Developer (cinema-themed design system and animations together with Person 6; then the web app: profile lobby and shelves, film pages, search, watch diary, chat, social, movie night and admin screens)
    * Person 6 : UI/UX Designer & Mobile Developer (cinema-themed design system and animations together with Person 5; then the mobile app: sign-in, search, film details, watch diary, chat and notifications; admin and moderation screens are web only)
* **GH Repo/Project URL:** {_Do not fill this field in yet; to be filled after charter approval_}

## 3. Project Scope
### Project domain
Entertainment and social media. Target users are film enthusiasts, students and friend groups who want to keep track of the films they watch, discover new ones and meet people with similar taste. Possible customers include independent cinemas, film festivals and film clubs that could use the platform to reach and engage their audience.

### In-Scope
* Authentication (registration and login implemented in-house, Google sign-in, password reset, session management with access and refresh tokens)
* Authorization & Security (role-based access: User, Moderator, Admin; profile privacy levels: public / matches only / private; blocking users so they cannot see the blocker anywhere; reporting users and content; rate limiting; protection against OWASP Top 10 vulnerabilities)
* Cinema Profile (personal cinema lobby with favorite film posters, shelves of watched films, custom lists as shelves, visiting other users' cinemas, profile photo upload with size limits and client-side compression)
* Film Database (movies, directors and actors imported from the TMDB API and cached in our own database; film, director and actor detail pages with filmographies; search and filtering by genre, year, director and actor)
* Watch Diary & Reviews (logging watched films, ratings, written reviews, watchlist, yearly statistics such as top genre, favorite director and total watch time)
* Taste Matching (similarity score between users, "find your film twin", shared favorites and films one user loved but the other has not seen, mutual approval required before messaging)
* Chat (public discussion room for each film, private messaging between matched users, spoiler tagging with blurred display)
* Content Moderation (spam and profanity filtering for messages and reviews, moderator review of reported content, removing content and suspending users)
* Movie Night Planning (creating a movie night with friends, suggesting candidate films, voting, notifying members of the chosen film and date)
* Recommendations (personalized film suggestions based on ratings, "people who liked this also liked" suggestions)
* Notifications (in-app notifications for matches, messages, movie night invitations and votes)
* Admin Panel (user and role management, platform statistics)
* Responsive Design (usable on desktop and mobile browsers)
* Mobile App (iOS and Android app built with React Native for the main user features, using the same backend API as the web app; admin and moderation screens remain web only)

### Out-of-Scope
* Streaming, hosting or synchronized playback of film content
* Cinema showtimes, ticket sales and payment processing
* Video or voice calls between users
* User-submitted film metadata outside of TMDB
* Monetization (subscriptions, advertisements)

## 4. Technology Stack

### Backend Stack
* Rust with Axum (REST API, authentication & authorization, real-time chat over WebSocket, business logic)
* Rust library crates (recommendation & taste matching engine, spam and profanity filtering), used directly by the API
* PostgreSQL (database; schema managed with sqlx migrations)
* S3-compatible object storage (profile images)
* TMDB API (film, director and actor data)

### Frontend Stack
* React with Vite and TypeScript (web user interface)
* Tailwind CSS (styling, responsive design)
* Motion, formerly Framer Motion (cinema-themed animations and transitions)

### Mobile Stack
* React Native with Expo and TypeScript (iOS and Android app)

### AI Stack
* Custom linear algebra based recommendation model (user–film rating matrix, user similarity and film recommendations), implemented in Rust

### Development & Infrastructure
* Monorepo containing the web app, mobile app, backend and database migrations (Yarn workspaces + Cargo workspace)
* Docker based development environment (VS Code Dev Containers) so every team member works in the same Linux setup
* Caddy reverse proxy (single entry point for web, API and real-time chat)
* GitHub Actions (CI/CD)
* Deployment on a single cloud virtual machine with Docker Compose, using a free-tier cloud provider

## 5. Project Milestones
| Deliverable                       | Deadline          |
|---                                |---                |
| Project Charter                   | 05.10.2026 23:59  |
| Project Plan                      | 19.10.2026 23:59  |
| Requirement Specification Report  | 02.11.2026 23:59  |
| Requirement Analysis Report       | 23.11.2026 23:59  |
| Software Design Report            | 07.12.2026 23:59  |
| Software Test Report              | 21.12.2026 23:59  |
| Codebase                          | 25.12.2026 23:59  |
| Demo                              | 26.12.2026 23:59  |
| Presentation                      | 28.12.2026 23:59  |