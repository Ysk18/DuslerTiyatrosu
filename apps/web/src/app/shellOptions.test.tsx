import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, expect, test } from 'vitest';
import { signOutLocally, startSessionWith } from '../api/session.ts';
import { Button } from '../design/index.ts';
import { fakeApi, json, tokenResponse, user } from '../test/api.ts';
import { screenIs } from '../test/screen.ts';
import Shell from './Shell.tsx';
import { type ShellOptions, useShellOptions } from './shellOptions.ts';

afterEach(() => signOutLocally());

const OPTIONS: ShellOptions = {
  appBar: {
    title: 'Diary',
    backTo: '/u/ada',
    actions: <Button variant="ghost" icon="tune" label="Filter" />,
  },
  topBarAction: (
    <Button variant="primary" icon="add_circle" testId="W-DIARY-03.log-film">
      Log a film
    </Button>
  ),
};

function Page() {
  useShellOptions(OPTIONS);
  return <p>diary</p>;
}

function open(width: number) {
  fakeApi({
    'GET /api/rooms/mine': json([]),
    'GET /api/notifications/unread': json({ unread: 0 }),
  });
  screenIs({ width });
  startSessionWith(tokenResponse('t', user()));
  const router = createMemoryRouter(
    [
      {
        element: <Shell />,
        children: [
          { path: '/diary', element: <Page /> },
          { path: '/u/ada', element: <p>cinema</p> },
        ],
      },
    ],
    { initialEntries: ['/', '/diary'], initialIndex: 1 },
  );
  render(<RouterProvider router={router} />);
  return router;
}

test("on a phone the page's app bar: its title, Back to its parent and its actions", async () => {
  const router = open(390);

  const bar = await screen.findByTestId('W-SYSTEM-05.header');
  expect(within(bar).getByRole('heading', { name: 'Diary' })).toBeInTheDocument();
  expect(within(bar).getByRole('button', { name: 'Filter' })).toBeInTheDocument();
  await userEvent.click(within(bar).getByRole('button', { name: 'Back' }));
  expect(router.state.location.pathname).toBe('/u/ada');
});

test("on a desktop the page's action sits in the top bar", async () => {
  open(1440);

  const bar = await screen.findByTestId('W-SYSTEM-05.header');
  expect(within(bar).getByTestId('W-DIARY-03.log-film')).toHaveTextContent('Log a film');
  expect(within(bar).queryByRole('heading', { name: 'Diary' })).not.toBeInTheDocument();
});
