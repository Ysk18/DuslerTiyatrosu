import { cleanup, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, fakeApi, type Handler, json, user } from '../../test/api.ts';
import { photo, photoIn, photoUrls } from '../../test/photo.ts';
import { renderApp } from '../../test/render.tsx';

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true, toFake: ['Date'] });
  // Evening on Saturday 14 November in UTC and in Istanbul alike.
  vi.setSystemTime(new Date('2026-11-14T20:00:00Z'));
});
afterEach(() => {
  vi.useRealTimers();
  signOutLocally();
  vi.unstubAllGlobals();
});

const ROOM = {
  id: 'r-1',
  kind: 'public',
  name: 'Slow Cinema Club',
  role: 'member',
  members: 7,
  unread: 0,
  other: null,
};
const night = (overrides: Record<string, unknown> = {}) => ({
  id: 'n-1',
  room: 'r-1',
  title: 'Sunday double feature?',
  created_by_name: 'deniz',
  starts_at: '2026-11-22T21:00:00Z',
  voting_deadline: '2026-11-19T20:00:00Z',
  state: 'voting',
  time_changed: false,
  participant_count: 7,
  participants: [],
  finished_voters: 6,
  candidates: [],
  winner: null,
  ends_at: null,
  cancelled: null,
  created_by: null,
  me: { participant: true, can_manage: false, can_pick: false, can_report: true },
  ...overrides,
});
const ticket = (overrides: Record<string, unknown> = {}) => ({
  id: 'e-1',
  room: 'r-1',
  film: {
    id: 1,
    title: 'Kairo',
    original_title: 'Kairo',
    poster_path: null,
    release_year: 2001,
    runtime_minutes: 118,
  },
  created_by_name: 'deniz',
  starts_at: '2026-11-15T18:00:00Z',
  venue_name: 'Kadıköy Sineması',
  venue_address: 'Kadıköy',
  changed: false,
  cancelled: null,
  going_count: 3,
  going: [],
  ticket_url: null,
  festival_url: null,
  note: null,
  created_by: null,
  me: { going: true, has_ticket: true, can_manage: false, can_edit_texts: false, can_report: true },
  ...overrides,
});
const twins = json({
  status: 'ready',
  ratings_needed: 0,
  twins: [
    {
      user: { id: 'u-d', username: 'deniz', verified: true },
      match_percent: 87,
      relation: 'none',
      shared_favorites: [],
      shared_favorites_count: 0,
    },
  ],
});
const forYou = json({
  source: 'personal',
  reason: null,
  ratings: 40,
  ratings_needed: 0,
  films: [
    { id: 27205, title: 'Inception', poster_path: null, predicted_rating: 4.6, release_year: 2010 },
  ],
});
const upcoming = json({
  films: [
    {
      id: 9100001,
      title: 'The Lantern Keeper',
      original_title: 'The Lantern Keeper',
      genres: ['Horror'],
      poster_path: null,
      release_date: '2026-11-20',
      turkish_date: true,
    },
  ],
  page: 1,
  has_more: false,
});

function home(routes: Record<string, Handler | Handler[]> = {}) {
  return fakeApi({
    'GET /api/notifications/unread': json({ unread: 0 }),
    'GET /api/rooms/mine': json([ROOM]),
    'GET /api/rooms/r-1/movie-nights': json({ items: [night()], page: 1, has_more: false }),
    'GET /api/film-events/tickets': json([ticket()]),
    'GET /api/matches/requests': json({
      received: [
        { user: { id: 'u-m', username: 'mert', verified: false }, sent_at: '2026-11-13T10:00:00Z' },
      ],
      sent: [],
    }),
    'GET /api/matches/twins': twins,
    'GET /api/recommendations/for-you': forYou,
    'GET /api/releases/upcoming': upcoming,
    ...routes,
  });
}

describe('W-HOME-01 Home', () => {
  // #431 (FR-07.4): a user without a version (no photo, or hidden from me) keeps the initial.
  test('match requests and film twins show the photos, else the initial', async () => {
    const twin = (username: string, photo_version: string | null) => ({
      user: { id: `u-${username}`, username, verified: false, photo_version },
      match_percent: 87,
      relation: 'none',
      shared_favorites: [],
      shared_favorites_count: 0,
    });
    const request = (username: string, photo_version: string | null) => ({
      user: { id: `u-${username}`, username, verified: false, photo_version },
      sent_at: '2026-11-13T10:00:00Z',
    });
    home({
      'GET /api/matches/requests': json({
        received: [request('mert', 'v1'), request('zeynep', null)],
        sent: [],
      }),
      'GET /api/matches/twins': json({
        status: 'ready',
        ratings_needed: 0,
        twins: [twin('deniz', 'v2'), twin('selin', null)],
      }),
      'GET /api/profiles/mert/photo?v=v1': photo,
      'GET /api/profiles/deniz/photo?v=v2': photo,
    });
    photoUrls();
    renderApp('/', { as: user() });

    const requests = await screen.findByTestId('W-HOME-01.match-requests');
    await waitFor(() => expect(photoIn(requests)).toHaveAttribute('src', 'blob:photo'));
    expect(requests.querySelectorAll('img')).toHaveLength(1);
    expect(requests).toHaveTextContent(/^Z/);

    const rows = within(await screen.findByTestId('W-HOME-01.twins')).getAllByRole('listitem');
    await waitFor(() => expect(photoIn(rows[0])).toHaveAttribute('src', 'blob:photo'));
    expect(photoIn(rows[1])).toBeNull();
    expect(rows[1]).toHaveTextContent('SE@selin');
  });

  test('shows every section', async () => {
    home();
    renderApp('/', { as: user() });

    expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent('Home');
    expect(screen.queryByText(/Welcome back/)).not.toBeInTheDocument();

    const tickets = await screen.findByTestId('W-HOME-01.tickets');
    expect(within(tickets).getByRole('link', { name: /Kairo/ })).toHaveAttribute(
      'href',
      '/film-events/e-1',
    );

    const nights = await screen.findByTestId('W-HOME-01.nights');
    expect(within(nights).getByText('Sunday double feature?')).toBeInTheDocument();
    expect(within(nights).getByText('Slow Cinema Club · 6 of 7 voted')).toBeInTheDocument();
    expect(within(nights).getByRole('link', { name: 'Vote' })).toHaveAttribute(
      'href',
      '/movie-nights/n-1',
    );

    const requests = await screen.findByTestId('W-HOME-01.match-requests');
    expect(requests).toHaveTextContent('1 match request');
    expect(within(requests).getByRole('link', { name: 'Review' })).toHaveAttribute(
      'href',
      '/twins',
    );

    const twinsSection = await screen.findByTestId('W-HOME-01.twins');
    expect(within(twinsSection).getByRole('link', { name: /deniz/ })).toHaveAttribute(
      'href',
      '/u/deniz',
    );
    expect(within(twinsSection).getByRole('img', { name: '87 percent match' })).toBeInTheDocument();

    const shelf = await screen.findByTestId('W-HOME-01.for-you');
    expect(within(shelf).getByRole('heading', { name: 'For you' })).toBeInTheDocument();
    expect(within(shelf).getByTestId('W-HOME-01.for-you.27205')).toHaveAttribute(
      'href',
      '/film/27205',
    );
    expect(screen.queryByTestId('W-HOME-01.for-you.hint')).not.toBeInTheDocument();

    const soon = await screen.findByTestId('W-HOME-01.coming-soon');
    expect(within(soon).getByTestId('W-HOME-01.coming-soon.9100001')).toHaveAttribute(
      'href',
      '/film/9100001',
    );
    expect(within(soon).getByRole('link', { name: /See all/ })).toHaveAttribute(
      'href',
      '/coming-soon',
    );
  });

  // RR-031: the personal tiles carry the predicted rating, and both shelves their subtitles.
  test('For you tiles show the predicted rating; the shelves say what they hold', async () => {
    home();
    renderApp('/', { as: user() });

    const tile = await screen.findByTestId('W-HOME-01.for-you.27205');
    expect(tile).toHaveTextContent('For you 4.6');
    expect(tile).toHaveAccessibleName(/predicted 4\.6 stars/);
    expect(screen.getByTestId('W-HOME-01.for-you')).toHaveTextContent(
      'Films you haven’t watched, ranked for you',
    );
    expect(await screen.findByTestId('W-HOME-01.coming-soon')).toHaveTextContent(
      'Turkish release dates',
    );
  });

  test('popular films carry no predicted rating', async () => {
    home({
      'GET /api/recommendations/for-you': json({
        source: 'popular',
        reason: 'too_few_ratings',
        ratings: 2,
        ratings_needed: 3,
        films: [
          {
            id: 27205,
            title: 'Inception',
            poster_path: null,
            predicted_rating: null,
            release_year: 2010,
          },
        ],
      }),
    });
    renderApp('/', { as: user() });

    const tile = await screen.findByTestId('W-HOME-01.for-you.27205');
    expect(tile).not.toHaveTextContent('For you');
  });

  test('with too few ratings: popular films with the hint and the twins progress', async () => {
    home({
      'GET /api/recommendations/for-you': json({
        source: 'popular',
        reason: 'too_few_ratings',
        ratings: 3,
        ratings_needed: 7,
        films: [
          {
            id: 27205,
            title: 'Inception',
            poster_path: null,
            predicted_rating: null,
            release_year: 2010,
          },
        ],
      }),
      'GET /api/matches/twins': json({ status: 'too_few_ratings', ratings_needed: 7, twins: [] }),
    });
    renderApp('/', { as: user() });

    const shelf = await screen.findByTestId('W-HOME-01.for-you');
    expect(within(shelf).getByRole('heading', { name: 'Popular on Solaris' })).toBeInTheDocument();
    expect(screen.getByTestId('W-HOME-01.for-you.hint')).toHaveTextContent(
      'Rate 7 more films and this becomes For you.',
    );
    expect(
      await screen.findByText('Rate 7 more films to find your film twins'),
    ).toBeInTheDocument();
  });

  test('a new account gets the welcome steps', async () => {
    home({
      'GET /api/rooms/mine': json([]),
      'GET /api/film-events/tickets': json([]),
      'GET /api/matches/requests': json({ received: [], sent: [] }),
      'GET /api/matches/twins': json({ status: 'too_few_ratings', ratings_needed: 12, twins: [] }),
      'GET /api/recommendations/for-you': json({
        source: 'popular',
        reason: 'too_few_ratings',
        ratings: 0,
        ratings_needed: 12,
        films: [
          {
            id: 27205,
            title: 'Inception',
            poster_path: null,
            predicted_rating: null,
            release_year: 2010,
          },
        ],
      }),
    });
    renderApp('/', { as: user() });

    const welcome = await screen.findByTestId('W-HOME-01.welcome');
    expect(within(welcome).getByRole('heading', { level: 1 })).toHaveTextContent(
      'Welcome to Solaris, ada',
    );
    // How many ratings For you needs (FR-10.4): the shelf has no hint of its own here.
    const rate = within(welcome).getByTestId('W-HOME-01.welcome.rate-films');
    expect(rate).toHaveAttribute('href', '/search');
    expect(rate.closest('li')).toHaveTextContent('Rate 12 films');
    expect(within(welcome).getByRole('link', { name: 'Set up' })).toHaveAttribute('href', '/u/ada');
    expect(within(welcome).getByRole('link', { name: 'Find rooms' })).toHaveAttribute(
      'href',
      '/rooms/discover',
    );
    expect(screen.queryByTestId('W-HOME-01.nights')).not.toBeInTheDocument();
  });

  test('the first step says 10 films while the recommender is unavailable', async () => {
    home({
      'GET /api/rooms/mine': json([]),
      'GET /api/film-events/tickets': json([]),
      'GET /api/recommendations/for-you': json({
        source: 'popular',
        reason: 'unavailable',
        ratings: 0,
        ratings_needed: 0,
        films: [],
      }),
    });
    renderApp('/', { as: user() });

    const rate = await screen.findByTestId('W-HOME-01.welcome.rate-films');
    expect(rate.closest('li')).toHaveTextContent('Rate 10 films');
  });

  test('on the day of the event the ticket says today', async () => {
    home({ 'GET /api/film-events/tickets': json([ticket({ starts_at: '2026-11-14T20:30:00Z' })]) });
    renderApp('/', { as: user() });

    const tickets = await screen.findByTestId('W-HOME-01.tickets');
    expect(within(tickets).getByRole('link', { name: /today/ })).toBeInTheDocument();
  });

  test('a live night offers Join chat in its room', async () => {
    home({
      'GET /api/rooms/r-1/movie-nights': json({
        items: [
          night({
            state: 'live',
            winner: {
              id: 1,
              title: 'Cure',
              original_title: 'Cure',
              poster_path: null,
              release_year: 1997,
              runtime_minutes: 111,
            },
          }),
        ],
        page: 1,
        has_more: false,
      }),
    });
    renderApp('/', { as: user() });

    const nights = await screen.findByTestId('W-HOME-01.nights');
    expect(within(nights).getByText('Now playing')).toBeInTheDocument();
    expect(within(nights).getByRole('link', { name: 'Join chat' })).toHaveAttribute(
      'href',
      '/rooms/r-1',
    );
  });

  test('my nights come from one read across my rooms, named by their room (BG-SCR-01)', async () => {
    const other = { ...ROOM, id: 'r-2', name: null, kind: 'direct', other: { username: 'selin' } };
    const calls = home({
      'GET /api/rooms/mine': json([ROOM, other]),
      'GET /api/movie-nights/mine': json({
        items: [
          night({
            id: 'n-live',
            room: 'r-2',
            title: null,
            state: 'live',
            starts_at: '2026-11-14T19:00:00Z',
            ends_at: '2026-11-14T21:12:00Z',
            winner: {
              id: 1,
              title: 'Cure',
              original_title: 'Cure',
              poster_path: null,
              release_year: 1997,
              runtime_minutes: 111,
              directors: [],
              platforms: [],
            },
          }),
          night({ id: 'n-2' }),
        ],
        page: 1,
        has_more: false,
      }),
    });
    renderApp('/', { as: user() });

    const nights = await screen.findByTestId('W-HOME-01.nights');
    const rows = within(nights).getAllByRole('listitem');
    expect(rows).toHaveLength(2);
    // The server's order: live first. The live night's end is always known (BG-CAT-11).
    expect(rows[0]).toHaveTextContent('Now playing');
    expect(rows[0]).toHaveTextContent('@selin · 1 h 12 min left');
    expect(rows[1]).toHaveTextContent('Slow Cinema Club · 6 of 7 voted');
    expect(calls.keys().filter((key) => key.includes('/api/rooms/r-'))).toEqual([]);
  });

  test('an empty "my nights" answer still looks in my rooms (placeholder, BG-SCR-01)', async () => {
    const calls = home({
      'GET /api/movie-nights/mine': json({ items: [], page: 1, has_more: false }),
    });
    renderApp('/', { as: user() });

    const nights = await screen.findByTestId('W-HOME-01.nights');
    expect(within(nights).getByText('Sunday double feature?')).toBeInTheDocument();
    expect(calls.keys()).toContain('GET /api/rooms/r-1/movie-nights');
  });

  test('without "my nights", nights are read from at most ten rooms', async () => {
    const rooms = Array.from({ length: 12 }, (_, n) => ({ ...ROOM, id: `r-${n + 1}` }));
    const calls = home({ 'GET /api/rooms/mine': json(rooms) });
    renderApp('/', { as: user() });

    await screen.findByTestId('W-HOME-01.nights');
    const nightCalls = calls.keys().filter((key) => /\/api\/rooms\/.+\/movie-nights/.test(key));
    expect(new Set(nightCalls).size).toBeLessThanOrEqual(10);
  });

  test('a failed For you offers Try again', async () => {
    home({ 'GET /api/recommendations/for-you': [failure(500, 'internal'), forYou] });
    renderApp('/', { as: user() });

    const error = await screen.findByTestId('W-HOME-01.for-you.error');
    fireEvent.click(within(error).getByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-HOME-01.for-you.27205')).toBeInTheDocument();
  });
});

describe("W-HOME-01.pick · today's pick", () => {
  const films = [
    { id: 11, title: 'Arrival', poster_path: '/a.jpg', predicted_rating: 4.6, release_year: 2016 },
    { id: 12, title: 'Seven', poster_path: '/s.jpg', predicted_rating: 4.5, release_year: 1995 },
    { id: 13, title: 'Alien', poster_path: '/l.jpg', predicted_rating: 4.4, release_year: 1979 },
  ];
  const list = (more: Record<string, unknown> = {}) =>
    json({ source: 'personal', reason: null, ratings: 40, ratings_needed: 0, films, ...more });
  const page = (film: (typeof films)[number], backdrop_path: string | null) =>
    json({
      film: { ...film, directors: [{ id: 1, name: 'A Director' }], runtime_minutes: 116 },
      details: backdrop_path && { backdrop_path },
    });
  const pages = {
    'GET /api/films/11': page(films[0], '/wide-a.jpg'),
    'GET /api/films/12': page(films[1], '/wide-s.jpg'),
    'GET /api/films/13': page(films[2], null),
  };
  const shown = async () => {
    const pick = await screen.findByTestId('W-HOME-01.pick');
    return within(pick).getByRole('heading', { level: 2 }).textContent;
  };

  test('is another film of For you every day, the same all day', async () => {
    const seen: (string | null)[] = [];
    for (const at of ['14T01:00', '14T20:00', '15T09:00', '16T09:00', '17T09:00']) {
      vi.setSystemTime(new Date(`2026-11-${at}:00Z`));
      home({ 'GET /api/recommendations/for-you': list(), ...pages });
      renderApp('/', { as: user() });
      seen.push(await shown());
      cleanup();
    }
    expect(seen[1]).toBe(seen[0]);
    expect(new Set(seen.slice(1, 4))).toEqual(new Set(['Arrival', 'Seven', 'Alien']));
    expect(seen[4]).toBe(seen[1]);
  });

  test('shows its wide picture, director and runtime, and opens the film', async () => {
    home({ 'GET /api/recommendations/for-you': list({ films: films.slice(0, 1) }), ...pages });
    renderApp('/', { as: user() });

    const pick = await screen.findByTestId('W-HOME-01.pick');
    expect(pick).toHaveTextContent("Today's pick for you");
    expect(await within(pick).findByText('2016 · A Director · 116 min')).toBeInTheDocument();
    expect(pick.querySelector('img')?.src).toMatch(/w1280\/wide-a\.jpg$/);
    expect(within(pick).getByRole('link', { name: 'See film' })).toHaveAttribute(
      'href',
      '/film/11',
    );
  });

  test('without the film page the poster stands behind the title', async () => {
    home({
      'GET /api/recommendations/for-you': list({ films: films.slice(1, 2) }),
      'GET /api/films/12': failure(500, 'internal'),
    });
    renderApp('/', { as: user() });

    const pick = await screen.findByTestId('W-HOME-01.pick');
    await waitFor(() => expect(pick.querySelector('img')?.src).toMatch(/w500\/s\.jpg$/));
    expect(pick).toHaveTextContent('Seven');
    expect(pick).toHaveTextContent('1995');
  });

  test('saves the film to my watchlist, on a touch screen too', async () => {
    const server = home({
      'GET /api/recommendations/for-you': list({ films: films.slice(0, 1) }),
      ...pages,
      'PUT /api/watchlist/11': empty(204),
    });
    renderApp('/', { as: user(), width: 390, touch: true });

    const pick = await screen.findByTestId('W-HOME-01.pick');
    fireEvent.click(within(pick).getByRole('button', { name: 'Watchlist' }));
    expect(await within(pick).findByRole('button', { name: 'On watchlist' })).toHaveAttribute(
      'aria-pressed',
      'true',
    );
    expect(server.count('PUT /api/watchlist/11')).toBe(1);
  });

  test('popular films are not called a pick for me; without films there is no pick', async () => {
    home({
      'GET /api/recommendations/for-you': list({ source: 'popular', ratings: 3 }),
      ...pages,
    });
    renderApp('/', { as: user() });
    const pick = await screen.findByTestId('W-HOME-01.pick');
    expect(pick).toHaveTextContent("Today's pick");
    expect(pick).not.toHaveTextContent('for you');
    cleanup();

    home({ 'GET /api/recommendations/for-you': list({ films: [] }) });
    renderApp('/', { as: user() });
    await screen.findByTestId('W-HOME-01.coming-soon');
    expect(screen.queryByTestId('W-HOME-01.pick')).not.toBeInTheDocument();
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('Home');
  });
});

describe('W-HOME-01.nights · posters and place', () => {
  const film = (id: number, title: string) => ({
    id,
    title,
    original_title: title,
    poster_path: `/${id}.jpg`,
    release_year: 2000,
    runtime_minutes: 100,
  });
  const nights = (overrides: Record<string, unknown>) => ({
    'GET /api/rooms/r-1/movie-nights': json({
      items: [night(overrides)],
      page: 1,
      has_more: false,
    }),
  });
  const posters = async () => {
    const section = await screen.findByTestId('W-HOME-01.nights');
    return [...section.querySelectorAll('img')].map((image) => image.src.split('/').at(-1));
  };
  const candidates = [1, 2, 3, 4].map((id) => ({
    film: film(id, `Film ${id}`),
    source: 'suggested',
  }));

  test('a vote shows the first candidates, a decided night only its film', async () => {
    home(nights({ candidates }));
    renderApp('/', { as: user() });
    expect(await posters()).toEqual(['1.jpg', '2.jpg', '3.jpg']);
    cleanup();

    home(nights({ candidates, state: 'scheduled', winner: film(4, 'Film 4') }));
    renderApp('/', { as: user() });
    expect(await posters()).toEqual(['4.jpg']);
  });

  test('it stands over the tickets, in the rail on a wide screen', async () => {
    home();
    renderApp('/', { as: user() });
    const rail = await screen.findByRole('complementary', { name: /Movie Nights/ });
    await within(rail).findByTestId('W-HOME-01.nights');
    const order = () =>
      [...document.querySelectorAll('[data-testid]')]
        .map((element) => element.getAttribute('data-testid'))
        .filter((id) => id === 'W-HOME-01.nights' || id === 'W-HOME-01.tickets');
    await screen.findByTestId('W-HOME-01.tickets');
    expect(order()).toEqual(['W-HOME-01.nights', 'W-HOME-01.tickets']);
    cleanup();

    home();
    renderApp('/', { as: user(), width: 390, touch: true });
    await screen.findByTestId('W-HOME-01.nights');
    const tickets = await screen.findByTestId('W-HOME-01.tickets');
    const title = within(tickets).getByRole('heading', { name: 'Your tickets' });
    expect(title.closest('.sr-only')).toBeNull();
    expect(order()).toEqual(['W-HOME-01.nights', 'W-HOME-01.tickets']);
  });
});

describe('W-HOME-01 · what Home says and hides', () => {
  test('a night weeks away carries its date, one this week its weekday (WDI-008)', async () => {
    home({
      'GET /api/movie-nights/mine': json({
        items: [
          night({ id: 'n-far', voting_deadline: '2027-01-22T08:00:00Z' }),
          night({ id: 'n-near', voting_deadline: '2026-11-19T20:00:00Z' }),
          night({
            id: 'n-set',
            state: 'scheduled',
            starts_at: '2027-01-23T08:00:00Z',
            winner: null,
          }),
        ],
        page: 1,
        has_more: false,
      }),
    });
    renderApp('/', { as: user() });

    const rows = within(await screen.findByTestId('W-HOME-01.nights')).getAllByRole('listitem');
    expect(rows[0]).toHaveTextContent(/Closes Fri 22 Jan \d\d:00/);
    expect(rows[1]).toHaveTextContent(/Closes Thu \d\d:00/);
    expect(rows[2]).toHaveTextContent(/Slow Cinema Club · Sat 23 Jan \d\d:00/);
  });

  test('every block that could not load says so and can be tried again (WDI-009)', async () => {
    const down = failure(500, 'internal');
    home({
      'GET /api/movie-nights/mine': down,
      'GET /api/rooms/r-1/movie-nights': [
        down,
        json({ items: [night()], page: 1, has_more: false }),
      ],
      'GET /api/film-events/tickets': [down, json([ticket()])],
      'GET /api/matches/requests': [down, json({ received: [], sent: [] })],
      'GET /api/matches/twins': [down, twins],
      'GET /api/releases/upcoming': [down, upcoming],
    });
    renderApp('/', { as: user() });

    for (const [failed, back] of [
      ['nights', 'nights'],
      ['tickets', 'tickets'],
      ['twins', 'twins'],
      ['coming-soon', 'coming-soon'],
    ]) {
      const error = await screen.findByTestId(`W-HOME-01.${failed}.error`);
      expect(error).toHaveTextContent("Couldn't load this.");
      fireEvent.click(within(error).getByRole('button', { name: 'Try again' }));
      expect(await screen.findByTestId(`W-HOME-01.${back}`)).toBeInTheDocument();
    }
    const requests = screen.getByTestId('W-HOME-01.match-requests.error');
    fireEvent.click(within(requests).getByRole('button', { name: 'Try again' }));
    await waitFor(() => expect(requests).not.toBeInTheDocument());
  });

  test('what failed offline loads again when the connection is back (WPR-051)', async () => {
    home({ 'GET /api/matches/twins': [failure(500, 'internal'), twins] });
    renderApp('/', { as: user() });
    await screen.findByTestId('W-HOME-01.twins.error');
    fireEvent(window, new Event('online'));
    expect(await screen.findByTestId('W-HOME-01.twins')).toBeInTheDocument();
  });

  test('a ticket has its poster (FR-14.4), on the day also the ticket page (WDI-026)', async () => {
    const film = { ...ticket().film, poster_path: '/kairo.jpg' };
    home({
      'GET /api/film-events/tickets': json([
        ticket({
          film,
          starts_at: '2026-11-14T20:30:00Z',
          ticket_url: 'https://tickets.example/kairo',
        }),
        ticket({ id: 'e-2', film }),
      ]),
    });
    renderApp('/', { as: user() });

    const tickets = await screen.findByTestId('W-HOME-01.tickets');
    expect(within(tickets).getByRole('link', { name: /Open ticket page/ })).toHaveAttribute(
      'href',
      'https://tickets.example/kairo',
    );
    expect(tickets.querySelectorAll('img')).toHaveLength(2);
    expect(within(tickets).getAllByRole('link', { name: /Open ticket page/ })).toHaveLength(1);
  });

  test('Coming soon marks the films of my watchlist (WDI-028)', async () => {
    home({
      'GET /api/recommendations/for-you': failure(500, 'internal'),
      'GET /api/profiles/me/films?ids=9100001': json({
        films: [{ film_id: 9100001, watched: false, viewings: 0, on_watchlist: true }],
      }),
    });
    renderApp('/', { as: user() });
    expect(await screen.findByText('From your watchlist')).toBeInTheDocument();
  });

  test('match requests have their title; the first Home has one Rate films (WDI-034)', async () => {
    home({
      'GET /api/rooms/mine': json([]),
      'GET /api/film-events/tickets': json([]),
      'GET /api/matches/twins': json({ status: 'too_few_ratings', ratings_needed: 10, twins: [] }),
      'GET /api/recommendations/for-you': json({
        source: 'popular',
        reason: 'too_few_ratings',
        ratings: 0,
        ratings_needed: 10,
        films: [{ id: 27205, title: 'Inception', poster_path: null, release_year: 2010 }],
      }),
    });
    renderApp('/', { as: user() });
    await screen.findByTestId('W-HOME-01.welcome');
    await screen.findByTestId('W-HOME-01.for-you.27205');
    expect(screen.getAllByRole('link', { name: 'Rate films' })).toHaveLength(1);
  });

  test('the match requests card stands under its title (WDI-034)', async () => {
    home();
    renderApp('/', { as: user() });
    await screen.findByTestId('W-HOME-01.match-requests');
    expect(screen.getByRole('heading', { name: 'Match requests' })).toBeInTheDocument();
  });
});
