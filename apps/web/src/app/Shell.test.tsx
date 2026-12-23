import { act, cleanup, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { getSession, markSuspended, signOutLocally } from '../api/session.ts';
import { admin, empty, failure, fakeApi, json, moderator, user } from '../test/api.ts';
import { photo, photoIn, photoUrls } from '../test/photo.ts';
import { renderApp } from '../test/render.tsx';
import { STATISTICS, staffShell } from '../features/staff/testing.ts';

// C-WEB-SHELL (W-SYSTEM-05): sidebar, top bar, bell, account menu; the collapsed sidebar at
// 1024; the app bar and bottom nav under 1024; the guest variants.

const health = { 'GET /api/health': json({ status: 'ok', database: 'ok' }) };
const rooms = (...unread: number[]) => ({
  'GET /api/rooms/mine': json(
    unread.map((count, index) => ({
      id: `r-${index}`,
      kind: 'group',
      members: 3,
      name: `Room ${index}`,
      role: 'member',
      unread: count,
    })),
  ),
});

afterEach(() => signOutLocally());

describe('a guest', () => {
  test('gets the logo, the search, Coming soon, Log in and Create account; no sidebar', async () => {
    fakeApi(health);
    renderApp('/film/27205');

    const header = await screen.findByTestId('W-SYSTEM-05.header');
    expect(header).toBe(screen.getByRole('banner'));
    expect(within(header).getByTestId('W-SYSTEM-05.logo')).toHaveAttribute('href', '/');
    expect(
      within(header).getByRole('combobox', { name: 'Search films and people' }),
    ).toBeInTheDocument();
    expect(within(header).getByRole('link', { name: 'Coming soon' })).toHaveAttribute(
      'href',
      '/coming-soon',
    );
    expect(within(header).getByTestId('W-SYSTEM-05.log-in')).toHaveAttribute(
      'href',
      '/login?next=%2Ffilm%2F27205',
    );
    expect(within(header).getByTestId('W-SYSTEM-05.create-account')).toHaveAttribute(
      'href',
      '/register?next=%2Ffilm%2F27205',
    );
    expect(screen.queryByRole('navigation', { name: 'Main' })).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-NOTIF-01.bell')).not.toBeInTheDocument();
  });

  test('the landing page has no search in the top bar, and Log in has no next', async () => {
    fakeApi(health);
    renderApp('/');

    const header = await screen.findByRole('banner');
    expect(within(header).queryByRole('combobox')).not.toBeInTheDocument();
    expect(within(header).getByTestId('W-SYSTEM-05.log-in')).toHaveAttribute('href', '/login');
    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
  });

  test('on a phone: the logo and Log in, nothing that scrolls sideways', async () => {
    fakeApi(health);
    renderApp('/film/27205', { width: 360 });

    const header = await screen.findByRole('banner');
    expect(within(header).getByTestId('W-SYSTEM-05.logo')).toBeInTheDocument();
    expect(within(header).getByTestId('W-SYSTEM-05.log-in')).toBeInTheDocument();
    expect(screen.queryByTestId('C-BOTTOM-NAV')).not.toBeInTheDocument();
  });
});

describe('a guest on a phone or a tablet (RR-003)', () => {
  test('on a phone: Search and Coming soon are in the top bar', async () => {
    fakeApi(health);
    renderApp('/film/27205', { width: 360, touch: true });

    const header = await screen.findByRole('banner');
    expect(within(header).getByRole('link', { name: 'Search' })).toHaveAttribute('href', '/search');
    expect(within(header).getByRole('link', { name: 'Coming soon' })).toHaveAttribute(
      'href',
      '/coming-soon',
    );
  });

  test('on the landing page of a phone too', async () => {
    fakeApi(health);
    renderApp('/', { width: 390, touch: true });

    const header = await screen.findByRole('banner');
    expect(within(header).getByRole('link', { name: 'Search' })).toBeInTheDocument();
    expect(within(header).getByRole('link', { name: 'Coming soon' })).toBeInTheDocument();
  });

  test('on a tablet: Coming soon next to the search', async () => {
    fakeApi(health);
    renderApp('/film/27205', { width: 820, touch: true });

    const header = await screen.findByRole('banner');
    expect(within(header).getByRole('combobox', { name: 'Search films and people' })).toBeVisible();
    expect(within(header).getByRole('link', { name: 'Coming soon' })).toHaveAttribute(
      'href',
      '/coming-soon',
    );
  });
});

describe('a member at 1440', () => {
  // The sidebar's column is sticky, so it is a stacking context of its own: without a z-index the
  // page's own sticky parts (the settings navigation) paint over the account menu that opens from
  // its foot, and a click on "Log out" lands on the page instead (live run, visiting.feature).
  test('the sidebar column stacks above the page, so its menus open over it', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/settings/account', { as: user() });

    const sidebar = await screen.findByTestId('W-SYSTEM-05.sidebar');
    const column = sidebar.firstElementChild;
    expect(column).toHaveClass('sticky');
    expect(column).toHaveClass('z-30');
  });

  // Collapsed, the links (48 px) are 1 px wider than the column inside its border: with classic
  // scrollbars (Windows, the live run's Chrome) a sideways scrollbar showed under the links.
  test('the sidebar links scroll only up and down', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/settings/account', { as: user() });

    const nav = await screen.findByRole('navigation', { name: 'Main' });
    const scroller = nav.parentElement;
    expect(scroller).toHaveClass('overflow-y-auto');
    expect(scroller).toHaveClass('overflow-x-hidden');
  });

  test('gets the open sidebar: Home, Search, Rooms, Profile, and no Staff section', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/search', { as: user() });

    const nav = await screen.findByRole('navigation', { name: 'Main' });
    const links = within(nav).getAllByRole('link');
    expect(links.map((link) => link.getAttribute('href'))).toEqual([
      '/',
      '/search',
      '/rooms',
      '/u/ada',
    ]);
    expect(links.map((link) => link.textContent)).toEqual(['Home', 'Search', 'Rooms', 'Profile']);
    expect(within(nav).getByRole('link', { name: 'Search' })).toHaveAttribute(
      'aria-current',
      'page',
    );
    expect(screen.getByTestId('W-SYSTEM-05.sidebar')).toHaveAttribute('data-collapsed', 'false');
    expect(screen.queryByRole('navigation', { name: 'Staff' })).not.toBeInTheDocument();
  });

  test('Rooms shows the unread count of my rooms', async () => {
    fakeApi({ ...health, ...rooms(2, 0, 1) });
    renderApp('/', { as: user() });

    const nav = await screen.findByRole('navigation', { name: 'Main' });
    expect(await within(nav).findByRole('link', { name: 'Rooms, 3 unread' })).toHaveAttribute(
      'href',
      '/rooms',
    );
  });

  test('the top bar has the search with the / shortcut, the bell and the account menu', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: user() });

    const header = await screen.findByTestId('W-SYSTEM-05.header');
    const search = within(header).getByRole('combobox', { name: 'Search films and people' });
    expect(within(header).getByTestId('W-NOTIF-01.bell')).toBeInTheDocument();
    expect(within(header).getByTestId('W-SYSTEM-05.user-menu')).toHaveAccessibleName('@ada');

    await userEvent.keyboard('/');
    expect(search).toHaveFocus();
  });

  // #431 (FR-07.4): `Me` has no photo, so the version comes from my own lobby.
  test('the account menu shows my photo, also when my profile is private', async () => {
    const calls = fakeApi({
      ...health,
      ...rooms(),
      'GET /api/profiles/ada': json({ username: 'ada', photo_version: 'v1' }),
      'GET /api/profiles/ada/photo?v=v1': photo,
    });
    photoUrls();
    renderApp('/search', { as: user() });

    const menu = await screen.findByTestId('W-SYSTEM-05.user-menu');
    await waitFor(() => expect(photoIn(menu)).toHaveAttribute('src', 'blob:photo'));
    const [{ init }] = calls.calls('GET /api/profiles/ada/photo?v=v1');
    expect(new Headers(init.headers).get('Authorization')).toBe('Bearer t');
  });

  test('without a photo, or when my lobby cannot be read, the account menu shows my initial', async () => {
    for (const lobby of [
      json({ username: 'ada', photo_version: null }),
      failure(500, 'internal'),
    ]) {
      const calls = fakeApi({ ...health, ...rooms(), 'GET /api/profiles/ada': lobby });
      renderApp('/search', { as: user() });

      const menu = await screen.findByTestId('W-SYSTEM-05.user-menu');
      await waitFor(() => expect(calls.count('GET /api/profiles/ada')).toBe(1));
      expect(photoIn(menu)).toBeNull();
      expect(menu).toHaveTextContent('A');
      cleanup();
    }
  });

  test('a guest asks for no photo', async () => {
    const calls = fakeApi(health);
    renderApp('/film/27205');

    await screen.findByTestId('W-SYSTEM-05.header');
    expect(calls.keys().filter((key) => key.includes('/api/profiles/'))).toEqual([]);
  });

  test('/ typed in a text field is just a slash', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: user() });
    const header = await screen.findByRole('banner');
    const search = within(header).getByRole('combobox');

    search.focus();
    await userEvent.keyboard('a/b');
    expect(search).toHaveValue('a/b');
  });

  test('a search goes to the search page with the words', async () => {
    fakeApi({ ...health, ...rooms() });
    const router = renderApp('/', { as: user() });
    const search = within(await screen.findByRole('banner')).getByRole('combobox');

    await userEvent.type(search, 'past lives{Enter}');

    expect(router.state.location.pathname).toBe('/search');
    expect(router.state.location.search).toBe('?q=past+lives');
  });

  test('the account menu: My cinema, Settings, Log out; Escape closes it', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: user() });
    const menuButton = await screen.findByTestId('W-SYSTEM-05.user-menu');

    await userEvent.click(menuButton);

    expect(menuButton).toHaveAttribute('aria-expanded', 'true');
    expect(screen.getByTestId('W-SYSTEM-05.my-cinema')).toHaveAttribute('href', '/u/ada');
    expect(screen.getByTestId('W-SYSTEM-05.settings')).toHaveAttribute('href', '/settings/account');
    expect(screen.getByTestId('W-SYSTEM-05.log-out')).toHaveTextContent('Log out');
    expect(screen.queryByTestId('W-SYSTEM-05.admin')).not.toBeInTheDocument();

    await userEvent.keyboard('{Escape}');
    expect(screen.queryByTestId('W-SYSTEM-05.settings')).not.toBeInTheDocument();
    expect(menuButton).toHaveAttribute('aria-expanded', 'false');
    expect(menuButton).toHaveFocus();
  });

  test('Log out ends the session and shows the landing page', async () => {
    const server = fakeApi({ ...health, ...rooms(), 'POST /api/auth/logout': empty(204) });
    // A page with the top bar (Home): the account menu is in it.
    const router = renderApp('/', { as: user() });
    await userEvent.click(await screen.findByTestId('W-SYSTEM-05.user-menu'));

    await userEvent.click(screen.getByTestId('W-SYSTEM-05.log-out'));

    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
    expect(server.count('POST /api/auth/logout')).toBe(1);
    expect(getSession()).toEqual({ status: 'anonymous' });
    expect(router.state.location.pathname).toBe('/');
  });

  test('a page without a top bar keeps the bell and the account at the sidebar foot', async () => {
    const server = fakeApi({ ...health, ...rooms(), 'POST /api/auth/logout': empty(204) });
    renderApp('/rooms', { as: user() });

    const sidebar = await screen.findByTestId('W-SYSTEM-05.sidebar');
    expect(screen.queryByTestId('W-SYSTEM-05.header')).not.toBeInTheDocument();
    expect(within(sidebar).getByTestId('W-NOTIF-01.bell')).toBeInTheDocument();
    await userEvent.click(within(sidebar).getByTestId('W-SYSTEM-05.user-menu'));
    await userEvent.click(screen.getByTestId('W-SYSTEM-05.log-out'));

    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
    expect(server.count('POST /api/auth/logout')).toBe(1);
  });

  test('a page with the top bar has no second bell in the sidebar', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: user() });

    const sidebar = await screen.findByTestId('W-SYSTEM-05.sidebar');
    expect(within(sidebar).queryByTestId('W-NOTIF-01.bell')).not.toBeInTheDocument();
    expect(screen.getAllByTestId('W-NOTIF-01.bell')).toHaveLength(1);
  });

  test('the rooms page runs to the edges at 1600 (no 1440 cap)', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/rooms', { as: user(), width: 1600 });

    await screen.findByTestId('W-CHAT-07');
    expect(screen.getByTestId('W-SYSTEM-05.content').className).not.toContain('max-w-360');
  });

  test('a skip link leads to the content', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: user() });

    const skip = await screen.findByTestId('W-SYSTEM-05.skip-to-content');
    expect(skip).toHaveAttribute('href', '#content');
    expect(screen.getByTestId('W-SYSTEM-05.content')).toHaveAttribute('id', 'content');
  });
});

describe('staff', () => {
  test('a Moderator gets the Staff section with Moderation only', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: moderator() });

    const staff = await screen.findByRole('navigation', { name: 'Staff' });
    expect(
      within(staff)
        .getAllByRole('link')
        .map((link) => link.textContent),
    ).toEqual(['Moderation']);
    expect(within(staff).getByRole('link', { name: /Moderation/ })).toHaveAttribute(
      'href',
      '/moderation',
    );
  });

  test('an Admin gets Admin and Moderation, opening in a new tab', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: admin() });

    const staff = await screen.findByRole('navigation', { name: 'Staff' });
    const links = within(staff).getAllByRole('link');
    expect(links.map((link) => link.getAttribute('href'))).toEqual(['/admin', '/moderation']);
    for (const link of links) {
      expect(link).toHaveAttribute('target', '_blank');
      expect(link).toHaveAttribute('rel', 'noopener');
    }
  });

  test('in the admin area its pages are listed under Admin, before Moderation', async () => {
    fakeApi({
      ...health,
      ...rooms(),
      ...staffShell(),
      'GET /api/admin/statistics': json(STATISTICS),
    });
    renderApp('/admin', { as: admin() });

    const staff = await screen.findByRole('navigation', { name: 'Staff' });
    const names = within(staff)
      .getAllByRole('link')
      .map((link) => link.textContent);
    expect(names.slice(0, 2)).toEqual(['Admin', 'Statistics']);
    expect(names.at(-1)).toBe('Moderation');
  });

  // RR-073: the staff frames draw a 256 px sidebar ("Verification requests (4)" in full); the
  // member shell keeps its 232 px (W-SYSTEM-05.desktop-shell-home).
  test('the staff area has the wider sidebar; member pages keep theirs', async () => {
    fakeApi({
      ...health,
      ...rooms(),
      ...staffShell(),
      'GET /api/admin/statistics': json(STATISTICS),
    });
    renderApp('/admin', { as: admin(), width: 1440 });

    const sidebar = await screen.findByTestId('W-SYSTEM-05.sidebar');
    expect(sidebar).toHaveClass('w-64');
    expect(sidebar).not.toHaveClass('w-58');
  });

  // WST-047, 048, 049, 058: the foot says who works here, only the page's own entry is current,
  // and the dialogs and toasts (drawn on the body) learn the area from the root element.
  test('the staff area says who works here and marks only the page itself', async () => {
    fakeApi({
      ...health,
      ...rooms(),
      ...staffShell(),
      'GET /api/admin/statistics': json(STATISTICS),
    });
    renderApp('/admin', { as: admin(), width: 1440 });

    const card = await screen.findByTestId('W-SYSTEM-05.user-menu');
    expect(card).toHaveTextContent(new RegExp(`${admin().username}.*admin`));
    const staff = screen.getByRole('navigation', { name: 'Staff' });
    const current = within(staff)
      .getAllByRole('link')
      .filter((link) => link.getAttribute('aria-current') === 'page');
    expect(current.map((link) => link.textContent)).toEqual(['Statistics']);
    expect(document.documentElement).toHaveAttribute('data-area', 'staff');
  });

  test('an Admin finds Admin in the account menu too', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/search', { as: admin() });

    await userEvent.click(await screen.findByTestId('W-SYSTEM-05.user-menu'));

    expect(screen.getByTestId('W-SYSTEM-05.admin')).toHaveAttribute('href', '/admin');
  });
});

describe('narrower screens', () => {
  test('at 1024 the sidebar is collapsed to icons that keep their names', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: user(), width: 1024 });

    const sidebar = await screen.findByTestId('W-SYSTEM-05.sidebar');
    expect(sidebar).toHaveAttribute('data-collapsed', 'true');
    const nav = within(sidebar).getByRole('navigation', { name: 'Main' });
    expect(within(nav).getByRole('link', { name: 'Home' })).toHaveAttribute('title', 'Home');
  });

  test.each([360, 390, 820])(
    'at %i px: the app bar with the bell and the menu button, and the bottom nav',
    async (width) => {
      fakeApi({ ...health, ...rooms(4) });
      renderApp('/', { as: user(), width });

      const header = await screen.findByTestId('W-SYSTEM-05.header');
      expect(within(header).getByTestId('W-NOTIF-01.bell')).toBeInTheDocument();
      expect(within(header).getByTestId('W-SYSTEM-05.user-menu')).toBeInTheDocument();
      expect(screen.queryByTestId('W-SYSTEM-05.sidebar')).not.toBeInTheDocument();

      const bottom = screen.getByTestId('C-BOTTOM-NAV');
      expect(within(bottom).getByTestId('C-BOTTOM-NAV.home')).toHaveAttribute('href', '/');
      expect(within(bottom).getByTestId('C-BOTTOM-NAV.search')).toHaveAttribute('href', '/search');
      expect(await within(bottom).findByRole('link', { name: 'Rooms, 4 unread' })).toBe(
        within(bottom).getByTestId('C-BOTTOM-NAV.rooms'),
      );
      expect(within(bottom).getByTestId('C-BOTTOM-NAV.profile')).toHaveAttribute('href', '/u/ada');
    },
  );

  test('on a phone the menu button opens the account menu', async () => {
    fakeApi({ ...health, ...rooms() });
    renderApp('/', { as: moderator(), width: 360 });

    await userEvent.click(await screen.findByTestId('W-SYSTEM-05.user-menu'));

    expect(screen.getByTestId('W-SYSTEM-05.log-out')).toBeInTheDocument();
    expect(screen.getByRole('menuitem', { name: 'Moderation' })).toHaveAttribute(
      'href',
      '/moderation',
    );
  });
});

describe('shell options', () => {
  // Settings keeps its app bar below 1024 px since RR-032; the person page draws its own
  // header there, and Settings has none from 1024 px.
  test.each([
    ['/person/525', 390],
    ['/person/525', 820],
    ['/settings/region', 1440],
  ] as const)('%s has no top bar at %i px; the bottom nav stays', async (path, width) => {
    fakeApi({
      ...health,
      ...rooms(),
      'GET /api/users/me/privacy': json({}),
      // The person page's error state is enough: only the shell is looked at.
      'GET /api/people/525': failure(500, 'internal'),
    });
    renderApp(path, { as: user(), width });

    expect(
      await screen.findByTestId(path === '/person/525' ? 'W-PERSON-01' : 'W-SETTINGS-01'),
    ).toBeInTheDocument();
    expect(screen.queryByTestId('W-SYSTEM-05.header')).not.toBeInTheDocument();
    if (width < 1024) expect(screen.getByTestId('C-BOTTOM-NAV')).toBeInTheDocument();
  });

  test('a guest keeps the guest top bar (Log in) on such a page', async () => {
    fakeApi({ ...health, 'GET /api/people/525': json({}) });
    renderApp('/person/525', { width: 390 });

    expect(await screen.findByTestId('W-SYSTEM-05.log-in')).toBeInTheDocument();
  });
});

// WID-032: nothing was marked on these pages.
test.each([
  ['/film/27205', 'Search', 1440],
  ['/film/27205', 'Search', 390],
  ['/movie-nights/n-1', 'Rooms', 1440],
  ['/lists/new', 'Profile', 390],
])('on %s the current entry is %s at %i px', async (path, name, width) => {
  fakeApi({ ...health, ...rooms() });
  renderApp(path, { as: user(), width });

  const nav = await screen.findByRole('navigation', { name: 'Main' });
  const marked = within(nav)
    .getAllByRole('link')
    .filter((link) => link.getAttribute('aria-current') === 'page');
  expect(marked.map((link) => link.getAttribute('aria-label') ?? link.textContent)).toEqual([
    expect.stringContaining(name),
  ]);
});

describe('session states', () => {
  test('a suspended account replaces the whole app, shell included', async () => {
    fakeApi(health);
    renderApp('/rooms');
    act(() => markSuspended());

    expect(await screen.findByTestId('W-AUTH-09')).toBeInTheDocument();
    expect(screen.queryByRole('banner')).not.toBeInTheDocument();
    // Identity's W-AUTH-09 screen, with its page title.
    expect(document.title).toBe('Account suspended · Solaris');
  });

  test('while the startup refresh is rate limited, the shell says it is reconnecting', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    try {
      fakeApi({
        ...health,
        'POST /api/auth/refresh': json({ error: { code: 'rate_limited', message: 'x' } }, 429, {
          'Retry-After': '30',
        }),
      });
      const { startSession } = await import('../api/session.ts');
      renderApp('/');
      await act(() => startSession());

      expect(await screen.findByTestId('W-SYSTEM-05.reconnecting')).toHaveTextContent(
        'Reconnecting…',
      );
      expect(getSession().status).toBe('unknown');
    } finally {
      vi.useRealTimers();
    }
  });
});
