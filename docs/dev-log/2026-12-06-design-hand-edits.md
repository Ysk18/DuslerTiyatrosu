# Editing the design pages by hand

**Where:** the design part of #186 (`feat/identity-cinema-safety-menu--design`), the first PR
under ADR 0029 (the repository's copy of the design is the source).

## What to know

- The `*.dc.html` pages are not React files: each has an `<x-dc>` template (`sc-for`,
  `sc-if`, `{{ it.field }}`) and one `<script type="text/x-dc" data-dc-script>` that builds the
  frame data in `renderVals()`. A new frame is one more call to the page's helper (`BD`, `S`,
  `lobby`, `col`, …); a new kind of frame needs a new `sc-if` block in the template and a flag
  on the data.
- A frame's anchor comes from its title: `anchors.js` tags any text that starts with
  `W-AREA-NN.state · `. Titles must keep that shape, or links from `copy.md` and
  `screen-map.md` break.
- `id-map.json` is written as `json.dumps(…, indent=1, ensure_ascii=False)` with no final
  newline; keep that format so the diff stays small.

## How to check a page

- Parse: extract the inline scripts and run them through `@babel/parser` from the root
  `node_modules`; also count `<sc-for>`/`<sc-if>` against their closing tags. Running the data
  script with a stub `class DCLogic {}` and calling `renderVals()` lists every frame, so
  duplicate IDs and missing fields show up without a browser.
- Look: there is no Playwright or Chromium in WSL, but Windows Edge works headless. Copy
  `design/web` and `design/mobile` to `%TEMP%`, then run
  `msedge.exe --headless --disable-gpu --window-size=1700,1200 --timeout=15000 --screenshot=<file.png> file:///C:/…/web/<page>.dc.html`.
  To see only some frames, filter `rows` in the copy's `renderVals()` (never in the
  repository). Material Symbols often do not load in time, so icons show as blank space;
  `--virtual-time-budget` hung the run. Stop leftover `msedge.exe` processes afterwards.
