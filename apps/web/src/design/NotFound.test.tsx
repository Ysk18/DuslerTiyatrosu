import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createBrowserRouter, createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { NotFound } from './index.ts';

const routes = [
  { path: '/', element: <p>Home</p> },
  { path: '/login', element: <p>Log in</p> },
  { path: '*', element: <NotFound /> },
];

function renderAt(path: string) {
  const router = createMemoryRouter(routes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

describe('C-NOT-FOUND (W-SYSTEM-01)', () => {
  test('one calm page, the copy of design/copy.md, never "blocked" or "private"', () => {
    renderAt('/u/somebody');

    const page = screen.getByTestId('W-SYSTEM-01');
    expect(screen.getByRole('heading', { name: 'Nothing here' })).toBeInTheDocument();
    expect(page).toHaveTextContent("This page doesn't exist, or it's no longer available.");
    expect(page.textContent).not.toMatch(/block|private|hidden/i);
  });

  test('opened from a link, its button goes to Home', async () => {
    const router = renderAt('/film/0');

    await userEvent.click(screen.getByTestId('W-SYSTEM-01.back-to-lobby'));

    expect(router.state.location.pathname).toBe('/');
  });

  // Back reads the browser's own history, so these run on it and not on the memory router.
  describe('in a tab of its own', () => {
    let router: ReturnType<typeof createBrowserRouter> | undefined;
    function openTab(path: string) {
      window.history.replaceState(null, '', path);
      router = createBrowserRouter(routes);
      render(<RouterProvider router={router} />);
      return router;
    }
    afterEach(() => {
      router?.dispose();
      window.history.replaceState(null, '', '/');
    });

    test('after the redirect of a log-in on its first page, the button goes to Home', async () => {
      const router = openTab('/login?next=%2Ffilm%2F0');
      await router.navigate('/film/0', { replace: true });

      await userEvent.click(await screen.findByTestId('W-SYSTEM-01.back-to-lobby'));

      await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
    });

    test('after another page of the app, the button goes back to it', async () => {
      const router = openTab('/login');
      await router.navigate('/film/0');

      await userEvent.click(await screen.findByTestId('W-SYSTEM-01.back-to-lobby'));

      await vi.waitFor(() => expect(router.state.location.pathname).toBe('/login'));
    });
  });

  test('the tab names the page (RR-026)', () => {
    renderAt('/u/somebody');
    expect(document.title).toBe('Nothing here · Solaris');
  });
});
