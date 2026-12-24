import type { Schemas } from '@solaris/api-types';
import { render } from '@testing-library/react';
import { createMemoryRouter, parsePath } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { vi } from 'vitest';
import { signOutLocally, startSessionWith } from '../api/session.ts';
import { appRoutes } from '../app/router.tsx';
import { FakeChannel, tokenResponse } from './api.ts';
import { screenIs } from './screen.ts';

/**
 * Opens `path` in the whole app (the real routes and shell) as `as` (a guest when `null` or not
 * given), on a screen `width` px wide (1440 by default), with the router `state` a page before
 * it would hand over (`{ firstGoogleSignIn: true }`). Stub the API with `fakeApi` first.
 * Returns the memory router: `router.state.location` is the address.
 */
export function renderApp(
  path: string,
  {
    as = null,
    width = 1440,
    touch = false,
    state,
  }: { as?: Schemas['Me'] | null; width?: number; touch?: boolean; state?: unknown } = {},
) {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
  screenIs({ width, touch });
  if (as) startSessionWith(tokenResponse('t', as));
  const router = createMemoryRouter(appRoutes, {
    initialEntries: [state === undefined ? path : { ...parsePath(path), state }],
  });
  render(<RouterProvider router={router} />);
  return router;
}
