# Solaris design hand-off

Design for the Solaris mobile app (Flutter, iOS and Android) and web app (React + Tailwind CSS v4), including the admin panel, moderation area and transactional e-mails. Dark theme first; light tokens are included in the token file.

## How this folder is maintained

- **Everything here is owned by the repository** after this hand-off: the Markdown files (`README.md`, `screen-map.md`, `components.md`, `copy.md`, `open-questions.md`), `id-map.json`, and since ADR 0029 also the screens and tokens in `mobile/`, `web/`, `email/` and `tokens/`.
- **Design changes are made here, by hand,** in the same pull request as the screen they change (rules in `CLAUDE.md`). No export replaces these folders; a later Claude Design import would start from this copy and come back as a pull request.

## What is here

| Path                         | Contents                                                                                                                                                                                                                                                                                                             |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `tokens/solaris.tokens.json` | Design tokens in W3C DTCG format: color (dark and light, semantic names, contrast ratio in each description), typography (Google Fonts), spacing (4 dp), size, radius, elevation, motion (incl. reduced-motion rules), breakpoints (360, 768, 1024, 1280, 1600). Source for Flutter ThemeData and Tailwind `@theme`. |
| `screen-map.md`              | Every screen ID: name, states, devices, reached from, goes to, requirement column (to fill in); main flows.                                                                                                                                                                                                          |
| `components.md`              | Every component ID (`C-…`): purpose, variants, states, props, where used, accessibility, links to where it is drawn.                                                                                                                                                                                                 |
| `copy.md`                    | Every error and refusal message, confirmation, toast, notification and e-mail, by screen ID. One source for app, web and backend.                                                                                                                                                                                    |
| `open-questions.md`          | Assumptions to confirm, with the current default.                                                                                                                                                                                                                                                                    |
| `id-map.json`                | Every frame: ID, state suffix, flow-step flag, file path, frame letter.                                                                                                                                                                                                                                              |
| `mobile/`                    | Mobile screens, the clickable prototype (`app.dc.html`), the design system page (`design-system.dc.html`) and the handbook.                                                                                                                                                                                          |
| `web/`                       | Web, admin and moderation screens. Two files also hold mobile frames that were designed alongside the web versions: `home-notifications.dc.html` (mobile Home, M-HOME-01) and `twins-verified.dc.html` (M-TWINS, mobile recommendation shelves).                                                                     |
| `email/`                     | The five e-mails: send-ready `.html`, `.txt`, and a preview page (`emails.dc.html`).                                                                                                                                                                                                                                 |

## IDs (frozen)

- **Screens:** `M-<AREA>-<NN>` (mobile), `W-<AREA>-<NN>` (web, incl. admin and moderation), `E-<NN>` (e-mails). One ID per screen, named for what the screen is. A screen is its own route or full-screen view; sheets and dialogs count as screens.
- **States:** the parent screen's ID plus a suffix: `M-CHAT-01.empty`, `W-ADMIN-02.search-no-results`, `W-HOME-01.1600`. Device variants are states too (`.phone`, `.1600`).
- **Flow steps:** a frame that shows an existing screen inside another flow carries that screen's ID, without a new number.
- **Components:** `C-<NAME>`, also shown on the design system page.
- Areas: AUTH, ACCOUNT, PRIVACY, SAFETY, VERIFIED, HOME, SEARCH, FILM, PERSON, SOON, DIARY, STATS, PROFILE, LISTS, TWINS, CHAT, NIGHT, EVENT, NOTIF, SETTINGS, ADMIN, MOD, SYSTEM.
- IDs are never reused or renumbered. New screens take the next free number in their area; new states take a new suffix. Retired IDs stay listed in `id-map.json`.
- Every frame title starts with its ID (`M-AUTH-02 · Create account`), and every frame has an anchor: `mobile/auth.dc.html#M-AUTH-02` or `web/admin.dc.html#W-ADMIN-02.search-no-results`.

## Viewing the designs

Open any `*.dc.html` in a browser. Each folder contains `support.js` (the runtime) and `anchors.js` (frame anchors), so keep them next to the files. Links between files are relative to `design/` and work after copying the folder into the repository. A link with `#ID` scrolls to that frame once the page has rendered (about two seconds on large files).

E-mail `.html` files are send-ready: put them in the mail tool and fill the `{{placeholders}}`.

## Fonts, icons, logos

Big Shoulders Display (titles), Instrument Sans (text), IBM Plex Mono (data), all on Google Fonts. Icons: Material Symbols Rounded (`material_symbols_icons` in Flutter). Streaming provider, TMDB and JustWatch logos in the designs are placeholders; use the logos delivered by their APIs.
