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

[Class diagram and notes.]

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

[Class diagram and notes.]

#### 3.1.10 CMP-10 — Moderation

<!-- Owner: Ali Eren Çiftçi -->

[Class diagram and notes.]

#### 3.1.11 CMP-11 — Recommender

<!-- Owner: Yavuz Selim Kara -->

[Class diagram and notes.]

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

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.9 UC-08.1 — Log and review a film

<!-- Owner: Ahmet Enes Çiğdem -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.10 UC-09.1 — Find a film twin

<!-- Owner: Yavuz Selim Kara -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.11 UC-10.1 — Get film recommendations

<!-- Owner: Yavuz Selim Kara -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

#### 3.2.12 UC-11.1 — Chat in a room

<!-- Owner: Taha Çali -->

| Field | Description |
|---|---|
| **Use case ID** | UC-11.1 |
| **Use case name** | Chat in a room |
| **Related Project Plan task(s)** | T-11 / WBS-11.1, WBS-11.2, WBS-11.3, WBS-16.6 |
| **Related functional requirement(s)** | FR-11.8–FR-11.11, FR-11.13–FR-11.15; FR-11.18 (Could) is optional and not part of this design |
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
