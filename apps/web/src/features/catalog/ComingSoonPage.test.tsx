import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { GENRES, requested, stubApi } from './testing.ts';

function upcoming(id: number, title: string, date: string, turkish = true, genres = ['Drama']) {
  return {
    id,
    title,
    original_title: title,
    poster_path: null,
    genres,
    release_date: date,
    turkish_date: turkish,
  };
}

const LONG_LIGHT = upcoming(1, 'The Long Light', '2026-11-20');
const NORTHBOUND = upcoming(2, 'Northbound', '2026-12-04', true, ['Thriller']);
const GLASS = upcoming(3, 'Glass Harbour', '2026-12-19', false, ['Science Fiction', 'Drama']);
const PAPER = upcoming(4, 'Paper Moons', '2027-01-08', true, ['Comedy']);

const page = (films: unknown[], hasMore = false, n = 1) => ({ films, page: n, has_more: hasMore });

function open(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

test('W-SOON-01: the wall groups films by month, nearest first, with their dates (FR-06.2)', async () => {
  stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([LONG_LIGHT, NORTHBOUND, GLASS]),
  });

  open('/coming-soon');

  expect(await screen.findByRole('heading', { name: 'Coming soon', level: 1 })).toBeInTheDocument();
  expect(screen.getByText('Turkish release dates, nearest first')).toBeInTheDocument();
  const november = await screen.findByRole('region', { name: 'November 2026' });
  expect(within(november).getByText('1 film')).toBeInTheDocument();
  expect(within(november).getByRole('link', { name: /The Long Light/ })).toHaveAttribute(
    'href',
    '/film/1',
  );
  expect(within(november).getByText('Fri 20 Nov 2026')).toBeInTheDocument();
  // The badge on the poster says the same in short.
  expect(within(november).getByText('20 Nov')).toHaveAttribute('aria-hidden', 'true');

  const december = screen.getByRole('region', { name: 'December 2026' });
  expect(within(december).getByText('2 films')).toBeInTheDocument();
  const titles = within(december)
    .getAllByRole('link')
    .map((link) => link.textContent);
  expect(titles[0]).toMatch(/Northbound/);
  expect(titles[1]).toMatch(/Glass Harbour/);
  expect(within(december).getByText('Thriller')).toBeInTheDocument();
  expect(screen.getByTestId('W-SOON-01.attribution')).toHaveTextContent(
    'This product uses the TMDB API but is not endorsed or certified by TMDB.',
  );
});

test('W-SOON-01: a film without a Turkish date carries the Worldwide date label (FR-06.3)', async () => {
  stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([NORTHBOUND, GLASS]),
  });

  open('/coming-soon');

  const glass = await screen.findByRole('link', { name: /Glass Harbour/ });
  expect(within(glass).getByText('Worldwide date')).toBeInTheDocument();
  expect(within(glass).getByText('Sat 19 Dec 2026')).toBeInTheDocument();
  const northbound = screen.getByRole('link', { name: /Northbound/ });
  expect(within(northbound).queryByText('Worldwide date')).not.toBeInTheDocument();
});

test('W-SOON-01: a genre chip narrows the wall and is kept in the address (FR-06.4)', async () => {
  const fetchMock = stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([LONG_LIGHT, PAPER]),
    '/api/releases/upcoming?genre=35': page([PAPER]),
  });

  const router = open('/coming-soon');

  await screen.findByRole('link', { name: /The Long Light/ });
  expect(screen.getByRole('button', { name: 'All' })).toHaveAttribute('aria-pressed', 'true');
  await userEvent.click(await screen.findByRole('button', { name: 'Comedy' }));

  expect(await screen.findByRole('link', { name: /Paper Moons/ })).toBeInTheDocument();
  expect(screen.queryByRole('link', { name: /The Long Light/ })).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Comedy' })).toHaveAttribute('aria-pressed', 'true');
  expect(router.state.location.search).toBe('?genre=35');
  expect(requested(fetchMock)).toContain('/api/releases/upcoming?genre=35');
});

test('W-SOON-01: a genre id that is not a number is not sent to the API', async () => {
  const fetchMock = stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([LONG_LIGHT]),
  });

  open('/coming-soon?genre=drama');

  expect(await screen.findByRole('link', { name: /The Long Light/ })).toBeInTheDocument();
  expect(requested(fetchMock).filter((path) => path.includes('drama'))).toEqual([]);
});

test('W-SOON-01: more films load 20 at a time, then the end of the list shows (FR-06.2)', async () => {
  stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([LONG_LIGHT], true),
    '/api/releases/upcoming?page=2': page([PAPER], false, 2),
  });

  open('/coming-soon');

  await screen.findByRole('link', { name: /The Long Light/ });
  expect(screen.queryByText('That’s everything announced so far.')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Load more' }));

  expect(await screen.findByRole('link', { name: /Paper Moons/ })).toBeInTheDocument();
  expect(screen.getByRole('link', { name: /The Long Light/ })).toBeInTheDocument();
  expect(screen.getByText('— End of reel —')).toBeInTheDocument();
  expect(screen.getByText('That’s everything announced so far.')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Load more' })).not.toBeInTheDocument();
});

test('W-SOON-01: a failed next page keeps the films shown and offers to try again', async () => {
  const fetchMock = stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([LONG_LIGHT], true),
  });

  open('/coming-soon');

  await screen.findByRole('link', { name: /The Long Light/ });
  fetchMock.mockImplementationOnce(async () => {
    throw new TypeError('offline');
  });
  await userEvent.click(screen.getByRole('button', { name: 'Load more' }));

  expect(await screen.findByText('Couldn’t load more films.')).toBeInTheDocument();
  expect(screen.getByRole('link', { name: /The Long Light/ })).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Try again' })).toBeInTheDocument();
});

test('W-SOON-01: an empty genre says so and goes back to all genres', async () => {
  stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([LONG_LIGHT]),
    '/api/releases/upcoming?genre=10749': page([]),
  });

  const router = open('/coming-soon?genre=10749');

  expect(
    await screen.findByRole('heading', { name: 'No romance coming soon' }),
  ).toBeInTheDocument();
  expect(screen.getByText('Nothing in this genre is announced yet.')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Show all genres' }));

  expect(await screen.findByRole('link', { name: /The Long Light/ })).toBeInTheDocument();
  expect(router.state.location.search).toBe('');
});

test('W-SOON-01: a failed first load offers to try again', async () => {
  const fetchMock = stubApi({ '/api/releases/upcoming/genres': GENRES });
  vi.spyOn(console, 'error').mockImplementation(() => {});

  open('/coming-soon');

  expect(await screen.findByRole('heading', { name: "Couldn't load this." })).toBeInTheDocument();
  fetchMock.mockImplementation(async (input: RequestInfo | URL) =>
    Response.json(String(input) === '/api/releases/upcoming/genres' ? GENRES : page([NORTHBOUND])),
  );
  await userEvent.click(screen.getByRole('button', { name: 'Try again' }));

  expect(await screen.findByRole('link', { name: /Northbound/ })).toBeInTheDocument();
});

test('W-SOON-01: the list view shows the same films as rows', async () => {
  stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([NORTHBOUND, GLASS]),
  });

  open('/coming-soon');

  await screen.findByRole('link', { name: /Northbound/ });
  expect(screen.getByRole('radio', { name: 'Wall' })).toBeChecked();
  await userEvent.click(screen.getByRole('radio', { name: 'List' }));

  expect(screen.getByRole('radio', { name: 'List' })).toBeChecked();
  const december = screen.getByRole('region', { name: 'December 2026' });
  expect(within(december).getAllByRole('link')).toHaveLength(2);
  // The row shows weekday and day; the whole date is read out.
  expect(
    within(december).getByRole('link', { name: /Northbound.*4 Dec 2026/ }),
  ).toBeInTheDocument();
  expect(within(december).getByText('4')).toHaveAttribute('aria-hidden', 'true');
  expect(within(december).getByText('Worldwide date')).toBeInTheDocument();
});

test('the header of a guest links to Coming soon', async () => {
  signOutLocally();
  stubApi({ '/api/releases/upcoming/genres': GENRES, '/api/releases/upcoming': page([]) });

  open('/coming-soon');

  const header = screen.getByRole('banner');
  expect(within(header).getByRole('link', { name: 'Coming soon' })).toHaveAttribute(
    'href',
    '/coming-soon',
  );
});

test('W-SOON-01: a next page that answers after a genre change does not replace the new wall', async () => {
  let answerPage2: (response: Response) => void = () => {};
  const answers: Record<string, unknown> = {
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([LONG_LIGHT], true),
    '/api/releases/upcoming?genre=35': page([PAPER]),
  };
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL) => {
      const path = String(input);
      if (path === '/api/releases/upcoming?page=2') {
        return new Promise<Response>((resolve) => {
          answerPage2 = resolve;
        });
      }
      return Response.json(answers[path]);
    }),
  );

  open('/coming-soon');

  await screen.findByRole('link', { name: /The Long Light/ });
  await userEvent.click(screen.getByRole('button', { name: 'Load more' }));
  await userEvent.click(await screen.findByRole('button', { name: 'Comedy' }));
  expect(await screen.findByRole('link', { name: /Paper Moons/ })).toBeInTheDocument();

  answerPage2(Response.json(page([NORTHBOUND], false, 2)));
  await new Promise((resolve) => setTimeout(resolve, 50));

  expect(screen.getByRole('link', { name: /Paper Moons/ })).toBeInTheDocument();
  expect(screen.queryByRole('link', { name: /Northbound/ })).not.toBeInTheDocument();
  expect(screen.queryByRole('status')).not.toBeInTheDocument();
});

test('the list view and the loaded pages are there again after Back', async () => {
  const fetchMock = stubApi({
    '/api/releases/upcoming/genres': GENRES,
    '/api/releases/upcoming': page([LONG_LIGHT], true),
    '/api/releases/upcoming?page=2': page([NORTHBOUND], false, 2),
  });
  const router = open('/coming-soon');
  await userEvent.click(await screen.findByRole('button', { name: 'Load more' }));
  await screen.findByRole('link', { name: /Northbound/ });
  await userEvent.click(screen.getByRole('radio', { name: 'List' }));
  expect(router.state.location.search).toBe('?view=list');

  await userEvent.click(screen.getByRole('link', { name: /Northbound/ }));
  await waitFor(() => expect(router.state.location.pathname).toBe('/film/2'));
  await router.navigate(-1);

  expect(await screen.findByRole('link', { name: /Northbound/ })).toBeInTheDocument();
  expect(screen.getByRole('link', { name: /The Long Light/ })).toBeInTheDocument();
  expect(screen.getByRole('radio', { name: 'List' })).toBeChecked();
  const walls = requested(fetchMock).filter((path) => path === '/api/releases/upcoming');
  expect(walls).toHaveLength(1);
});
