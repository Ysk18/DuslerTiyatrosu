# Privacy, blocking and reporting in the app

**Where:** `apps/mobile` (`feat/identity-authz-mobile`, T-02 / WBS-2.3; PR #147, stacked on #144
and #145).

## What changed

- M-PRIVACY-01 Privacy settings and M-PRIVACY-02 Profile preview, M-SAFETY-03 Blocked users, all
  from the settings hub's PRIVACY AND SAFETY rows.
- `showBlockSheet` (M-SAFETY-01), `showReportSheet` (M-SAFETY-02) and `SafetyMenuButton`, the ⋯
  menu the cinema, review, chat, room, night and event owners put on their screens. None of those
  screens is on `develop` yet, so this PR places no entry point itself.

## Pitfalls

- **One frame is not enough for a request.** The app's Dio client runs the asynchronous auth
  interceptor first, so a test that holds a response with a `Completer` must pump a few short
  frames before the request shows up in `FakeAdapter.requests`. `pumpAndSettle` cannot be used
  while a spinner turns.
- **A lazy `ListView` hides rows from tests.** Rows below the 800×600 test window are not built;
  the Privacy form is a `SingleChildScrollView` so every row exists.
- **Open sheets from the button's context, not the popup menu's.** `PopupMenuButton.onSelected`
  runs after the menu route is gone; its `itemBuilder` context is unmounted by then.
- **A swipe closes a bottom sheet past `PopScope`.** `showModalBottomSheet` pops on a drag
  without asking `PopScope`, so a busy sheet needs `enableDrag: false`.
- **Offset pages shift after a delete.** The blocked list is paged by offset; after an unblock
  the next user moved up a page. The list asks for the page of the first row it does not hold
  (`rows ~/ 50 + 1`) and drops duplicates.
- **A screen's own queue must outlive the screen.** The Privacy queue stopped at `!mounted`, so
  a change made just before leaving was never sent. Only `setState` needs `mounted`.
- **`dart format lib` rewrites `lib/api/generated/`** (again): format with the command in
  `apps/mobile/CLAUDE.md` only.

## Rule

Report and Block are never rebuilt on a feature screen: use `SafetyMenuButton` or the two
`show…Sheet` functions, so every place says the same thing and nothing reveals a block.
