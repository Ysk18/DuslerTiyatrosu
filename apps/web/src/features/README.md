# `src/features/`

One folder per area, mirroring the backend crates and their owners (`/CLAUDE.md`, "Owners"):
`identity/`, `catalog/`, `profile/`, `recommender/`, `chat/`, `notification/`, `screenings/`,
`moderation/`, `admin/`.

## Adding pages

1. Write the pages in `src/features/<area>/`, with their unit tests next to them
   (`<Page>.test.tsx`, ADR 0018).
2. Export the area's routes from `src/features/<area>/routes.tsx`:

   ```tsx
   import type { RouteObject } from 'react-router';
   import CinemaPage from './CinemaPage.tsx';

   export const profileRoutes: RouteObject[] = [{ path: 'u/:username', element: <CinemaPage /> }];
   ```

3. Add them to `featureRoutes` in `src/app/router.tsx`. Every page then appears inside the
   shared layout, and a page that fails shows the error page instead of a blank screen.
4. The shell has the four top-level sections of the design (W-SYSTEM-05, `src/app/sections.ts`). Any
   other page is linked from the screen its frame shows the link on, not from the header.

Paths are relative (no leading `/`): they are children of the layout route.

## Pages that need login

Wrap the element in `RequireLogin` (`identity/RequireLogin.tsx`). Guests go to
`/login?next=<the page>` and come back after logging in; while the startup refresh runs, the
page waits instead of redirecting.

```tsx
import RequireLogin from '../identity/RequireLogin.tsx';

export const chatRoutes: RouteObject[] = [
  {
    path: 'rooms',
    element: (
      <RequireLogin>
        <RoomsPage />
      </RequireLogin>
    ),
  },
];
```

## Staff pages

The admin panel lives under `/admin` (`admin/routes.tsx`): wrap a new admin page as a child of
that route, so it gets `RequireAdmin` (Admins only, desktop only, W-SYSTEM-04) and the staff
layout. Moderation pages (`moderation/routes.tsx`, #141) sit next to it, each a child of
`ModerationLayout` (their own navigation: Queue, Word lists, Blocked domains, Settings, and the
flag-only banner); the staff navigation in `admin/AdminLayout.tsx` links to `/moderation`.

Read the user with `useCurrentUser()` from `src/api/session.ts`. Settings sections go under the
`settings` route in `identity/routes.tsx` (already behind `RequireLogin`), as children next to
`account` and `region`.

## Block and report

Every page that shows a user or their content offers block and report through the two dialogs
of the identity area (FR-02.11), for a signed-in user (`useCurrentUser() !== null`) and never on
their own content:

```tsx
import BlockDialog from '../identity/BlockDialog.tsx';
import ReportDialog from '../identity/ReportDialog.tsx';
import { blockedToast } from '../identity/safety.ts';

{
  reporting && (
    <ReportDialog
      target={{ kind: 'message', id: message.id }} // user, review, list, message, room, movie_night, film_event
      context={`In ${room.name}`}
      quote={{ text: message.text, author: message.author_name }}
      blockable={{ id: message.author_id, username: message.author_username }} // offers "Also block"
      onClose={() => setReporting(false)}
      onBlocked={(username) => showToast(blockedToast(username))}
    />
  );
}
{
  blocking && (
    <BlockDialog
      user={{ id: user.id, username: user.username }}
      onClose={() => setBlocking(false)}
      onBlocked={(username) => showToast(blockedToast(username))}
    />
  );
}
```

A page with a ⋯ menu uses `SafetyMenu` (C-SAFETY-MENU, design W-PROFILE-01.profile-menu)
instead: it lists the page's own entries ("Share cinema"), then "Report …" and "Block @name",
opens the two dialogs itself and calls `onBlocked(username)` after either way of blocking:

```tsx
<SafetyMenu
  id="W-PROFILE-01.more" // entries: W-PROFILE-01.more.share / .report / .block
  items={[{ name: 'share', label: 'Share cinema', icon: 'share', onSelect: share }]}
  report={{ target: { kind: 'user', id: lobby.id }, username: lobby.username }}
  reportLabel={`Report @${lobby.username}`}
  blockable={{ id: lobby.id, username: lobby.username }}
  onBlocked={(username) => showToast(blockedToast(username))}
/>
```

`ReportDialog` titles itself from `target.kind` ("Report @name" needs `username` for `user`).
Pass `blockable` only when the page has the author's user id. After a block, the page should
leave or reload: the other user's content is now hidden both ways.
