import type { Schemas } from '@solaris/api-types';
import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { setUser, signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';

const PAST_LIVES: Schemas['FilmPageDto'] = {
  film: {
    id: 666277,
    title: 'Past Lives',
    original_title: '패스트 라이브즈',
    release_year: 2023,
    runtime_minutes: 106,
    poster_path: '/k3waqVXSnvCZWfJYNtdamTgTtTA.jpg',
    genres: ['Drama', 'Romance'],
    directors: [{ id: 1599133, name: 'Celine Song' }],
    release_date: '2023-06-02',
    turkish_date: false,
    upcoming: false,
  },
  details: {
    overview: 'Two childhood friends are separated when one family emigrates.',
    backdrop_path: '/backdrop.jpg',
    cast: [
      { id: 1253360, name: 'Greta Lee', character: 'Nora', profile_path: '/greta.jpg' },
      { id: 1253361, name: 'Teo Yoo', character: 'Hae Sung', profile_path: null },
    ],
    platforms: [
      {
        key: 'prime_video',
        name: 'Prime Video',
        kinds: ['stream'],
        search_url: 'https://www.primevideo.com/search?phrase=Past%20Lives',
      },
      {
        key: 'netflix',
        name: 'Netflix',
        kinds: ['stream'],
        search_url: 'https://www.netflix.com/search?q=Past%20Lives',
      },
    ],
  },
};

/** Answers `fetch` from a map of API paths; any other path answers `404 not_found`. */
function stubApi(answers: Record<string, unknown>) {
  const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
    const path = String(input);
    if (path in answers) return Response.json(answers[path]);
    return Response.json({ error: { code: 'not_found', message: 'Not found.' } }, { status: 404 });
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

// A guest, unless the test signs in: the page waits until the session is known.
beforeEach(() => signOutLocally());
afterEach(() => signOutLocally());

function open(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

test('W-FILM-01: the film page shows the film, its people and the TMDB attribution (FR-05.3)', async () => {
  const fetchMock = stubApi({ '/api/films/666277': PAST_LIVES });

  open('/film/666277');

  expect(await screen.findByRole('heading', { level: 1, name: 'Past Lives' })).toBeInTheDocument();
  expect(fetchMock).toHaveBeenCalledWith('/api/films/666277', expect.anything());
  expect(screen.getByRole('img', { name: 'Past Lives poster' })).toHaveAttribute(
    'src',
    'https://image.tmdb.org/t/p/w342/k3waqVXSnvCZWfJYNtdamTgTtTA.jpg',
  );
  expect(screen.getByRole('link', { name: 'Celine Song' })).toHaveAttribute(
    'href',
    '/person/1599133',
  );

  const facts = screen.getByRole('list', { name: 'Film facts' });
  expect(within(facts).getByText('2023')).toBeInTheDocument();
  expect(within(facts).getByText('1 h 46 min')).toBeInTheDocument();
  expect(within(facts).getByText('Drama, Romance')).toBeInTheDocument();
  expect(within(facts).getByText('패스트 라이브즈')).toBeInTheDocument();

  expect(screen.getByText(/Two childhood friends are separated/)).toBeInTheDocument();

  const cast = screen.getByRole('region', { name: 'Cast' });
  expect(within(cast).getByRole('link', { name: /Greta Lee/ })).toHaveAttribute(
    'href',
    '/person/1253360',
  );
  expect(within(cast).getByText('Nora')).toBeInTheDocument();
  expect(within(cast).getByText('Hae Sung')).toBeInTheDocument();

  expect(
    screen.getByText('This product uses the TMDB API but is not endorsed or certified by TMDB.'),
  ).toBeInTheDocument();
});

test('the original title is left out when it is the same as the title', async () => {
  stubApi({
    '/api/films/666277': {
      ...PAST_LIVES,
      film: { ...PAST_LIVES.film, original_title: 'Past Lives' },
    },
  });

  open('/film/666277');

  const facts = await screen.findByRole('list', { name: 'Film facts' });
  expect(within(facts).queryByText('Original title')).not.toBeInTheDocument();
});

test('"Where to watch" lists the platforms, each opening a search in a new tab (FR-05.7, FR-05.8)', async () => {
  stubApi({ '/api/films/666277': PAST_LIVES });

  open('/film/666277');

  const where = await screen.findByRole('region', { name: 'Where to watch' });
  expect(within(where).getByText('Turkey')).toBeInTheDocument();
  const links = within(within(where).getByRole('list')).getAllByRole('link');
  // In the order the API gives them.
  expect(links.map((link) => link.getAttribute('aria-label'))).toEqual([
    'Prime Video, search opens in a new tab',
    'Netflix, search opens in a new tab',
  ]);
  const netflix = within(where).getByRole('link', { name: 'Netflix, search opens in a new tab' });
  expect(netflix).toHaveAttribute('href', 'https://www.netflix.com/search?q=Past%20Lives');
  expect(netflix).toHaveAttribute('target', '_blank');
  expect(netflix).toHaveAttribute('rel', 'noopener noreferrer');
  expect(within(where).getByText('Where to watch data by JustWatch')).toBeInTheDocument();
});

const member = (country: string): Schemas['Me'] => ({
  id: '0190e6c0-0000-7000-8000-000000000001',
  email: 'deniz@solaris.test',
  username: 'deniz',
  role: 'user',
  country,
  created_at: '2026-11-01T00:00:00Z',
  google_linked: false,
  has_password: true,
  passkey_count: 0,
});

test('"Where to watch" follows the member\'s country and offers to change it (FR-05.10)', async () => {
  signIn('token', member('DE'));
  const fetchMock = stubApi({
    '/api/films/666277?country=DE': PAST_LIVES,
    '/api/films/666277?country=FR': PAST_LIVES,
  });

  open('/film/666277');

  const where = await screen.findByRole('region', { name: 'Where to watch' });
  expect(within(where).getByText('Germany')).toBeInTheDocument();
  expect(within(where).getByRole('link', { name: 'Change country' })).toHaveAttribute(
    'href',
    '/settings/region',
  );

  act(() => setUser(member('FR')));

  expect(await screen.findByText('France')).toBeInTheDocument();
  expect(fetchMock).toHaveBeenCalledWith('/api/films/666277?country=FR', expect.anything());
});

test('a guest sees Turkey and can log in to change it (FR-05.10)', async () => {
  stubApi({ '/api/films/666277': PAST_LIVES });

  open('/film/666277');

  const where = await screen.findByRole('region', { name: 'Where to watch' });
  expect(within(where).getByText('Turkey')).toBeInTheDocument();
  expect(within(where).getByRole('link', { name: 'Log in to change' })).toHaveAttribute(
    'href',
    '/login?next=%2Ffilm%2F666277',
  );
});

test('"Where to watch" is hidden when the film is on none of the platforms (FR-05.11)', async () => {
  stubApi({
    '/api/films/666277': {
      ...PAST_LIVES,
      details: { ...PAST_LIVES.details!, platforms: [] },
    },
  });

  open('/film/666277');

  expect(await screen.findByRole('heading', { level: 1, name: 'Past Lives' })).toBeInTheDocument();
  expect(screen.queryByRole('region', { name: 'Where to watch' })).not.toBeInTheDocument();
});

test('without details the basics show with a notice, not an error (FR-05.14, NFR-21)', async () => {
  stubApi({ '/api/films/666277': { ...PAST_LIVES, details: null } });

  open('/film/666277');

  expect(await screen.findByRole('heading', { level: 1, name: 'Past Lives' })).toBeInTheDocument();
  expect(screen.getByText('2023')).toBeInTheDocument();
  expect(screen.getByText('Drama, Romance')).toBeInTheDocument();
  expect(
    screen.getByText(
      "The overview, cast and where to watch can't be loaded right now. Try again later.",
    ),
  ).toBeInTheDocument();
  expect(screen.queryByRole('region', { name: 'Cast' })).not.toBeInTheDocument();
  expect(screen.queryByRole('region', { name: 'Where to watch' })).not.toBeInTheDocument();
});

test('an unknown film shows "Nothing here" (UC-05.1 E2)', async () => {
  stubApi({});

  open('/film/1');

  expect(await screen.findByRole('heading', { name: 'Nothing here' })).toBeInTheDocument();
  expect(
    screen.getByText("This page doesn't exist, or it's no longer available."),
  ).toBeInTheDocument();
});

test('an address that is not a film id shows "Nothing here" without asking the API', async () => {
  const fetchMock = stubApi({});

  open('/film/past-lives');

  expect(await screen.findByRole('heading', { name: 'Nothing here' })).toBeInTheDocument();
  expect(fetchMock).not.toHaveBeenCalled();
});

test('a failed load says so and "Try again" loads the film again', async () => {
  const fetchMock = vi
    .fn()
    .mockRejectedValueOnce(new TypeError('network down'))
    .mockResolvedValue(Response.json(PAST_LIVES));
  vi.stubGlobal('fetch', fetchMock);
  const user = userEvent.setup();

  open('/film/666277');

  expect(await screen.findByRole('heading', { name: "Couldn't load this." })).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Try again' }));
  expect(await screen.findByRole('heading', { level: 1, name: 'Past Lives' })).toBeInTheDocument();
});

const ALSO_LIKED = '/api/recommendations/films/666277/also-liked';
const AFTERSUN: Schemas['FilmCard'] = {
  id: 965150,
  title: 'Aftersun',
  release_year: 2022,
  poster_path: '/aftersun.jpg',
};

test('"People who liked this also liked" sits between the cast and the reviews (W-FILM-01, FR-10.2)', async () => {
  stubApi({ '/api/films/666277': PAST_LIVES, [ALSO_LIKED]: { films: [AFTERSUN] } });

  open('/film/666277');

  const shelf = await screen.findByTestId('W-FILM-01.also-liked');
  expect(
    within(shelf).getByRole('heading', { name: 'People who liked this also liked' }),
  ).toBeInTheDocument();
  const tile = screen.getByTestId('W-FILM-01.also-liked.965150');
  expect(tile).toHaveAttribute('href', '/film/965150');
  // The attribution stays last (FR-05.3, NFR-28).
  const cast = screen.getByRole('region', { name: 'Cast' });
  const attribution = screen.getByText(
    'This product uses the TMDB API but is not endorsed or certified by TMDB.',
  );
  expect(cast.compareDocumentPosition(shelf) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(
    shelf.compareDocumentPosition(attribution) & Node.DOCUMENT_POSITION_FOLLOWING,
  ).toBeTruthy();
});

/** Like `stubApi`, but the "also liked" request gets `alsoLiked` (other unknown paths: 404). */
function stubFilmWithAlsoLiked(alsoLiked: () => Promise<Response>) {
  const fetchMock = vi.fn(async (input: RequestInfo | URL) => {
    const path = String(input);
    if (path === ALSO_LIKED) return alsoLiked();
    if (path === '/api/films/666277') return Response.json(PAST_LIVES);
    return Response.json({ error: { code: 'not_found', message: 'Not found.' } }, { status: 404 });
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

test('the film shows while "also liked" is still loading', async () => {
  // The request never answers.
  stubFilmWithAlsoLiked(() => new Promise<Response>(() => {}));

  open('/film/666277');

  await screen.findByRole('heading', { level: 1, name: 'Past Lives' });
  expect(screen.queryByTestId('W-FILM-01.also-liked')).not.toBeInTheDocument();
});

test('a failed "also liked" list leaves no trace on the film page', async () => {
  const fetchMock = stubFilmWithAlsoLiked(async () =>
    Response.json({ error: { code: 'internal', message: 'boom' } }, { status: 500 }),
  );

  open('/film/666277');

  await screen.findByRole('heading', { level: 1, name: 'Past Lives' });
  await vi.waitFor(() => expect(fetchMock).toHaveBeenCalledWith(ALSO_LIKED, expect.anything()));
  expect(screen.queryByTestId('W-FILM-01.also-liked')).not.toBeInTheDocument();
  expect(screen.queryByText(/couldn't load/i)).not.toBeInTheDocument();
});

test('a tile opens its film, whose page asks for its own "also liked"', async () => {
  const AFTERSUN_PAGE: Schemas['FilmPageDto'] = {
    film: { ...PAST_LIVES.film, id: 965150, title: 'Aftersun', original_title: 'Aftersun' },
    details: null,
  };
  const fetchMock = stubApi({
    '/api/films/666277': PAST_LIVES,
    [ALSO_LIKED]: { films: [AFTERSUN] },
    '/api/films/965150': AFTERSUN_PAGE,
    '/api/recommendations/films/965150/also-liked': { films: [] },
  });
  const user = userEvent.setup();

  open('/film/666277');
  await user.click(await screen.findByTestId('W-FILM-01.also-liked.965150'));

  expect(await screen.findByRole('heading', { level: 1, name: 'Aftersun' })).toBeInTheDocument();
  await vi.waitFor(() =>
    expect(fetchMock).toHaveBeenCalledWith(
      '/api/recommendations/films/965150/also-liked',
      expect.anything(),
    ),
  );
  // Aftersun's list is empty: the old film's shelf does not stay on the page.
  expect(screen.queryByTestId('W-FILM-01.also-liked')).not.toBeInTheDocument();
});

test('"Where to watch" comes after the overview and before the cast and the reviews', async () => {
  stubApi({ '/api/films/666277': PAST_LIVES });

  open('/film/666277');

  const where = await screen.findByRole('region', { name: 'Where to watch' });
  const before = (first: Element, second: Element) =>
    Boolean(first.compareDocumentPosition(second) & Node.DOCUMENT_POSITION_FOLLOWING);
  expect(before(screen.getByTestId('W-FILM-01.overview'), where)).toBe(true);
  expect(before(where, screen.getByRole('region', { name: 'Cast' }))).toBe(true);
  expect(before(where, screen.getByTestId('W-FILM-01.reviews'))).toBe(true);
});
