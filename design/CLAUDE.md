# `design/`

The UI design of Solaris (WBS-16.5, whole team): every mobile, web, admin and moderation screen,
the five account e-mails and the design tokens, made in Claude Design and handed off here
(ADR 0019). Since ADR 0029 this copy is the source: the frames are edited here, in the PR that
changes the screen. It is the reference every web and Flutter screen is built from. `README.md`
explains the folder for people; this file holds the rules.

## What is where

| Path                         | Owned by                  | Contents                                                       |
| ---------------------------- | ------------------------- | -------------------------------------------------------------- |
| `mobile/`, `web/`, `email/`  | the repository (ADR 0029) | screens as `*.dc.html` pages, e-mail `.html`/`.txt`, runtime   |
| `tokens/solaris.tokens.json` | the repository (ADR 0029) | design tokens (W3C DTCG), the only token source                |
| `id-map.json`                | the repository            | every frame: ID, state, file, anchor                           |
| `screen-map.md`              | the repository            | every screen ID: purpose, states, from/to, requirement IDs     |
| `components.md`              | the repository            | every component ID (`C-…`): variants, states, props, a11y      |
| `copy.md`                    | the repository            | user-facing texts by screen ID: errors, toasts, notifications  |
| `open-questions.md`          | the repository            | assumptions still to confirm, with the default the design uses |

## Rules

- **IDs are frozen.** Screens `M-<AREA>-<NN>` / `W-<AREA>-<NN>` / `E-<NN>`, states
  `<ID>.<suffix>`, components `C-<NAME>`. Never renumber or reuse one; a new screen takes the
  next free number. Cite the ID in PRs, issues and review comments (`W-CHAT-03.empty`), and in a
  short comment on the page or widget that implements it.
- **Draw the change in the same PR** (ADR 0029). The `*.dc.html` pages, the e-mail pages and
  the token file are edited by hand here; no export replaces them. Copy the helpers, data shapes,
  tokens and spacing of the neighbouring frames on the same page, keep every existing frame, and
  take the wording from `copy.md`. Add each new frame to `id-map.json` and `screen-map.md`, and
  name the new or changed frame IDs in the PR. A change you cannot draw yet goes under "Frame
  changes still to draw" in `open-questions.md`.
- **Check an edited page:** its inline `<script>` blocks must still parse (`@babel/parser` from
  the root `node_modules`), and look at the new frames in a browser (how:
  `docs/dev-log/2026-12-06-design-hand-edits.md`). The pages and `id-map.json`
  are excluded from Prettier and collapsed in PR diffs (`.prettierignore`, `.gitattributes`).
- **The Markdown files and `id-map.json` are edited here** too: fill requirement IDs, close open
  questions, record decisions from reviews.
- **The frames are the target.** A screen is done when its screenshot, put next to its frame at the
  same size, shows the same layout, type, colours and texts (`/CLAUDE.md`, Workflow rules). Never
  edit a frame so that it matches code that was written differently.
- **Rebuild the look, don't import the code.** The `*.dc.html` pages are prototypes (React and Babel from unpkg,
  inline styles). Build the real screens in `apps/web` (React + Tailwind) and `apps/mobile`
  (Flutter) from the same tokens and components; never import `support.js` or prototype code.
- **Tokens:** apps use the semantic names only (`color.dark.surface.0`, not a hex value).
  The web theme (`apps/web/src/design/theme.g.css`) is generated from `tokens/solaris.tokens.json`:
  after a token change run `yarn workspace @solaris/web theme:generate`. The Flutter theme copies
  its values by hand, from that file only, never from a screen.
- **Texts:** use the wording in `copy.md`. Error and notification texts there are also the
  source for backend messages; change both together.
- **A design change goes through the owner** of the area (`/CLAUDE.md`, Owners) and is recorded
  in the PR with the screen IDs it touches.

## Viewing

Open a `*.dc.html` file in a browser (needs internet for unpkg and Google Fonts). Keep
`support.js` and `anchors.js` next to the pages. Links between files are relative to `design/`;
`#ID` scrolls to a frame after the page has rendered.
