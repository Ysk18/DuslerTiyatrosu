# 2026-11-15: The design hand-off

The full UI was designed in Claude Design (project "Design brief submission") from a series of
prompts, one per feature area, and imported into `design/` on `feat/design-system` (ADR 0019).

## What changed

- `design/`: mobile, web, admin, moderation screens and the four e-mails as `*.dc.html`
  prototypes, `tokens/solaris.tokens.json` (W3C DTCG), `id-map.json` and the Markdown hand-off
  notes (screen map, components, copy, open questions), with frozen screen and component IDs.
- `.prettierignore` and `.gitattributes`: the export folders are not formatted and are
  collapsed in PR diffs. `design/CLAUDE.md` holds the rules; root and app `CLAUDE.md` point to
  it; CODEOWNERS asks the whole team to review `design/`.

## Problems and fixes

- The export's frame IDs first followed the file a frame sat in (mobile Home had two AUTH
  IDs). Fixed in Claude Design before the export: one ID per screen, states as suffixes.
- Long paste prompts were cut off in Claude Design; prompts over ~150 lines go in two parts.
- The export has two token files; the earlier flat one was left out so there is one source.
- Claude Design's MCP can read a project, but only file by file into the model's context;
  the zip export is the reliable way to bring a whole project into the repository.

## Action items

- Everyone: review your area's screens in the design PR and answer your numbered questions.
- Whole team: accept or change ADR 0019.
- Follow-ups: the token generator for Tailwind and Flutter; the requirement column of
  `design/screen-map.md`; a per-screen audit of `design/copy.md`.
