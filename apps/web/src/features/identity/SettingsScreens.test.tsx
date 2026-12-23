import type { Schemas } from '@solaris/api-types';
import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, FakeChannel, failure, fakeApi, json, user } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';

afterEach(() => signOutLocally());

type Privacy = Schemas['PrivacySettings'];
const privacy = (overrides: Partial<Privacy> = {}): Privacy => ({
  profile: 'public',
  diary: 'public',
  reviews: 'public',
  lists: 'public',
  watchlist: 'private',
  stats: 'matches_only',
  use_ratings_for_twins: true,
  ...overrides,
});

const blocked = (n: number) => ({
  id: `0190e6c0-0000-7000-8000-00000000010${n}`,
  username: `blocked_${n}`,
  blocked_at: '2026-11-03T10:00:00Z',
});

describe('Settings · signed out and phones', () => {
  test.each(['/settings/privacy', '/settings/blocked', '/settings/region'])(
    'a guest at %s is sent to Log in',
    async (path) => {
      const router = renderApp(path);

      expect(await screen.findByTestId('W-AUTH-02')).toBeInTheDocument();
      expect(new URLSearchParams(router.state.location.search).get('next')).toBe(path);
    },
  );

  test('on a phone /settings is the list of sections with Log out', async () => {
    fakeApi({});
    const router = renderApp('/settings', { as: user(), width: 360 });

    const list = await screen.findByTestId('W-SETTINGS-NAV');
    expect(router.state.location.pathname).toBe('/settings');
    expect(within(list).getByRole('link', { name: 'Privacy' })).toHaveAttribute(
      'href',
      '/settings/privacy',
    );
    expect(within(list).getByTestId('W-SETTINGS-NAV.log-out')).toBeInTheDocument();
  });

  // RR-032: below 1024 px Settings keeps the app bar (bell, account), the list has a way
  // back, and Profile is the current tab, since Settings sits under Profile.
  test('on a phone the settings list keeps the app bar, a way back and Profile as current', async () => {
    fakeApi({ 'GET /api/notifications/unread': json({ unread: 0 }) });
    renderApp('/settings', { as: user(), width: 390, touch: true });

    const list = await screen.findByTestId('W-SETTINGS-NAV');
    expect(screen.getByTestId('W-SYSTEM-05.header')).toBeInTheDocument();
    expect(within(list).getByRole('link', { name: 'Back' })).toHaveAttribute('href', '/u/ada');
    expect(screen.getByRole('link', { name: 'Profile' })).toHaveAttribute('aria-current', 'page');
  });

  test('on a tablet a settings section keeps the app bar', async () => {
    fakeApi({
      'GET /api/notifications/unread': json({ unread: 0 }),
      'GET /api/users/me/blocks?page=1': json({ items: [], page: 1, has_more: false }),
    });
    renderApp('/settings/blocked', { as: user(), width: 820, touch: true });

    expect(await screen.findByTestId('W-SAFETY-01')).toBeInTheDocument();
    expect(screen.getByTestId('W-SYSTEM-05.header')).toBeInTheDocument();
  });

  test('logged out in another tab: the page goes to Log in, which says why', async () => {
    fakeApi({ 'GET /api/users/me/blocks?page=1': json({ items: [], page: 1, has_more: false }) });
    const router = renderApp('/settings/blocked', { as: user() });
    expect(await screen.findByTestId('W-SAFETY-01')).toBeInTheDocument();

    new FakeChannel('solaris-session').postMessage({ type: 'logged-out' });

    expect(await screen.findByTestId('W-AUTH-02.banner')).toHaveTextContent(
      'You were logged out in another tab.',
    );
    expect(router.state.location.pathname).toBe('/login');
  });
});

describe('W-PRIVACY-01 · Privacy', () => {
  test('a section that failed offline loads again when the browser is back online (RR-036)', async () => {
    fakeApi({
      'GET /api/users/me/privacy': [
        () => {
          throw new TypeError('Failed to fetch');
        },
        json(privacy()),
      ],
    });
    renderApp('/settings/privacy', { as: user() });
    expect(await screen.findByText(/Couldn.t load this/)).toBeInTheDocument();
    window.dispatchEvent(new Event('online'));
    expect(await screen.findByTestId('W-PRIVACY-01.profile')).toBeInTheDocument();
  });

  test('what each level means is on phones too, under the sections (RR-033)', async () => {
    fakeApi({ 'GET /api/users/me/privacy': json(privacy()) });
    renderApp('/settings/privacy', { as: user(), width: 390 });
    await screen.findByTestId('W-PRIVACY-01.profile');
    const heading = screen.getByRole('heading', { name: 'What each level means' });
    expect(heading.closest('.hidden')).toBeNull();
  });

  test('shows each level, and a change saves only that field', async () => {
    const server = fakeApi({
      'GET /api/users/me/privacy': json(privacy()),
      'PATCH /api/users/me/privacy': json(privacy({ profile: 'private' })),
    });
    renderApp('/settings/privacy', { as: user() });

    const profile = await screen.findByTestId('W-PRIVACY-01.profile');
    expect(within(profile).getByRole('radio', { name: 'Public' })).toBeChecked();
    expect(
      within(screen.getByTestId('W-PRIVACY-01.stats')).getByRole('radio', {
        name: 'Matches only',
      }),
    ).toBeChecked();
    await userEvent.click(screen.getByTestId('W-PRIVACY-01.profile.private'));

    expect(await screen.findByTestId('W-PRIVACY-01.toast')).toHaveTextContent(
      'Privacy settings saved',
    );
    expect(server.bodies('PATCH /api/users/me/privacy')).toEqual([{ profile: 'private' }]);
    expect(screen.getByText('Only you can see your cinema. Everyone else gets "not found".'));
    // Every looser section is limited by the private profile, and says so (UI-128); the
    // private watchlist is not.
    expect(screen.getAllByText('Limited by profile: Private')).toHaveLength(4);
  });

  test('a failed save keeps the previous level and offers Try again', async () => {
    const server = fakeApi({
      'GET /api/users/me/privacy': json(privacy()),
      'PATCH /api/users/me/privacy': [
        failure(500, 'internal'),
        json(privacy({ diary: 'private' })),
      ],
    });
    renderApp('/settings/privacy', { as: user() });

    await userEvent.click(await screen.findByTestId('W-PRIVACY-01.diary.private'));

    const toast = await screen.findByTestId('W-PRIVACY-01.toast');
    expect(toast).toHaveTextContent("Couldn't save. Your previous levels are kept.");
    expect(
      within(screen.getByTestId('W-PRIVACY-01.diary')).getByRole('radio', { name: 'Public' }),
    ).toBeChecked();
    await userEvent.click(within(toast).getByRole('button', { name: 'Try again' }));

    await vi.waitFor(() =>
      expect(
        within(screen.getByTestId('W-PRIVACY-01.diary')).getByRole('radio', { name: 'Private' }),
      ).toBeChecked(),
    );
    expect(server.count('PATCH /api/users/me/privacy')).toBe(2);
  });

  test('while a rate limit runs the wait is said and no choice looks saved (WID-016)', async () => {
    const server = fakeApi({
      'GET /api/users/me/privacy': json(privacy()),
      'PATCH /api/users/me/privacy': failure(429, 'rate_limited', 'x', { 'Retry-After': '40' }),
    });
    renderApp('/settings/privacy', { as: user() });

    await userEvent.click(await screen.findByTestId('W-PRIVACY-01.reviews.private'));

    const toast = await screen.findByTestId('W-PRIVACY-01.toast');
    expect(toast).toHaveTextContent(
      "Couldn't save. Your previous levels are kept. Try again in 40 seconds.",
    );
    expect(within(toast).queryByRole('button', { name: 'Try again' })).not.toBeInTheDocument();
    expect(screen.getByTestId('W-PRIVACY-01.limited')).toHaveTextContent('Too many attempts');
    const lists = screen.getByTestId('W-PRIVACY-01.lists');
    expect(lists).toHaveAttribute('aria-disabled', 'true');
    expect(screen.getByTestId('W-PRIVACY-01.use-ratings-for-twins')).toHaveAttribute(
      'aria-disabled',
      'true',
    );

    await userEvent.click(screen.getByTestId('W-PRIVACY-01.lists.private'));

    expect(within(lists).getByRole('radio', { name: 'Public' })).toBeChecked();
    expect(server.count('PATCH /api/users/me/privacy')).toBe(1);
  });

  test('the choices work again when the wait is over (WID-016)', async () => {
    const server = fakeApi({
      'GET /api/users/me/privacy': json(privacy()),
      'PATCH /api/users/me/privacy': [
        failure(429, 'rate_limited', 'x', { 'Retry-After': '1' }),
        json(privacy({ lists: 'private' })),
      ],
    });
    renderApp('/settings/privacy', { as: user() });
    await userEvent.click(await screen.findByTestId('W-PRIVACY-01.lists.private'));
    await screen.findByTestId('W-PRIVACY-01.limited');

    await vi.waitFor(
      () => expect(screen.queryByTestId('W-PRIVACY-01.limited')).not.toBeInTheDocument(),
      { timeout: 3000 },
    );
    await userEvent.click(screen.getByTestId('W-PRIVACY-01.lists.private'));

    await vi.waitFor(() => expect(server.count('PATCH /api/users/me/privacy')).toBe(2));
  });

  test('the film-twins switch saves and explains what off means', async () => {
    const server = fakeApi({
      'GET /api/users/me/privacy': json(privacy()),
      'PATCH /api/users/me/privacy': json(privacy({ use_ratings_for_twins: false })),
    });
    renderApp('/settings/privacy', { as: user() });

    const toggle = await screen.findByTestId('W-PRIVACY-01.use-ratings-for-twins');
    expect(toggle).toHaveAttribute('aria-checked', 'true');
    await userEvent.click(toggle);

    await vi.waitFor(() => expect(toggle).toHaveAttribute('aria-checked', 'false'));
    expect(server.bodies('PATCH /api/users/me/privacy')).toEqual([
      { use_ratings_for_twins: false },
    ]);
    expect(screen.getByText(/You won't appear in other people's film twins/)).toBeInTheDocument();
    // Who sees the ratings does not depend on the switch: it follows the Diary (UI-187).
    expect(screen.getByTestId('W-PRIVACY-01.ratings.explain')).toHaveTextContent(
      'Your ratings follow your Diary: everyone can see them, even without logging in.',
    );
  });

  test('the switch does not claim nobody sees my ratings (UI-187)', async () => {
    fakeApi({ 'GET /api/users/me/privacy': json(privacy()) });
    renderApp('/settings/privacy', { as: user() });

    const toggle = await screen.findByTestId('W-PRIVACY-01.use-ratings-for-twins');
    expect(toggle).toHaveAccessibleDescription(
      'Your ratings help find your film twins. Who can see them follows your Diary.',
    );
    expect(screen.queryByText(/nobody else can see/i)).not.toBeInTheDocument();
  });

  test.each([
    ['public', 'public', 'everyone can see them, even without logging in'],
    ['public', 'matches_only', 'only your film twins can see them'],
    ['public', 'private', 'only you can see them'],
    // The profile's limit comes first: a public Diary in a matches-only cinema.
    ['matches_only', 'public', 'only your film twins can see them'],
    ['private', 'public', 'only you can see them'],
  ] as const)(
    'who sees my ratings follows the Diary after the profile limit (UI-187): profile %s, diary %s',
    async (profile, diary, who) => {
      fakeApi({ 'GET /api/users/me/privacy': json(privacy({ profile, diary })) });
      renderApp('/settings/privacy', { as: user() });

      expect(await screen.findByTestId('W-PRIVACY-01.ratings.explain')).toHaveTextContent(
        `Your ratings follow your Diary: ${who}.`,
      );
    },
  );

  test('the visitor preview says a matches-only cinema is "not found"', async () => {
    fakeApi({ 'GET /api/users/me/privacy': json(privacy({ profile: 'matches_only' })) });
    renderApp('/settings/privacy', { as: user() });

    await userEvent.click(await screen.findByTestId('W-PRIVACY-01.preview-visitor'));

    expect(screen.getByTestId('W-PRIVACY-01.preview.sentence')).toHaveTextContent(
      'A visitor gets "not found"',
    );
  });

  test('the preview shows what the server says a viewer sees (BG-ID-06)', async () => {
    const server = fakeApi({
      'GET /api/users/me/privacy': json(privacy()),
      'GET /api/users/me/privacy/preview?viewer=match': json({
        viewer: 'match',
        profile: true,
        diary: true,
        reviews: false,
        lists: true,
        watchlist: false,
        stats: true,
      }),
    });
    renderApp('/settings/privacy', { as: user() });

    await userEvent.click(await screen.findByTestId('W-PRIVACY-01.preview-match'));

    const dialog = screen.getByTestId('W-PRIVACY-01.preview');
    await vi.waitFor(() =>
      expect(within(dialog).getByText('Reviews').parentElement).toHaveTextContent('Hidden'),
    );
    expect(within(dialog).getByText('Watchlist').parentElement).toHaveTextContent('Hidden');
    expect(within(dialog).getByText('Lists').parentElement).toHaveTextContent('Shown');
    expect(server.count('GET /api/users/me/privacy/preview?viewer=match')).toBe(1);
  });

  test('a server preview with the cinema hidden says "not found"', async () => {
    fakeApi({
      'GET /api/users/me/privacy': json(privacy()),
      'GET /api/users/me/privacy/preview?viewer=visitor': json({
        viewer: 'visitor',
        profile: false,
        diary: false,
        reviews: false,
        lists: false,
        watchlist: false,
        stats: false,
      }),
    });
    renderApp('/settings/privacy', { as: user() });

    await userEvent.click(await screen.findByTestId('W-PRIVACY-01.preview-visitor'));

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-PRIVACY-01.preview.sentence')).toHaveTextContent(
        'A visitor gets "not found"',
      ),
    );
  });

  test('a load error offers Try again', async () => {
    fakeApi({
      'GET /api/users/me/privacy': [failure(503, 'unknown'), json(privacy())],
    });
    renderApp('/settings/privacy', { as: user() });

    await userEvent.click(await screen.findByRole('button', { name: 'Try again' }));

    expect(await screen.findByTestId('W-PRIVACY-01.profile')).toBeInTheDocument();
  });
});

describe('W-SAFETY-01 · Blocked users', () => {
  test('lists blocked users as plain names with dates; Unblock confirms and removes', async () => {
    const server = fakeApi({
      'GET /api/users/me/blocks?page=1': json({ items: [blocked(1)], page: 1, has_more: false }),
      [`DELETE /api/users/me/blocks/${blocked(1).id}`]: empty(204),
    });
    renderApp('/settings/blocked', { as: user() });

    const row = await screen.findByTestId('W-SAFETY-01.blocked-user');
    expect(row).toHaveTextContent('@blocked_1');
    expect(row).toHaveTextContent('Blocked 3 Nov 2026');
    // A blocked user's cinema is hidden: no link to it.
    expect(within(row).queryByRole('link')).not.toBeInTheDocument();
    await userEvent.click(within(row).getByTestId('W-SAFETY-01.unblock'));
    const dialog = screen.getByRole('dialog', { name: 'Unblock @blocked_1?' });
    expect(dialog).toHaveTextContent(
      "They'll be able to find your cinema and contact you again, as your privacy settings allow.",
    );
    await userEvent.click(screen.getByTestId('W-SAFETY-01.confirm-unblock'));

    expect(await screen.findByTestId('W-SAFETY-01.empty')).toHaveTextContent(
      "You haven't blocked anyone.",
    );
    expect(screen.getByTestId('W-SAFETY-01.toast')).toHaveTextContent('@blocked_1 is unblocked.');
    expect(server.count(`DELETE /api/users/me/blocks/${blocked(1).id}`)).toBe(1);
  });

  test('Load more reads the next page', async () => {
    const first = Array.from({ length: 50 }, (_, n) => ({
      ...blocked(0),
      id: `0190e6c0-0000-7000-8000-${String(n).padStart(12, '0')}`,
      username: `user_${n}`,
    }));
    fakeApi({
      'GET /api/users/me/blocks?page=1': json({ items: first, page: 1, has_more: true }),
      'GET /api/users/me/blocks?page=2': json({ items: [blocked(2)], page: 2, has_more: false }),
    });
    renderApp('/settings/blocked', { as: user() });

    await userEvent.click(await screen.findByTestId('W-SAFETY-01.load-more'));

    expect(await screen.findByText('@blocked_2')).toBeInTheDocument();
    expect(screen.getAllByTestId('W-SAFETY-01.blocked-user')).toHaveLength(51);
    expect(screen.queryByTestId('W-SAFETY-01.load-more')).not.toBeInTheDocument();
  });

  test('a long username (no spaces) wraps', async () => {
    const long = { ...blocked(3), username: 'x'.repeat(45) };
    fakeApi({
      'GET /api/users/me/blocks?page=1': json({ items: [long], page: 1, has_more: false }),
    });
    renderApp('/settings/blocked', { as: user(), width: 360 });

    const name = await screen.findByText(`@${'x'.repeat(45)}`);
    expect(name.className).toContain('overflow-wrap:anywhere');
  });
});

describe('W-SETTINGS-01 · Region', () => {
  test('choosing a country saves it; typing in the search does not', async () => {
    const server = fakeApi({
      'PATCH /api/users/me/country': json(user({ country: 'DE' })),
    });
    renderApp('/settings/region', { as: user() });

    const picker = await screen.findByTestId('W-SETTINGS-01.country');
    expect(picker).toHaveTextContent('Turkey');
    expect(picker).toHaveTextContent('Default');
    await userEvent.click(picker);
    await userEvent.type(screen.getByTestId('W-SETTINGS-01.search'), 'ger');

    expect(screen.getAllByRole('option')).toHaveLength(1);
    expect(server.count('PATCH /api/users/me/country')).toBe(0);
    await userEvent.click(screen.getByTestId('W-SETTINGS-01.option.de'));

    expect(await screen.findByTestId('W-SETTINGS-01.toast')).toHaveTextContent('Saved.');
    expect(server.bodies('PATCH /api/users/me/country')).toEqual([{ country: 'DE' }]);
    expect(screen.getByTestId('W-SETTINGS-01.country')).toHaveTextContent('Germany');
  });

  test('the list comes from the server, Turkey first, and is searched by name (BG-ID-07)', async () => {
    fakeApi({
      'GET /api/users/countries': json([
        { code: 'JP', name: 'Japan' },
        { code: 'BR', name: 'Brazil' },
        { code: 'TR', name: 'Turkey' },
      ]),
    });
    renderApp('/settings/region', { as: user() });

    await userEvent.click(await screen.findByTestId('W-SETTINGS-01.country'));
    await vi.waitFor(() =>
      expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual([
        expect.stringContaining('Turkey'),
        expect.stringContaining('Brazil'),
        expect.stringContaining('Japan'),
      ]),
    );
    await userEvent.type(screen.getByTestId('W-SETTINGS-01.search'), 'jap');
    expect(screen.getAllByRole('option')).toHaveLength(1);
    expect(screen.getByTestId('W-SETTINGS-01.option.jp')).toBeInTheDocument();
  });

  test('the keyboard picks a country with the arrows and Enter', async () => {
    const server = fakeApi({ 'PATCH /api/users/me/country': json(user({ country: 'FR' })) });
    renderApp('/settings/region', { as: user() });

    await userEvent.click(await screen.findByTestId('W-SETTINGS-01.country'));
    await userEvent.keyboard('{ArrowDown}{Enter}');

    await vi.waitFor(() =>
      expect(server.bodies('PATCH /api/users/me/country')).toEqual([{ country: 'FR' }]),
    );
  });

  test('a failed save says the country is kept and offers Try again (WID-034)', async () => {
    const server = fakeApi({
      'PATCH /api/users/me/country': [failure(500, 'internal'), json(user({ country: 'DE' }))],
    });
    renderApp('/settings/region', { as: user() });
    await userEvent.click(await screen.findByTestId('W-SETTINGS-01.country'));
    await userEvent.click(screen.getByTestId('W-SETTINGS-01.option.de'));

    const toast = await screen.findByTestId('W-SETTINGS-01.toast');
    expect(toast).toHaveTextContent("Couldn't save. Your previous country is kept.");
    expect(screen.getByTestId('W-SETTINGS-01.country')).toHaveTextContent('Turkey');
    await userEvent.click(within(toast).getByRole('button', { name: 'Try again' }));

    await vi.waitFor(() =>
      expect(screen.getByTestId('W-SETTINGS-01.country')).toHaveTextContent('Germany'),
    );
    expect(server.count('PATCH /api/users/me/country')).toBe(2);
  });

  test('the arrow keys keep the active country in view (WID-014)', async () => {
    const scrolled: string[] = [];
    Element.prototype.scrollIntoView = function (this: Element) {
      scrolled.push(this.id);
    };
    fakeApi({});
    renderApp('/settings/region', { as: user() });
    await userEvent.click(await screen.findByTestId('W-SETTINGS-01.country'));
    await userEvent.keyboard('{ArrowDown}{ArrowDown}');

    const active = screen.getByTestId('W-SETTINGS-01.search').getAttribute('aria-activedescendant');
    expect(active).toMatch(/-DE$/);
    expect(scrolled.at(-1)).toBe(active);
    Reflect.deleteProperty(Element.prototype, 'scrollIntoView');
  });

  test('ArrowDown on the closed picker opens it (RR-037)', async () => {
    fakeApi({});
    renderApp('/settings/region', { as: user() });
    const picker = await screen.findByTestId('W-SETTINGS-01.country');
    picker.focus();
    await userEvent.keyboard('{ArrowDown}');
    expect(picker).toHaveAttribute('aria-expanded', 'true');
  });
});
