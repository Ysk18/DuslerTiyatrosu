import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { recommenderRoutes } from './routes.tsx';

type Handler = () => Response;

/** `fetch` answers each "METHOD /path" from its handlers in turn, repeating the last one. */
function fakeApi(routes: Record<string, Handler[]>) {
  const served = new Map<string, number>();
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
      const key = `${init.method ?? 'GET'} ${String(input)}`;
      const handlers = routes[key];
      if (!handlers) return new Response('no such route in the test', { status: 404 });
      const index = served.get(key) ?? 0;
      served.set(key, index + 1);
      return handlers[Math.min(index, handlers.length - 1)]();
    }),
  );
}

const json = (body: unknown) => () => Response.json(body);
const noContent = () => new Response(null, { status: 204 });

const deniz: Schemas['UserCard'] = { id: 'u-deniz', username: 'deniz', verified: false };

function list(relation: Schemas['Relation']): Schemas['TwinList'] {
  return {
    status: 'ready',
    ratings_needed: 0,
    twins: [
      { user: deniz, match_percent: 87, relation, shared_favorites: [], shared_favorites_count: 0 },
    ],
  };
}

// The detail is fetched once; its relation is the one from before the action.
const detail: Schemas['TwinDetail'] = {
  user: deniz,
  match_percent: 87,
  relation: 'none',
  shared_favorites: [],
  loved_unseen: [],
  films_hidden: false,
};

function renderAt(path: string) {
  render(
    <RouterProvider router={createMemoryRouter(recommenderRoutes, { initialEntries: [path] })} />,
  );
}

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

test('a request sent from the detail panel shows as sent in the panel', async () => {
  fakeApi({
    'GET /api/matches/twins': [json(list('none')), json(list('request_sent'))],
    'GET /api/matches/twins/u-deniz': [json(detail)],
    'GET /api/matches/requests': [json({ received: [], sent: [] })],
    'POST /api/matches/requests': [json({ outcome: 'requested' })],
  });
  renderAt('/twins/u-deniz');

  const panel = await screen.findByRole('complementary', { name: 'Twin detail' });
  await userEvent.click(
    await within(panel).findByRole('button', { name: 'Send match request to deniz' }),
  );

  expect(
    await within(panel).findByRole('button', { name: 'Request sent to deniz. Withdraw' }),
  ).toBeInTheDocument();
  expect(
    within(panel).queryByRole('button', { name: 'Send match request to deniz' }),
  ).not.toBeInTheDocument();
});

test('a request withdrawn from the detail panel can be sent again from the panel', async () => {
  fakeApi({
    'GET /api/matches/twins': [json(list('request_sent')), json(list('none'))],
    'GET /api/matches/twins/u-deniz': [json({ ...detail, relation: 'request_sent' })],
    'GET /api/matches/requests': [json({ received: [], sent: [] })],
    'DELETE /api/matches/requests/u-deniz': [noContent],
  });
  renderAt('/twins/u-deniz');

  const panel = await screen.findByRole('complementary', { name: 'Twin detail' });
  await userEvent.click(
    await within(panel).findByRole('button', { name: 'Request sent to deniz. Withdraw' }),
  );
  await userEvent.click(await screen.findByRole('button', { name: 'Withdraw' }));

  expect(
    await within(panel).findByRole('button', { name: 'Send match request to deniz' }),
  ).toBeInTheDocument();
});
