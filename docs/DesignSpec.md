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
| **Submission date** | [YYYY-MM-DD] |
| **Document version** | 1.0 |

---

## Change Log

<!-- Owner: Yavuz Selim Kara (filled from the PR descriptions after the blocks are merged) -->

| Version | Date | Author(s) | Section(s) affected | Change type | Description of change |
|---|---|---|---|---|---|
| [Version] | [YYYY-MM-DD] | [Name(s)] | [Section number and title] | [Added / Removed / Updated] | [What changed and why] |

---

## 1. Introduction

<!-- Owner: Yavuz Selim Kara -->

[Introduce the project briefly, explain the purpose of this document and the following sections.]

---

## 2. System Architecture

### 2.1 System Architecture Diagram

<!-- Owner: Yavuz Selim Kara -->

[High-level system architecture diagram: internal and external components and their communication paths; notes on every component and connection; architectural decisions and constraints.]

### 2.2 Component (Package) Diagram

<!-- Owner: Yavuz Selim Kara -->

[Component diagram of the backend crates and the clients, with their interfaces; component and service responsibilities.]

#### Component IDs

Every section uses these IDs. The owner writes the component's class diagram in Section 3.1.

| Component ID | Component | Code | Owner |
|---|---|---|---|
| CMP-01 | Web client | `apps/web` | Ahmet Enes Çiğdem |
| CMP-02 | Mobile client | `apps/mobile` | Ali Eren Çiftçi |
| CMP-03 | API host | `services/api` | Mehmet Akif Dündar |
| CMP-04 | Kernel | `crates/kernel` | Yavuz Selim Kara |
| CMP-05 | Identity: authentication, access and admin | `crates/identity` | Emre Yazıcı |
| CMP-06 | Identity: verified accounts | `crates/identity/src/verification` | Yavuz Selim Kara |
| CMP-07 | Catalog | `crates/catalog` | Mehmet Akif Dündar |
| CMP-08 | Realtime | `crates/realtime` | Taha Çali |
| CMP-09 | Profile | `crates/profile` | Ahmet Enes Çiğdem |
| CMP-10 | Moderation | `crates/moderation` | Ali Eren Çiftçi |
| CMP-11 | Recommender | `crates/recommender` | Yavuz Selim Kara |
| CMP-12 | Notification | `crates/notification` | Taha Çali |
| CMP-13 | Chat | `crates/chat` | Taha Çali |
| CMP-14 | Screenings | `crates/screenings` | Ali Eren Çiftçi |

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

[Class diagram and notes.]

#### 3.1.3 CMP-03 — API host

<!-- Owner: Mehmet Akif Dündar -->

[Class diagram and notes.]

#### 3.1.4 CMP-04 — Kernel

<!-- Owner: Yavuz Selim Kara -->

[Class diagram and notes.]

#### 3.1.5 CMP-05 — Identity: authentication, access and admin

<!-- Owner: Emre Yazıcı -->

[Class diagram and notes.]

#### 3.1.6 CMP-06 — Identity: verified accounts

<!-- Owner: Yavuz Selim Kara -->

[Class diagram and notes.]

#### 3.1.7 CMP-07 — Catalog

<!-- Owner: Mehmet Akif Dündar -->

[Class diagram and notes.]

#### 3.1.8 CMP-08 — Realtime

<!-- Owner: Taha Çali -->

[Class diagram and notes.]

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

[Class diagram and notes.]

#### 3.1.11 CMP-11 — Recommender

<!-- Owner: Yavuz Selim Kara -->

[Class diagram and notes.]

#### 3.1.12 CMP-12 — Notification

<!-- Owner: Taha Çali -->

[Class diagram and notes.]

#### 3.1.13 CMP-13 — Chat

<!-- Owner: Taha Çali -->

[Class diagram and notes.]

#### 3.1.14 CMP-14 — Screenings

<!-- Owner: Ali Eren Çiftçi -->

[Class diagram and notes.]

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
| [UC-##.#] | [Use case name] | [FR-##.#] | [CMP-##] | [Section 3.2.#] |

#### 3.2.2 UC-01.1 — Register and verify an account

<!-- Owner: Emre Yazıcı -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.3 UC-02.1 — Set privacy levels

<!-- Owner: Emre Yazıcı -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.4 UC-03.1 — Apply for a verified account

<!-- Owner: Yavuz Selim Kara -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.5 UC-04.1 — Change a user's role

<!-- Owner: Emre Yazıcı -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.6 UC-05.1 — Browse and search films

<!-- Owner: Mehmet Akif Dündar -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.7 UC-06.1 — Follow upcoming releases

<!-- Owner: Mehmet Akif Dündar -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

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

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.11 UC-10.1 — Get film recommendations

<!-- Owner: Yavuz Selim Kara -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.12 UC-11.1 — Chat in a room

<!-- Owner: Taha Çali -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.13 UC-12.1 — Receive a notification

<!-- Owner: Taha Çali -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.14 UC-13.1 — Plan a Movie Night

<!-- Owner: Ali Eren Çiftçi -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.15 UC-14.1 — Organize a Film Event

<!-- Owner: Ali Eren Çiftçi -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.16 UC-15.1 — Check content when it is posted

<!-- Owner: Ali Eren Çiftçi -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

### 3.3 Data Flow Diagrams

<!-- Owner: Emre Yazıcı (each member sends the changes of their own process in their PR description) -->

Update and extend the DFDs of Requirements Analysis Section 5.3, where necessary, based on the detailed software design.

#### 3.3.1 Level 0 — Context Diagram

[The revised Level 0 DFD, or the original one if the design has not changed its external data exchanges; notes on every external entity and the data crossing the boundary.]

#### 3.3.2 Level 1 — Main System Processes

[The revised Level 1 DFD; process table (process ID, name, input flows, output flows, data stores, FR / UC IDs); notes; balance with Level 0.]

#### 3.3.3 Level 2 — [Subtask / Use Case Name]

[Parent process table (parent process, Project Plan subtask, use cases, requirements, reason for decomposition); the Level 2 DFD; subprocess table (ID, name, input, output, purpose); notes; balance with Level 1.]

#### DFD Updates from Requirements Analysis

| Diagram / process affected | Change from Requirements Specification | Reason for change | Related requirement or design component |
|---|---|---|---|
| [DFD level / process ID] | [Added / removed / modified data flow, entity, process, or data store] | [Reason based on the detailed design] | [FR-## / UC-## / CMP-##] |

[Record the changes made to the original DFDs. If no revisions are needed, explain why the original diagrams remain consistent with the design.]
