import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createBrowserRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { BackButton } from './parts.tsx';

// Back reads the browser's own history, so these run on it and not on the memory router.
describe('Back on the film, person and Coming soon pages', () => {
  let router: ReturnType<typeof createBrowserRouter> | undefined;
  function openTab(path: string) {
    window.history.replaceState(null, '', path);
    router = createBrowserRouter([
      { path: '/film/:id', element: <BackButton /> },
      { path: '*', element: <p>Another page</p> },
    ]);
    render(<RouterProvider router={router} />);
    return router;
  }
  afterEach(() => {
    router?.dispose();
    window.history.replaceState(null, '', '/');
  });

  test('after the redirect of a log-in on the first page of a tab, it goes to Home', async () => {
    const router = openTab('/login?next=%2Ffilm%2F27205');
    await router.navigate('/film/27205', { replace: true });

    await userEvent.click(await screen.findByRole('button', { name: 'Back' }));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/'));
  });

  test('after another page of the app, it goes back to it', async () => {
    const router = openTab('/search');
    await router.navigate('/film/27205');

    await userEvent.click(await screen.findByRole('button', { name: 'Back' }));

    await vi.waitFor(() => expect(router.state.location.pathname).toBe('/search'));
  });
});
