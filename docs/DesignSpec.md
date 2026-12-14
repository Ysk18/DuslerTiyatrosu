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
