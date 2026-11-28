import type { Schemas } from '@solaris/api-types';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import RelationButton from './RelationButton.tsx';

type Handler = (init: RequestInit) => Response;

function fakeApi(routes: Record<string, Handler>) {
  const calls: { key: string; init: RequestInit }[] = [];
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
      const key = `${init.method ?? 'GET'} ${String(input)}`;
      calls.push({ key, init });
      const route = routes[key];
      return route ? route(init) : new Response('no such route in the test', { status: 404 });
    }),
  );
  return { calls: (key: string) => calls.filter((call) => call.key === key) };
}

const json =
  (body: unknown, status = 200) =>
  () =>
    Response.json(body, { status });
const noContent = () => new Response(null, { status: 204 });
const error = (status: number, code: string, headers?: HeadersInit) => () =>
  Response.json({ error: { code, message: code } }, { status, headers });

const deniz: Schemas['UserCard'] = { id: 'u-deniz', username: 'deniz', verified: false };

function renderButton(relation: Schemas['Relation']) {
  const changed = vi.fn();
  render(<RelationButton user={deniz} relation={relation} onChange={changed} />);
  return changed;
}

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

test('sends a match request and then shows it as sent', async () => {
  const server = fakeApi({ 'POST /api/matches/requests': json({ outcome: 'requested' }) });
  const changed = renderButton('none');

  await userEvent.click(screen.getByRole('button', { name: 'Send match request to deniz' }));

  const [call] = server.calls('POST /api/matches/requests');
  expect(JSON.parse(String(call.init.body))).toEqual({ user_id: 'u-deniz' });
  expect(changed).toHaveBeenCalledWith('request_sent');
});

test('a request answered by their own request says you are matched', async () => {
  fakeApi({ 'POST /api/matches/requests': json({ outcome: 'matched' }) });
  const changed = renderButton('none');

  await userEvent.click(screen.getByRole('button', { name: 'Send match request to deniz' }));

  expect(
    await screen.findByRole('dialog', { name: "You're matched with deniz" }),
  ).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Close' }));
  expect(changed).toHaveBeenCalledWith('matched');
});

test('withdrawing asks first, then deletes the request', async () => {
  const server = fakeApi({ 'DELETE /api/matches/requests/u-deniz': noContent });
  const changed = renderButton('request_sent');

  await userEvent.click(screen.getByRole('button', { name: 'Request sent to deniz. Withdraw' }));
  const dialog = await screen.findByRole('dialog', { name: 'Withdraw your request?' });
  expect(dialog).toHaveTextContent("deniz won't be told. You can send a new request any time.");

  await userEvent.click(screen.getByRole('button', { name: 'Keep request' }));
  expect(server.calls('DELETE /api/matches/requests/u-deniz')).toHaveLength(0);

  await userEvent.click(screen.getByRole('button', { name: 'Request sent to deniz. Withdraw' }));
  await userEvent.click(await screen.findByRole('button', { name: 'Withdraw' }));
  expect(server.calls('DELETE /api/matches/requests/u-deniz')).toHaveLength(1);
  expect(changed).toHaveBeenCalledWith('none');
});

test('accepting a request matches the two users', async () => {
  const server = fakeApi({ 'POST /api/matches/requests/u-deniz/approve': noContent });
  const changed = renderButton('request_received');

  await userEvent.click(screen.getByRole('button', { name: 'Accept match request from deniz' }));

  expect(server.calls('POST /api/matches/requests/u-deniz/approve')).toHaveLength(1);
  expect(
    await screen.findByRole('dialog', { name: "You're matched with deniz" }),
  ).toHaveTextContent(
    "You can message each other now, and you'll see what deniz shares with matches.",
  );
  // Reported when the dialog closes (Escape works too).
  expect(changed).not.toHaveBeenCalled();
  await userEvent.keyboard('{Escape}');
  expect(changed).toHaveBeenCalledWith('matched');
});

test('declining asks first and tells the user the sender is not told', async () => {
  const server = fakeApi({ 'POST /api/matches/requests/u-deniz/decline': noContent });
  const changed = renderButton('request_received');

  await userEvent.click(screen.getByRole('button', { name: 'Decline match request from deniz' }));
  const dialog = await screen.findByRole('dialog', { name: "Decline deniz's request?" });
  expect(dialog).toHaveTextContent("deniz won't be told. You can still send them a request later.");
  await userEvent.click(screen.getByRole('button', { name: 'Decline' }));

  expect(server.calls('POST /api/matches/requests/u-deniz/decline')).toHaveLength(1);
  expect(changed).toHaveBeenCalledWith('none');
});

test('a matched user shows the match, not a request button', () => {
  renderButton('matched');

  expect(screen.getByText('Matched')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /match request/ })).not.toBeInTheDocument();
});

test('too many requests today says when to try again, and nothing changes', async () => {
  fakeApi({
    'POST /api/matches/requests': error(429, 'rate_limited', { 'Retry-After': '3600' }),
  });
  const changed = renderButton('none');

  await userEvent.click(screen.getByRole('button', { name: 'Send match request to deniz' }));

  expect(await screen.findByRole('alert')).toHaveTextContent(
    "You've sent a lot of match requests today. Try again later.",
  );
  expect(changed).not.toHaveBeenCalled();
});

test('a user who is gone or hidden says so', async () => {
  fakeApi({ 'POST /api/matches/requests': error(404, 'not_found') });
  const changed = renderButton('none');

  await userEvent.click(screen.getByRole('button', { name: 'Send match request to deniz' }));

  expect(await screen.findByRole('alert')).toHaveTextContent("This person isn't available.");
  expect(changed).not.toHaveBeenCalled();
});

test('a request that was already sent says so and asks the page to refresh', async () => {
  // For example sent from another tab, or the two users are already matched.
  fakeApi({ 'POST /api/matches/requests': error(409, 'conflict') });
  const changed = renderButton('none');

  await userEvent.click(screen.getByRole('button', { name: 'Send match request to deniz' }));

  expect(await screen.findByRole('alert')).toHaveTextContent(
    "You've already sent deniz a request, or you're already matched.",
  );
  // Called with the unchanged relation: the page reloads and shows where the users stand.
  expect(changed).toHaveBeenCalledWith('none');
});

test('a dialog keeps the focus inside and gives it back when it closes', async () => {
  fakeApi({});
  renderButton('request_sent');
  const opener = screen.getByRole('button', { name: 'Request sent to deniz. Withdraw' });

  await userEvent.click(opener);
  const keep = await screen.findByRole('button', { name: 'Keep request' });
  expect(keep).toHaveFocus();
  await userEvent.tab();
  expect(screen.getByRole('button', { name: 'Withdraw' })).toHaveFocus();
  await userEvent.tab();
  expect(keep).toHaveFocus();
  await userEvent.tab({ shift: true });
  expect(screen.getByRole('button', { name: 'Withdraw' })).toHaveFocus();

  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(opener).toHaveFocus();
});
