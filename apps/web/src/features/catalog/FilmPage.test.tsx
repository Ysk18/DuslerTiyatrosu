import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test, vi } from 'vitest';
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
        search_url: 'https://www.primevideo.com/search?phrase=Past%20Lives',
      },
      {
        key: 'netflix',
        name: 'Netflix',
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
  const links = within(where).getAllByRole('link');
  // In the order the API gives them.
  expect(links.map((link) => link.textContent)).toEqual(['Prime Video', 'Netflix']);
  const netflix = within(where).getByRole('link', { name: 'Netflix, search opens in a new tab' });
  expect(netflix).toHaveAttribute('href', 'https://www.netflix.com/search?q=Past%20Lives');
  expect(netflix).toHaveAttribute('target', '_blank');
  expect(netflix).toHaveAttribute('rel', 'noopener noreferrer');
  expect(within(where).getByText('Where to watch data by JustWatch')).toBeInTheDocument();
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
