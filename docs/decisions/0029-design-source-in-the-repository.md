# 0029. The repository's copy of the design is the source

- **Status:** Accepted (Emre decided, 2026-12-06)
- **Date:** 2026-12-06
- **Deciders:** @eemreyazc (design hand-off, ADR 0019)
- **Supersedes:** the export rule of [0019](0019-design-handoff.md) ("the export is replaced as a
  whole by the next export and never edited by hand"); the rest of 0019 stays

## Context

ADR 0019 made the Claude Design project the source of the screens and tokens: `design/mobile/`,
`design/web/`, `design/email/` and `design/tokens/` were to be replaced by the next export and
never edited by hand, and frame changes waited in a "Changes for the next export" list. That
list grew with every task, but no new export came, so the frames drifted away from what the
apps build. Three things settle it now:

- The feature freeze is on 2026-12-10, and no new export is planned before it.
- Standalone Claude Design is moving into Claude; the standalone app closes on 2026-12-14.
- The final demo is presented from the design documents, so they have to match the build. A
  frame edited in the same PR as the screen stays in step with it and is reviewed with it.

## Decision

- **The repository's copy of `design/` is the source** of the design, including the export
  folders (`mobile/`, `web/`, `email/`, `tokens/`). Nothing replaces them from outside.
- **A UI change edits the frames in the same PR**: the `*.dc.html` pages, the e-mail pages or the
  token file, next to the code that builds it. A PR that changes a screen without drawing it
  lists the change under "Frame changes still to draw" in `design/open-questions.md`.
- **Hand edits keep the prototype style**: copy the helpers, data shapes, tokens and spacing of
  the neighbouring frames on the same page; keep every existing frame and anchor. The frozen ID
  rules of `design/CLAUDE.md` still apply: a new state takes a new suffix, a new screen the next
  free number, and every new frame is added to `id-map.json` and `screen-map.md`.
- **The text and ID sources do not change:** `copy.md` holds the wording, `screen-map.md`,
  `components.md` and `id-map.json` hold the IDs. A frame shows the wording from `copy.md`.
- The `*.dc.html` pages and `id-map.json` stay excluded from Prettier and collapsed in PR diffs
  (`.prettierignore`, `.gitattributes`); reviewers expand them when a PR names a changed frame.

## Consequences

- The design no longer lags the build: the frames, `copy.md` and the code change together, and
  the demo can be shown from `design/`.
- Every PR that changes UI also has to draw it. Edited pages must still render: their inline
  scripts must parse, and the new frames should be looked at in a browser.
- The pages are prototypes (`support.js` runtime, inline styles, React and Babel from unpkg).
  Hand edits are harder to review than an export, so the PR names each new or changed frame ID.
- A later Claude Design import (in Claude after 2026-12-14) starts from the repository's copy
  and comes back as a normal PR; it never overwrites hand edits.
- `apps/mobile/lib/theme/tokens.g.dart` is still generated from `design/tokens/`; changing a
  token means editing the token file and running the generator.

## Alternatives considered

- **Keep Claude Design as the source and wait for an export:** no export is planned before the
  freeze, the standalone tool closes on 2026-12-14, and the frames would stay wrong for the demo.
- **Stop updating the frames and treat the apps as the design:** the screen IDs, the frame links
  in `copy.md` and `components.md`, and the demo all rely on the frames.
- **Screenshot the built screens into `design/`:** pictures cannot be diffed or edited, and they
  lose the states and notes the frames carry.
