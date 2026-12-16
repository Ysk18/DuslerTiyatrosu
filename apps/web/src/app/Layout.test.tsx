import type { Schemas } from '@solaris/api-types';
import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { setUser, signIn, signOutLocally } from '../api/session.ts';
import { Toast } from '../features/profile/parts.tsx';
import Layout from './Layout.tsx';

const ada: Schemas['Me'] = {
  id: '0195f3a0-0000-7000-8000-000000000001',
  username: 'ada',
  email: 'ada@example.com',
  role: 'user',
  country: 'TR',
  created_at: '2026-11-01T00:00:00Z',
  google_linked: false,
  has_password: true,
  passkey_count: 0,
};

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => new Response(null, { status: 404 })),
  );
});
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

function openAt(path: string) {
  const router = createMemoryRouter([{ path: '*', element: <Layout /> }], {
    initialEntries: [path],
  });
  render(<RouterProvider router={router} />);
}

const sections = [
  ['Home', '/'],
  ['Search', '/search'],
  ['Rooms', '/rooms'],
  ['Profile', '/u/ada'],
];
// jsdom has no widths: the sidebar (from 1024 px) and the bottom bar (below) are both there.
const links = (navigation: string) =>
  within(screen.getByRole('navigation', { name: navigation })).getAllByRole('link');

test.each(['Main', 'Sections'])(
  'members get the four sections in "%s"; the open one is marked',
  (navigation) => {
    signIn('token', ada);
    openAt('/rooms/42');

    expect(links(navigation).map((link) => [link.textContent, link.getAttribute('href')])).toEqual(
      sections,
    );
    expect(links(navigation).map((link) => link.getAttribute('aria-current'))).toEqual([
      null,
      null,
      'page',
      null,
    ]);
  },
);

test('guests get no sidebar and no bottom bar: the sections need an account', () => {
  openAt('/film/603');

  expect(screen.queryByRole('navigation', { name: 'Main' })).not.toBeInTheDocument();
  expect(screen.queryByRole('navigation', { name: 'Sections' })).not.toBeInTheDocument();
  expect(screen.getByRole('link', { name: 'Coming soon' })).toHaveAttribute('href', '/coming-soon');
});

test.each([
  ['user', []],
  ['moderator', ['Moderation']],
  ['admin', ['Admin', 'Moderation']],
] as const)('the sidebar of a %s has the staff pages %j', (role, staff) => {
  signIn('token', { ...ada, role });
  openAt('/');

  expect(
    links('Main')
      .slice(4)
      .map((link) => link.textContent),
  ).toEqual(staff);
});

test('the account menu has what the sections do not', async () => {
  signIn('token', ada);
  openAt('/film/603');

  await userEvent.click(screen.getByRole('button', { name: 'Account menu, @ada' }));

  const menu = screen.getByTestId('W-SYSTEM-05.menu');
  expect(
    within(menu)
      .getAllByRole('listitem')
      .map((item) => item.textContent),
  ).toEqual(['My cinema', 'Film twins', 'Coming soon', 'Settings', 'Log out']);
});

test.each([
  ['moderator', ['Moderation']],
  ['admin', ['Admin', 'Moderation']],
] as const)(
  'below 1024 px a %s has the staff pages %j in the account menu',
  async (role, staff) => {
    signIn('token', { ...ada, role });
    openAt('/u/ada');

    await userEvent.click(screen.getByRole('button', { name: 'Account menu, @ada' }));

    // The sidebar has them from 1024 px, so there the menu hides them.
    const items = within(screen.getByTestId('W-SYSTEM-05.menu'))
      .getAllByRole('listitem')
      .filter((item) => item.classList.contains('lg:hidden'));
    expect(items.map((item) => item.textContent)).toEqual(staff);
  },
);

test('My cinema is recognised however its address is written', () => {
  signIn('token', ada);
  openAt('/u/Ada');

  expect(screen.getByText('My cinema')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Back' })).not.toBeInTheDocument();
});

test('a toast makes room for the bottom bar only when there is one', () => {
  const toast = { id: 1, text: 'Link copied' };
  const { rerender } = render(<Toast toast={toast} />);
  expect(screen.getByRole('status').className).not.toContain('88px');

  act(() => signIn('token', ada));
  rerender(<Toast toast={toast} />);
  expect(screen.getByRole('status').className).toContain('88px');
});

test('on phones a page that is not a section has a Back button instead of the logo', async () => {
  signIn('token', ada);
  openAt('/film/603');

  // Opened from a link, there is no page of ours to go back to: Back leads Home.
  await userEvent.click(screen.getByRole('button', { name: 'Back' }));

  expect(links('Sections')[0]).toHaveAttribute('aria-current', 'page');
  expect(screen.queryByRole('button', { name: 'Back' })).not.toBeInTheDocument();
});

test('Rooms shows how many messages are unread', async () => {
  const rooms = [{ unread: 2 }, { unread: 0 }, { unread: 3 }];
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) =>
      url === '/api/rooms/mine' ? Response.json(rooms) : new Response(null, { status: 404 }),
    ),
  );
  signIn('token', ada);
  openAt('/');

  for (const navigation of ['Main', 'Sections']) {
    const bar = screen.getByRole('navigation', { name: navigation });
    expect(await within(bar).findByRole('link', { name: 'Rooms, 5 unread' })).toBeInTheDocument();
  }
});

test('a refreshed token and a changed account keep the unread count; another user starts anew', async () => {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) =>
      url === '/api/rooms/mine'
        ? Response.json([{ unread: 5 }])
        : new Response(null, { status: 404 }),
    ),
  );
  signIn('token', ada);
  openAt('/');
  const rooms = () =>
    within(screen.getByRole('navigation', { name: 'Main' })).getByRole('link', { name: /^Rooms/ });
  await screen.findAllByRole('link', { name: 'Rooms, 5 unread' });

  act(() => signIn('new token', ada));
  expect(rooms()).toHaveAccessibleName('Rooms, 5 unread');
  act(() => setUser({ ...ada, country: 'DE' }));
  expect(rooms()).toHaveAccessibleName('Rooms, 5 unread');

  act(() =>
    signIn('token', { ...ada, id: '0195f3a0-0000-7000-8000-000000000002', username: 'bo' }),
  );
  expect(rooms()).toHaveAccessibleName('Rooms');
});
