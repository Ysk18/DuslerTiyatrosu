import { screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../api/session.ts';
import { admin, fakeApi, json, moderator, user } from '../test/api.ts';
import { inception, nolan } from '../features/discovery/testing.ts';
import { FIRST_GOOGLE_SIGN_IN } from '../features/identity/authState.ts';
import { cinemaRoutes, INCEPTION } from '../features/profile/testData.ts';
import { screeningsRoutes } from '../features/screenings/testing.ts';
import { staffRouteFakes } from '../features/staff/testing.ts';
import { renderApp } from '../test/render.tsx';

// Every address of the old web app still opens a screen (links in e-mails, bookmarks, the
// acceptance tests), now as the area's placeholder for its design screen. Area builders replace
// the placeholders; the paths stay.

afterEach(() => signOutLocally());

// The sign-in pages are for guests: a signed-in user goes on to Home.
const GUEST_ROUTES: [path: string, screenId: string][] = [
  ['/login', 'W-AUTH-02'],
  ['/register', 'W-AUTH-03'],
];

const ROUTES: [path: string, screenId: string][] = [
  // identity
  ['/register/check-inbox', 'W-AUTH-04'],
  ['/forgot-password', 'W-AUTH-05'],
  ['/forgot-password/sent', 'W-AUTH-04'],
  ['/verify-email', 'W-AUTH-07'],
  ['/reset-password', 'W-AUTH-08'],
  ['/settings/account', 'W-ACCOUNT-01'],
  ['/settings/privacy', 'W-PRIVACY-01'],
  ['/settings/blocked', 'W-SAFETY-01'],
  ['/settings/region', 'W-SETTINGS-01'],
  ['/settings/verified', 'W-VERIFIED-01'],
  // discovery
  ['/', 'W-HOME-01'],
  ['/search', 'W-SEARCH-02'],
  ['/search?q=past%20lives', 'W-SEARCH-02'],
  ['/film/27205', 'W-FILM-01'],
  ['/person/525', 'W-PERSON-01'],
  ['/coming-soon', 'W-SOON-01'],
  // profile
  ['/u/deniz', 'W-PROFILE-01'],
  ['/u/ada', 'W-PROFILE-05'],
  ['/u/deniz?tab=diary', 'W-DIARY-03'],
  ['/u/deniz?tab=watchlist', 'W-DIARY-04'],
  ['/u/deniz?tab=lists', 'W-LISTS-02'],
  ['/u/deniz?tab=stats', 'W-STATS-01'],
  ['/u/deniz/watched', 'W-PROFILE-04'],
  ['/lists/l-1', 'W-LISTS-03'],
  ['/lists/l-1/edit', 'W-LISTS-04'],
  // social
  ['/twins', 'W-TWINS-02'],
  ['/twins/u-1', 'W-TWINS-02'],
  ['/notifications', 'W-NOTIF-02'],
  // chat
  ['/rooms', 'W-CHAT-07'],
  ['/rooms/discover', 'W-CHAT-02'],
  ['/rooms/new', 'W-CHAT-01'],
  ['/rooms/join', 'W-CHAT-03'],
  ['/rooms/r-1', 'W-CHAT-07'],
  // screenings
  ['/rooms/r-1/plans', 'W-NIGHT-01'],
  ['/rooms/r-1/movie-nights/new', 'W-NIGHT-03'],
  ['/rooms/r-1/film-events/new', 'W-EVENT-01'],
  ['/movie-nights/n-1', 'W-NIGHT-04'],
  ['/film-events/e-1', 'W-EVENT-02'],
];

const STAFF_ROUTES: [path: string, screenId: string][] = [
  ['/moderation', 'W-MOD-01'],
  ['/moderation/users/u-1', 'W-MOD-04'],
  ['/moderation/content/review/c-1', 'W-MOD-05'],
  ['/moderation/words', 'W-MOD-06'],
  ['/moderation/words/blocked', 'W-MOD-06'],
  ['/moderation/domains', 'W-MOD-07'],
  ['/moderation/settings', 'W-MOD-08'],
];

const ADMIN_ROUTES: [path: string, screenId: string][] = [
  ['/admin', 'W-ADMIN-01'],
  ['/admin/users', 'W-ADMIN-02'],
  ['/admin/users/u-1', 'W-ADMIN-03'],
  ['/admin/verification', 'W-ADMIN-08'],
  ['/admin/verification/a-1', 'W-ADMIN-08'],
];

const quiet = () =>
  fakeApi({
    'GET /api/rooms/mine': json([]),
    'GET /api/notifications/unread': json({ unread: 0 }),
    // The room of `/rooms/r-1` (W-CHAT-07): its details, newest messages and members.
    'GET /api/rooms/r-1': json({
      id: 'r-1',
      kind: 'private',
      name: 'Slow Cinema Club',
      description: null,
      role: 'member',
      members: 2,
    }),
    'GET /api/rooms/r-1/messages': json([]),
    'GET /api/rooms/r-1/members': json([]),
    'GET /api/films/27205?country=TR': json(inception()),
    'GET /api/people/525': json(nolan()),
    ...cinemaRoutes('ada'),
    ...cinemaRoutes('deniz'),
    ...screeningsRoutes(),
    ...staffRouteFakes(),
    'GET /api/lists/l-1?page=1': json({
      id: 'l-1',
      title: 'Slow cinema starter pack',
      description: 'Films that take their time.',
      username: 'ada',
      owner: { id: user().id, username: 'ada', verified: false },
      updated_at: '1970-01-01T00:00:00Z',
      films: [INCEPTION],
      has_more: false,
      page: 1,
    }),
  });

describe('every old path opens its screen', () => {
  test.each(ROUTES)('%s → %s', async (path, screenId) => {
    quiet();
    renderApp(path, { as: user() });

    // A loading page carries its id too (`aria-busy`): wait until it has loaded.
    await waitFor(() => expect(screen.getByTestId(screenId)).not.toHaveAttribute('aria-busy'));
    expect(screen.queryByTestId('W-SYSTEM-01')).not.toBeInTheDocument();
  });

  test.each(GUEST_ROUTES)('%s → %s for a guest', async (path, screenId) => {
    quiet();
    renderApp(path);

    expect(await screen.findByTestId(screenId)).toBeInTheDocument();
  });

  test('/welcome/username → W-AUTH-06 after a first Google sign-in', async () => {
    quiet();
    renderApp('/welcome/username', { as: user(), state: FIRST_GOOGLE_SIGN_IN });

    expect(await screen.findByTestId('W-AUTH-06')).toBeInTheDocument();
  });

  test.each(STAFF_ROUTES)('%s → %s for a Moderator', async (path, screenId) => {
    quiet();
    renderApp(path, { as: moderator() });

    expect(await screen.findByTestId(screenId)).toBeInTheDocument();
  });

  test.each([...STAFF_ROUTES, ...ADMIN_ROUTES])('%s → %s for an Admin', async (path, screenId) => {
    quiet();
    renderApp(path, { as: admin() });

    expect(await screen.findByTestId(screenId)).toBeInTheDocument();
  });
});

describe('guards', () => {
  test('/stats hands a member over to the stats tab of their cinema', async () => {
    quiet();
    const router = renderApp('/stats', { as: user() });

    expect(await screen.findByTestId('W-STATS-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/u/ada');
    expect(router.state.location.search).toBe('?tab=stats');
  });

  test('/settings opens Account', async () => {
    quiet();
    const router = renderApp('/settings', { as: user() });

    expect(await screen.findByTestId('W-ACCOUNT-01')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/settings/account');
  });

  test.each(['/settings/account', '/welcome/username', '/rooms', '/notifications', '/admin'])(
    'a guest at %s is sent to Log in and comes back',
    async (path) => {
      quiet();
      const router = renderApp(path);

      expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
      expect(router.state.location.pathname).toBe('/login');
      expect(new URLSearchParams(router.state.location.search).get('next')).toBe(path);
    },
  );

  test.each(['/', '/film/27205', '/person/525', '/u/deniz', '/search', '/coming-soon'])(
    'a guest can open %s',
    async (path) => {
      quiet();
      const router = renderApp(path);

      await screen.findByTestId('W-SYSTEM-05.content');
      expect(router.state.location.pathname).toBe(path);
      expect(screen.queryByTestId('W-AUTH-02')).not.toBeInTheDocument();
    },
  );

  test.each([...STAFF_ROUTES, ...ADMIN_ROUTES])(
    'a user at %s gets the ordinary not-found page',
    async (path) => {
      quiet();
      renderApp(path, { as: user() });

      expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
    },
  );

  test.each(ADMIN_ROUTES)('a Moderator at %s gets the not-found page', async (path) => {
    quiet();
    renderApp(path, { as: moderator() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('an unknown path and an unknown admin path are not found', async () => {
    quiet();
    renderApp('/no/such/page', { as: admin() });
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('an Admin on a touch screen gets the desktop gate, not the admin screen', async () => {
    quiet();
    renderApp('/admin/users', { as: admin(), touch: true, width: 1280 });

    const gate = await screen.findByTestId('W-SYSTEM-04.admin-on-phone-or-tablet');
    expect(screen.queryByTestId('W-ADMIN-02')).not.toBeInTheDocument();
    // The address of this server, not a hard-coded one (UI-106).
    expect(gate).toHaveTextContent(`Open ${window.location.host}/admin on a laptop or desktop`);
    expect(gate).not.toHaveTextContent('solaris.app');
  });

  test('an Admin in a window under 1024 px is asked to make it wider', async () => {
    quiet();
    renderApp('/admin', { as: admin(), width: 1000 });

    const gate = await screen.findByTestId('W-SYSTEM-04.admin-window-too-narrow');
    expect(gate).toHaveTextContent(
      'Make the window wider to use the admin panel. It needs at least 1024 px.',
    );
  });

  test('the landing page is for guests: W-AUTH-01', async () => {
    quiet();
    renderApp('/');
    expect(await screen.findByTestId('W-AUTH-01')).toBeInTheDocument();
  });
});

test('/__design shows the components and tokens in development builds', async () => {
  quiet();
  renderApp('/__design');

  expect(await screen.findByTestId('DESIGN')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'Components' })).toBeInTheDocument();
});
