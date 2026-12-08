import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally, startSessionWith } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { FakeChannel, failure, fakeApi, json, tokenResponse } from './testing.ts';

type Settings = Schemas['PrivacySettings'];

const PRIVACY = 'GET /api/users/me/privacy';
const CHANGE = 'PATCH /api/users/me/privacy';

function settings(overrides: Partial<Settings> = {}): Settings {
  return {
    profile: 'public',
    diary: 'public',
    reviews: 'public',
    lists: 'public',
    watchlist: 'public',
    stats: 'public',
    use_ratings_for_twins: true,
    ...overrides,
  };
}

function renderPrivacy() {
  startSessionWith(tokenResponse('t'));
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/settings/privacy'] });
  render(<RouterProvider router={router} />);
  return screen.findByTestId('W-PRIVACY-01');
}

/** The radio group of one control: "My cinema" or a section name. */
const group = (name: string) => screen.getByRole('radiogroup', { name });
const choice = (groupName: string, level: string) =>
  within(group(groupName)).getByRole('radio', { name: level });

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => signOutLocally());

describe('W-PRIVACY-01 · Privacy', () => {
  test('is a settings section next to Account and Region', async () => {
    fakeApi({ [PRIVACY]: json(settings()) });
    await renderPrivacy();

    const nav = screen.getByRole('navigation', { name: 'Settings' });
    expect(
      within(nav)
        .getAllByRole('link')
        .map((link) => link.textContent),
    ).toEqual(['Account', 'Privacy', 'Blocked users', 'Verified account', 'Region']);
    expect(within(nav).getByRole('link', { name: 'Privacy' })).toHaveAttribute(
      'aria-current',
      'page',
    );
  });

  test('shows the levels the server keeps, for the profile and each section', async () => {
    fakeApi({
      [PRIVACY]: json(
        settings({
          profile: 'public',
          diary: 'matches_only',
          reviews: 'private',
          lists: 'public',
          watchlist: 'private',
          stats: 'matches_only',
        }),
      ),
    });
    const page = await renderPrivacy();

    expect(within(page).getByRole('heading', { level: 1, name: 'Privacy' })).toBeInTheDocument();
    await screen.findByRole('radiogroup', { name: 'My cinema' });
    expect(screen.getByTestId('W-PRIVACY-01.profile')).toBe(group('My cinema'));
    expect(choice('My cinema', 'Public')).toBeChecked();
    expect(choice('Diary', 'Matches only')).toBeChecked();
    expect(choice('Reviews', 'Private')).toBeChecked();
    expect(choice('Lists', 'Public')).toBeChecked();
    expect(choice('Watchlist', 'Private')).toBeChecked();
    expect(choice('Statistics', 'Matches only')).toBeChecked();
    for (const [id, name] of [
      ['diary', 'Diary'],
      ['reviews', 'Reviews'],
      ['lists', 'Lists'],
      ['watchlist', 'Watchlist'],
      ['stats', 'Statistics'],
    ]) {
      expect(screen.getByTestId(`W-PRIVACY-01.${id}`)).toBe(group(name));
    }
    expect(screen.getByTestId('W-PRIVACY-01.profile-private')).toBe(choice('My cinema', 'Private'));
    expect(
      within(page).getByText(
        'The stricter level wins. Your ratings still help us find your film twins, but nobody else can see them.',
      ),
    ).toBeInTheDocument();
    expect(
      within(page).getByText('Entries, watched shelves and individual ratings'),
    ).toBeInTheDocument();
  });

  test('explains the three levels', async () => {
    fakeApi({ [PRIVACY]: json(settings()) });
    const page = await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    expect(
      within(page).getByText("Everyone, including people who aren't logged in."),
    ).toBeInTheDocument();
    expect(
      within(page).getByText("Only people you've both approved as film twins."),
    ).toBeInTheDocument();
    expect(within(page).getByText('Only you.')).toBeInTheDocument();
  });

  test('a new level is saved at once: only that field is sent, then Privacy settings saved', async () => {
    const server = fakeApi({
      [PRIVACY]: json(settings()),
      [CHANGE]: json(settings({ reviews: 'private' })),
    });
    await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    await userEvent.click(choice('Reviews', 'Private'));

    expect(await screen.findByTestId('W-PRIVACY-01.toast')).toHaveTextContent(
      'Privacy settings saved',
    );
    expect(server.bodies(CHANGE)).toEqual([{ reviews: 'private' }]);
    expect(choice('Reviews', 'Private')).toBeChecked();
  });

  test("each level's visible label carries <row>.<level>, the app's id (acceptance tests tap it)", async () => {
    const server = fakeApi({
      [PRIVACY]: json(settings()),
      [CHANGE]: json(settings({ profile: 'matches_only' })),
    });
    await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    for (const id of ['profile', 'diary', 'reviews', 'lists', 'watchlist', 'stats']) {
      for (const level of ['public', 'matches-only', 'private']) {
        const label = screen.getByTestId(`W-PRIVACY-01.${id}.${level}`);
        expect(label.tagName).toBe('LABEL');
        expect(label).toContainElement(screen.getByTestId(`W-PRIVACY-01.${id}-${level}`));
      }
    }
    expect(screen.getByTestId('W-PRIVACY-01.profile.matches-only')).toHaveTextContent(
      'Matches only',
    );

    await userEvent.click(screen.getByTestId('W-PRIVACY-01.profile.matches-only'));

    expect(await screen.findByTestId('W-PRIVACY-01.toast')).toHaveTextContent(
      'Privacy settings saved',
    );
    expect(server.bodies(CHANGE)).toEqual([{ profile: 'matches_only' }]);
  });

  test('a change made while another is saved is not sent, and the controls keep their focus', async () => {
    let answer: (response: Response) => void = () => {};
    const server = fakeApi({
      [PRIVACY]: json(settings()),
      [CHANGE]: () => new Promise<Response>((resolve) => (answer = resolve)),
    });
    await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    await userEvent.click(choice('Lists', 'Matches only'));

    // Disabling the focused radio would throw keyboard users out of the group (review fix).
    expect(choice('Lists', 'Matches only')).toBeEnabled();
    expect(choice('Lists', 'Matches only')).toHaveFocus();
    await userEvent.click(choice('My cinema', 'Private'));
    await userEvent.click(screen.getByRole('switch', { name: 'Use my ratings for film twins' }));
    expect(server.count(CHANGE)).toBe(1);
    expect(choice('My cinema', 'Private')).not.toBeChecked();
    expect(screen.getByRole('switch', { name: 'Use my ratings for film twins' })).toHaveAttribute(
      'aria-checked',
      'true',
    );
    answer(Response.json(settings({ lists: 'matches_only' })));
    expect(await screen.findByTestId('W-PRIVACY-01.toast')).toBeInTheDocument();
    await userEvent.click(choice('My cinema', 'Private'));
    expect(server.count(CHANGE)).toBe(2);
  });

  test('a failed save shows the previous level again and offers Try again', async () => {
    const server = fakeApi({
      [PRIVACY]: json(settings({ diary: 'matches_only' })),
      [CHANGE]: [failure(503, 'unknown'), json(settings({ diary: 'private' }))],
    });
    await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    await userEvent.click(choice('Diary', 'Private'));

    expect(await screen.findByRole('alert')).toHaveTextContent(
      "Couldn't save. Your previous levels are kept.",
    );
    expect(choice('Diary', 'Matches only')).toBeChecked();
    await userEvent.click(screen.getByTestId('W-PRIVACY-01.try-again'));

    expect(await screen.findByTestId('W-PRIVACY-01.toast')).toBeInTheDocument();
    expect(choice('Diary', 'Private')).toBeChecked();
    expect(server.bodies(CHANGE)).toEqual([{ diary: 'private' }, { diary: 'private' }]);
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  test('too many changes: Try again waits for Retry-After', async () => {
    fakeApi({
      [PRIVACY]: json(settings()),
      [CHANGE]: failure(429, 'rate_limited', 'too many requests', { 'Retry-After': '42' }),
    });
    await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    await userEvent.click(choice('Statistics', 'Private'));

    const retry = await screen.findByTestId('W-PRIVACY-01.try-again');
    expect(retry).toHaveTextContent('Try again in 0:42');
    expect(retry).toBeDisabled();
  });

  test('while Retry-After runs, other changes are held too', async () => {
    const server = fakeApi({
      [PRIVACY]: json(settings()),
      [CHANGE]: failure(429, 'rate_limited', 'too many requests', { 'Retry-After': '42' }),
    });
    await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    await userEvent.click(choice('Statistics', 'Private'));
    await screen.findByText('Try again in 0:42');
    await userEvent.click(choice('Diary', 'Private'));

    expect(server.count(CHANGE)).toBe(1);
    expect(choice('Diary', 'Public')).toBeChecked();
  });

  test('limited by profile: a section keeps its own choice and says the profile level wins', async () => {
    fakeApi({
      [PRIVACY]: json(settings({ profile: 'private', diary: 'public', watchlist: 'private' })),
    });
    await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    expect(choice('Diary', 'Public')).toBeChecked();
    expect(screen.getByTestId('W-PRIVACY-01.diary-limited')).toHaveTextContent(
      'Limited by profile: Private',
    );
    // A section as strict as the profile is not limited.
    expect(screen.queryByTestId('W-PRIVACY-01.watchlist-limited')).not.toBeInTheDocument();
  });

  test('limited by profile: every level stays open and looks it, so a section can be set in advance', async () => {
    const server = fakeApi({
      [PRIVACY]: json(settings({ profile: 'private', diary: 'public' })),
      [CHANGE]: json(settings({ profile: 'private', diary: 'matches_only' })),
    });
    await renderPrivacy();
    const diary = await screen.findByRole('radiogroup', { name: 'Diary' });

    // Not dimmed: the control is as usable as an unlimited one.
    expect(diary.className).not.toMatch(/opacity/);
    for (const level of ['Public', 'Matches only', 'Private']) {
      expect(choice('Diary', level)).toBeEnabled();
    }

    await userEvent.click(choice('Diary', 'Matches only'));

    expect(server.bodies(CHANGE)).toEqual([{ diary: 'matches_only' }]);
    expect(choice('Diary', 'Matches only')).toBeChecked();
    expect(screen.getByTestId('W-PRIVACY-01.diary-limited')).toHaveTextContent(
      'Limited by profile: Private',
    );
  });

  test('limited by profile also counts matches only', async () => {
    fakeApi({ [PRIVACY]: json(settings({ profile: 'matches_only', stats: 'private' })) });
    await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    expect(screen.getByTestId('W-PRIVACY-01.reviews-limited')).toHaveTextContent(
      'Limited by profile: Matches only',
    );
    expect(screen.queryByTestId('W-PRIVACY-01.stats-limited')).not.toBeInTheDocument();
  });

  test('the profile help says who still sees the cinema', async () => {
    fakeApi({ [PRIVACY]: json(settings({ profile: 'matches_only' })) });
    const page = await renderPrivacy();
    await screen.findByRole('radiogroup', { name: 'My cinema' });

    expect(
      within(page).getByText(
        'Only your film twins can see your cinema. Everyone else gets "not found".',
      ),
    ).toBeInTheDocument();
  });

  test('the film twins switch: turning it off sends only that field and says what it means', async () => {
    const server = fakeApi({
      [PRIVACY]: json(settings()),
      [CHANGE]: json(settings({ use_ratings_for_twins: false })),
    });
    await renderPrivacy();
    const toggle = await screen.findByRole('switch', { name: 'Use my ratings for film twins' });
    expect(toggle).toHaveAttribute('aria-checked', 'true');
    expect(toggle).toBe(screen.getByTestId('W-PRIVACY-01.use-ratings-for-twins'));
    expect(
      screen.getByText('Your ratings help find your film twins. Nobody else can see them.'),
    ).toBeInTheDocument();

    await userEvent.click(toggle);

    expect(await screen.findByTestId('W-PRIVACY-01.toast')).toBeInTheDocument();
    expect(server.bodies(CHANGE)).toEqual([{ use_ratings_for_twins: false }]);
    expect(toggle).toHaveAttribute('aria-checked', 'false');
    expect(
      screen.getByText(
        "You won't appear in other people's film twins, match suggestions or shared favorites. You still see your own film twins.",
      ),
    ).toBeInTheDocument();
  });

  test('a failed load says so and loads again on Try again', async () => {
    const server = fakeApi({ [PRIVACY]: [failure(503, 'unknown'), json(settings())] });
    const page = await renderPrivacy();

    expect(await within(page).findByRole('alert')).toHaveTextContent(
      "Couldn't load this. Check your connection and try again.",
    );
    await userEvent.click(within(page).getByRole('button', { name: 'Try again' }));

    expect(await screen.findByRole('radiogroup', { name: 'My cinema' })).toBeInTheDocument();
    expect(server.count(PRIVACY)).toBe(2);
  });
});
