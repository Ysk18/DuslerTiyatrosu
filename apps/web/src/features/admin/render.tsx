import { render } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { vi } from 'vitest';
import { signOutLocally, startSessionWith } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { admin, FakeChannel, screenIs, tokenResponse } from './testing.ts';

/** Signs Burak (Admin) in on a desktop screen and opens `path` in the whole app. */
export function openAsAdmin(path: string) {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
  screenIs({ width: 1440 });
  startSessionWith(tokenResponse('t', admin()));
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}
