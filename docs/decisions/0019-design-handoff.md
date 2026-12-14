# 0019. The design lives in `design/`, with one token source and frozen screen IDs

- **Status:** Proposed; the export rule (never edit `mobile/`, `web/`, `email/`, `tokens/` by hand)
  is superseded by [0029](0029-design-source-in-the-repository.md): the repository's copy is the source
- **Date:** 2026-11-15
- **Deciders:** @eemreyazc (proposed); whole team (WBS-16.5), to accept in the design PR

## Context

The Project Plan gives the design system (WBS-16.5) to the whole team, and each owner builds
their feature's web and mobile screens. NFR-17 asks for the same cinema theme on web and
mobile. The full UI (mobile, web, admin, moderation, e-mails) was designed in Claude Design,
which exports HTML prototypes, a W3C DTCG token file and Markdown hand-off notes. The team
needs one place to read it, a way to refer to a screen precisely in reviews, and one source of
colors and type for React (Tailwind) and Flutter. Standalone Claude Design closes on
2026-12-14, so later exports must be possible without losing what the repository adds.

## Decision

- The design lives in a top-level **`design/`** folder, not inside `apps/web` or
  `apps/mobile`: it covers both clients and the e-mails, and the token file feeds both.
- **Ownership is split:** the export (`mobile/`, `web/`, `email/`, `tokens/`) is replaced as a
  whole by the next export and never edited by hand; the Markdown files and `id-map.json` are
  maintained in the repository.
- **`design/tokens/solaris.tokens.json` is the only token source.** The web and Flutter themes
  are generated from it (a follow-up task); no app hard-codes a design value.
- **Screen and component IDs are frozen** (`M-`, `W-`, `E-`, `C-`, see `design/CLAUDE.md`) and
  are used in PRs, issues and code comments.
- The prototypes are references: screens are rebuilt in React and Flutter, prototype code is
  never imported.

## Consequences

- Every owner reads the same screens and texts; reviews can point at `W-CHAT-03.empty`.
- A design change means a new export plus a PR that names the touched IDs; the export diff is
  collapsed (`linguist-generated`) and skipped by Prettier.
- A token generator (Tailwind `@theme` and Flutter theme classes) must be built before themed
  screens; until then values are copied from the token file only.
- After 2026-12-14 the design project moves into Claude; exports from there replace the same
  folders.

## Alternatives considered

- **Split by client (`apps/web/design`, `apps/mobile/design`):** duplicates the tokens and the
  shared screens, and the e-mails and admin fit neither.
- **Keep the design only in Claude Design:** no review trail, nothing for agents to read, and
  the standalone tool closes in December.
- **Tokens as hand-written Tailwind and Dart files:** two sources that drift apart (NFR-17).
