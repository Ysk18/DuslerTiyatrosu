# Software Engineering — Design Specification

<!--
Team workflow (not rendered):
- Create your own branch from docs/design-spec (docs/design-spec--<part>) and open a PR into docs/design-spec.
  One teammate reviews and approves it before it is merged.
- Edit only the blocks marked "Owner: <your name>". Every component and use case has its own subsection, so merges do not conflict.
- Reuse the IDs of the Project Plan (docs/ProjectPlan.md: T-##, D-##, WBS-#.#) and of the Requirements Analysis
  (docs/RequirementsAnalysis.md on docs/requirements-analysis, version 2.0 of the Requirements Specification: FR-##.#, NFR-##, UC-##.#, UT-##).
  Component IDs (CMP-##) are fixed in Section 2.2: use them everywhere.
- Diagrams are Mermaid code blocks, as in the earlier reports. Class diagrams: major classes and interfaces (traits), attributes with
  types and visibility (+ pub, ~ pub(crate), - private), operations with parameters and return types, relationships and multiplicities.
  Use the real names from the code, so the design matches what is built.
- Sequence diagrams: one for each detailed use case (Requirements Analysis 3.4.2–3.4.16). A further use case of your feature
  (UC-03.2, UC-10.2 ...) gets a short subsection inside your block if you draw it; the coverage matrix (3.2.1) names the diagram
  that covers every use case.
- Word limit: the whole document has at most 7500 words (penalty above it). Budget: about 220 words of text per use case
  (table and flows together) and about 110 words of notes per class diagram; diagram code and comments are not text.
  Explain every table and diagram, but briefly. The coordinator counts the words before the release.
- Change Log: list your changes in your PR description; the Change Log owner adds the rows after the merge.
- Tables that collect everyone's IDs (3.2.1 coverage matrix, DFD updates) are filled by their owner after the blocks are merged:
  send your rows in your PR description.
- Submission (course guide): PR from docs/design-spec into main, release design-spec-v1.0 with target docs/design-spec (not main)
  by the deadline, then add the TA as a reviewer (after a teammate's approval).
-->

## Cover Page

<!-- Owner: Yavuz Selim Kara -->

Only one person from each group should submit this report. Under each heading or subheading, explain every item shown in its tables, charts, and diagrams.

| Field | Details |
|---|---|
| **Course** | BLG 411E Software Engineering |
| **Report name** | Design Specification |
| **Project title** | Solaris |
| **Group name / number** | Düşler Tiyatrosu |
| **Group members** | Yavuz Selim Kara — 150220032, Ahmet Enes Çiğdem — 150220079, Ali Eren Çiftçi — 150220022, Emre Yazıcı — 150220063, Taha Çali — 150220050, Mehmet Akif Dündar — 150220015 |
| **Instructor** | Prof. Dr. Tolga Ovatman, Assoc. Prof. Dr. Ayşe Tosun Kühn |
| **Submission date** | 2026-12-20 |
| **Document version** | 1.0 |

---

## Change Log

<!-- Owner: Yavuz Selim Kara (filled from the PR descriptions after the blocks are merged) -->

| Version | Date | Author(s) | Section(s) affected | Change type | Description of change |
|---|---|---|---|---|---|
| 1.0 | 2026-12-14 | Yavuz Selim Kara | 1, 2, 3.1.4, 3.1.6, 3.1.11, 3.2.4, 3.2.10, 3.2.11 | Added | Introduction, architecture; verified accounts, matching, recommendations. |
| 1.0 | 2026-12-14 | Taha Çali | 3.1.8, 3.1.12, 3.1.13, 3.2.12, 3.2.13 | Added | Realtime, notifications, chat. |
| 1.0 | 2026-12-14 | Emre Yazıcı | 3.1.5, 3.2.2, 3.2.3, 3.2.5, 3.3 | Added | Identity, privacy, roles, account deletion; DFDs with the TA's fixes. |
| 1.0 | 2026-12-14 | Ahmet Enes Çiğdem | 3.1.1, 3.1.9, 3.2.8, 3.2.9 | Added | Web client, profile, cinema profile, diary. |
| 1.0 | 2026-12-15 | Ali Eren Çiftçi | 3.1.2, 3.1.10, 3.1.14, 3.2.14–3.2.16 | Added | Mobile client, moderation, screenings. |
| 1.0 | 2026-12-17 | Yavuz Selim Kara | 3.2.2, 3.3.3 | Updated | Deletion sets some foreign keys to null. |
| 1.0 | 2026-12-19 | Mehmet Akif Dündar | 3.1.3, 3.1.7, 3.2.6, 3.2.7 | Added | API host, catalog, film search, upcoming releases. |
| 1.0 | 2026-12-19 | Emre Yazıcı | Cover Page, Change Log, 3.3 | Updated | Submission date, Change Log; DFD flows from the other areas. |

---

## 1. Introduction

<!-- Owner: Yavuz Selim Kara -->

Solaris is a social film platform where every profile is a small cinema: users log and review films, find film twins, chat, and plan Movie Nights and Film Events, on the web and on mobile.

This document describes how Solaris is built to meet the Requirements Analysis (version 2.0 of the Requirements Specification). Section 2 shows the system architecture and its components; Section 3 the class diagram of each component, a sequence diagram for each use case, and the data flow diagrams updated to the design. The diagrams use the class and operation names of the code, so the design can be traced to the implementation.

---

## 2. System Architecture

### 2.1 System Architecture Diagram

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart TB
    User["Users (guest, user, moderator, admin)"]

    subgraph System["Solaris / system boundary"]
        Web["CMP-01 Web client<br/>(React, browser)"]
        Mobile["CMP-02 Mobile client<br/>(Flutter, iOS / Android)"]
        subgraph VM["Azure VM"]
            Proxy["Caddy reverse proxy<br/>(TLS, security headers, web build)"]
            API["CMP-03 API host: one Rust process<br/>(CMP-04 to CMP-14)"]
        end
    end

    DB[("PostgreSQL 17<br/>(Supabase)")]
    Store[("Object storage<br/>(Supabase Storage)")]
    TMDB["TMDB API"]
    Google["Google Sign-In"]
    Mail["SMTP e-mail service"]

    User -->|"clicks, taps, text"| Web & Mobile
    Web & Mobile <-->|"HTTPS: REST /api, WebSocket /ws"| Proxy
    Proxy <-->|"forwarded requests, client IP"| API
    API <-->|"SQL over TLS"| DB
    API <-->|"S3 API: photos"| Store
    API <-->|"film data (server token)"| TMDB
    API -->|"account e-mails"| Mail
    API <-->|"signing keys"| Google
    Web & Mobile -.->|"poster images"| TMDB
    Web & Mobile -.->|"sign-in, ID token"| Google
```

- **Internal components:** the web and mobile clients (CMP-01, CMP-02), the Caddy reverse proxy and the API host (CMP-03), which runs CMP-04 to CMP-14 as one process.
- **External components:** PostgreSQL and object storage (both Supabase), the TMDB API, Google Sign-In and an SMTP e-mail service.

**System architecture notes:**
Both clients send every request over HTTPS to Caddy, the single entry point: it ends TLS, adds the security headers, serves the web build and forwards `/api` (REST) and `/ws` (one WebSocket per client) to the API host with the client address (NFR-10). The database runs on Supabase outside the VM; each area owns one schema in it. Photos go to Supabase Storage. Film data comes from TMDB only to the backend, which keeps the token (NFR-27) and stores the films, so stored pages work without TMDB (NFR-21); clients load posters from TMDB's image server (NFR-29). The backend checks Google ID tokens with Google's signing keys. A failed e-mail never fails a request (NFR-37).

**Architectural decisions and constraints:**

| Decision | Reason | Requirements |
|---|---|---|
| Modular monolith: one process, one component per area, function calls between areas (ADR 0003) | one deployment for six developers | NFR-13, NFR-24 |
| Layers; an upward question is a trait of the lower component | no cycles; areas testable alone | NFR-26 |
| One schema per area, checked in CI | an area changes its tables alone | NFR-26 |
| One `AccessPolicy` for blocks, privacy, suspension and roles; hidden data answers `404` | no area forgets a rule | NFR-03, NFR-07 |
| Side effects as events after the commit | requests do not wait | NFR-13, NFR-30 |
| Generated OpenAPI contract and client types | clients cannot drift | NFR-25 |

Constraints: TMDB and Supabase have request limits, so TMDB calls are bounded (NFR-41). The recommender's model lives in memory, so one API process is assumed.

### 2.2 Component (Package) Diagram

<!-- Owner: Yavuz Selim Kara -->

```mermaid
flowchart TB
    Web["CMP-01 Web client"]
    Mobile["CMP-02 Mobile client"]

    subgraph Backend["CMP-03 API host (services/api): routes, AppState, adapters, jobs"]
        subgraph L5["layer 5"]
            SCR["CMP-14 Screenings<br/>ScreeningsService"]
        end
        subgraph L4["layer 4"]
            CHAT["CMP-13 Chat<br/>ChatService"]
        end
        subgraph L3["layer 3"]
            REC["CMP-11 Recommender<br/>RecommenderService"]
            NOT["CMP-12 Notification<br/>NotificationService"]
        end
        subgraph L2["layer 2"]
            PRO["CMP-09 Profile<br/>ProfileService"]
            MOD["CMP-10 Moderation<br/>ModerationService"]
        end
        subgraph L1["layer 1"]
            IDN["CMP-05 Identity<br/>IdentityService, AccessPolicy"]
            VER["CMP-06 Verified accounts<br/>VerificationService"]
            CAT["CMP-07 Catalog<br/>CatalogService"]
            RT["CMP-08 Realtime<br/>Hub"]
        end
        K["CMP-04 Kernel<br/>Actor, AppError, EventBus, ids"]
    end

    Web & Mobile -->|"REST /api (OpenAPI contract), /ws"| Backend
    SCR -->|"group_suggestions, group_scores"| REC
    SCR -->|"room membership"| CHAT
    CHAT -->|"are_matched"| REC
    REC -->|"RatingsSource (adapter)"| PRO
    REC -->|"PopularFilms, summaries"| CAT
    PRO -->|"summaries"| CAT
    PRO -->|"TextScreen (adapter)"| MOD
    CHAT & SCR -->|"check texts"| MOD
    REC -->|"is_verified"| VER
    CHAT -->|"can open public rooms"| VER
    NOT & CHAT -->|"publish to topics"| RT
    REC -.->|"implements RelationshipLookup"| IDN
    MOD -.->|"implements LinkCheck"| VER
    Backend -.->|"every component uses"| K
```

**Component diagram notes:**
Each box is one Rust crate in the API host, placed in its layer. A solid arrow is a call to another component's public service: to a lower layer, or within one layer through a trait the caller declares and an adapter in the API host implements ("adapter"). A dashed arrow is an upward interface: the lower component declares the trait and the higher one implements it, as `RelationshipLookup` (the "matches only" privacy level) and `LinkCheck` (blocked domains). Not drawn: every area's call to identity's `AccessPolicy`, and the events on the kernel's `EventBus`; each component's section lists them. The clients use only the REST and WebSocket interface of the generated OpenAPI contract.

#### Component and Service Responsibilities

| ID | Component (code) | Responsibility | Provided interface | Data owned |
|---|---|---|---|---|
| CMP-01 | Web client (`apps/web`) | all screens in the browser, staff screens included | screens (W-…) | none |
| CMP-02 | Mobile client (`apps/mobile`) | user screens on iOS and Android | screens (M-…) | tokens in secure storage |
| CMP-03 | API host (`services/api`) | builds the services, mounts the routes, implements adapters, runs jobs | HTTP server, `AppState` | none |
| CMP-04 | Kernel (`crates/kernel`) | shared ids, `Actor`, `AppError`, `DomainEvent`, `EventBus` | Rust types | none |
| CMP-05 | Identity (`crates/identity`) | accounts, sessions, privacy, blocks, suspensions, roles, admin | `IdentityService`, `AccessPolicy` | schema `identity` |
| CMP-06 | Verified accounts (`identity/src/verification`) | blue tick applications and decisions | `VerificationService` | `identity.verification_requests` |
| CMP-07 | Catalog (`crates/catalog`) | TMDB films and people, search, Coming Soon, popular films | `CatalogService` | schema `catalog` |
| CMP-08 | Realtime (`crates/realtime`) | WebSocket hub, topics per user and room | `Hub` | none |
| CMP-09 | Profile (`crates/profile`) | cinema, diary, ratings, reviews, lists, photos, statistics | `ProfileService` | schema `profile`, photos |
| CMP-10 | Moderation (`crates/moderation`) | text filter, link checks, reports, removals | `ModerationService` | schema `moderation` |
| CMP-11 | Recommender (`crates/recommender`) | taste model, film twins, matches, recommendations | `RecommenderService` | schema `recommender` |
| CMP-12 | Notification (`crates/notification`) | in-app notifications from events | `NotificationService` | schema `notification` |
| CMP-13 | Chat (`crates/chat`) | rooms, members, messages, private messages | `ChatService` | schema `chat` |
| CMP-14 | Screenings (`crates/screenings`) | Movie Nights, votes, Film Events | `ScreeningsService` | schema `screenings` |

Every service takes the calling `Actor`, checks access through `AccessPolicy` and returns `Result<_, AppError>`, which the API host turns into the JSON error answer.

---

## 3. Low Level Design

Describe how the components defined in Section 2 are implemented and how they collaborate to realize the use cases from the Requirements Specification.

### 3.1 Class Diagrams

One class diagram for each designed software component: major classes and interfaces, important attributes with data types and visibility, operations with parameters and return types, relationships with multiplicities.

#### 3.1.1 CMP-01 — Web client

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
classDiagram
    class router["app/router.tsx"] {
        <<module>>
        -featureRoutes: RouteObject[]
        +appRoutes: RouteObject[]
    }
    class RequireLogin {
        <<component>>
        +children: ReactNode
    }
    class client["api/client.ts"] {
        <<module>>
        +api~T~(path: string, options: RequestOptions) Promise~T~
        -send(path: string, options: RequestOptions) Promise~Response~
    }
    class ApiError {
        +status: number
        +code: string
        +retryAfterSeconds: number | undefined
    }
    class session["api/session.ts"] {
        <<module>>
        -accessToken: string | null
        -expiresAt: number
        -session: Session
        +startSession() Promise~void~
        +refreshSession() Promise~ApiError | null~
        +getAccessToken() string | null
        +useSession() Session
        +useCurrentUser() Me | null
        +setUser(user: Me) void
        +markSuspended() void
        +logOut() Promise~void~
    }
    class live["api/live.ts"] {
        <<module>>
        -socket: WebSocket | null
        -phase: string
        -listeners: Set~LiveListener~
        +listen(listener: LiveListener) function
        +useLive(listener: LiveListener) void
        -connect() Promise~void~
        -closed(code: number) void
    }
    class LiveListener {
        <<interface>>
        +frame(frame: LiveFrame) void
        +resync() void
    }
    class profileData["features/profile/data.ts"] {
        <<module>>
        +paths: object
        +useResource~T~(path: string) Loaded~T~
        +usePaged~P, T~(pathFor: function, itemsOf: function) Paged~T, P~
        +useMe() Me | null
        +failureText(error: unknown, generic: string) string
    }
    class CinemaPage {
        <<component>>
        -lobby: Loaded~LobbyDto~
        -own: boolean
        -changed(text: string) void
    }
    class PhotoEditor {
        <<component>>
        +username: string
        +version: string | null
        +onChanged() void
        +showToast(text: string) void
        -choose(file: File) void
        -send(photo: Blob) Promise~void~
        -remove() Promise~void~
    }
    class AboutDialog {
        <<component>>
        +name: string
        +bio: string
        +onSaved() void
        -submit(event: FormEvent) Promise~void~
    }
    class FavoritesDialog {
        <<component>>
        +initial: FilmCard[]
        +onSaved() void
        -films: FilmCard[]
        -save() Promise~void~
    }
    class Bell {
        <<component>>
        -rows: NotificationView[] | null
        -open: boolean
    }
    router "1" --> "0..*" RequireLogin : wraps protected pages
    router "1" --> "1" CinemaPage : u/username
    router "1" --> "1" Bell : header of Layout
    RequireLogin ..> session : useSession
    CinemaPage "1" *-- "0..1" PhotoEditor : own cinema
    CinemaPage "1" *-- "0..1" AboutDialog : own cinema
    CinemaPage "1" *-- "0..1" FavoritesDialog : own cinema
    CinemaPage ..> profileData : useResource, useMe
    profileData ..> client
    PhotoEditor ..> client : PUT or DELETE photo
    AboutDialog ..> client : PUT about
    FavoritesDialog ..> client : PUT favorites
    client ..> session : token, refresh on 401
    client ..> ApiError : throws
    live ..> session : signed in only
    live "1" o-- "0..*" LiveListener
    Bell ..> live : useLive
```

The browser loads `main.tsx`, which calls `startSession()` (refresh cookie) and serves `appRoutes`: every page sits inside `SuspendedGate` and `Layout`, and protected pages inside `RequireLogin`, which sends guests to `/login?next=…`. Screens call the server only through `api()`: it adds the in-memory access token, refreshes once on `401` (single-flight across tabs) and turns every error body into one `ApiError`. `live.ts` keeps the one WebSocket: it opens while the user is signed in and a screen listens, gets a ticket, and asks listeners to `resync` after each reconnect. Each feature folder exports its routes; its components take generated `Schemas['…']` types from `@solaris/api-types` (`LobbyDto`, `Me`). A `404` loads as `hidden`, so private and missing look alike.

#### 3.1.2 CMP-02 — Mobile client

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
classDiagram
    class SolarisApp {
        <<StatefulWidget>>
        +session: SessionController
        +routerOf(context: BuildContext) GoRouter$
    }
    class AppScope {
        <<InheritedWidget>>
        +session: SessionController
        +api: SolarisApi
        +google: GoogleAuth
        +live: LiveConnection
        +notifications: NotificationCenter
        +of(context: BuildContext) AppScope$
        +maybeOf(context: BuildContext) AppScope$
    }
    class SessionController {
        <<ChangeNotifier>>
        -_store: TokenStore
        -_ended: SessionEnd
        +me: Me
        +restore() Future
        +logIn(email: String, password: String) Future~Me~
        +signInWithGoogle(idToken: String) Future~Me~
        +logOut() Future
        +end(reason: SessionEnd) Future
        +updateMe(me: Me)
    }
    class TokenStore {
        <<interface>>
        +read() Future~Tokens~
        +write(tokens: Tokens) Future
        +clear() Future
    }
    class SecureTokenStore
    class SolarisApi {
        <<generated client>>
    }
    class AuthInterceptor {
        <<Dio Interceptor>>
        +session: SessionController
        +refresher: TokenRefresher
        +onRequest(options, handler)
        +onError(error, handler)
    }
    class TokenRefresher {
        <<interface>>
        +refresh(refreshToken: String) Future~Tokens~
    }
    class ApiTokenRefresher
    class ApiError {
        +status: int
        +code: String
        +message: String
        +retryAfter: Duration
        +from(error: DioException) ApiError$
    }
    class LiveConnection {
        -_session: SessionController
        +state: ValueListenable~LiveState~
        +listen(listener: LiveListener) VoidCallback
        +dispose()
    }
    class LiveUpdates {
        <<mixin>>
        +onLiveFrame(frame: LiveFrame)
        +onLiveResync()
    }
    class NotificationCenter {
        <<ChangeNotifier>>
        +unread: int
        +arrival: ValueListenable~Arrival~
    }
    class TestId {
        <<StatelessWidget>>
        +id: String
        +child: Widget
    }
    SolarisApp ..> AppScope : reads
    AppScope "1" *-- "1" SessionController
    AppScope "1" *-- "1" SolarisApi
    AppScope "1" o-- "0..1" LiveConnection
    AppScope "1" o-- "0..1" NotificationCenter
    SessionController "1" --> "1" TokenStore
    SecureTokenStore ..|> TokenStore
    SolarisApi "1" --> "1" AuthInterceptor : Dio interceptor
    AuthInterceptor --> TokenRefresher
    ApiTokenRefresher ..|> TokenRefresher
    AuthInterceptor ..> ApiError : maps failures
    LiveConnection --> SessionController : follows
    NotificationCenter --> LiveConnection : listens
    LiveUpdates ..> LiveConnection : listen
```

The app is one Flutter project for iOS and Android. `main.dart` builds the `SessionController`, the generated `SolarisApi` over Dio, the `LiveConnection` and the `NotificationCenter`, and gives them to every screen through `AppScope`; go_router's redirect (`buildRouter(session)`) sends signed-out users to Welcome. Tokens live only in secure storage. `AuthInterceptor` adds the access token, shares one refresh among parallel `401`s and ends the session when the refresh is refused. `ApiError` brings the server's code, message and `Retry-After` to the screen. A screen with live data mixes in `LiveUpdates`: a frame reloads it, a reconnect resyncs over REST. `TestId` puts the design ID on every screen and control a test touches.

#### 3.1.3 CMP-03 — API host

<!-- Owner: Mehmet Akif Dündar -->

```mermaid
classDiagram
    class main {
        <<binary>>
        +main() Result
        -spawn_hourly_jobs(state: AppState)
        -spawn_limit_sweep(state: AppState)
    }
    class Config {
        +database_url: String
        +port: u16
        +identity: IdentityConfig
        +request_limits: RequestLimitSettings
        +photo_store: Option~S3Settings~
        +from_env() Config$
    }
    class api {
        <<module>>
        +MIGRATOR: Migrator
        +app(state: AppState) Router
    }
    class AppState {
        +db: PgPool
        +events: EventBus
        +realtime: Hub
        +identity: IdentityService
        +catalog: CatalogService
        +profile: ProfileService
        +recommender: RecommenderService
        +notification: NotificationService
        +chat: ChatService
        +screenings: ScreeningsService
        +request_limits: RequestLimits
        +with_photo_store(db: PgPool, identity: IdentityConfig, mailer: Arc~Mailer~, photo_store: Option~S3Settings~) AppState$
    }
    class RequestLimits {
        -settings: RequestLimitSettings
        -per_ip: KeyedLimit
        +new(settings: RequestLimitSettings) RequestLimits$
        +retain_recent()
    }
    class RequestLimitSettings {
        +per_ip_per_minute: u32
        +max_body_bytes: usize
        +timeout: Duration
        +upload_timeout: Duration
    }
    class jobs {
        <<module>>
        +spawn(state: AppState)
        -forward_events(state: AppState)
        +notify_from_events(state: AppState)
        +close_ended_connections(state: AppState)
        -sync_upcoming(state: AppState)
        -recompute_twins(state: AppState)
    }
    class ws {
        <<module>>
        ~router(state: AppState) Router
        -connect(query: TicketQuery, upgrade: WebSocketUpgrade) Response
        -pump(socket: WebSocket, connection: Connection)
    }
    class ModerationTextScreen {
        <<impl TextScreen>>
    }
    class ProfileRatingsSource {
        <<impl RatingsSource>>
    }
    class WatchlistReleaseWatchers {
        <<impl ReleaseWatchers>>
        -profile: ProfileService
        -catalog: CatalogService
    }
    main ..> Config : reads
    main ..> AppState : builds once
    main ..> api : serves app(state)
    AppState "1" *-- "1" RequestLimits
    RequestLimits --> RequestLimitSettings
    AppState ..> ModerationTextScreen : wires
    AppState ..> ProfileRatingsSource : wires
    AppState ..> WatchlistReleaseWatchers : wires
    api ..> AppState : every area router
    api ..> ws : /ws
    api ..> RequestLimits : wraps /api and /ws
    jobs ..> AppState : subscribes to events
```

`main` reads `Config`, runs the migrations, builds `AppState`, gives catalog a `TmdbClient` when `TMDB_ACCESS_TOKEN` is set, starts the jobs and serves `app`. `AppState` is the only place where areas meet: it builds every service once, in layer order, and wires the adapters, each implementing the trait one area declares with another area's service (five more serve moderation, chat and notification). `app` mounts every area's router under `/api`, the WebSocket at `/ws`, answers unknown paths `404` and wraps all of it in `RequestLimits`: 1200 requests a minute per client IP, 64 KiB bodies, 30 s per request. `jobs` hands `EventBus` events to recommender, screenings, notification and the hub, and schedules the timed jobs, whose work stays in each crate.

#### 3.1.4 CMP-04 — Kernel

<!-- Owner: Yavuz Selim Kara -->

```mermaid
classDiagram
    class Actor {
        +id: UserId
        +role: Role
        +session: SessionId
        +require(role: Role) Result
    }
    class Role {
        <<enumeration>>
        User
        Moderator
        Admin
    }
    class ActorResolver {
        <<trait>>
        +resolve(bearer_token: str) Result~Actor~
    }
    class AppError {
        <<enumeration>>
        NotFound
        Unauthorized
        Forbidden
        Validation
        Conflict
        EmailNotVerified
        AccountSuspended
        RateLimited
        Internal
    }
    class EventBus {
        -sender: broadcast Sender~DomainEvent~
        +new(capacity: usize) EventBus
        +publish(event: DomainEvent)
        +subscribe() Receiver~DomainEvent~
    }
    class DomainEvent {
        <<enumeration>>
        RatingLogged
        MatchRequested
        MatchApproved
        VerificationDecided
        and 17 more
    }
    class JsonBody~T~ {
        +0: T
    }
    class UserId {
        +0: Uuid
    }
    Actor "1" --> "1" Role
    Actor --> UserId
    ActorResolver ..> Actor : creates
    ActorResolver ..> AppError : fails with
    EventBus "1" o-- "0..*" DomainEvent : carries
```

The kernel holds the types every component shares. A handler that needs a logged-in user takes an `Actor`, built through `ActorResolver`, which identity implements, so no component parses tokens; `require` answers `Forbidden` for a too-low role. Every failure is an `AppError`, which the API host turns into `{"error": {"code", "message"}}`; `Internal` details are only logged. `EventBus` is an in-process broadcast channel for events published after a commit. Typed ids keep a film id from being passed as a user id. `JsonBody` answers every malformed body with one fixed error (NFR-38).

#### 3.1.5 CMP-05 — Identity: authentication, access and admin

<!-- Owner: Emre Yazıcı -->

```mermaid
classDiagram
    class IdentityService {
        ~inner: Arc~Inner~
        +register(input: RegisterInput)
        +verify_email(token: str)
        +resend_verification(email: str, ip: IpAddr)
        +login(input: LoginInput) IssuedTokens
        +refresh(refresh_token: str, ip: IpAddr) IssuedTokens
        +google_sign_in(input: GoogleSignInInput) GoogleSignIn
        +delete_account(actor: Actor, input: DeleteAccountInput)
        +privacy(actor: Actor) PrivacySettings
        +change_privacy(actor: Actor, change: PrivacyChange) PrivacySettings
        +block(actor: Actor, target: UserId)
        +suspend(by: Actor, user: UserId, reason: str, ends_at: Option~OffsetDateTime~)
        +policy() AccessPolicy
        +with_deletion_step(step: Arc~AccountDeletionStep~) IdentityService
        +bind_relationships(lookup: Arc~RelationshipLookup~)
    }
    class Inner {
        ~db: PgPool
        ~config: IdentityConfig
        ~mailer: Arc~Mailer~
        ~events: EventBus
        ~limits: RateLimiter
        ~deletion_steps: Vec~AccountDeletionStep~
        ~relationships: OnceLock~RelationshipLookup~
    }
    class ActorResolver {
        <<trait>>
        +resolve(bearer_token: str) Actor
    }
    class AccessPolicy {
        -db: PgPool
        -clock: Arc~Clock~
        -relationships: Relationships
        +ensure_can_view(viewer: Option~Actor~, owner: UserId, scope: Scope)
        +ensure_can_view_in_tools(viewer: Actor, owner: UserId, scope: Scope)
        +visible_owners(viewer: Option~Actor~, owners: UserId[], scope: Scope) HashSet~UserId~
        +is_blocked(a: UserId, b: UserId) bool
        +is_suspended(user: UserId) bool
        +twin_opt_outs() HashSet~UserId~
    }
    class Scope {
        <<enumeration>>
        Profile
        Diary
        Reviews
        Lists
        Watchlist
        Stats
    }
    class PrivacyLevel {
        <<enumeration>>
        Public
        MatchesOnly
        Private
    }
    class PrivacySettings {
        +profile, diary, reviews, lists, watchlist, stats: PrivacyLevel
        +use_ratings_for_twins: bool
    }
    class RelationshipLookup {
        <<trait>>
        +are_matched(a: UserId, b: UserId) bool
        +matched_among(user: UserId, others: UserId[]) HashSet~UserId~
    }
    class AccountDeletionStep {
        <<trait>>
        +name() str
        +before_delete(conn: PgConnection, user: UserId) AfterCommit
    }
    class Mailer {
        <<trait>>
        +send(mail: Mail)
    }
    class AdminService {
        -identity: IdentityService
        -verification: VerificationService
        -role_limit: KeyedLimit
        -suspension_limit: KeyedLimit
        -stats_sources: Vec~StatsSource~
        +users(actor: Actor, query: UserQuery) UserPage
        +change_role(actor: Actor, user: UserId, role: Role) RoleChange
        +suspend(actor: Actor, user: UserId, reason: str, ends_at: Option~OffsetDateTime~)
        +lift_suspension(actor: Actor, user: UserId, reason: str)
        +history(actor: Actor, user: UserId, page: u32) HistoryPage
        +statistics(actor: Actor) PlatformStatistics
    }
    class StatsSource {
        <<trait>>
        +counts() Vec~[PlatformCount, u64]~
    }
    class Operator {
        -db: PgPool
        +grant_admin(email: str) GrantAdmin
    }
    class MatchLookup
    class AccountDeletion
    class SmtpMailer

    IdentityService "1" *-- "1" Inner
    IdentityService ..|> ActorResolver
    IdentityService ..> AccessPolicy : creates
    Inner "1" --> "0..*" AccountDeletionStep : runs on deletion
    Inner "1" --> "0..1" RelationshipLookup : bound once
    Inner "1" --> "1" Mailer : sends with
    AccessPolicy "1" --> "0..1" RelationshipLookup : matches_only
    AccessPolicy ..> Scope
    AccessPolicy ..> PrivacyLevel
    PrivacySettings --> PrivacyLevel
    AdminService "1" --> "1" IdentityService
    AdminService "1" --> "0..*" StatsSource : statistics
    MatchLookup ..|> RelationshipLookup : recommender
    AccountDeletion ..|> AccountDeletionStep : chat
    SmtpMailer ..|> Mailer
```

Operations return `Result<T, AppError>`; the diagram shows `T`. `IdentityService` is the only door to the `identity` schema. As the kernel's `ActorResolver` it turns a bearer token into an `Actor`, reading session, suspension and role in one query, so a role change applies at the next request. `AccessPolicy` is the one implementation of the block, privacy and suspension rules (NFR-03): every area calls it, and hidden data is `NotFound`. Two ports serve higher layers: recommender's `MatchLookup` answers `matches_only`, and an `AccountDeletionStep` (chat's room hand-over) runs inside the deletion transaction (ADR 0023). Every `AdminService` use case requires the Admin role; `Operator` appoints the first Admin from the server only (FR-04.9).

#### 3.1.6 CMP-06 — Identity: verified accounts

<!-- Owner: Yavuz Selim Kara -->

```mermaid
classDiagram
    class VerificationService {
        -db: PgPool
        -apply_limit: KeyedLimit
        -link_check: Option~LinkCheck~
        -events: EventBus
        +apply(actor: Actor, form: ApplicationForm) Application
        +my_status(actor: Actor) Option~Application~
        +pending(actor: Actor, page: u32) Vec~Application~
        +approve(actor: Actor, id: ApplicationId) Application
        +reject(actor: Actor, id: ApplicationId, reason: Option~str~) Application
        +revoke(actor: Actor, user: UserId, reason: str)
        +is_verified(users: UserId[]) HashSet~UserId~
    }
    class LinkCheck {
        <<trait>>
        +check_link(url: str) Result
    }
    class ApplicationForm {
        +account_type: AccountType
        +description: String
        +link: String
    }
    class Application {
        +id: ApplicationId
        +user: UserId
        +account_type: AccountType
        +status: VerificationStatus
        +created_at: OffsetDateTime
        +decided_by_name: Option~String~
        +rejection_reason: Option~String~
    }
    class AccountType {
        <<enumeration>>
        FilmClub
        IndependentCinema
        Festival
        Critic
    }
    class VerificationStatus {
        <<enumeration>>
        Pending
        Approved
        Rejected
        Revoked
    }
    class ModerationService
    VerificationService "1" --> "0..1" LinkCheck : checks links with
    ModerationService ..|> LinkCheck
    VerificationService ..> ApplicationForm : validates
    VerificationService "1" --> "0..*" Application : stores
    Application --> AccountType
    Application --> VerificationStatus
```

Operations return `Result<T, AppError>`; the diagram shows `T`. A user is verified while they have an approved, unrevoked application, so every decision stays in the history. `apply` validates the form (description 20–1000 characters, an `https` link), asks moderation's `LinkCheck` about the domain and allows three applications a day. Partial unique indexes allow one pending application and one live approval per user. Admin operations call `require(Role::Admin)`; nobody decides on their own application. Each decision publishes `VerificationDecided` for notification. `is_verified` answers for many users at once: every screen with a name shows the blue tick (FR-03.4), and chat asks it before opening a public room (FR-03.6).

#### 3.1.7 CMP-07 — Catalog

<!-- Owner: Mehmet Akif Dündar -->

```mermaid
classDiagram
    class CatalogService {
        -db: PgPool
        -tmdb: Option~TmdbClient~
        -on_demand: OnDemandFetch
        -events: EventBus
        +with_tmdb(tmdb: TmdbClient, on_demand: OnDemandFetch) CatalogService
        +search_films(query: Pairs) FilmCards
        +search_people(text: str, role: Option~PersonRole~) Vec~PersonCard~
        +film_page(film: FilmId, country: Option~str~) FilmPage
        +person_page(person: PersonId) PersonPage
        +upcoming(query: Pairs, today: Date) UpcomingFilms
        +upcoming_genres(today: Date) Vec~Genre~
        +summaries(films: FilmId[]) HashMap~FilmId, FilmSummary~
        +release_dates(films: FilmId[]) HashMap~FilmId, ReleaseDate~
        +upcoming_release(film: FilmId, today: Date) Option~UpcomingRelease~
        +platform_links(films: FilmId[], country: Option~str~) HashMap~FilmId, PlatformLink[]~
        +popular(limit: u32) Vec~FilmId~
        +sync_upcoming_if_due(today: Date) Option~UpcomingReport~
        +publish_release_reminders(today: Date) Vec~FilmId~
    }
    class TmdbClient {
        -http: reqwest Client
        -config: Arc~TmdbConfig~
        -throttle: Arc~Throttle~
        +discover(query: DiscoverQuery, page: u32) DiscoverPage
        +discover_upcoming(query: UpcomingQuery, page: u32) DiscoverPage
        +movie(id: i64) MovieDetails
        +person(id: i64) PersonDetails
    }
    class OnDemandFetch {
        +timeout: Duration
        +per_minute: u32
    }
    class store {
        <<module>>
        ~search_films(db: PgPool, search: FilmSearchRows) Vec~CardRow~
        ~save_details(db: PgPool, details: DetailsRows) u64
        ~upcoming_films(db: PgPool, today: Date, genre: Option~i32~, limit: i64, offset: i64) Vec~UpcomingRow~
        ~claim_release_reminders(db: PgPool, today: Date) Vec~i64~
    }
    class jobs {
        <<module>>
        +initial_import(db: PgPool, tmdb: TmdbClient, options: ImportOptions) ImportReport
        +upcoming_sync(db: PgPool, tmdb: TmdbClient, today: Date) UpcomingReport
        +upcoming_cleanup(db: PgPool, today: Date) CleanupReport
        +today_in_istanbul() Date
    }
    class FilmPage {
        +film: FilmSummary
        +details: Option~FilmDetails~
    }
    class FilmDetails {
        +overview: String
        +cast: Vec~CastMember~
        +platforms: Vec~PlatformLink~
    }
    class PlatformLink {
        +platform: Platform
        +search_url: String
        +kinds: Vec~WatchKind~
        +logo_path: Option~String~
    }
    class Platform {
        <<enumeration>>
        Netflix
        PrimeVideo
        DisneyPlus
        AppleTv
        HboMax
        Mubi
    }
    class FilmSummary {
        +id: FilmId
        +title: String
        +release_year: Option~i32~
        +genres: Vec~String~
        +directors: Vec~Director~
        +release_date: Option~Date~
        +turkish_date: bool
    }
    class ProfileService
    class RecommenderService
    class ScreeningsService
    CatalogService "1" --> "0..1" TmdbClient : on-demand fetches
    CatalogService --> OnDemandFetch
    CatalogService ..> store : SQL on schema catalog
    CatalogService ..> jobs : runs the upcoming sync
    jobs ..> TmdbClient : imports with
    CatalogService ..> FilmPage : builds
    FilmPage --> FilmSummary
    FilmPage "1" --> "0..1" FilmDetails
    FilmDetails "1" --> "0..6" PlatformLink
    PlatformLink --> Platform
    ProfileService --> CatalogService : summaries, release dates
    RecommenderService --> CatalogService : popular, summaries
    ScreeningsService --> CatalogService : summaries, platform links
```

Operations return `Result<T, AppError>`; the diagram shows `T`, and `Pairs` are the raw query pairs. `CatalogService` is the only door to the `catalog` schema: other areas call `summaries`, `release_dates`, `platform_links` and `popular` instead of joining its tables (FR-05.12, FR-05.15). `domain` validates each query and holds the rules, `store` runs the SQL, `http` maps routes to DTOs. Text, genre and year filters read only `films`, matching a substring or a close title (trigram), so typos still find the film (FR-05.5). `film_page` fetches missing details from TMDB within `OnDemandFetch` (5 s, 30 a minute, NFR-41); a failed fetch still returns the stored page (NFR-21). Only `TmdbClient` calls TMDB, at most 20 requests a second, with the server's token (NFR-27).

#### 3.1.8 CMP-08 — Realtime

<!-- Owner: Taha Çali -->

```mermaid
classDiagram
    class Hub {
        -state: Arc~Mutex~State~~
        +new() Hub$
        +connect(user: UserId, session: SessionId) Connection
        +subscribe(connection: ConnectionId, room: RoomId)
        +join_room(user: UserId, room: RoomId)
        +leave_room(user: UserId, room: RoomId)
        +publish(topic: Topic, envelope: Envelope) usize
        +publish_except(topic: Topic, envelope: Envelope, skip: UserId[]) usize
        +disconnect_user(user: UserId) usize
        +disconnect_sessions(sessions: SessionId[]) usize
        +handle_event(event: DomainEvent)
        +drop_all() usize
    }
    class State {
        -buffer: usize
        -connections: HashMap~ConnectionId, Entry~
        -by_user: HashMap~UserId, HashSet~ConnectionId~~
        -by_room: HashMap~RoomId, HashSet~ConnectionId~~
    }
    class Entry {
        -user: UserId
        -session: SessionId
        -rooms: HashSet~RoomId~
        -sender: Sender~Outgoing~
    }
    class Connection {
        -id: ConnectionId
        -receiver: Receiver~Outgoing~
        +recv() Option~Outgoing~
        +activate()
        +is_closed() bool
    }
    class Topic {
        <<enumeration>>
        User(UserId)
        Room(RoomId)
    }
    class Envelope {
        +kind: String
        +data: Value
    }
    class Outgoing {
        <<enumeration>>
        Frame(Envelope)
        Close(CloseReason)
    }
    class CloseReason {
        <<enumeration>>
        Suspended
        SessionEnded
        Replaced
    }
    class ChatService
    class NotificationService
    Hub "1" *-- "1" State
    State "1" *-- "0..*" Entry : one per connection
    Hub ..> Connection : creates
    Connection --> Hub : unregisters when dropped
    Entry ..> Outgoing : queues up to 256
    Outgoing --> Envelope
    Outgoing --> CloseReason
    Hub ..> Topic
    ChatService --> Hub : room frames
    NotificationService --> Hub : user frames
```

The hub decides who receives a frame and never touches a socket. A client gets a single-use ticket (`POST /api/auth/ws-ticket`, 30 s) and opens `GET /ws?ticket=…`; the API host redeems it with identity, calls `connect`, lets chat `subscribe_rooms`, and pumps each `Outgoing` into the socket as JSON `{"type", "data"}`. `Topic::User` reaches every device of a user (notifications); `Topic::Room`, every connection subscribed to a room (chat, Movie Night updates). `publish` never waits: a connection with 256 frames waiting is dropped (close `1013`), and the client reloads over REST, since every area stores before it publishes. A sixth connection closes the user's oldest (`4008`, NFR-42). `handle_event` closes connections on `UserSuspended` (`4003`) and `SessionsRevoked` (`4001`).

#### 3.1.9 CMP-09 — Profile

<!-- Owner: Ahmet Enes Çiğdem -->

```mermaid
classDiagram
    class ProfileService {
        -db: PgPool
        -events: EventBus
        -identity: IdentityService
        -verification: VerificationService
        -catalog: CatalogService
        -screen: Arc~dyn TextScreen~
        -photos: Arc~dyn PhotoStore~
        -write_limit: KeyedLimit
        -photo_limit: KeyedLimit
        +with_photo_store(photos: Arc~dyn PhotoStore~) ProfileService
        +check_write_limit(user: UserId)
        +log_film(user: UserId, entry: LogFilm) Uuid
        +edit_entry(user: UserId, id: Uuid, change: EntryChange)
        +delete_entry(user: UserId, id: Uuid)
        +write_review(user: UserId, entry: Uuid, text: str, spoiler: bool)
        +delete_review(user: UserId, entry: Uuid)
        +rate(user: UserId, film: FilmId, stars: f32)
        +add_to_watchlist(user: UserId, film: FilmId)
        +film_state(user: UserId, film: FilmId) FilmState
        +set_favorites(user: UserId, films: FilmId[])
        +set_about(user: UserId, display_name: str, bio: Option~str~) About
        +set_photo(user: UserId, upload: u8[]) String
        +create_list(user: UserId, texts: ListTexts) Uuid
        +add_to_list(user: UserId, list: Uuid, film: FilmId)
        +lobby(viewer: Option~Actor~, username: str) Lobby
        +visible_diary(viewer: Option~Actor~, username: str, year: Option~i32~, month: Option~u32~, page: u32) Page~DiaryItem~
        +visible_shelves(viewer: Option~Actor~, username: str, sort: ShelfSort, year: Option~i32~, page: u32) Page~ShelfFilm~
        +visible_list(viewer: Option~Actor~, list: Uuid, page: u32) ListView
        +visible_stats(viewer: Option~Actor~, username: str, year: i32) YearStats
        +film_reviews(viewer: Option~Actor~, film: FilmId, page: u32) FilmReviews
        +ratings_of(users: UserId[]) HashMap~UserId, HashMap~FilmId, f32~~
        +watched_films(users: UserId[]) HashMap~UserId, HashSet~FilmId~~
        +watchers(films: FilmId[]) Vec~(UserId, FilmId)~
        +review_source() ReviewSource
        +list_source() ListSource
        +about_source() AboutSource
        +sweep_photos() usize
    }
    class LogFilm {
        +film: FilmId
        +watched_on: String
        +rating: Option~f32~
        +rewatch: bool
    }
    class DiaryEntry {
        +id: Uuid
        +film: FilmId
        +watched_on: String
        +rating: Option~f32~
        +rewatch: bool
        +review: Option~Review~
    }
    class Review {
        +id: Uuid
        +text: String
        +spoiler: bool
    }
    class Stars {
        -0: u8
        ~new(stars: f32) Stars$
        ~half_stars() i16
    }
    class FilmState {
        +rating: Option~f32~
        +on_watchlist: bool
        +logged: bool
    }
    class Lobby {
        +user: UserId
        +username: String
        +display_name: Option~String~
        +bio: Option~String~
        +favorites: Vec~FilmCard~
        +photo_version: Option~String~
        +verified: bool
    }
    class About {
        +display_name: String
        +bio: Option~String~
    }
    class ListView {
        +id: Uuid
        +owner: UserId
        +title: String
        +description: Option~String~
        +films: Page~FilmCard~
    }
    class YearStats {
        +year: i32
        +films: u32
        +viewings: u32
        +minutes: i64
        +per_month: u32[12]
        +ratings: u32[10]
        +genres: Vec~GenreCount~
        +directors: Vec~DirectorCount~
    }
    class FilmReviews {
        +average_rating: Option~f32~
        +rating_count: i64
        +reviews: Page~FilmReview~
    }
    class TextScreen {
        <<trait>>
        +screen(author: UserId, target: ProfileText, text: str)
    }
    class ProfileText {
        <<enumeration>>
        Profile(UserId)
        Review(Uuid)
        List(Uuid)
    }
    class PhotoStore {
        <<trait>>
        +put(key: str, content_type: str, bytes: Bytes)
        +get(key: str) Option~Bytes~
        +delete(key: str)
        +keys_older_than(age: Duration) Vec~String~
    }
    class ReviewSource {
        -db: PgPool
        -policy: AccessPolicy
        +snapshot(viewer: Actor, id: Uuid) (UserId, String)
        +remove(id: Uuid)
    }
    class store {
        <<module>>
        ~insert_entry(db, id: Uuid, user: UserId, film: FilmId, watched_on: str, half_stars: Option~i16~, rewatch: bool)
        ~upsert_rating(db, user: UserId, film: FilmId, half_stars: i16)
        ~newer_rated_viewing_exists(db, id: Uuid) bool
        ~remove_from_watchlist(db, user: UserId, film: FilmId)
        ~upsert_review(db, id: Uuid, entry: Uuid, text: str, spoiler: bool) bool
    }
    class ContentSource {
        <<trait>>
    }
    class RatingsSource {
        <<trait>>
    }
    class ReleaseWatchers {
        <<trait>>
    }
    class StatsSource {
        <<trait>>
    }
    class ModerationTextScreen
    class ProfileReviewSource
    class ProfileRatingsSource
    class WatchlistReleaseWatchers
    class ProfileCounts
    class S3PhotoStore
    class MemoryPhotoStore
    class ListSource
    class AboutSource
    class IdentityService
    class CatalogService

    ProfileService "1" --> "1" TextScreen : screen
    ProfileService "1" --> "1" PhotoStore : photos
    ProfileService "1" --> "1" IdentityService : AccessPolicy, usernames
    ProfileService "1" --> "1" CatalogService : summaries
    ProfileService ..> store : SQL, profile schema
    ProfileService ..> Stars : validates ratings
    ProfileService ..> LogFilm
    ProfileService ..> ReviewSource : creates
    ProfileService ..> ListSource : creates
    ProfileService ..> AboutSource : creates
    DiaryEntry "1" *-- "0..1" Review
    TextScreen ..> ProfileText
    ModerationTextScreen ..|> TextScreen
    S3PhotoStore ..|> PhotoStore
    MemoryPhotoStore ..|> PhotoStore
    ProfileReviewSource "1" --> "1" ReviewSource
    ProfileReviewSource ..|> ContentSource
    ListSource ..> ContentSource : adapted like reviews
    AboutSource ..> ContentSource : adapted like reviews
    ProfileRatingsSource ..|> RatingsSource
    ProfileRatingsSource --> ProfileService
    WatchlistReleaseWatchers ..|> ReleaseWatchers
    WatchlistReleaseWatchers --> ProfileService
    ProfileCounts ..|> StatsSource
```

Operations return `Result<T, AppError>`; the diagram shows `T` and a selection of the 40 operations. `ProfileService` is the crate's only door: every write route calls `check_write_limit` first (60 a minute), and reads of another user's data pass identity's `AccessPolicy` (`Scope::Profile`, `Diary`, `Reviews`, `Lists`, `Stats`); hidden data is `NotFound`. `Stars` keeps 0.5–5 stars as half stars, so ratings compare without rounding. Profile and moderation share a layer, so profile declares the `TextScreen` port, which `ModerationTextScreen` (`services/api/src/adapters.rs`) implements; reviews, list texts and display name with bio pass it before they are stored. Files go to a `PhotoStore`: `S3PhotoStore` (Supabase Storage) in production, `MemoryPhotoStore` otherwise. Other crates' ports are implemented by adapters over profile: `ContentSource` (moderation, through `ReviewSource`, `ListSource`, `AboutSource`), `RatingsSource` (recommender), `ReleaseWatchers` (notification); `ProfileCounts` gives admin statistics. Rating changes publish `RatingLogged`.

#### 3.1.10 CMP-10 — Moderation

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
classDiagram
    class ModerationService {
        -db: PgPool
        -identity: IdentityService
        -filter: RwLock~Filter~
        -sources: Sources, one ContentSource per ContentKind
        -events: EventBus
        ~report_limit: KeyedLimit
        +screen(author: UserId, target: ContentRef, text: str) Result
        +check_link(url: str) Result
        +report(reporter: Actor, input: NewReport) Result
        +queue(actor: Actor, query: QueueQuery) QueuePage
        +decide(actor: Actor, item: Uuid, input: DecisionInput) Decision
        +spoiler_marks(author: UserId, marks: Vec~SpoilerMark~) Result
        +block_domain(actor: Actor, input: NewBlockedDomain) BlockedDomain
        +scan_linked_content() u32
        +set_source(kind: ContentKind, source: ContentSource)
    }
    class Filter {
        -words: map of entry to WordAction
        -blocked_domains: Vec~String~
        -flag_only: bool
        +check(text: str) Verdict
        +check_link(url: str) Result
    }
    class Verdict {
        <<enumeration>>
        Allow
        Flag
        Block
    }
    class Reason {
        <<enumeration>>
        BlockedWord
        FlaggedWord
        InsecureLink
        BlockedDomain
    }
    class ContentSource {
        <<trait>>
        +snapshot(viewer: Actor, id: Uuid) ContentSnapshot
        +remove(id: Uuid) Result
    }
    class ContentRef {
        +kind: ContentKind
        +id: Uuid
    }
    class ContentKind {
        <<enumeration>>
        User
        Review
        List
        Message
        Room
        MovieNight
        FilmEvent
    }
    class QueueItem {
        +id: Uuid
        +target: ContentRef
        +author_name: String
        +text: String
        +report_reasons: Vec~ReportReason~
        +filter_reasons: Vec~Reason~
        +report_count: i64
        +flag_count: i64
    }
    class DecisionInput {
        +action: DecisionAction
        +reason: Option~ReportReason~
        +details: Option~String~
        +suspend_days: Option~u16~
    }
    class LinkCheck {
        <<trait>>
        +check_link(url: str) Result
    }
    class MovieNightSource
    class MessageSource
    ModerationService "1" *-- "1" Filter
    Filter ..> Verdict : returns
    Verdict --> Reason
    ModerationService "1" o-- "0..7" ContentSource : one per kind
    MovieNightSource ..|> ContentSource
    MessageSource ..|> ContentSource
    ModerationService ..|> LinkCheck
    ModerationService "1" --> "0..*" QueueItem : groups reports and flags
    ModerationService ..> DecisionInput : decide
    QueueItem --> ContentRef
    ContentRef --> ContentKind
```

Every user text passes `screen` before it is stored. The in-memory `Filter` checks the word lists, phrases and links (`https` only, no blocked domain). A block is refused with its reason, a flag is stored and queued, and `screen` also indexes link hosts for the five-minute scan of newly blocked domains (FR-15.4). Moderation reads no other schema: each area registers a `ContentSource` (e.g. `MovieNightSource`, `MessageSource`) that gives the current text and removes content. Reports keep a content copy (20 an hour). The queue groups reports, flags and spoiler marks per content. `decide` closes an item under a lock, may ask identity to suspend, removes through the source and publishes `ContentRemoved` and `ReportsReviewed`. Moderation implements identity's `LinkCheck`.

#### 3.1.11 CMP-11 — Recommender

<!-- Owner: Yavuz Selim Kara -->

```mermaid
classDiagram
    class RecommenderService {
        ~db: PgPool
        ~events: EventBus
        ~ratings: RatingsSource
        ~popular: PopularFilms
        ~engine: RwLock~Engine~
        ~request_limit: KeyedLimit
        +twin_list(actor: Actor) TwinList
        +twin_detail(actor: Actor, user: UserId) TwinDetail
        +request_match(actor: Actor, target: UserId) MatchRequestOutcome
        +withdraw_request(actor: Actor, target: UserId)
        +approve(actor: Actor, requester: UserId)
        +decline(actor: Actor, requester: UserId)
        +match_list(actor: Actor) MatchList
        +are_matched(a: UserId, b: UserId) bool
        +for_you(actor: Actor) ForYou
        +also_liked_films(film: FilmId) Vec~FilmCard~
        +group_suggestions(participants: UserId[], exclude: FilmId[], limit: usize) Recommendations
        +group_scores(participants: UserId[], films: FilmId[]) Option~Vec~
        +handle_event(event: DomainEvent)
        +recompute_twins() usize
    }
    class RatingsSource {
        <<trait>>
        +all_ratings() HashMap~UserId, Ratings~
        +ratings_of(users: UserId[]) HashMap~UserId, Ratings~
        +watched_films(users: UserId[]) HashMap~UserId, FilmSet~
    }
    class PopularFilms {
        <<trait>>
        +popular(limit: u32) Vec~FilmId~
    }
    class Engine {
        ~version: ModelVersion
        -space: FilmSpace
        -index: TwinIndex
        -also_liked: AlsoLiked
    }
    class TasteModel {
        +fit(ratings: HashMap~UserId, Ratings~) TasteModel$
        +to_saved() SavedModel
    }
    class FilmSpace {
        +from_saved(saved: SavedModel) FilmSpace$
        +fold_in(user: UserId, ratings: Ratings) Option~TasteVector~
        +predictor(ratings: Ratings) UserPredictor
    }
    class TwinIndex {
        +twins(user: UserId, skip: Fn) Vec~Twin~
        +upsert(vector: TasteVector)
        +remove(user: UserId) bool
    }
    class MatchLookup {
        -db: PgPool
    }
    class RelationshipLookup {
        <<trait>>
        +are_matched(a: UserId, b: UserId) bool
    }
    class Relation {
        <<enumeration>>
        None
        RequestSent
        RequestReceived
        Matched
    }
    class ProfileRatingsSource
    class CatalogService
    RecommenderService "1" o-- "0..1" Engine : model in memory
    Engine "1" *-- "1" FilmSpace
    Engine "1" *-- "1" TwinIndex
    TasteModel ..> FilmSpace : saved as
    RecommenderService --> RatingsSource
    RecommenderService --> PopularFilms
    ProfileRatingsSource ..|> RatingsSource
    CatalogService ..|> PopularFilms
    RecommenderService ..|> RelationshipLookup
    MatchLookup ..|> RelationshipLookup
    RecommenderService ..> Relation : button state
```

Operations return `Result<T, AppError>`; the diagram shows `T`. Ratings belong to profile, so they arrive through the `RatingsSource` port (the API host's `ProfileRatingsSource`); popular films come from catalog through `PopularFilms`. The engine is pure code: `TasteModel::fit` removes a baseline (mean, user and film biases) and keeps 20 taste dimensions per user and film (truncated SVD). The `Engine` in memory holds this `FilmSpace`, the `TwinIndex` (twins by cosine similarity, computed per request) and the "also liked" lists. `RatingLogged` folds its user into the model at once; the job refits at most hourly, only after changes (FR-09.1), and stores the model, so a restart needs no refit. Requests never refit, which keeps lists under one second (NFR-14). `MatchLookup` answers identity's `RelationshipLookup` with only the pool, avoiding a reference cycle. `Relation` is the state of a user card's button. Thresholds (10 ratings, lists of 20, 30 requests a day) are provisional until Solaris has its own ratings.

#### 3.1.12 CMP-12 — Notification

<!-- Owner: Taha Çali -->

```mermaid
classDiagram
    class NotificationService {
        -db: PgPool
        -identity: IdentityService
        -verification: VerificationService
        -hub: Hub
        -release_watchers: Option~ReleaseWatchers~
        +handle_event(event: DomainEvent)
        +list(actor: Actor, page: u32) NotificationPage
        +list_unread(actor: Actor, page: u32) NotificationPage
        +unread(actor: Actor) UnreadCount
        +mark_read(actor: Actor, id: Uuid)
        +mark_all_read(actor: Actor)
        +delete_older_than(now: OffsetDateTime) u64
        -notify(notice: Notice)
        -hidden(user: UserId) Vec~Uuid~
    }
    class Notice {
        -recipient: UserId
        -kind: NotificationKind
        -actor: Option~UserId~
        -target_kind: str
        -target_id: Uuid
        -room: Option~Uuid~
        -event_key: String
    }
    class NotificationKind {
        <<enumeration>>
        MatchRequested
        MatchApproved
        DirectMessage
        RoomModerator
        RemovedFromRoom
        SpoilerMarked
        ContentRemoved
        NightCreated
        VoteReminder
        EventReminder
        VerificationApproved
        ReleaseReminder
        … 22 kinds
    }
    class NotificationView {
        +id: Uuid
        +kind: NotificationKind
        +text: String
        +actor: Option~NotificationUser~
        +target_kind: String
        +target_id: Uuid
        +film: Option~i64~
        +room: Option~Uuid~
        +count: i32
        +read: bool
        +time: OffsetDateTime
    }
    class NotificationPage {
        +items: Vec~NotificationView~
        +page: u32
        +has_more: bool
        +unread: i64
    }
    class NotificationFrame {
        +notification: NotificationView
        +unread: i64
    }
    class ReleaseWatchers {
        <<trait>>
        +released(film: FilmId) Option~ReleasedFilm~
    }
    class WatchlistReleaseWatchers
    class AccessPolicy
    class Hub
    NotificationService ..> Notice : one per recipient of an event
    Notice --> NotificationKind
    NotificationPage "1" *-- "0..20" NotificationView
    NotificationFrame "1" *-- "1" NotificationView
    NotificationService ..> NotificationPage : list
    NotificationService ..> NotificationFrame : pushes
    NotificationService --> ReleaseWatchers
    WatchlistReleaseWatchers ..|> ReleaseWatchers
    NotificationService --> AccessPolicy : blocks, suspensions
    NotificationService --> Hub : notification.* frames
```

Notifications are created only from domain events: `handle_event` turns 15 event types into one `Notice` per recipient and ignores the rest. `notify` drops a notice whose actor is the recipient, is suspended, or is blocked with them (FR-12.5). One `INSERT … ON CONFLICT (recipient_id, event_key) WHERE read_at IS NULL` stores it, so a repeated event changes nothing (FR-12.6) and another private message only raises `count` (FR-12.7). The row then goes to `Topic::User` as `notification.created` or `notification.updated` with the new counter. Reading and deletions send `notification.read` and `notification.deleted`, so every device's bell stays in step (FR-12.9). Lists have 20 per page and hide blocked and suspended actors when read. The hourly job deletes notices untouched for 90 days (FR-12.8). Release-day reminders use the `ReleaseWatchers` port, which the API host implements with profile's watchlists and catalog's titles.

#### 3.1.13 CMP-13 — Chat

<!-- Owner: Taha Çali -->

```mermaid
classDiagram
    class ChatService {
        ~db: PgPool
        ~events: EventBus
        -moderation: ModerationService
        -hub: Hub
        -identity: IdentityService
        -recommender: RecommenderService
        -limits: Limits
        +create_room(actor: Actor, new: NewRoom) RoomId
        +public_rooms(search: Option~str~, page: u32) Vec~PublicRoom~
        +join_public_room(actor: Actor, room: RoomId) Membership
        +join_with_code(actor: Actor, ip: IpAddr, code: str) Membership
        +leave_room(actor: Actor, room: RoomId)
        +my_rooms(actor: Actor) Vec~MyRoom~
        +mark_read(actor: Actor, room: RoomId)
        +create_invite(actor: Actor, room: RoomId) Invite
        +set_room_role(actor: Actor, room: RoomId, target: UserId, role: RoomRole)
        +remove_member(actor: Actor, room: RoomId, target: UserId)
        +send(actor: Actor, room: RoomId, message: NewMessage) TimelineItem
        +history(actor: Actor, room: RoomId, before: Option~MessageId~) Vec~TimelineItem~
        +delete_message(actor: Actor, room: RoomId, message: MessageId)
        +mark_spoiler(actor: Actor, room: RoomId, message: MessageId)
        +open_conversation(actor: Actor, other: UserId) OpenedConversation
        +subscribe_rooms(actor: Actor, connection: ConnectionId)
        +ensure_member(user: UserId, room: RoomId) Membership
        +post_card(author: UserId, room: RoomId, card: RoomCard) MessageId
        +broadcast(room: RoomId, kind: str, data: Serialize)
    }
    class Membership {
        +room: RoomId
        +kind: RoomKind
        +role: RoomRole
    }
    class RoomKind {
        <<enumeration>>
        Public
        Private
        Direct
    }
    class RoomRole {
        <<enumeration>>
        Owner
        Moderator
        Member
        +can_moderate() bool
    }
    class MyRoom {
        +id: RoomId
        +kind: RoomKind
        +name: Option~String~
        +role: RoomRole
        +members: i64
        +unread: i64
    }
    class TimelineItem {
        +id: MessageId
        +room: RoomId
        +author: Option~UserId~
        +content: ItemContent
        +removed: bool
    }
    class ItemContent {
        <<enumeration>>
        Text(body, spoiler: Option~Spoiler~, marked: bool)
        Deleted
        Card(card: RoomCard)
    }
    class NewMessage {
        +text: String
        +spoiler: Option~Spoiler~
    }
    class Spoiler {
        +film: Option~FilmId~
    }
    class ContentSource {
        <<trait>>
        +snapshot(viewer: Actor, id: Uuid) ContentSnapshot
        +remove(id: Uuid)
    }
    class AccountDeletionStep {
        <<trait>>
        +before_delete(conn: PgConnection, user: UserId) AfterCommit
    }
    class StatsSource {
        <<trait>>
        +counts() Vec~PlatformCount, u64~
    }
    class MessageSource
    class RoomSource
    class AccountDeletion
    class ChatCounts
    class RoomAccess {
        +ensure_member(user: UserId, room: RoomId) Membership
        +broadcast(room: RoomId, kind: str, data: Serialize)
    }
    ChatService ..> Membership
    Membership --> RoomKind
    Membership --> RoomRole
    ChatService ..> MyRoom : room list with unread
    ChatService ..> TimelineItem : history, send
    TimelineItem "1" *-- "1" ItemContent
    ItemContent ..> Spoiler
    NewMessage "1" o-- "0..1" Spoiler
    MessageSource ..|> ContentSource
    RoomSource ..|> ContentSource
    AccountDeletion ..|> AccountDeletionStep
    ChatCounts ..|> StatsSource
    RoomAccess ..> ChatService : built from
```

Operations return `Result<T, AppError>`; the diagram shows `T`. A room is public, private or a private conversation (`Direct`), with up to 100 members. `ensure_member` checks membership in the database on every call, so a removed user loses access at once; for a non-member a room is `NotFound`. `send` checks the limit (30 messages a minute), the membership and the length (1 to 2,000 characters), asks moderation's `screen`, stores the message, publishes `MessageSent`, and pushes `chat.message` to the room, skipping members blocked with the author (FR-11.13). Moderation reaches messages and rooms through `MessageSource` and `RoomSource`; identity reaches chat for account deletion and platform counts. Screenings posts its cards with `post_card` and checks members with `RoomAccess`, which holds only the pool and the hub, so no reference cycle forms. `my_rooms` counts unread messages from `read_marks` (FR-11.14).

#### 3.1.14 CMP-14 — Screenings

<!-- Owner: Ali Eren Çiftçi -->

```mermaid
classDiagram
    class ScreeningsService {
        ~db: PgPool
        ~chat: ChatService
        ~moderation: ModerationService
        ~catalog: CatalogService
        ~films: GroupFilms
        ~write_limit: KeyedLimit
        -clock: Clock
        ~events: Option~EventBus~
        +create_night(actor: Actor, input: NewMovieNight) MovieNight
        +movie_night(actor: Actor, id: MovieNightId) MovieNight
        +join_night(actor: Actor, id: MovieNightId) Result
        +add_candidate(actor: Actor, id: MovieNightId, film: FilmId) Result
        +vote(actor: Actor, id: MovieNightId, film: FilmId, yes: bool) Result
        +change_night_time(actor: Actor, id: MovieNightId, change: NightTimeChange) MovieNight
        +pick_film(actor: Actor, id: MovieNightId, film: FilmId) Result
        +create_event(actor: Actor, input: NewFilmEvent) FilmEvent
        +join_event(actor: Actor, id: FilmEventId) Result
        +set_ticket(actor: Actor, id: FilmEventId, has_ticket: bool) Result
        +tickets(actor: Actor) Vec~FilmEvent~
        +run_due(now: OffsetDateTime) DueReport
        +handle_event(event: DomainEvent) Result
    }
    class GroupFilms {
        <<trait>>
        +suggestions(group: UserId[], exclude: FilmId[], limit: usize) Vec~FilmId~
        +scores(group: UserId[], films: FilmId[]) Option~TieScores~
    }
    class RecommendedFilms
    class MovieNight {
        +id: MovieNightId
        +room: RoomId
        +title: Option~String~
        +starts_at: OffsetDateTime
        +voting_deadline: OffsetDateTime
        +state: NightState
        +winner: Option~ScreeningFilm~
        +candidates: Vec~Candidate~
        +me: MyNightPart
    }
    class NightState {
        <<enumeration>>
        Voting
        AwaitingPick
        Scheduled
        Live
        Ended
        Cancelled
    }
    class MyNightPart {
        +participant: bool
        +can_manage: bool
        +can_pick: bool
        +can_report: bool
    }
    class FilmEvent {
        +id: FilmEventId
        +room: RoomId
        +film: ScreeningFilm
        +starts_at: OffsetDateTime
        +venue_name: String
        +ticket_url: Option~String~
        +going_count: i64
        +me: MyAttendance
    }
    class MyAttendance {
        +going: bool
        +has_ticket: bool
        +can_manage: bool
        +can_report: bool
    }
    class DueReport {
        +decided: u32
        +live: u32
        +ended: u32
        +vote_reminders: u32
        +event_reminders: u32
    }
    class ContentSource {
        <<trait>>
    }
    class MovieNightSource
    class FilmEventSource
    RecommendedFilms ..|> GroupFilms
    ScreeningsService "1" --> "1" GroupFilms
    ScreeningsService ..> MovieNight : builds
    ScreeningsService ..> FilmEvent : builds
    ScreeningsService ..> DueReport : run_due
    MovieNight --> NightState
    MovieNight "1" *-- "1" MyNightPart
    FilmEvent "1" *-- "1" MyAttendance
    MovieNightSource ..|> ContentSource
    FilmEventSource ..|> ContentSource
```

Nights and events live in chat rooms: every use case first asks chat for the actor's membership, so a non-member gets `NotFound`, and writes are limited per user. Titles, venues, notes and links go through moderation's `screen`. Group suggestions and the tie-break come from the recommender through the `GroupFilms` port. After a commit the service posts the room card, sends a `screenings.*_updated` frame to the room and publishes a `ScreeningNotice` for notification. `run_due`, the minute job, sends reminders, closes the vote, starts and ends nights, each step once under a row lock. `MyNightPart` and `MyAttendance` tell clients which actions to show; the service checks each again. `MovieNightSource` and `FilmEventSource` let moderation read and remove them.

### 3.2 Sequence or Collaboration Diagrams

A sequence diagram for each use case of the Requirements Specification, showing how the actor, UI, backend, services and data stores or external integrations interact. Use the classes, interfaces and operations of Sections 2.2 and 3.1.

<!--
Structure for every use case subsection (template 3.2.2):
| Field | Description |
|---|---|
| **Use case ID** | UC-##.# |
| **Use case name** | [Name from the Requirements Specification] |
| **Related Project Plan task(s)** | [T-## / WBS-#.#] |
| **Related functional requirement(s)** | [FR-##.#] |
| **Actor(s)** | [UT-## — Actor name] |
| **Participating components** | [CMP-## — Component name(s)] |
| **Pre-condition(s)** | [Conditions from the corresponding use case] |
| **Post-condition(s)** | [Expected system state after successful completion] |

**Sequence diagram:** (Mermaid sequenceDiagram; alt blocks for the alternative and exception flows)

**Main success flow:** [the messages in order: which component performs each operation, what is exchanged]

**Alternative / exception flows:** [each branch, its condition, the response and the resulting state; consistent with the use case]
-->

#### 3.2.1 Use Case Design Coverage Matrix

<!-- Owner: Ahmet Enes Çiğdem (filled after the use case subsections are merged) -->

| Use case ID | Use case name | Related functional requirement ID(s) | Participating component ID(s) | Diagram reference |
|---|---|---|---|---|
| UC-01.1 | Register and verify an account | FR-01.1–FR-01.6, FR-01.8, FR-01.17, FR-02.9 | CMP-01, CMP-02, CMP-03, CMP-05 | Section 3.2.2 |
| UC-01.6 | Delete my account | FR-01.19 | CMP-01, CMP-02, CMP-03, CMP-05, CMP-13 | Section 3.2.2 |
| UC-02.1 | Set privacy levels | FR-02.3, FR-02.4, FR-02.5, FR-02.11, FR-02.12 | CMP-01, CMP-02, CMP-03, CMP-05, CMP-09, CMP-11 | Section 3.2.3 |
| UC-03.1 | Apply for a verified account | FR-03.1, FR-03.2 | CMP-01, CMP-02, CMP-03, CMP-06, CMP-10 | Section 3.2.4 |
| UC-03.2 | Revoke a blue tick | FR-03.5 | CMP-01, CMP-03, CMP-06, CMP-12 | Section 3.2.4 |
| UC-04.1 | Change a user's role | FR-04.1–FR-04.3, FR-04.5, FR-04.8, FR-02.1, FR-02.2 | CMP-01, CMP-03, CMP-05 | Section 3.2.5 |
| UC-05.1 | Browse and search films | FR-05.1–FR-05.11, FR-05.13, FR-05.14, FR-08.7 | CMP-01, CMP-02, CMP-03, CMP-07, CMP-09 | Section 3.2.6 |
| UC-06.1 | Follow upcoming releases | FR-06.1–FR-06.9 | CMP-01, CMP-02, CMP-03, CMP-07, CMP-09, CMP-12 | Section 3.2.7 |
| UC-07.1 | Build my cinema profile | FR-07.1–FR-07.4, FR-07.6, FR-07.7, FR-07.9 | CMP-01, CMP-02, CMP-03, CMP-05, CMP-07, CMP-09, CMP-10 | Section 3.2.8 |
| UC-08.1 | Log and review a film | FR-08.1–FR-08.3, FR-08.6, FR-08.9 | CMP-01, CMP-02, CMP-03, CMP-07, CMP-09, CMP-10, CMP-11 | Section 3.2.9 |
| UC-09.1 | Find a film twin | FR-09.1–FR-09.6 | CMP-01, CMP-02, CMP-03, CMP-05, CMP-06, CMP-09, CMP-11, CMP-12 | Section 3.2.10 |
| UC-10.1 | Get film recommendations | FR-10.1, FR-10.2, FR-10.4 | CMP-01, CMP-02, CMP-03, CMP-07, CMP-09, CMP-11 | Section 3.2.11 |
| UC-10.2 | Get group recommendations | FR-10.3 | CMP-07, CMP-09, CMP-11, CMP-14 | Section 3.2.11 |
| UC-11.1 | Chat in a room | FR-11.8–FR-11.11, FR-11.13–FR-11.15 | CMP-01, CMP-02, CMP-03, CMP-05, CMP-08, CMP-10, CMP-13 | Section 3.2.12 |
| UC-12.1 | Receive a notification | FR-12.1–FR-12.3, FR-12.5–FR-12.7, FR-12.9 | CMP-01, CMP-02, CMP-03, CMP-05, CMP-08, CMP-12 | Section 3.2.13 |
| UC-13.1 | Plan a Movie Night | FR-13.1–FR-13.4, FR-13.10–FR-13.12, FR-13.16 | CMP-01, CMP-02, CMP-03, CMP-10, CMP-11, CMP-12, CMP-13, CMP-14 | Section 3.2.14 |
| UC-14.1 | Organize a Film Event | FR-14.1, FR-14.2, FR-14.6, FR-14.7, FR-14.9, FR-14.10 | CMP-01, CMP-02, CMP-03, CMP-07, CMP-10, CMP-12, CMP-13, CMP-14 | Section 3.2.15 |
| UC-15.1 | Check content when it is posted | FR-15.1–FR-15.4 | CMP-01, CMP-02, CMP-03, CMP-08, CMP-10, CMP-13 | Section 3.2.16 |

#### 3.2.2 UC-01.1 — Register and verify an account

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-01.1 |
| **Use case name** | Register and verify an account |
| **Related Project Plan task(s)** | T-01 / WBS-1.1, WBS-1.2, WBS-1.3 |
| **Related functional requirement(s)** | FR-01.1–FR-01.6, FR-01.8, FR-01.17, FR-02.9 |
| **Actor(s)** | UT-01 — Guest; UT-07 — E-mail service |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-05 Identity |
| **Pre-condition(s)** | The guest is logged out. |
| **Post-condition(s)** | A verified User account exists; the guest can log in (UC-01.2). |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor G as Guest
    participant UI as Client (W-AUTH-03, M-AUTH-02)
    participant H as API host: identity router
    participant S as IdentityService
    participant DB as identity.users, email_tokens
    participant M as Mailer (SMTP)

    G->>UI: e-mail, username, password
    UI->>H: POST /api/auth/register
    H->>S: register(RegisterInput)
    S->>S: limits.check(RegisterPerIp), parse_email, parse_username, check_password
    alt A1: malformed e-mail or username, weak password
        S-->>UI: 422 validation
        UI-->>G: field marked with the reason
    else well-formed
        S->>S: hash_password (argon2id)
        S->>DB: find_by_email, username_taken
        alt A1: username of another account
            S-->>UI: 409 conflict
        else e-mail of a verified account (FR-01.6)
            S--)M: already_registered_mail (owner's notice)
            S-->>UI: 202
        else new or unverified e-mail
            S->>DB: users::insert (unverified), email_tokens::insert(VerifyEmail, 24 h)
            S--)M: verify_email_mail(link), after the commit
            S-->>UI: 202
            UI-->>G: "Check your inbox" (W-AUTH-04, M-AUTH-03)
        end
    end
    M--)G: link /verify-email#token=…
    G->>UI: open the link (W-AUTH-07)
    UI->>H: POST /api/auth/verify-email {token}
    H->>S: verify_email(token)
    S->>DB: find_valid, users::lock, consume
    alt token valid
        S->>DB: mark_verified
        S-->>UI: 204
        UI-->>G: "E-mail verified", log in
    else E1: unknown, used or expired link
        S-->>UI: 422 validation
        UI-->>G: "Send a new link"
        G->>UI: e-mail address
        UI->>H: POST /api/auth/verify-email/resend
        H->>S: resend_verification(email, ip)
        S->>DB: invalidate old token, insert a new one
        S--)M: verify_email_mail(new link)
        S-->>UI: 202
    end
```

**Main success flow:** `register` checks the rate limit, the e-mail, the username and the password strength, hashes the password with argon2id and, in one transaction, stores an unverified user and a hashed single-use token valid for 24 hours. After the commit the `Mailer` sends the link; a failed e-mail does not change the `202` (NFR-37). `verify_email` locks the user row, consumes the token and marks the address verified (`204`).

**Alternative / exception flows:** A1: malformed input answers `422` naming the field, a taken username `409`; nothing is stored. A verified account's e-mail also gets `202`, and its owner a notice instead of a link, so no answer reveals an account (NFR-04). Google sign-up creates a verified account once a username is chosen (W-AUTH-06). E1: an unknown, used or expired link answers `422`; `resend_verification` issues a new link and always answers `202`. Accounts unverified after 7 days are deleted hourly (FR-01.5).

##### UC-01.6 — Delete my account

Actor UT-02 Registered user; FR-01.19, NFR-39; components CMP-01/02, CMP-03, CMP-05, CMP-13. Pre-condition: logged in, not an Admin. Post-condition: the user's data is gone from every area.

```mermaid
sequenceDiagram
    actor U as Registered user
    participant UI as Client (W-ACCOUNT-01, M-ACCOUNT-01)
    participant S as IdentityService
    participant C as chat AccountDeletion
    participant DB as PostgreSQL (every schema)
    participant B as EventBus

    U->>UI: Delete account, with the password
    UI->>S: DELETE /api/auth/account → delete_account(actor, input)
    alt Admin / wrong password or Google confirmation
        S-->>UI: 409 / 422, nothing is deleted
    else confirmed
        S->>DB: BEGIN, users::lock_for_update
        S->>C: before_delete(tx, user)
        C->>DB: leave rooms (hand over owned ones), close private conversations
        S->>DB: DELETE identity.users (CASCADE or SET NULL in every schema)
        alt a step or the delete fails
            S->>DB: ROLLBACK
            S-->>UI: 500, the account stays
        else
            S->>DB: COMMIT
            S--)B: SessionsRevoked, then the steps' AfterCommit work
            S-->>UI: 204
        end
    end
```

One transaction deletes the account everywhere or nowhere (NFR-39): every area's foreign keys to `identity.users` cascade, or are set to null where another record outlives the account (moderation items, staff decisions), and chat's `AccountDeletionStep` hands over rooms first. Profile's hourly sweep removes the photo file.

#### 3.2.3 UC-02.1 — Set privacy levels

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-02.1 |
| **Use case name** | Set privacy levels |
| **Related Project Plan task(s)** | T-02 / WBS-2.1, WBS-2.2, WBS-2.3 |
| **Related functional requirement(s)** | FR-02.3, FR-02.4, FR-02.5, FR-02.11, FR-02.12 |
| **Actor(s)** | UT-02 — Registered user |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-05 Identity; CMP-09 Profile and CMP-11 Recommender as callers of `AccessPolicy` |
| **Pre-condition(s)** | The user is logged in. |
| **Post-condition(s)** | The new levels are stored and apply to every viewer from the next request. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Registered user
    participant UI as Client (W-PRIVACY-01, M-PRIVACY-01)
    participant H as API host: identity router
    participant S as IdentityService
    participant DB as identity.privacy_settings
    participant O as Other areas (ProfileService, RecommenderService)
    participant P as AccessPolicy

    U->>UI: open privacy settings
    UI->>H: GET /api/users/me/privacy
    H->>S: privacy(actor)
    S->>DB: privacy::find(user)
    S-->>UI: 200 PrivacySettings (defaults: all public)
    U->>UI: change a level or the twin switch
    UI->>H: PATCH /api/users/me/privacy {PrivacyChange}
    alt E1: unknown level or field
        H-->>UI: 422 validation
        UI-->>U: save failed, the old level stays
    else valid body
        H->>S: change_privacy(actor, change)
        S->>S: limits.check(PrivacyChangePerUser)
        alt E1: over 60 changes an hour, or the save fails
            S-->>UI: 429 / 500, nothing stored
            UI-->>U: save failed, the old level stays
        else
            S->>DB: privacy::upsert(user, change)
            DB-->>S: all settings
            S-->>UI: 200 PrivacySettings
            UI-->>U: saved
        end
    end
    Note over O,P: any viewer's next request
    O->>P: ensure_can_view(viewer, owner, scope) / visible_owners
    P->>DB: levels, blocks, suspension (one query)
    alt hidden by the stricter of section and profile level
        P-->>O: NotFound (404)
    else visible
        P-->>O: Ok
    end
    opt A1: use_ratings_for_twins = false
        O->>P: twin_opt_outs()
        P-->>O: users left out of others' twin lists
    end
```

**Main success flow:** `privacy` returns the stored settings, or the defaults (all `public`, ratings used for twins) for a user who never changed them. A change sends only the changed fields as `PrivacyChange`; `change_privacy` checks the limit and upserts the row in one statement. Nothing is cached: `AccessPolicy` reads the levels on every call, applies the stricter of the section's and the profile's level, asks recommender's `RelationshipLookup` for `matches_only`, and answers `NotFound` for hidden content (FR-02.5).

**Alternative / exception flows:** A1: switching off "Use my ratings for film twins" adds the user to `twin_opt_outs`; recommender leaves them out of other users' twin lists and suggestions. E1: an unknown level or field answers `422`, a 61st change in an hour `429`, a failed save `500`; the single upsert leaves the old levels in place, and the client shows the save-failed state.

#### 3.2.4 UC-03.1 — Apply for a verified account

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-03.1 |
| **Use case name** | Apply for a verified account |
| **Related Project Plan task(s)** | T-03 / WBS-3.1, WBS-3.2, WBS-3.3 |
| **Related functional requirement(s)** | FR-03.1, FR-03.2 |
| **Actor(s)** | UT-02 — Registered user |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-06 Verified accounts, CMP-10 Moderation |
| **Pre-condition(s)** | The user is logged in and not verified. |
| **Post-condition(s)** | A pending application is stored and awaits an admin (UC-04.3). |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Registered user
    participant UI as Client (W-VERIFIED-01–03)
    participant H as API host: verification router
    participant V as VerificationService
    participant L as ModerationService (LinkCheck)
    participant DB as identity.verification_requests

    U->>UI: open "Verified account"
    UI->>H: GET /api/verification/me
    H->>V: my_status(actor)
    V->>DB: latest_of(user)
    DB-->>V: none or latest application
    alt A1: an application is pending
        V-->>UI: Application (pending)
        UI-->>U: status card instead of the form
    else no pending application
        V-->>UI: none / rejected / revoked
        UI-->>U: form: type, description, link
        U->>UI: submit
        UI->>H: POST /api/verification/applications {form}
        H->>V: apply(actor, form)
        V->>V: validate(form)
        V->>L: check_link(url) (only for a valid form)
        alt E1: invalid field or blocked domain
            V-->>UI: 422 naming the field
            UI-->>U: field marked with the reason
        else valid
            V->>V: apply_limit.check, is_verified(actor)
            V->>DB: insert(user, form)
            DB-->>V: row (pending)
            V-->>UI: 201 Application (pending)
            UI-->>U: "Application sent" status card
        end
    end
```

**Main success flow:** the client asks `my_status` for the latest application and, without a pending one, shows the form. On submit, the API host resolves the `Actor` and calls `apply`, which validates the fields, has `LinkCheck` check the domain, checks the daily limit and that the user is not verified, and inserts a pending row. The client shows the status card.

**Alternative / exception flows:** A1: a pending application shows its status card instead of the form; a rejected one also shows the reason (FR-03.2). E1: an invalid field, a non-`https` link or a blocked domain answers `422` naming the field and stores nothing. A second pending application answers `409`, a fourth in a day `429`.

##### UC-03.2 — Revoke a blue tick

Actor UT-05 Admin; FR-03.5; components CMP-01, CMP-03, CMP-06, CMP-12. Pre-condition: the user is verified. Post-condition: the blue tick is gone and the user may apply again.

```mermaid
sequenceDiagram
    actor A as Admin
    participant UI as Web (W-ADMIN-07)
    participant V as VerificationService
    participant DB as identity.verification_requests
    participant N as NotificationService

    A->>UI: Revoke, with a reason
    UI->>V: POST /api/admin/users/{id}/revoke-verification → revoke(actor, user, reason)
    V->>V: require(Admin), validate_reason
    alt user is verified
        V->>DB: revoke(user, admin, reason)
        V--)N: VerificationDecided(Revoked, reason)
        N->>N: store the user's notice
        V-->>UI: 204
    else not verified / no reason
        V-->>UI: 404 / 422, nothing changes
    end
```

The approved row is marked revoked, so the history stays; after the commit, notification tells the user the reason.

#### 3.2.5 UC-04.1 — Change a user's role

<!-- Owner: Emre Yazıcı -->

| Field | Description |
|---|---|
| **Use case ID** | UC-04.1 |
| **Use case name** | Change a user's role |
| **Related Project Plan task(s)** | T-04 / WBS-4.1, WBS-4.2 |
| **Related functional requirement(s)** | FR-04.1–FR-04.3, FR-04.5, FR-04.8, FR-02.1, FR-02.2 |
| **Actor(s)** | UT-05 — Admin |
| **Participating components** | CMP-01 Web client, CMP-03 API host, CMP-05 Identity |
| **Pre-condition(s)** | The Admin is logged in on the web (the mobile app has no admin screens, FR-04.8). |
| **Post-condition(s)** | The user has the new role from their next request; their history shows the change. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor A as Admin
    participant UI as Web (W-ADMIN-02, -03, -04)
    participant H as API host: admin router
    participant S as AdminService
    participant DB as identity.users, role_changes, suspensions

    A->>UI: search users
    UI->>H: GET /api/admin/users?q=…
    H->>S: users(actor, UserQuery)
    S-->>UI: 200 UserPage (role, status)
    A->>UI: open a user, "Change role"
    alt A1: the Admin cancels
        UI-->>A: dialog closes, nothing is sent
    else the Admin confirms a role
        UI->>H: PUT /api/admin/users/{id}/role {role}
        H->>S: change_role(actor, user, role)
        S->>S: require_admin, role_limit.check
        alt E1: own role
            S-->>UI: 403 forbidden
        else another user
            S->>DB: lock_many_for_update(admin, user)
            alt no longer Admin / unknown user / staff role for a suspended user
                S-->>UI: 403 / 404 / 409, nothing changes
            else the user already has the role
                S-->>UI: 204 (Unchanged, no history row)
            else a new role
                S->>DB: set_role, role_changes::insert(old, new, admin)
                S-->>UI: 204 (Changed)
                UI-->>A: new role shown on the user page
            end
        end
    end
    Note over A,DB: the user's next request: resolve() reads the new role
```

**Main success flow:** the Admin finds the user through `users` (search, role and status filters) and confirms a role in the dialog. `change_role` checks the limit and that the target is someone else, locks both rows in id order, reads the Admin's role again under the lock, and writes the role with a `role_changes` row naming the old role, the new one and the Admin (FR-04.5). Access tokens carry no role: `resolve` reads it on every request, so the change applies from the next one (FR-04.3).

**Alternative / exception flows:** A1: cancelling sends nothing. E1: an Admin's own role answers `403`, so an Admin always remains. Two Admins demoting each other at once cannot both succeed: the second finds itself no longer Admin (`403`). An unknown or unverified user answers `404`, a staff role for a suspended user `409`, a 31st change in an hour `429`.

#### 3.2.6 UC-05.1 — Browse and search films

<!-- Owner: Mehmet Akif Dündar -->

| Field | Description |
|---|---|
| **Use case ID** | UC-05.1 |
| **Use case name** | Browse and search films |
| **Related Project Plan task(s)** | T-05 / WBS-5.1, WBS-5.2, WBS-5.3, WBS-5.4 |
| **Related functional requirement(s)** | FR-05.1–FR-05.11, FR-05.13, FR-05.14, FR-08.7 |
| **Actor(s)** | UT-02 — Registered user; UT-01 — Guest; UT-08 — TMDB API |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-07 Catalog, CMP-09 Profile (reviews) |
| **Pre-condition(s)** | The catalogue is available (the initial import has run). |
| **Post-condition(s)** | The user knows where to watch the film. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Guest / Registered user
    participant UI as Client (W-SEARCH-01/02, W-FILM-01, M-SEARCH-01/02, M-FILM-01)
    participant H as API host: catalog router
    participant C as CatalogService
    participant DB as catalog.films, film_details, credits, film_providers
    participant T as TMDB API (TmdbClient)
    participant P as ProfileService

    U->>UI: title, genres, years, director or actor
    UI->>H: GET /api/films?q=…&genre=…&sort=…&page=…
    H->>C: search_films(query)
    alt invalid filter
        C-->>UI: 422 naming the parameter
    else valid
        C->>DB: search_films, count_films (substring or trigram)
        C-->>UI: 200 FilmCards (20 per page, total)
    end
    U->>UI: open a film
    UI->>H: GET /api/films/{id}?country=TR
    H->>C: film_page(film, country)
    C->>DB: film_state(film)
    opt details not stored (FR-05.14)
        C->>T: movie(id), within OnDemandFetch
        alt E1: TMDB down, slow or over 30 a minute
            T-->>C: error or 5 s timeout, logged only
        else fetched
            C->>DB: save_details (not permanent)
        end
    end
    C->>DB: summaries, film_details, film_cast, film_providers(country)
    C-->>UI: 200 FilmPage (details or none)
    UI->>P: GET /api/films/{id}/reviews → film_reviews(viewer, film, page)
    P-->>UI: reviews the viewer may see
    alt A1: no platform in the country
        UI-->>U: page without "Where to watch"
    else platforms
        UI-->>U: details, reviews, platform icons
        U->>UI: tap a platform
        UI-->>U: web: the platform's search, mobile: its app, else the website
    end
```

**Main success flow:** `search_films` validates the query, then matches titles by substring or trigram similarity, so a typo still finds the film (FR-05.5); genre and year filters read `films`, director and actor filters the stored credits (FR-05.6). Results come 20 a page with the total, by relevance, newest or rating. `film_page` checks the film exists, fetches missing details once and returns summary, overview, main cast and "Where to watch" for the country, `TR` by default (FR-05.10): one entry per platform, in a fixed order of six, with how it is offered (stream, rent, buy). Each entry carries a search link (FR-05.8, FR-05.9); profile supplies the reviews the viewer may see (FR-08.7). A cast or director name opens the person page with the filmography (FR-05.4).

**Alternative / exception flows:** A1: a country without platforms hides the section (FR-05.11). E1: TMDB down, slow or over budget is only logged; the page shows stored data (NFR-21). An invalid filter answers `422`, an unknown film `404`.

#### 3.2.7 UC-06.1 — Follow upcoming releases

<!-- Owner: Mehmet Akif Dündar -->

| Field | Description |
|---|---|
| **Use case ID** | UC-06.1 |
| **Use case name** | Follow upcoming releases |
| **Related Project Plan task(s)** | T-06 / WBS-6.1, WBS-6.2, WBS-6.3 |
| **Related functional requirement(s)** | FR-06.1–FR-06.9 |
| **Actor(s)** | UT-02 — Registered user; UT-01 — Guest; UT-08 — TMDB API |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host (jobs), CMP-07 Catalog, CMP-09 Profile (watchlist), CMP-12 Notification |
| **Pre-condition(s)** | The daily upcoming sync has run. |
| **Post-condition(s)** | The film is on the user's watchlist, and the user got one reminder on its release day. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Guest / Registered user
    participant UI as Client (W-SOON-01, M-SOON-01)
    participant J as API host: hourly job
    participant C as CatalogService
    participant T as TMDB API
    participant DB as catalog.upcoming_films, releases_tr, release_reminders
    participant P as ProfileService
    participant N as NotificationService

    J->>C: sync_upcoming_if_due(today)
    opt no successful run in 24 h
        C->>T: discover_upcoming (Turkey, world), movie(id) per tracked film
        C->>DB: tonight's list, Turkish dates, upcoming_cleanup
    end
    U->>UI: open "Coming Soon", pick a genre
    UI->>C: GET /api/releases/upcoming?genre=&page= → upcoming(query, today)
    C->>DB: upcoming_films(today, genre, 21, offset)
    C-->>UI: 200 UpcomingFilms (nearest first, 20 per page)
    U->>UI: bookmark a film
    alt E1: guest
        UI-->>U: log in, then back to "Coming Soon"
    else logged in
        UI->>P: PUT /api/watchlist/{film_id} → add_to_watchlist(user, film)
        P-->>UI: 204
    end
    Note over J,DB: A1: a moved date is stored by the next sync
    J->>C: publish_release_reminders(today), every hour
    C->>DB: claim_release_reminders(today), ON CONFLICT (film_id) DO NOTHING
    C--)N: ReleaseUpcoming(film), once per film
    N->>P: released(film) through WatchlistReleaseWatchers
    P-->>N: watchers (title from catalog's summaries)
    N--)U: one release notice per watcher
```

**Main success flow:** Every hour the API host asks catalog to sync, which runs once a day: the 50 most popular Turkish theatrical releases and the world's 50 most popular films of the next 30 days (FR-06.1), each refreshed with its Turkish date. `upcoming` lists them from today in Istanbul, by the Turkish date, else the primary one (FR-06.2–FR-06.5). The bookmark adds the film to profile's watchlist (FR-06.6). On the release day one `ReleaseUpcoming` lets notification remind each watcher (FR-06.7).

**Alternative / exception flows:** A1: a moved date replaces the stored one, so the reminder comes on the new day; `release_reminders` is keyed by film, so it comes once (FR-06.8). E1: on the web a guest's bookmark opens Log in and comes back (the mobile app is used logged in). A film only the sync added and nobody uses is deleted 7 days after it leaves the list, or 30 days after its release when it has under 20 votes (FR-06.9).

#### 3.2.8 UC-07.1 — Build my cinema profile

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-07.1 |
| **Use case name** | Build my cinema profile |
| **Related Project Plan task(s)** | T-07 / WBS-7.1, WBS-7.2, WBS-7.3 |
| **Related functional requirement(s)** | FR-07.1–FR-07.4, FR-07.6, FR-07.7, FR-07.9 |
| **Actor(s)** | UT-02 — Registered user |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-09 Profile, CMP-05 Identity (`AccessPolicy`), CMP-10 Moderation (`TextScreen`), CMP-07 Catalog; photo storage (Supabase Storage) |
| **Pre-condition(s)** | The user is logged in. |
| **Post-condition(s)** | The texts, photo, favorites and lists are stored; visitors see the cinema as privacy allows. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Registered user
    participant UI as Client (W-PROFILE-05)
    participant H as API host: profile router
    participant P as ProfileService
    participant A as AccessPolicy
    participant M as ModerationService (TextScreen)
    participant C as CatalogService
    participant S as PhotoStore (Supabase Storage)
    participant DB as profile schema

    U->>UI: open my cinema
    UI->>H: GET /api/profiles/{username}
    H->>P: lobby(actor, username)
    P->>A: ensure_can_view(viewer, owner, Scope::Profile)
    P->>DB: favorites, photo_of, about_of
    P->>C: summaries(favorites)
    P-->>UI: 200 LobbyDto
    UI-->>U: lobby with the owner's controls
    U->>UI: edit name and bio
    UI->>H: PUT /api/profiles/me/about {display_name, bio}
    H->>P: check_write_limit, set_about(user, name, bio)
    P->>P: about_texts (1–50, ≤300, one line)
    P->>M: screen(user, ProfileText::Profile(user), text)
    alt E1: invalid or blocked text
        M-->>P: Validation(reason)
        P-->>UI: 422, nothing stored
        UI-->>U: reason, texts kept in the dialog
    else allowed or flagged
        P->>DB: set_about
        P-->>UI: 200 AboutDto
    end
    U->>UI: choose a photo
    UI->>UI: photoProblem(file), crop, cropToBlob (512 px)
    UI->>H: PUT /api/profiles/me/photo (image bytes)
    H->>P: check_write_limit, set_photo(user, bytes)
    P->>P: photo_limit.check, check_photo (type by bytes, metadata removed)
    alt E1: invalid photo or 11th upload in an hour
        P-->>UI: 422 / 429, the old photo stays
    else valid
        P->>S: put(key, content_type, bytes)
        P->>DB: replace_photo, then the old file is deleted
        P-->>UI: 200 PhotoSaved {photo_version}
    end
    U->>UI: choose favorites
    opt A1: four favorites already
        UI-->>U: "Your four are full. Remove one to add another."
    end
    UI->>H: PUT /api/profiles/me/favorites {films}
    H->>P: set_favorites(user, films)
    P->>P: check_favorites (≤4, no film twice)
    P->>DB: replace_favorites
    P-->>UI: 204
    U->>UI: create a list
    UI->>H: POST /api/lists {title, description}
    H->>P: create_list(user, texts)
    P->>M: screen(user, ProfileText::List(id), texts)
    P->>DB: count_lists < 100, insert_list
    P-->>UI: 201 CreatedList
    UI->>H: GET /api/profiles/{username} (reload)
    UI-->>U: lobby and shelves
```

**Main success flow:** The client loads the lobby; on the user's own cinema it shows the owner's controls. Each change is one call, counted by `check_write_limit` (60 writes a minute). Texts pass length checks, then moderation's `screen`, before anything is stored. The browser checks, crops and compresses the photo; the server checks its bytes again, strips metadata, stores the file, then names it in `profile.photos`. After a save the client reloads the lobby.

**Alternative / exception flows:** A1: with four favorites the dialog refuses a fifth until one is removed; the server answers `422` to five films or a film twice, `404` to an unknown film. E1: a bad or blocked name, bio or list text answers `422` with the reason and stores nothing; a photo over 5 MB, of another type, animated or over 4096 px answers `422`, an eleventh upload in an hour `429`; the old photo stays.

#### 3.2.9 UC-08.1 — Log and review a film

<!-- Owner: Ahmet Enes Çiğdem -->

| Field | Description |
|---|---|
| **Use case ID** | UC-08.1 |
| **Use case name** | Log and review a film |
| **Related Project Plan task(s)** | T-08 / WBS-8.1, WBS-8.2, WBS-8.3 |
| **Related functional requirement(s)** | FR-08.1–FR-08.3, FR-08.6, FR-08.9 |
| **Actor(s)** | UT-02 — Registered user |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-07 Catalog, CMP-09 Profile, CMP-10 Moderation, CMP-11 Recommender |
| **Pre-condition(s)** | The user is logged in. |
| **Post-condition(s)** | The entry is in the diary, the film is off the watchlist, and the review, if written, is stored with the entry. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Registered user
    participant UI as Client (W-DIARY-01, W-DIARY-02)
    participant H as API host: profile router
    participant C as CatalogService
    participant P as ProfileService
    participant DB as profile schema
    participant T as TextScreen (ModerationTextScreen)
    participant M as ModerationService
    participant R as RecommenderService

    U->>UI: "Log", search a title
    UI->>H: GET /api/films?q=
    H->>C: search_films(query)
    C-->>UI: film cards
    UI->>H: GET /api/profiles/me/films/{film_id}
    H->>P: film_state(user, film)
    P-->>UI: FilmState, "Rewatch" preset if logged before
    U->>UI: date, stars (A1: none), Save
    UI->>H: POST /api/diary {film_id, watched_on, rating, rewatch}
    H->>P: check_write_limit(user), log_film(user, LogFilm)
    P->>P: Stars::new(rating)
    P->>C: check_released: upcoming_release(film, today)
    P->>DB: begin, date_not_after_tomorrow(watched_on)
    alt E1: not released yet, future or invalid date, bad rating
        P-->>UI: 422 validation, nothing stored
    else valid
        P->>DB: insert_entry (film_id references catalog.films)
        alt film not in the catalogue
            DB-->>P: foreign key violation
            P-->>UI: 404, transaction rolled back
        else film exists
            P->>DB: upsert_rating unless newer_rated_viewing_exists
            P->>DB: remove_from_watchlist, commit
            P--)R: RatingLogged, only if the current rating changed
            P-->>UI: 201 {id}
        end
    end
    U->>UI: write a review on the entry (A1: skip)
    UI->>H: PUT /api/diary/{entry_id}/review {text, spoiler}
    H->>P: check_write_limit(user), write_review(user, entry, text, spoiler)
    P->>P: review_text: trimmed, 1–5000 characters
    P->>DB: review_of_entry(user, entry)
    P->>T: screen(user, ProfileText::Review(id), text)
    T->>M: screen(author, ContentRef(Review, id), text)
    alt E1: blocked by the content filter
        M-->>P: Validation(reason)
        P-->>UI: 422, nothing stored
        UI-->>U: the reason
    else allowed or flagged
        P->>DB: upsert_review(id, entry, text, spoiler)
        P-->>UI: 204
    end
```

**Main success flow:** The log dialog finds the film through catalog's search; `film_state` presets "Rewatch" for a film logged before. `POST /api/diary` counts the write (60 a minute), then `log_film` runs one transaction: it checks stars and date, stores the entry, makes its rating current unless a newer viewing has one (FR-08.2), and takes the film off the watchlist (FR-08.6). After commit, `RatingLogged` lets the recommender fold the user in. The review dialog sends the text; moderation's filter screens it before `upsert_review` stores it with its spoiler mark (FR-08.3).

**Alternative / exception flows:** A1: rating and review are optional; without a rating no event is published. E1: an unreleased film, a date after tomorrow in UTC (so UTC+3 users can log their local today), a malformed date or a bad rating answers `422`, storing nothing; a blocked review answers `422` with the reason. A flagged review is stored and queued for moderators. Unknown film or foreign entry: `404`; review removed by a moderator: `409`; over the limit: `429`.

#### 3.2.10 UC-09.1 — Find a film twin

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-09.1 |
| **Use case name** | Find a film twin |
| **Related Project Plan task(s)** | T-09 / WBS-9.1, WBS-9.2, WBS-9.3 |
| **Related functional requirement(s)** | FR-09.1–FR-09.6 |
| **Actor(s)** | UT-02 — Registered user (A); another registered user (B) |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-05 Identity, CMP-06 Verified accounts, CMP-09 Profile, CMP-11 Recommender, CMP-12 Notification |
| **Pre-condition(s)** | A is logged in and has rated at least 10 films. |
| **Post-condition(s)** | A and B are matched and can send each other private messages (FR-09.5). |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor A as User A
    actor B as User B
    participant UI as Clients (W-TWINS-02)
    participant R as RecommenderService
    participant RS as RatingsSource (profile)
    participant E as Engine (memory)
    participant P as AccessPolicy (identity)
    participant DB as recommender schema
    participant N as NotificationService

    A->>UI: open Film twins
    UI->>R: GET /api/matches/twins → twin_list(actor)
    R->>RS: ratings_of([A])
    RS-->>R: A's ratings (≥ 10)
    R->>P: blocked_with(A), twin_opt_outs()
    R->>E: twins(A, skip hidden)
    E-->>R: up to 20 twins by cosine score
    R->>P: visible_owners(twins) (not suspended)
    R-->>UI: TwinList: names, blue ticks, match %, shared favorites
    A->>UI: Send request to B
    UI->>R: POST /api/matches/requests {B} → request_match(actor, B)
    R->>R: request_limit.check
    R->>P: ensure_visible(B)
    R->>DB: request_or_match(A, B)
    DB-->>R: Pending
    R--)N: MatchRequested(A, B)
    N-->>B: "A sent you a match request"
    alt B accepts
        B->>UI: Accept
        UI->>R: POST /api/matches/requests/{A}/approve → approve(actor B, A)
        R->>P: ensure_visible(A)
        R->>DB: approve_request(A, B): match stored once
        R--)N: MatchApproved(A, B)
        N-->>A: "You and B are matched"
    else A1: B declines
        B->>UI: Decline
        UI->>R: decline(actor B, A)
        R->>DB: decline_request: declined_at set
        Note over R,A: nothing is published, A still sees "Request sent"
    else E1: A or B blocks the other
        B->>UI: Accept (after a block)
        UI->>R: approve(actor B, A)
        R->>P: ensure_visible(A)
        P-->>R: hidden
        R-->>UI: 404, no match
    end
```

**Main success flow:** with at least 10 ratings, `twin_list` takes up to 20 twins from the `TwinIndex`, skipping blocked, opted-out and suspended users. A card shows the name, blue tick, match percentage and, if B's diary is visible to A, shared favorites (FR-09.3). `request_match` counts the attempt (30 a day), checks that B is visible and stores a pending request; `MatchRequested` makes notification tell B. B's `approve` checks visibility again and stores the pair once; `MatchApproved` tells A. Chat then allows private messages, as `are_matched(A, B)` is true.

**Alternative / exception flows:** fewer than 10 ratings answer `TooFewRatings` with the number still needed. If B had already asked A, the match is created at once. A1: a decline is never announced; A still sees "Request sent" and may ask again after 30 days (FR-09.4). E1: the policy is read on every call, so after a block the request and any match leave both lists at once and `approve` answers `404`; the block cannot be detected (FR-09.6). A random or suspended id is never stored.

#### 3.2.11 UC-10.1 — Get film recommendations

<!-- Owner: Yavuz Selim Kara -->

| Field | Description |
|---|---|
| **Use case ID** | UC-10.1 |
| **Use case name** | Get film recommendations |
| **Related Project Plan task(s)** | T-10 / WBS-10.1, WBS-10.2, WBS-10.3 |
| **Related functional requirement(s)** | FR-10.1, FR-10.2, FR-10.4 |
| **Actor(s)** | UT-02 — Registered user; UT-01 — Guest (film page only) |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-07 Catalog, CMP-09 Profile, CMP-11 Recommender |
| **Pre-condition(s)** | The user is logged in (a guest sees only the film page's list). |
| **Post-condition(s)** | The user picked a film; nothing is stored. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Registered user
    participant UI as Clients (W-HOME-01, W-FILM-01)
    participant R as RecommenderService
    participant RS as RatingsSource (profile)
    participant E as Engine (memory)
    participant C as CatalogService

    U->>UI: open Home ("For you")
    UI->>R: GET /api/recommendations/for-you → for_you_films(actor)
    R->>RS: ratings_of([U]), watched_films([U])
    RS-->>R: ratings, rated or logged films
    R->>E: predictor(ratings).known_count()
    alt 10 or more known ratings
        E-->>R: unwatched films by predicted rating (≤ 20)
        R->>C: summaries(films)
        R-->>UI: RecommendedFilms (personal)
    else A1: too few ratings / E1: engine or a read fails
        R->>C: popular(20)
        R-->>UI: RecommendedFilms (popular, reason, ratings needed)
        UI-->>U: popular films and "rate n more films"
    end
    U->>UI: open a film
    UI->>R: GET /api/recommendations/films/{id}/also-liked → also_liked_films(film)
    R->>C: summaries([film]) (unknown film → 404)
    R->>E: also-liked list of the film
    R->>C: summaries(list)
    R-->>UI: film cards ("People who liked this also liked")
```

**Main success flow:** `for_you_films` reads the user's ratings and watched films (rated or logged) through `RatingsSource` and ranks unwatched films with at least 3 raters by predicted rating; catalog adds titles and posters. The answer says whether the list is `personal` or `popular`. On a film page, `also_liked_films` returns the films most often rated 4 or more by those who rated this film 4 or more, read from memory and the same for every viewer, guests included.

**Alternative / exception flows:** A1: with fewer than 10 known ratings the list is unwatched popular films, with `too_few_ratings` and the ratings still needed. E1: without a model or after a failed read the reason is `unavailable` and the page still works (NFR-22). An unknown film answers `404`. Answers never carry another user's ratings.

##### UC-10.2 — Get group recommendations

Included by UC-13.1 (Plan a Movie Night); FR-10.3; components CMP-14, CMP-11, CMP-09. Screenings has already checked the participants (membership, blocks).

```mermaid
sequenceDiagram
    participant S as ScreeningsService
    participant R as RecommenderService
    participant RS as RatingsSource (profile)
    participant E as Engine (memory)
    participant C as CatalogService

    S->>R: group_suggestions(participants, exclude, limit)
    R->>RS: ratings_of(participants), watched_films(participants)
    alt a participant has 10 or more known ratings
        R->>E: predictors(participants)
        E-->>R: films by group score
        R-->>S: Recommendations (personal)
    else nobody has enough ratings / engine unavailable
        R->>C: popular(limit)
        R-->>S: Recommendations (popular, reason)
    end
```

A film's group score is the participants' mean predicted rating; a film anyone is predicted below 2.5 ranks after every film that suits all. Watched films and films already on the night are left out. `group_scores` scores a given list for vote ties (FR-13.7) and is never shown.

#### 3.2.12 UC-11.1 — Chat in a room

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-11.1 |
| **Use case name** | Chat in a room |
| **Related Project Plan task(s)** | T-11 / WBS-11.1, WBS-11.2, WBS-11.3, WBS-16.6 |
| **Related functional requirement(s)** | FR-11.8–FR-11.11, FR-11.13–FR-11.15 |
| **Actor(s)** | UT-02 — Registered user (member) |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-13 Chat, CMP-05 Identity (`AccessPolicy`), CMP-10 Moderation, CMP-08 Realtime |
| **Pre-condition(s)** | The user is logged in and a member of the room; their client has an open `/ws` connection subscribed to the room. |
| **Post-condition(s)** | The message is stored, and every member online sees it, except members blocked with the author. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Member
    participant UI as Client (W-CHAT-07, M-CHAT-10)
    participant H as API host: chat router
    participant C as ChatService
    participant P as AccessPolicy
    participant M as ModerationService
    participant DB as chat.messages
    participant R as Hub
    participant O as Other members' clients

    U->>UI: open the room
    UI->>H: GET /api/rooms/{room}/messages
    H->>C: history(actor, room, None)
    C->>C: ensure_member(user, room)
    C->>P: blocked_with(user), suspended_now()
    C->>DB: 50 newest items, without hidden authors
    C-->>UI: 200 MessageView[]
    UI->>H: POST /api/rooms/{room}/read
    H->>C: mark_read(actor, room)
    U->>UI: write a message, optionally tag a spoiler (A1)
    UI->>H: POST /api/rooms/{room}/messages {text, spoiler}
    H->>C: send(actor, room, NewMessage)
    C->>C: limits.send.check, ensure_member, message_text
    alt E1: over 30 messages a minute
        C-->>UI: 429 rate_limited
    else
        C->>M: screen(author, ContentRef(Message, id), text)
        alt E1: blocked by the content filter
            M-->>C: Validation(reason)
            C-->>UI: 422, nothing stored
            UI-->>U: the reason
        else allowed or flagged
            C->>DB: insert_message(id, room, author, text, spoiler)
            C->>C: events.publish(MessageSent)
            C->>P: blocked_with(author)
            C->>R: publish_except(Room(room), chat.message, blocked)
            R-->>O: chat.message frame
            C-->>UI: 201 MessageView
        end
    end
```

**Main success flow:** The client loads the 50 newest items, without authors blocked with the user or suspended, and pages back with `before`. Opening the room calls `mark_read`, which resets its unread counter (FR-11.14). `send` checks the limit, the membership and the length, and moderation's `screen` runs before anything is stored. Stored first and announced second, a lost frame never loses a message. The hub sends `chat.message` to the room's connections, except those of members blocked with the author (FR-11.13). Night and event cards join the same timeline through `post_card` (FR-11.15).

**Alternative / exception flows:** A1: a spoiler tag, optionally with its film, stores the message veiled until "Show spoiler" (FR-11.11). E1: a 31st message in a minute answers `429` with `Retry-After`; a blocked text answers `422` with the reason, and nothing is stored or sent. A flagged text is stored and queued for moderators. A non-member, or a member removed meanwhile, gets `404`.

#### 3.2.13 UC-12.1 — Receive a notification

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-12.1 |
| **Use case name** | Receive a notification |
| **Related Project Plan task(s)** | T-12 / WBS-12.1, WBS-12.2, WBS-12.3, WBS-16.6 |
| **Related functional requirement(s)** | FR-12.1–FR-12.3, FR-12.5–FR-12.7, FR-12.9 |
| **Actor(s)** | UT-02 — Registered user |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-12 Notification, CMP-05 Identity (`AccessPolicy`), CMP-08 Realtime; the area that publishes the event (e.g. CMP-11, CMP-13, CMP-14) |
| **Pre-condition(s)** | An area stored an action that concerns the user and published its domain event (FR-12.1). |
| **Post-condition(s)** | One unread notification exists for the event, and the user's open clients show it with the new counter. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Registered user
    participant UI as Client (W-NOTIF-01/02, M-NOTIF-01)
    participant H as API host: notification router
    participant A as Area service (e.g. RecommenderService)
    participant B as EventBus
    participant N as NotificationService
    participant P as AccessPolicy
    participant DB as notification.notifications
    participant R as Hub

    A->>B: publish(DomainEvent) after storing its action
    B-->>N: handle_event(event)
    N->>N: one Notice per recipient (kind, actor, target, event_key)
    N->>P: is_suspended(actor), is_blocked(actor, recipient)
    alt E1: the actor is suspended, blocked either way, or the recipient
        N-->>B: nothing stored
    else
        N->>DB: INSERT … ON CONFLICT (recipient_id, event_key) WHERE unread
        alt the same event again
            DB-->>N: no row, nothing sent
        else new, or added to an unread message notice
            DB-->>N: row (count)
            N->>P: blocked_with(recipient), suspended_now()
            N->>DB: unread(recipient, hidden)
            N->>R: publish(User(recipient), notification.created / .updated)
            alt the user is online
                R-->>UI: {notification, unread}
                UI-->>U: bell counter and list update
            else A1: offline
                U->>UI: later, open the app
                UI->>H: GET /api/notifications/unread, GET /api/notifications?page=1
                H->>N: unread(actor), list(actor, 1)
                N-->>UI: 200 UnreadCount, NotificationPage (20)
            end
        end
    end
```

**Main success flow:** The area stores its action and publishes the event; notification listens on its own subscription, so a slow listener cannot delay it. `handle_event` builds a `Notice` per recipient, keyed by the event. `notify` checks the actor, stores the row in one statement, counts the unread notifications and sends the frame to all the user's devices (FR-12.3, FR-12.9). Each carries a type, text, time, actor and target (FR-12.2).

**Alternative / exception flows:** A1: nothing waits for an offline user; the bell and the list load the stored notifications on the next visit. A private message while that conversation's notice is unread raises its `count` (`notification.updated`, FR-12.7). E1: nothing is created from a suspended actor or across a block in either direction (FR-12.5). The same event twice finds the unread row with its key and changes nothing (FR-12.6).

#### 3.2.14 UC-13.1 — Plan a Movie Night

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-13.1 |
| **Use case name** | Plan a Movie Night |
| **Related Project Plan task(s)** | T-13 / WBS-13.1, WBS-13.2, WBS-13.3 |
| **Related functional requirement(s)** | FR-13.1–FR-13.4, FR-13.10–FR-13.12, FR-13.16 |
| **Actor(s)** | UT-02 — Registered user (room member) |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-14 Screenings, CMP-13 Chat, CMP-10 Moderation, CMP-11 Recommender, CMP-12 Notification |
| **Pre-condition(s)** | The user is a member of the room, or of a private conversation with a match. |
| **Post-condition(s)** | The night is in `Voting` with suggested candidates; its card is in the room and the members are notified. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Room member
    participant UI as Clients (W-NIGHT-03 / M-NIGHT-02)
    participant S as ScreeningsService
    participant C as ChatService
    participant M as ModerationService
    participant G as GroupFilms (recommender)
    participant DB as screenings schema
    participant N as NotificationService

    U->>UI: New Movie Night: title, start, deadline
    UI->>S: POST /api/movie-nights → create_night(actor, NewMovieNight)
    S->>S: write_limit.check
    S->>C: ensure_member(actor, room)
    C-->>S: Membership (kind, role)
    alt E1: deadline not before the start, or a time in the past
        S-->>UI: 422 with the field's message
    else not a member, or a hidden room
        C-->>S: NotFound
        S-->>UI: 404
    else the title is refused by the filter
        S->>M: screen(actor, night, title)
        M-->>S: Validation(reason)
        S-->>UI: 422 with the reason
    else valid
        S->>M: screen(actor, night, title)
        S->>DB: insert night, creator takes part (A1: both users of a private conversation)
        S->>G: suggestions(participants, exclude, 5)
        G-->>S: film ids
        S->>DB: add suggested candidates
        S->>C: post_card(room, MovieNight), broadcast night_updated
        S--)N: ScreeningNotice night_created (the other members)
        S-->>UI: 201 MovieNight (Voting, candidates, me)
    end
    U->>UI: another member joins and adds a film
    UI->>S: join_night / add_candidate
```

**Main success flow:** `create_night` counts the write, asks chat for the membership and checks the times (deadline in the future, before the start, start at most 180 days ahead). The title goes through `screen`. The night is stored with the creator as the first participant, and up to five group suggestions come from the recommender, leaving out films a participant has watched. After the commit the card goes into the room timeline, the room gets a live update and the other members a notice. Members then join and add films, which the room sees live.

**Alternative / exception flows:** A1: in a private conversation with a match, both users take part at once. E1: invalid times answer `422` naming the field; nothing is stored. A non-member gets `404`, as if the room did not exist. A refused title answers `422` with the filter's reason. If the recommender cannot answer, popular films are suggested; a failed card or notice is logged and does not undo the night.

#### 3.2.15 UC-14.1 — Organize a Film Event

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-14.1 |
| **Use case name** | Organize a Film Event |
| **Related Project Plan task(s)** | T-14 / WBS-14.1, WBS-14.2, WBS-14.3 |
| **Related functional requirement(s)** | FR-14.1, FR-14.2, FR-14.6, FR-14.7, FR-14.9, FR-14.10 |
| **Actor(s)** | UT-02 — Registered user (room member) |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-14 Screenings, CMP-13 Chat, CMP-10 Moderation, CMP-07 Catalog, CMP-12 Notification |
| **Pre-condition(s)** | The user is a member of a room that is not a private conversation. |
| **Post-condition(s)** | The event and its card are in the room; members can say they are going. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as Room member
    participant UI as Clients (W-EVENT-01 / M-EVENT-01)
    participant S as ScreeningsService
    participant C as ChatService
    participant M as ModerationService
    participant K as CatalogService
    participant DB as screenings schema
    participant N as NotificationService

    U->>UI: film, date, venue, ticket and festival links, note
    UI->>S: POST /api/film-events → create_event(actor, NewFilmEvent)
    S->>S: write_limit.check
    S->>C: ensure_member(actor, room)
    C-->>S: Membership (kind, role)
    S->>K: summaries([film])
    alt private conversation
        S-->>UI: 422 "A Film Event cannot be created in a private conversation."
    else E1: a link is not https, or goes to a blocked domain
        S->>M: check_link(url)
        M-->>S: InsecureLink / BlockedDomain
        S-->>UI: 422 with the reason
    else valid
        S->>M: check_link(festival_url), check_link(ticket_url)
        S->>M: screen(actor, event, venue + note + links)
        S->>DB: insert event, creator is going
        S->>C: post_card(room, FilmEvent), broadcast event_updated
        S-->>UI: 201 FilmEvent (me: going, can_manage)
    end
    opt A1: the creator changes or cancels it
        U->>UI: Change / Cancel
        UI->>S: change_event / cancel_event
        S--)N: ScreeningNotice event_changed / event_cancelled (the others going)
    end
```

**Main success flow:** `create_event` counts the write, checks membership and that the room is not a private conversation, and checks the film in the catalogue and the date. Each link must be `https` and not on the blocked list (`check_link`); venue, note and links then go through `screen`, which also indexes the links for a domain blocked later. The event is stored with the creator going, and its card and a live update reach the room. Solaris never sells tickets: the ticket link opens the seller's site.

**Alternative / exception flows:** A private conversation answers `422`. E1: a non-`https` or blocked link answers `422` with the reason; nothing is stored. A non-member gets `404`. A1: the creator or a room moderator changes or cancels the event before it starts; the others going get a notice and their ticket cards follow.

#### 3.2.16 UC-15.1 — Check content when it is posted

<!-- Owner: Ali Eren Çiftçi -->

| Field | Description |
|---|---|
| **Use case ID** | UC-15.1 |
| **Use case name** | Check content when it is posted |
| **Related Project Plan task(s)** | T-15 / WBS-15.1 |
| **Related functional requirement(s)** | FR-15.1–FR-15.4 |
| **Actor(s)** | UT-02 — Registered user |
| **Participating components** | CMP-01/02 Clients, CMP-03 API host, CMP-13 Chat (or any area that stores text), CMP-10 Moderation, CMP-08 Realtime |
| **Pre-condition(s)** | The user may post there (here: a member of the room). |
| **Post-condition(s)** | Only accepted text is stored; doubtful text is also in the moderator queue. |

**Sequence diagram:**

```mermaid
sequenceDiagram
    actor U as User
    participant UI as Clients (W-CHAT-07 / M-CHAT-10)
    participant C as ChatService
    participant M as ModerationService
    participant F as Filter (memory)
    participant MDB as moderation schema
    participant CDB as chat schema
    participant H as Hub (realtime)

    U->>UI: send a message
    UI->>C: POST /api/rooms/{room}/messages → send(actor, room, NewMessage)
    C->>C: membership and rate limit
    C->>M: screen(author, ContentRef(Message, id), text)
    M->>F: check(text)
    alt E1: Block(reason): a blocked word, a non-https link or a blocked domain
        F-->>M: Block(reason)
        M-->>C: Validation(reason)
        C-->>UI: 422 with the reason, nothing stored
    else A1: Flag(reasons): a flagged word, or flag-only mode
        F-->>M: Flag(reasons)
        M->>MDB: join or open the queue item, add the flag with a text copy
        M-->>C: Ok
        C->>CDB: store the message
        C->>H: publish chat.message to the room
    else Allow
        F-->>M: Allow
        M-->>C: Ok
        C->>CDB: store the message
        C->>H: publish chat.message to the room
    end
    opt the text has links
        M->>MDB: record_links(target, author, hosts)
    end
```

**Main success flow:** every area calls `screen` with the content's id before storing a text: chat for messages and room texts, profile through its `TextScreen` port, screenings for titles and venues. The `Filter` runs in memory, so the check adds no database query for most texts (NFR-31). It matches the Turkish and English word lists as whole words and phrases, ignoring case, and checks every link. Clean text is stored and delivered as usual.

**Alternative / exception flows:** A1: a flagged word, or any reason in flag-only mode, stores the text and opens or joins a queue item with a copy, for a moderator to decide (UC-15.2). E1: a blocked word or link refuses the text with a reason that never repeats the word. The hosts of every stored link are kept, so a domain blocked later finds the content (FR-15.4).

### 3.3 Data Flow Diagrams

<!-- Owner: Emre Yazıcı (each member sends the changes of their own process in their PR description) -->

#### 3.3.1 Level 0 — Context Diagram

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

Unchanged from the analysis. People use only the REST and WebSocket interface; the E-mail service is the SMTP server behind `SmtpMailer`; only the backend calls TMDB (NFR-27); the Operator uses the server program `grant_admin`.

#### 3.3.2 Level 1 — Main System Processes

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
    P2 <-->|"films, details, people, upcoming list, sent reminders"| D2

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
    P7 <-->|"queue items, reports, flags, link hosts"| D7

    P8 -->|"notifications"| U
    P8 <-->|"notifications"| D8
```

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

    P1 -->|"answers to access questions"| P3 & P4 & P5 & P6 & P8
    P1 ==>|"account deletion (one transaction)"| P3 & P4 & P5 & P6 & P7 & P8
    P4 -->|"mutual matches"| P1
    P3 & P5 & P6 & P7 -->|"platform counts"| P1
    P1 -->|"application links"| P7
    P7 -->|"domain checks, moderator suspensions"| P1
    P2 -->|"film summaries, release dates"| P3
    P2 -->|"film summaries"| P4
    P2 -->|"film summaries, Where to watch links"| P6
    P2 -->|"film titles"| P8
    P3 -->|"watchers of a released film"| P8
    P3 -->|"ratings"| P4
    P4 -->|"group candidates, group scores"| P6
    P4 -->|"matches"| P5
    P6 -->|"cards, live updates"| P5
    P5 -->|"room membership"| P6
    P3 & P5 & P6 -->|"texts to check, content copies"| P7
    P7 -->|"removals"| P3 & P5 & P6
    P1 & P2 & P3 & P4 & P5 & P6 & P7 -.->|"events"| P8
```

The first diagram shows the processes, stores and entities; the second the flows between processes (solid: calls; thick: the deletion transaction; dashed: events).

| Process ID | Name | Input flows | Output flows | Data stores | FR / UC IDs |
|---|---|---|---|---|---|
| 1.0 | Manage identity and access | credentials, settings, admin actions, Google claims, matches, counts, suspensions | tokens, admin views, e-mails, access answers, deletion | D1 | FR-01.1–FR-04.9 / UC-01.1–UC-04.4 |
| 2.0 | Maintain the film catalogue | search queries, TMDB data | film pages, Coming Soon, film summaries, film titles | D2 | FR-05.1–FR-06.9 / UC-05.1, UC-06.1 |
| 3.0 | Keep cinemas and diaries | ratings, diary, reviews, lists, photo | cinemas, statistics, ratings, counts, watchers | D3, D9 | FR-07.1–FR-08.9 / UC-07.1–UC-08.2 |
| 4.0 | Match tastes and recommend | match requests, ratings | twins, recommendations, group candidates and scores, matches | D4 | FR-09.1–FR-10.4 / UC-09.1–UC-10.2 |
| 5.0 | Run chat rooms | messages, room actions, matches, cards | messages, live updates, membership, counts | D5 | FR-11.1–FR-11.18 / UC-11.1–UC-11.5 |
| 6.0 | Plan nights and events | nights, events, votes, candidates, membership | cards, results, counts | D6 | FR-13.1–FR-14.10 / UC-13.1–UC-14.2 |
| 7.0 | Moderate content | reports, decisions, texts | queue, removals, suspensions, counts | D7 | FR-15.1–FR-15.12 / UC-15.1–UC-15.3 |
| 8.0 | Notify users | events, film titles, watchers | notifications | D8 | FR-12.1–FR-12.9 / UC-12.1, UC-12.2 |

Each process is one area component owning one store (NFR-26). The external flows equal Level 0's, so the levels balance.

#### 3.3.3 Level 2 — process 1.0 Manage identity and access

| Parent process | Project Plan subtask | Use cases | Requirements | Reason for decomposition |
|---|---|---|---|---|
| 1.0 Manage identity and access | T-01, T-02, T-04 / WBS-1.1, WBS-2.1, WBS-4.1 | UC-01.1–UC-01.6, UC-02.1–UC-02.3, UC-03.1, UC-04.1–UC-04.4 | FR-01.1–FR-02.7, FR-02.9–FR-04.9 | every process depends on its access decisions |

```mermaid
flowchart LR
    U["Guest / Registered user"]
    A["Admin"]
    O["Operator"]
    GS["Google Sign-In"]
    ES["E-mail service"]
    OP["3.0–8.0<br/>Other processes"]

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
    S12 -->|"Google accounts and links"| D11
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
    S14 -->|"the account's rows (cascade or set null)"| D13 & D14 & D15 & D16
    S14 ==>|"account deletion, chat's deletion step"| OP
    S14 -.->|"sessions revoked"| OP

    U -->|"privacy levels, twin switch, blocks"| S15
    S15 <-->|"settings, blocks"| D15

    OP -->|"access questions"| S16
    S16 -->|"access decisions"| OP
    OP -->|"mutual matches (4.0)"| S16
    D11 -->|"role, verified e-mail"| S16
    D12 -->|"session state"| S16
    D14 -->|"active suspensions"| S16
    D15 -->|"privacy levels, blocks"| S16

    A -->|"role changes, suspensions, verification decisions"| S17
    S17 -->|"user list, user history, applications, statistics"| A
    U -->|"blue tick application"| S17
    S17 -->|"application status"| U
    O -->|"e-mail address of the first Admin"| S17
    OP -->|"moderator suspensions, domain checks (7.0), platform counts"| S17
    S17 -->|"application links (7.0)"| OP
    S17 <-->|"suspensions, role changes"| D14
    S17 <-->|"applications"| D16
    S17 <-->|"accounts, new role"| D11
    S17 -.->|"suspension and role events"| OP
```

| ID | Name | Input | Output | Purpose |
|---|---|---|---|---|
| 1.1 | Register and verify e-mail | registration details, link | account, token, e-mails | proven addresses (UC-01.1) |
| 1.2 | Authenticate and keep sessions | credentials, tokens, Google claims, account | tokens, sessions, Google accounts | log in, stay logged in (UC-01.2, UC-01.4) |
| 1.3 | Recover and change credentials | e-mail, reset link, new values | changed account, e-mails, ended sessions | UC-01.3, UC-01.5 |
| 1.4 | Delete an account | confirmation | deletion in D1 and 3.0–8.0 | all data at once (UC-01.6, NFR-39) |
| 1.5 | Manage privacy and blocks | levels, twin switch, blocks | settings, blocks | UC-02.1, UC-02.3 |
| 1.6 | Decide access | access questions, stores, matches | access decisions | one policy for all areas (NFR-03, UC-02.2) |
| 1.7 | Administer users and blue ticks | admin actions, applications, first Admin, suspensions, counts | admin views, status, events | UC-03.1, UC-04.1–UC-04.4 |

1.6 is `AccessPolicy`; 1.7 is `AdminService`, `VerificationService` and `Operator`; the others are `IdentityService` use cases. M1 is process memory, emptied by a restart. The outer flows equal 1.0's at Level 1, so the levels balance.

#### DFD Updates from Requirements Analysis

| Diagram / process affected | Change from Requirements Specification | Reason for change | Related requirement or design component |
|---|---|---|---|
| Level 1: 1.0 → 3.0–8.0; Level 2: 1.4 | "Deletion steps" to 5.0 became "account deletion" to every area and to D1.3–D1.6 | review (NFR-39); one transaction deletes the user, every area's rows cascade or are set to null | NFR-39, UC-01.6, CMP-05, CMP-13 |
| Level 2: D1.1 → 1.2 | Reversed; Google sign-up writes separately | review; `login` only reads | FR-01.7, FR-01.8 |
| Level 1: 4.0 → 1.0; Level 2: → 1.6 | Added "mutual matches" | `matches_only` asks recommender's `RelationshipLookup` | FR-02.4, CMP-05, CMP-11 |
| Level 1: 3.0, 5.0–7.0 → 1.0; Level 2: → 1.7 | Added "platform counts" | each area's `StatsSource` | FR-04.7 |
| Level 1: 1.0 ↔ 7.0; Level 2: 1.7 | Added "application links", "domain checks" | blocked domains (`LinkCheck`) | FR-03.1, CMP-06, CMP-10 |
| Level 1: 1.0 → 8.0 | Added "answers to access questions" | notification checks blocks and suspensions | FR-12.5, CMP-12 |
| Level 2: D1.1 → 1.7 | Added "accounts" | the admin user list | FR-04.2 |
| Level 1: 4.0 → 5.0 | Added "matches" | private conversations need a match (`are_matched`) | FR-11.12, CMP-13 |
| Level 1: 6.0 → 5.0 | Added "cards, live updates" | sent through chat (`post_card`, `broadcast`) | FR-11.15, CMP-14 |
| Level 1: 2.0, 3.0 → 8.0 | Added "film titles", "watchers of a released film" | release reminders (`ReleaseWatchers`) | FR-06.7, CMP-12 |
| Level 1: 2.0 → 3.0, 6.0 | Added release dates, "Where to watch" links | film page, night cards | FR-05.7, FR-06.6 |
| Level 1: 2.0 ↔ D2 | Added upcoming list, sent reminders | one reminder per film | FR-06.8 |
| Level 1: 4.0 → 6.0 | Added "group scores" | tied votes (`GroupFilms::scores`) | FR-13.7 |
| Level 1: 7.0 ↔ D7 | Added "link hosts" | a later domain block finds old content | FR-15.4 |

Level 0 is unchanged.
