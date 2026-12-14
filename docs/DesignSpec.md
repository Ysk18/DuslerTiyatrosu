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

[Class diagram and notes.]

#### 3.1.7 CMP-07 — Catalog

<!-- Owner: Mehmet Akif Dündar -->

[Class diagram and notes.]

#### 3.1.8 CMP-08 — Realtime

<!-- Owner: Taha Çali -->

[Class diagram and notes.]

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

**Alternative / exception flows:** A1: malformed input answers `422` naming the field, a taken username `409`; nothing is stored. A verified account's e-mail also gets `202`, and its owner a notice instead of a link, so no answer reveals an account (NFR-04). A sixth registration in an hour from one address gets `429`. Google sign-up creates a verified account once a username is chosen (W-AUTH-06). E1: an unknown, used or expired link answers `422`; `resend_verification` issues a new link and always answers `202`. Accounts unverified after 7 days are deleted hourly (FR-01.5).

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
        S->>DB: DELETE identity.users (ON DELETE CASCADE in every schema)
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

One transaction deletes the account everywhere or nowhere (NFR-39): every area's foreign keys to `identity.users` cascade, and chat's `AccountDeletionStep` hands over rooms first. Profile's hourly sweep removes the photo file.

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

**Alternative / exception flows:** A1: switching off "Use my ratings for film twins" adds the user to `twin_opt_outs`; recommender leaves them out of other users' twin lists and suggestions, while they keep their own. E1: an unknown level or field answers `422`, a 61st change in an hour `429`, a failed save `500`; the single upsert leaves the old levels in place, and the client shows the save-failed state.

#### 3.2.4 UC-03.1 — Apply for a verified account

<!-- Owner: Yavuz Selim Kara -->

[Use case table, sequence diagram, main success flow, alternative / exception flows.]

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

**Main success flow:** the Admin finds the user through `users` (search, role and status filters) and confirms a role in the dialog. Every admin use case requires the Admin role (FR-04.1). `change_role` checks the limit and that the target is someone else, locks both rows in id order, reads the Admin's role again under the lock, and writes the role with a `role_changes` row naming the old role, the new one and the Admin (FR-04.5). Access tokens carry no role: `resolve` reads it on every request, so the change applies from the next one (FR-04.3).

**Alternative / exception flows:** A1: cancelling sends nothing. E1: an Admin's own role answers `403`, so an Admin always remains. Two Admins demoting each other at once cannot both succeed: the second finds itself no longer Admin (`403`). An unknown or unverified user answers `404`, a staff role for a suspended user `409`, a 31st change in an hour `429`.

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

Unchanged from the analysis. People reach Solaris only through the REST and WebSocket interface; Google Sign-In supplies ID tokens and signing keys (`HttpGoogleKeys`); the E-mail service is the SMTP server behind `SmtpMailer`; only the backend calls TMDB (NFR-27); the Operator uses the server program `grant_admin`.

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
    P2 -->|"film summaries"| P3 & P4 & P6
    P3 -->|"ratings"| P4
    P4 -->|"group candidates"| P6
    P5 -->|"room membership"| P6
    P3 & P5 & P6 -->|"texts to check, content copies"| P7
    P7 -->|"removals"| P3 & P5 & P6
    P1 & P2 & P3 & P4 & P5 & P6 & P7 -.->|"events"| P8
```

The first diagram shows the processes, stores and entities; the second the flows between processes (solid: calls; thick: the deletion transaction; dashed: events).

| Process ID | Name | Input flows | Output flows | Data stores | FR / UC IDs |
|---|---|---|---|---|---|
| 1.0 | Manage identity and access | credentials, settings, admin actions, Google claims, matches, counts, suspensions | tokens, admin views, e-mails, access answers, deletion | D1 | FR-01.1–FR-04.9 / UC-01.1–UC-04.4 |
| 2.0 | Maintain the film catalogue | search queries, TMDB data | film pages, Coming Soon, film summaries | D2 | FR-05.1–FR-06.9 / UC-05.1, UC-06.1 |
| 3.0 | Keep cinemas and diaries | ratings, diary, reviews, lists, photo | cinemas, statistics, ratings, counts | D3, D9 | FR-07.1–FR-08.9 / UC-07.1–UC-08.2 |
| 4.0 | Match tastes and recommend | match requests, ratings | twins, recommendations, group candidates, matches | D4 | FR-09.1–FR-10.4 / UC-09.1–UC-10.2 |
| 5.0 | Run chat rooms | messages, room actions | messages, live updates, membership, counts | D5 | FR-11.1–FR-11.18 / UC-11.1–UC-11.5 |
| 6.0 | Plan nights and events | nights, events, votes, candidates, membership | cards, results, counts | D6 | FR-13.1–FR-14.10 / UC-13.1–UC-14.2 |
| 7.0 | Moderate content | reports, decisions, texts | queue, removals, suspensions, counts | D7 | FR-15.1–FR-15.12 / UC-15.1–UC-15.3 |
| 8.0 | Notify users | events | notifications | D8 | FR-12.1–FR-12.9 / UC-12.1, UC-12.2 |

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
    S14 -->|"the account's rows (cascade)"| D13 & D14 & D15 & D16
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
| Level 1: 1.0 → 3.0–8.0; Level 2: 1.4 | "Deletion steps" to 5.0 became "account deletion" to every area and to D1.3–D1.6 | review (NFR-39); one transaction deletes the user, every area's rows cascade | NFR-39, UC-01.6, CMP-05, CMP-13 |
| Level 2: D1.1 → 1.2 | Reversed; Google sign-up writes separately | review; `login` only reads | FR-01.7, FR-01.8 |
| Level 1: 4.0 → 1.0; Level 2: → 1.6 | Added "mutual matches" | `matches_only` asks recommender's `RelationshipLookup` | FR-02.4, CMP-05, CMP-11 |
| Level 1: 3.0, 5.0–7.0 → 1.0; Level 2: → 1.7 | Added "platform counts" | each area's `StatsSource` | FR-04.7 |
| Level 1: 1.0 ↔ 7.0; Level 2: 1.7 | Added "application links", "domain checks" | blocked domains (`LinkCheck`) | FR-03.1, CMP-06, CMP-10 |
| Level 1: 1.0 → 8.0 | Added "answers to access questions" | notification checks blocks and suspensions | FR-12.5, CMP-12 |
| Level 2: D1.1 → 1.7 | Added "accounts" | the admin user list | FR-04.2 |

Level 0 and the flows among processes 2.0–8.0 are unchanged.
