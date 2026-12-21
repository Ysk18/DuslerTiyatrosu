import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { describe, expect, test } from 'vitest';
import { NotFound } from './index.ts';

function renderAt(path: string) {
  const router = createMemoryRouter(
    [
      { path: '/', element: <p>Home</p> },
      { path: '*', element: <NotFound /> },
    ],
    { initialEntries: [path] },
  );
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

  test('the tab names the page (RR-026)', () => {
    renderAt('/u/somebody');
    expect(document.title).toBe('Nothing here · Solaris');
  });
});
