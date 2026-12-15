import { act, render, screen, within } from '@testing-library/react';
import { createMemoryRouter, type RouteObject } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../api/session.ts';
import { appRoutes } from './router.tsx';

beforeEach(() => {
  // The home page checks the API; these tests are about routing, not the API.
  vi.stubGlobal(
    'fetch',
    vi.fn().mockResolvedValue(Response.json({ status: 'ok', database: 'ok' })),
  );
  signOutLocally();
});

afterEach(() => signOutLocally());

function renderAt(path: string, routes: RouteObject[] = appRoutes) {
  const router = createMemoryRouter(routes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

test('the home page opens inside the layout for a signed-in user', async () => {
  // Guests get the landing page at `/` (W-AUTH-01, features/identity).
  signIn('token');
  renderAt('/');

  expect(await screen.findByRole('heading', { name: 'Solaris' })).toBeInTheDocument();
  const header = screen.getByRole('banner');
  expect(within(header).getByRole('link', { name: 'Solaris home' })).toHaveAttribute('href', '/');
  expect(screen.getByRole('main')).toBeInTheDocument();
});

test('an unknown address shows the not-found page with a way home', async () => {
  renderAt('/no/such/page');

  expect(await screen.findByRole('heading', { name: 'Page not found' })).toBeInTheDocument();
  const main = screen.getByRole('main');
  expect(within(main).getByRole('link', { name: 'Back to the lobby' })).toHaveAttribute(
    'href',
    '/',
  );
  // Still inside the layout, so the navigation stays usable.
  expect(screen.getByRole('banner')).toBeInTheDocument();
});

test('a page that crashes shows the error page instead of a blank screen', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => {});
  function Broken(): never {
    throw new Error('boom');
  }
  const [root] = appRoutes;
  const routes: RouteObject[] = [
    {
      path: root.path,
      element: root.element,
      errorElement: root.errorElement,
      children: [...(root.children ?? []), { path: 'broken', element: <Broken /> }],
    },
  ];

  renderAt('/broken', routes);

  expect(await screen.findByRole('heading', { name: 'Something went wrong' })).toBeInTheDocument();
  expect(screen.queryByText('boom')).not.toBeInTheDocument();
});

test('a skip link lets keyboard users jump to the page content', async () => {
  renderAt('/');

  const skip = await screen.findByRole('link', { name: 'Skip to content' });
  expect(skip).toHaveAttribute('href', '#content');
  expect(screen.getByRole('main')).toHaveAttribute('id', 'content');
  // The shell's test ids (acceptance tests, W-SYSTEM-05).
  expect(skip).toHaveAttribute('data-testid', 'W-SYSTEM-05.skip-to-content');
  expect(screen.getByRole('main')).toHaveAttribute('data-testid', 'W-SYSTEM-05.content');
  expect(screen.getByRole('navigation', { name: 'Main' })).toHaveAttribute(
    'data-testid',
    'W-SYSTEM-05.header',
  );
  expect(screen.getByRole('link', { name: 'Solaris home' })).toHaveAttribute(
    'data-testid',
    'W-SYSTEM-05.logo',
  );
});

test('the skip link target takes the focus but stays out of the Tab order', async () => {
  renderAt('/');

  await screen.findByRole('link', { name: 'Skip to content' });
  const main = screen.getByRole('main');
  // Without tabIndex the browser scrolls to #content but leaves the focus on <body> (found live).
  expect(main).toHaveAttribute('tabindex', '-1');
  main.focus();
  expect(main).toHaveFocus();
});

test('a new page opens at the top; Back and a filter in the address keep the place', async () => {
  const scrollTo = vi.spyOn(window, 'scrollTo').mockImplementation(() => {});
  const [root] = appRoutes;
  const router = renderAt('/one', [
    {
      path: root.path,
      element: root.element,
      children: [
        { path: 'one', element: <h1>One</h1> },
        { path: 'two', element: <h1>Two</h1> },
      ],
    },
  ]);
  await screen.findByRole('heading', { name: 'One' });
  expect(scrollTo).not.toHaveBeenCalled();

  await act(() => router.navigate('/one?genre=18'));
  expect(scrollTo).not.toHaveBeenCalled();

  await act(() => router.navigate('/two'));
  await screen.findByRole('heading', { name: 'Two' });
  expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 0);

  await act(() => router.navigate(-1));
  await screen.findByRole('heading', { name: 'One' });
  expect(scrollTo).toHaveBeenCalledTimes(1);

  // A link to a part of a page goes to that part.
  await act(() => router.navigate('/two#reviews'));
  expect(scrollTo).toHaveBeenCalledTimes(1);
});
