# 0008. Mobile app in Flutter

- **Status:** Accepted (replaces the Expo / React Native scaffold)
- **Date:** 2026-11-06
- **Deciders:** team (Project Plan, WBS-16.4)

## Context

The repository was bootstrapped with an Expo app; the Project Plan chose Flutter for iOS and
Android. The Flutter shell is owned by the mobile shell owner.

## Decision

The Expo scaffold was removed and `apps/mobile` is empty until the Flutter project is created
there (WBS-16.4). The Dart API client is generated from `contracts/openapi.json` (ADR 0005).

## Consequences

- The Flutter toolchain still has to be added to the dev container or documented, plus a CI job
  (`apps/mobile/CLAUDE.md` lists what the scaffold must include).
- Web and mobile do not share UI code; they share the contract and the design tokens (WBS-16.5).
