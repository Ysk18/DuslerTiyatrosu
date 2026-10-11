# Project Charter: Solaris

## 1. Project Purpose and Objectives
Solaris is a social film platform where every user's profile is designed as their own small cinema: a lobby with posters of their favorite films and shelves of watched movies, like an old video rental store. Users log and review films, explore directors and actors, and get matched with people who share their taste. Matched users can chat, discuss films in public rooms and plan movie nights together, in a secure and privacy-aware environment.

## 2. Stakeholders & Roles
* **Product Owner:** Yavuz Selim Kara
* **Software Engineering Team:**
    * Ahmet Enes Çiğdem : Project Manager & Backend Developer (NestJS REST API, real-time chat)
    * Yavuz Selim Kara : UI/UX Designer & Recommendation System Developer (cinema-themed visual design, profile lobby and shelf components, Rust recommendation service and its backend integration)
    * Ali Eren Çiftçi : Frontend Developer (frontend implementation: film pages, search, watch diary, chat, social and admin screens)
    * Emre Yazıcı : Security Engineer (authentication, authorization, blocking, messaging security)
    * Mehmet Akif Dündar : Database & Security Engineer (database design, data protection, TMDB data integration)
    * Taha Çali : QA & DevOps Engineer (testing, CI/CD, Rust spam and profanity filter)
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
* Responsive Design (usable on desktop and mobile browsers, API designed to support future mobile clients)

### Out-of-Scope
* Streaming, hosting or synchronized playback of film content
* Cinema showtimes, ticket sales and payment processing
* Video or voice calls between users
* User-submitted film metadata outside of TMDB
* Monetization (subscriptions, advertisements)

## 4. Technology Stack

### Backend Stack
* NestJS (REST API, authentication & authorization, real-time chat, business logic)
* Rust (recommendation & taste matching engine, spam and profanity filtering)
* PostgreSQL via Supabase (database, profile image storage)
* TMDB API (film, director and actor data)
* GitHub Actions (CI/CD)

### Frontend Stack
* React (user interface)
* Tailwind CSS (styling, responsive design)
* Framer Motion (cinema-themed animations and transitions)

### AI Stack
* Custom linear algebra based recommendation model (user–film rating matrix, user similarity and film recommendations), implemented in Rust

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