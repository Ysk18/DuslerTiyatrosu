import type { Schemas } from '@solaris/api-types';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { recommenderRoutes } from './routes.tsx';

type Handler = () => Response;

/** A fake API: `fetch` answers from `routes` by "METHOD /path" and records the calls. */
function fakeApi(routes: Record<string, Handler>) {
  const calls: string[] = [];
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
      const key = `${init.method ?? 'GET'} ${String(input)}`;
      calls.push(key);
      const route = routes[key];
      return route ? route() : new Response('no such route in the test', { status: 404 });
    }),
  );
  return { calls };
}

const json =
  (body: unknown, status = 200) =>
  () =>
    Response.json(body, { status });
const error = (status: number, code: string) => json({ error: { code, message: code } }, status);

const deniz: Schemas['UserCard'] = { id: 'u-deniz', username: 'deniz', verified: true };
const cem: Schemas['UserCard'] = { id: 'u-cem', username: 'cem', verified: false };
const moonlight: Schemas['FilmCard'] = {
  id: 376867,
  title: 'Moonlight',
  release_year: 2016,
  poster_path: '/moon.jpg',
};
const stalker: Schemas['FilmCard'] = {
  id: 1398,
  title: 'Stalker',
  release_year: 1979,
  poster_path: null,
};

const list: Schemas['TwinList'] = {
  status: 'ready',
  ratings_needed: 0,
  twins: [
    {
      user: deniz,
      match_percent: 87,
      relation: 'none',
      shared_favorites: [moonlight],
      shared_favorites_count: 6,
    },
    {
      user: cem,
      match_percent: 41,
      relation: 'none',
      shared_favorites: [],
      shared_favorites_count: 0,
    },
  ],
};

function renderAt(path: string) {
  const router = createMemoryRouter(recommenderRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

test('lists the twins best first with name, tick, match percent and shared favorites', async () => {
  fakeApi({ 'GET /api/matches/twins': json(list) });

  renderAt('/twins');

  const twins = await screen.findByRole('list', { name: 'Your film twins' });
  const cards = Array.from(twins.children) as HTMLElement[];
  expect(cards).toHaveLength(2);
  expect(within(cards[0]).getByText('deniz')).toBeInTheDocument();
  expect(within(cards[0]).getByRole('img', { name: 'Verified' })).toBeInTheDocument();
  expect(within(cards[0]).getByLabelText('87 percent match')).toBeInTheDocument();
  expect(within(cards[0]).getByText('6 shared favorites')).toBeInTheDocument();
  expect(within(cards[0]).getByRole('img', { name: 'Moonlight (2016)' })).toHaveAttribute(
    'src',
    'https://image.tmdb.org/t/p/w185/moon.jpg',
  );
  // No tick for an account that is not verified.
  expect(within(cards[1]).queryByRole('img', { name: 'Verified' })).not.toBeInTheDocument();
  expect(within(cards[1]).getByText('No shared favorites yet')).toBeInTheDocument();
});

test('a selected twin shows their detail next to the list', async () => {
  fakeApi({
    'GET /api/matches/twins': json(list),
    'GET /api/matches/twins/u-deniz': json({
      user: deniz,
      match_percent: 87,
      relation: 'none',
      shared_favorites: [moonlight],
      loved_unseen: [stalker],
      films_hidden: false,
    } satisfies Schemas['TwinDetail']),
  });

  renderAt('/twins/u-deniz');

  const panel = await screen.findByRole('complementary', { name: 'Twin detail' });
  expect(await within(panel).findByRole('heading', { name: /deniz/ })).toBeInTheDocument();
  expect(within(panel).getByRole('list', { name: 'Shared favorites' })).toBeInTheDocument();
  // A film without a poster still shows its title.
  expect(
    within(within(panel).getByRole('list', { name: "They loved, you haven't seen" })).getByRole(
      'img',
      { name: 'Stalker (1979)' },
    ),
  ).toBeInTheDocument();
  const link = within(await screen.findByRole('list', { name: 'Your film twins' })).getByRole(
    'link',
    {
      name: /deniz/,
    },
  );
  expect(link).toHaveAttribute('aria-current', 'true');
});

test("the twin detail links to the twin's cinema (UI-029)", async () => {
  fakeApi({
    'GET /api/matches/twins': json(list),
    'GET /api/matches/twins/u-deniz': json({
      user: deniz,
      match_percent: 87,
      relation: 'none',
      shared_favorites: [],
      loved_unseen: [],
      films_hidden: false,
    } satisfies Schemas['TwinDetail']),
  });

  renderAt('/twins/u-deniz');

  const panel = await screen.findByRole('complementary', { name: 'Twin detail' });
  expect(await within(panel).findByRole('link', { name: 'Visit cinema' })).toHaveAttribute(
    'href',
    '/u/deniz',
  );
});

test('every poster on the twins page opens its film page (UI-030)', async () => {
  fakeApi({
    'GET /api/matches/twins': json(list),
    'GET /api/matches/twins/u-deniz': json({
      user: deniz,
      match_percent: 87,
      relation: 'none',
      shared_favorites: [moonlight],
      loved_unseen: [stalker],
      films_hidden: false,
    } satisfies Schemas['TwinDetail']),
  });

  renderAt('/twins/u-deniz');

  const cards = await screen.findByRole('list', { name: 'Your film twins' });
  expect(within(cards).getByRole('link', { name: 'Moonlight (2016)' })).toHaveAttribute(
    'href',
    '/film/376867',
  );
  const panel = await screen.findByRole('complementary', { name: 'Twin detail' });
  const unseen = await within(panel).findByRole('list', { name: "They loved, you haven't seen" });
  expect(within(unseen).getByRole('link', { name: 'Stalker (1979)' })).toHaveAttribute(
    'href',
    '/film/1398',
  );
});

/** A window narrower than 1280 px, where the detail opens as a sheet (UI-034). */
function narrowWindow() {
  vi.stubGlobal(
    'matchMedia',
    vi.fn((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })),
  );
}

const denizDetail = json({
  user: deniz,
  match_percent: 87,
  relation: 'none',
  shared_favorites: [moonlight],
  loved_unseen: [stalker],
  films_hidden: false,
} satisfies Schemas['TwinDetail']);

test('below 1280 px a selected twin opens as a sheet over the list (UI-034)', async () => {
  narrowWindow();
  fakeApi({ 'GET /api/matches/twins': json(list), 'GET /api/matches/twins/u-deniz': denizDetail });

  const router = renderAt('/twins/u-deniz');

  const sheet = await screen.findByRole('dialog', { name: 'Twin detail' });
  expect(sheet).toHaveAttribute('aria-modal', 'true');
  expect(await within(sheet).findByRole('heading', { name: /deniz/ })).toBeInTheDocument();
  expect(screen.queryByRole('complementary', { name: 'Twin detail' })).not.toBeInTheDocument();
  const close = within(sheet).getByRole('button', { name: 'Close' });
  expect(close).toHaveFocus();

  fireEvent.click(close);
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  expect(router.state.location.pathname).toBe('/twins');
});

test('Escape closes the twin sheet', async () => {
  narrowWindow();
  fakeApi({ 'GET /api/matches/twins': json(list), 'GET /api/matches/twins/u-deniz': denizDetail });

  const router = renderAt('/twins/u-deniz');
  await screen.findByRole('dialog', { name: 'Twin detail' });

  fireEvent.keyDown(document, { key: 'Escape' });
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  expect(router.state.location.pathname).toBe('/twins');
});

test('Escape on a confirmation inside the sheet closes only the confirmation', async () => {
  narrowWindow();
  fakeApi({
    'GET /api/matches/twins': json({
      ...list,
      twins: list.twins.map((twin) => ({ ...twin, relation: 'request_received' as const })),
    }),
    'GET /api/matches/twins/u-deniz': denizDetail,
  });

  const router = renderAt('/twins/u-deniz');
  const sheet = await screen.findByRole('dialog', { name: 'Twin detail' });
  await within(sheet).findByRole('heading', { name: /deniz/ });
  fireEvent.click(within(sheet).getByRole('button', { name: /Decline/ }));
  await screen.findByRole('dialog', { name: /Decline deniz/ });

  fireEvent.keyDown(document, { key: 'Escape' });
  await waitFor(() =>
    expect(screen.queryByRole('dialog', { name: /Decline deniz/ })).not.toBeInTheDocument(),
  );
  expect(screen.getByRole('dialog', { name: 'Twin detail' })).toBeInTheDocument();
  expect(router.state.location.pathname).toBe('/twins/u-deniz');
});

test('a twin whose diary is private shows no films', async () => {
  fakeApi({
    'GET /api/matches/twins': json(list),
    'GET /api/matches/twins/u-deniz': json({
      user: deniz,
      match_percent: 87,
      relation: 'none',
      shared_favorites: [],
      loved_unseen: [],
      films_hidden: true,
    } satisfies Schemas['TwinDetail']),
  });

  renderAt('/twins/u-deniz');

  const panel = await screen.findByRole('complementary', { name: 'Twin detail' });
  expect(
    await within(panel).findByText("deniz keeps their diary private, so their films aren't shown."),
  ).toBeInTheDocument();
  expect(within(panel).queryByRole('list', { name: 'Shared favorites' })).not.toBeInTheDocument();
});

test('a user who is no longer on the list gets a way back', async () => {
  fakeApi({
    'GET /api/matches/twins': json(list),
    'GET /api/matches/twins/u-gone': error(404, 'not_found'),
  });

  renderAt('/twins/u-gone');

  const panel = await screen.findByRole('complementary', { name: 'Twin detail' });
  expect(await within(panel).findByRole('link', { name: 'Back to your twins' })).toHaveAttribute(
    'href',
    '/twins',
  );
});

test('a failed list says so instead of an empty page', async () => {
  fakeApi({ 'GET /api/matches/twins': error(500, 'internal') });

  renderAt('/twins');

  expect(await screen.findByRole('alert')).toHaveTextContent('Something went wrong');
});

test('a visitor who is not signed in is asked to log in, and nothing is requested', async () => {
  signOutLocally();
  const server = fakeApi({ 'GET /api/matches/twins': json(list) });

  renderAt('/twins');

  expect(await screen.findByText('Log in to find your film twins.')).toBeInTheDocument();
  expect(server.calls).toEqual([]);
});
