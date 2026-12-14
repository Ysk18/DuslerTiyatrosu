# 0017. Same-layer crates talk through ports and adapters in `services/api`

- **Status:** Accepted
- **Date:** 2026-11-13
- **Deciders:** @itu-itis23-ciftcia22 (moderation), @eemreyazc (architecture review of PR #40)

## Context

ADR 0003 lets a crate depend only on lower layers. When a lower crate needs an answer from a
higher one, the lower crate declares a trait and the higher crate implements it
(`identity::RelationshipLookup`, implemented by `recommender`). That rule does not cover two
crates in the **same layer**: neither may depend on the other, so neither can implement the
other's trait.

The first case is layer 2. `profile` must run display names, bios and reviews through
moderation's filter before storing them (FR-07.3, FR-08.3, FR-15.1). `moderation` must read and
remove profile texts and reviews when they are reported or removed (FR-02.8, FR-15.6).

## Decision

1. **The crate that needs the answer declares a port**: a trait in its own crate, in its own
   words. Example: `profile::TextScreen` with `ProfileText::{Profile, Review, List}`.
2. **The adapter lives in `services/api/src/adapters.rs`.** It implements the port with the
   other crate's public service. An adapter only maps types and forwards the call. It has no
   rules, no SQL and no state of its own. Every rule stays in the crates.
3. **Wiring is in `services/api/src/state.rs`**, like every other connection between areas: the
   adapter is passed to the constructor of the crate that needs it, or registered late when the
   build order requires it (`ModerationService::set_source`).
4. **Tests:** each adapter has a test in `services/api/tests/adapters.rs`. The crate that owns
   the port tests itself with a fake of the port.
5. Use this only between crates of the same layer. A lower crate that needs a higher one still
   follows ADR 0003 (trait in the lower crate, implemented by the higher crate). A dependency the
   layer graph already allows is a direct call, not a port.

Ports in use or planned:

| Port                                                         | Declared in  | Adapter                                                 | Status                                                                |
| ------------------------------------------------------------ | ------------ | ------------------------------------------------------- | --------------------------------------------------------------------- |
| `TextScreen`                                                 | `profile`    | `ModerationTextScreen` over `ModerationService`         | declared and tested (PR #40); used by `ProfileService` in WBS-7.1/8.1 |
| `ContentSource` for `ContentKind::User`, `Review` and `List` | `moderation` | adapter over `ProfileService` (moderation contract, §5) | planned (profile)                                                     |

## Consequences

- No crate dependency changes: the layer graph stays as it is and Cargo still rejects cycles.
- `services/api` now holds a little mapping code. It stays free of business logic, because an
  adapter that decides anything belongs in a crate.
- A new port touches two areas, so both owners review it.
- Finding the implementation of a port means looking in `adapters.rs` as well as the crates.

## Alternatives considered

- **Move one crate up a layer:** `profile` above `moderation` would put it next to
  `recommender`, which depends on `profile`; the graph would need to be reshuffled for one call.
- **Put the filter in `kernel`:** the kernel is closed (ADR 0016), and the filter is area logic
  with its own data, not a shared type.
- **Events:** a text must be blocked before it is stored, so the answer is needed synchronously.
  Events are only for side effects (ADR 0003, rule 4).
