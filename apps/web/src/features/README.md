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
4. If the area needs a top-level link, add it to the header in `src/app/Layout.tsx`.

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
layout. Moderation pages (`moderation/routes.tsx`, #141) sit next to it; the staff navigation in
`admin/AdminLayout.tsx` links to `/moderation`.

Read the user with `useCurrentUser()` from `src/api/session.ts`. Settings sections go under the
`settings` route in `identity/routes.tsx` (already behind `RequireLogin`), as children next to
`account` and `region`.
