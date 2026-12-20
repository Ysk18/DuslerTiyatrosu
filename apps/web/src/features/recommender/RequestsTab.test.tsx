import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { recommenderRoutes } from './routes.tsx';

type Handler = () => Response;

function fakeApi(routes: Record<string, Handler | Handler[]>) {
  const served = new Map<string, number>();
  const calls: string[] = [];
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
      const key = `${init.method ?? 'GET'} ${String(input)}`;
      calls.push(key);
      const route = routes[key];
      if (!route) return new Response('no such route in the test', { status: 404 });
      const handlers = Array.isArray(route) ? route : [route];
      const index = served.get(key) ?? 0;
      served.set(key, index + 1);
      return handlers[Math.min(index, handlers.length - 1)]();
    }),
  );
  return { count: (key: string) => calls.filter((call) => call === key).length };
}

const json = (body: unknown) => () => Response.json(body);
const noContent = () => new Response(null, { status: 204 });

const ada: Schemas['UserCard'] = { id: 'u-ada', username: 'ada', verified: true };
const cem: Schemas['UserCard'] = { id: 'u-cem', username: 'cem', verified: false };
const emptyList: Schemas['TwinList'] = { status: 'ready', ratings_needed: 0, twins: [] };
const requests: Schemas['MatchRequests'] = {
  received: [{ user: ada, sent_at: '2026-11-25T10:00:00Z' }],
  sent: [{ user: cem, sent_at: '2026-11-22T10:00:00Z' }],
};

function renderAt(path: string) {
  const router = createMemoryRouter(
    [...recommenderRoutes, { path: '/rooms/:roomId', element: <p>conversation</p> }],
    { initialEntries: [path] },
  );
  render(<RouterProvider router={router} />);
  return router;
}

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

test('the tabs switch between twins, requests and matches', async () => {
  fakeApi({
    'GET /api/matches/twins': json(emptyList),
    'GET /api/matches/requests': json(requests),
    'GET /api/matches': json({ matches: [] }),
  });
  const router = renderAt('/twins');

  const tabs = await screen.findByRole('tablist', { name: 'Film twins' });
  expect(within(tabs).getByRole('tab', { name: 'Twins' })).toHaveAttribute('aria-selected', 'true');

  await userEvent.click(within(tabs).getByRole('tab', { name: /Requests/ }));
  expect(router.state.location.search).toBe('?tab=requests');
  expect(await screen.findByRole('heading', { name: 'Received' })).toBeInTheDocument();

  await userEvent.click(within(tabs).getByRole('tab', { name: 'Matches' }));
  expect(await screen.findByText("You don't have any matches yet.")).toBeInTheDocument();
});

test('received and sent requests are listed, and accepting one moves it to matches', async () => {
  const server = fakeApi({
    'GET /api/matches/twins': json(emptyList),
    'GET /api/matches/requests': [json(requests), json({ received: [], sent: requests.sent })],
    'POST /api/matches/requests/u-ada/approve': noContent,
    'GET /api/matches': json({ matches: [{ user: ada, matched_at: '2026-11-26T09:00:00Z' }] }),
  });
  renderAt('/twins?tab=requests');

  const received = await screen.findByRole('list', { name: 'Received' });
  expect(within(received).getByText('ada')).toBeInTheDocument();
  expect(within(received).getByRole('img', { name: 'Verified' })).toBeInTheDocument();
  const sent = screen.getByRole('list', { name: 'Sent' });
  expect(
    within(sent).getByRole('button', { name: 'Request sent to cem. Withdraw' }),
  ).toBeInTheDocument();

  await userEvent.click(
    within(received).getByRole('button', { name: 'Accept match request from ada' }),
  );
  await userEvent.click(await screen.findByRole('button', { name: 'Close' }));

  expect(server.count('GET /api/matches/requests')).toBe(2);
  expect(
    await screen.findByText('When someone sends you a match request, it shows up here.'),
  ).toBeInTheDocument();

  await userEvent.click(screen.getByRole('tab', { name: 'Matches' }));
  const matches = await screen.findByRole('list', { name: 'Your matches' });
  expect(within(matches).getByText('ada')).toBeInTheDocument();
});

test('every person on Requests and Matches links to their cinema (UI-029)', async () => {
  fakeApi({
    'GET /api/matches/twins': json(emptyList),
    'GET /api/matches/requests': json(requests),
    'GET /api/matches': json({ matches: [{ user: cem, matched_at: '2026-11-26T09:00:00Z' }] }),
  });
  renderAt('/twins?tab=requests');

  const received = await screen.findByRole('list', { name: 'Received' });
  expect(within(received).getByRole('link', { name: /ada/ })).toHaveAttribute('href', '/u/ada');
  const sent = screen.getByRole('list', { name: 'Sent' });
  expect(within(sent).getByRole('link', { name: /cem/ })).toHaveAttribute('href', '/u/cem');

  await userEvent.click(screen.getByRole('tab', { name: 'Matches' }));
  const matches = await screen.findByRole('list', { name: 'Your matches' });
  expect(within(matches).getByRole('link', { name: /cem/ })).toHaveAttribute('href', '/u/cem');
});

test('the requests tab shows how many requests wait for an answer', async () => {
  fakeApi({
    'GET /api/matches/twins': json(emptyList),
    'GET /api/matches/requests': json(requests),
  });
  renderAt('/twins');

  expect(await screen.findByRole('tab', { name: 'Requests, 1 waiting' })).toBeInTheDocument();
});

test('the Matches tab messages a match: the private conversation opens', async () => {
  // FR-11.12: also a match who is not in the twins list.
  fakeApi({
    'GET /api/matches/twins': json(emptyList),
    'GET /api/matches/requests': json({ received: [], sent: [] }),
    'GET /api/matches': json({ matches: [{ user: ada, matched_at: '2026-11-26T09:00:00Z' }] }),
    'POST /api/conversations': json({
      room: 'r-ada',
      kind: 'direct',
      role: 'member',
      created: false,
    }),
  });
  const router = renderAt('/twins?tab=matches');

  const matches = await screen.findByRole('list', { name: 'Your matches' });
  await userEvent.click(within(matches).getByRole('button', { name: 'Message ada' }));

  expect(router.state.location.pathname).toBe('/rooms/r-ada');
  expect(await screen.findByText('conversation')).toBeInTheDocument();
});

test('after Accept, a failed Message stays readable in the moment until it closes', async () => {
  // The requests reload only when the moment closes; before, the row and its text went at once.
  const server = fakeApi({
    'GET /api/matches/twins': json(emptyList),
    'GET /api/matches/requests': [json(requests), json({ received: [], sent: requests.sent })],
    'POST /api/matches/requests/u-ada/approve': noContent,
    'POST /api/conversations': () =>
      Response.json({ error: { code: 'not_found', message: 'not_found' } }, { status: 404 }),
  });
  renderAt('/twins?tab=requests');

  const received = await screen.findByRole('list', { name: 'Received' });
  await userEvent.click(
    within(received).getByRole('button', { name: 'Accept match request from ada' }),
  );
  const moment = await screen.findByRole('dialog', { name: "You're matched with ada" });
  await userEvent.click(within(moment).getByRole('button', { name: 'Message' }));

  expect(await within(moment).findByRole('alert')).toHaveTextContent(
    "This person isn't available.",
  );
  expect(server.count('GET /api/matches/requests')).toBe(1);

  await userEvent.click(within(moment).getByRole('button', { name: 'Close' }));
  expect(
    await screen.findByText('When someone sends you a match request, it shows up here.'),
  ).toBeInTheDocument();
  expect(server.count('GET /api/matches/requests')).toBe(2);
});
