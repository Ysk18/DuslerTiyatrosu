# `design/`

The UI design of Solaris (WBS-16.5, whole team): every mobile, web, admin and moderation screen,
the five account e-mails and the design tokens, made in Claude Design and handed off here
(ADR 0019). It is the reference every web and Flutter screen is built from. `README.md` explains
the folder for people; this file holds the rules.

## What is where

| Path                         | Owned by                 | Contents                                                       |
| ---------------------------- | ------------------------ | -------------------------------------------------------------- |
| `mobile/`, `web/`, `email/`  | the Claude Design export | screens as `*.dc.html` pages, e-mail `.html`/`.txt`, runtime   |
| `tokens/solaris.tokens.json` | the Claude Design export | design tokens (W3C DTCG), the only token source                |
| `id-map.json`                | the repository           | every frame: ID, state, file, anchor                           |
| `screen-map.md`              | the repository           | every screen ID: purpose, states, from/to, requirement IDs     |
| `components.md`              | the repository           | every component ID (`C-…`): variants, states, props, a11y      |
| `copy.md`                    | the repository           | user-facing texts by screen ID: errors, toasts, notifications  |
| `open-questions.md`          | the repository           | assumptions still to confirm, with the default the design uses |

## Rules

- **IDs are frozen.** Screens `M-<AREA>-<NN>` / `W-<AREA>-<NN>` / `E-<NN>`, states
  `<ID>.<suffix>`, components `C-<NAME>`. Never renumber or reuse one; a new screen takes the
  next free number. Cite the ID in PRs, issues and review comments (`W-CHAT-03.empty`), and in a
  short comment on the page or widget that implements it.
- **Do not edit the export by hand** (`mobile/`, `web/`, `email/`, `tokens/`). Change the
  design in the Claude Design project, export again and replace only those folders. They are
  excluded from Prettier and collapsed in PR diffs (`.prettierignore`, `.gitattributes`).
- **The Markdown files and `id-map.json` are edited here**, never overwritten by an export:
  fill requirement IDs, close open questions, record decisions from reviews.
- **Rebuild, don't copy.** The `*.dc.html` pages are prototypes (React and Babel from unpkg,
  inline styles). Build the real screens in `apps/web` (React + Tailwind) and `apps/mobile`
  (Flutter) from the same tokens and components; never import `support.js` or prototype code.
- **Tokens:** apps use the semantic names only (`color.dark.surface.0`, not a hex value).
  Generating Tailwind `@theme` variables and Flutter theme classes from
  `tokens/solaris.tokens.json` is a follow-up task; until it exists, copy values from that file
  only, never from a screen.
- **Texts:** use the wording in `copy.md`. Error and notification texts there are also the
  source for backend messages; change both together.
- **A design change goes through the owner** of the area (`/CLAUDE.md`, Owners) and is recorded
  in the PR with the screen IDs it touches.

## Viewing

Open a `*.dc.html` file in a browser (needs internet for unpkg and Google Fonts). Keep
`support.js` and `anchors.js` next to the pages. Links between files are relative to `design/`;
`#ID` scrolls to a frame after the page has rendered.
