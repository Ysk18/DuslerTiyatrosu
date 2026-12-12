import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { chatRoutes } from './routes.tsx';
import {
  ada,
  cem,
  clubDetails,
  deniz,
  fakeApi,
  failure,
  filmClub,
  type Handler,
  held,
  json,
  me,
  noContent,
} from './testing.ts';

type Message = Schemas['MessageView'];

const text = (id: string, author: Schemas['ChatUser'], body: string): Message => ({
  id,
  room: 'r-club',
  author,
  kind: 'text',
  body,
  created_at: '2026-11-28T20:00:00Z',
});

// Newest first, as the API answers.
const history: Message[] = [
  { ...text('m4', deniz, 'He dies at the end'), spoiler: { film: 976893 } },
  { id: 'm3', room: 'r-club', author: cem, kind: 'deleted', created_at: '2026-11-28T19:58:00Z' },
  {
    id: 'm2',
    room: 'r-club',
    author: deniz,
    kind: 'card',
    card: { type: 'movie_night', id: 'n1' },
    created_at: '2026-11-28T19:57:00Z',
  },
  text('m1', ada, 'Friday at nine?'),
];

const memberDetails: Schemas['RoomDetails'] = { ...clubDetails, role: 'member' };

function renderAt(path: string) {
  const router = createMemoryRouter(chatRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

function room(routes: Record<string, Handler>, details = memberDetails) {
  return fakeApi({
    'GET /api/auth/me': json(me),
    'GET /api/rooms/mine': json([filmClub]),
    'GET /api/rooms/r-club': json(details),
    'POST /api/rooms/r-club/read': noContent(),
    'GET /api/rooms/r-club/messages': json(history),
    'GET /api/films/976893': json({
      film: {
        id: 976893,
        title: 'Perfect Days',
        original_title: 'Perfect Days',
        genres: [],
        directors: [],
      },
    }),
    ...routes,
  });
}

async function timeline() {
  return screen.findByRole('list', { name: 'Messages' });
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

// Reading (FR-11.9, FR-11.11, FR-11.15)

test('shows the history oldest first with names, the tick and every kind of item', async () => {
  room({});
  const user = userEvent.setup();

  renderAt('/rooms/r-club');

  const items = within(await timeline()).getAllByRole('listitem');
  expect(items).toHaveLength(4);
  expect(items[0]).toHaveTextContent('You');
  expect(items[0]).toHaveTextContent('Friday at nine?');
  expect(items[1]).toHaveTextContent('Movie Night');
  expect(items[2]).toHaveTextContent('Message deleted');
  expect(within(items[3]).getByLabelText('Verified')).toBeInTheDocument();
  expect(items[3]).not.toHaveTextContent('He dies at the end');
  expect(await within(items[3]).findByText('Spoiler · Perfect Days')).toBeInTheDocument();

  const show = within(items[3]).getByRole('button', { name: 'Show spoiler' });
  expect(show).toHaveAttribute('data-testid', 'W-CHAT-07.message-m4.show-spoiler');
  await user.click(show);

  expect(items[3]).toHaveTextContent('He dies at the end');
  expect(within(items[3]).getByTestId('W-CHAT-07.message-m4.text')).toHaveTextContent(
    'He dies at the end',
  );
});

test('loads older messages before the oldest one shown', async () => {
  const page = Array.from({ length: 50 }, (_, i) => text(`p${50 - i}`, deniz, `message ${50 - i}`));
  const api = room({
    'GET /api/rooms/r-club/messages': json(page),
    'GET /api/rooms/r-club/messages?before=p1': json([text('p0', cem, 'the very first')]),
  });
  const user = userEvent.setup();

  renderAt('/rooms/r-club');
  await timeline();

  await user.click(screen.getByRole('button', { name: 'Load older messages' }));

  const items = within(await timeline()).getAllByRole('listitem');
  expect(items).toHaveLength(51);
  expect(items[0]).toHaveTextContent('the very first');
  expect(api.keys()).toContain('GET /api/rooms/r-club/messages?before=p1');
  expect(screen.queryByRole('button', { name: 'Load older messages' })).not.toBeInTheDocument();
});

// Requests that finish in another order (review on #106)

test('a message sent while older messages load stays in the timeline', async () => {
  const page = Array.from({ length: 50 }, (_, i) => text(`p${50 - i}`, deniz, `message ${50 - i}`));
  const older = held(json([text('p0', cem, 'the very first')]));
  room({
    'GET /api/rooms/r-club/messages': json(page),
    'GET /api/rooms/r-club/messages?before=p1': older.handler,
    'POST /api/rooms/r-club/messages': json(text('m5', ada, 'See you there'), 201),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  await user.click(screen.getByRole('button', { name: 'Load older messages' }));
  await user.type(screen.getByRole('textbox', { name: 'Message' }), 'See you there{Enter}');
  expect(
    within(await timeline())
      .getAllByRole('listitem')
      .at(-1),
  ).toHaveTextContent('See you there');
  older.release();

  await vi.waitFor(() =>
    expect(
      within(screen.getByRole('list', { name: 'Messages' })).getAllByRole('listitem'),
    ).toHaveLength(52),
  );
  const items = within(await timeline()).getAllByRole('listitem');
  expect(items[0]).toHaveTextContent('the very first');
  expect(items.at(-1)).toHaveTextContent('See you there');
});

test('a delete that finishes after a send keeps the sent message', async () => {
  const removal = held(noContent());
  room({
    'DELETE /api/rooms/r-club/messages/m1': removal.handler,
    'POST /api/rooms/r-club/messages': json(text('m5', ada, 'See you there'), 201),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const first = within(await timeline()).getAllByRole('listitem')[0];

  await user.click(within(first).getByRole('button', { name: 'Delete message' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Delete' }));
  await user.type(screen.getByRole('textbox', { name: 'Message' }), 'See you there{Enter}');
  await within(await timeline()).findByText('See you there');
  removal.release();

  await vi.waitFor(() =>
    expect(
      within(screen.getByRole('list', { name: 'Messages' })).getAllByRole('listitem')[0],
    ).toHaveTextContent('Message deleted'),
  );
  expect(
    within(await timeline())
      .getAllByRole('listitem')
      .at(-1),
  ).toHaveTextContent('See you there');
});

test('a room id from the address stays one segment of the API path', async () => {
  const api = fakeApi({
    'GET /api/auth/me': json(me),
    'GET /api/rooms/mine': json([filmClub]),
  });

  renderAt('/rooms/..%2Fauth%2Fme');

  await vi.waitFor(() => expect(api.keys()).toContain('GET /api/rooms/..%2Fauth%2Fme'));
  expect(api.keys().filter((key) => key.includes('/rooms/../'))).toEqual([]);
});

test('an older film search does not replace a newer one', async () => {
  const card = (id: number, title: string) => ({ id, title, genres: [], directors: [] });
  const first = held(json({ films: [card(1, 'Alien')] }));
  room({
    'GET /api/films?q=ali': first.handler,
    'GET /api/films?q=aftersun': json({ films: [card(2, 'Aftersun')] }),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();
  const tag = screen.getByRole('button', { name: 'Spoiler' });
  expect(tag).toHaveAttribute('data-testid', 'W-CHAT-07.spoiler');
  await user.click(tag);
  const search = screen.getByRole('searchbox', { name: 'Which film? (optional)' });

  await user.type(search, 'ali');
  await user.click(screen.getByRole('button', { name: 'Search films' }));
  await user.clear(search);
  await user.type(search, 'aftersun');
  await user.click(screen.getByRole('button', { name: 'Search films' }));
  expect(await screen.findByRole('button', { name: /Aftersun/ })).toBeInTheDocument();
  first.release();

  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(screen.queryByRole('button', { name: /Alien/ })).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: /Aftersun/ })).toBeInTheDocument();
});

// Sending (FR-11.8, FR-11.11)

test('Enter sends the message and it appears at the end', async () => {
  const api = room({
    'POST /api/rooms/r-club/messages': json(text('m5', ada, 'See you there'), 201),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  const box = screen.getByRole('textbox', { name: 'Message' });
  await user.type(box, 'See you there{Enter}');

  const items = within(await timeline()).getAllByRole('listitem');
  expect(items.at(-1)).toHaveTextContent('See you there');
  expect(api.bodyOf('POST /api/rooms/r-club/messages')).toEqual({
    text: 'See you there',
    spoiler: null,
  });
  expect(box).toHaveValue('');
});

test('Shift+Enter writes a new line instead of sending', async () => {
  const api = room({});
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  const box = screen.getByRole('textbox', { name: 'Message' });
  await user.type(box, 'one{Shift>}{Enter}{/Shift}two');

  expect(box).toHaveValue('one\ntwo');
  expect(api.keys()).not.toContain('POST /api/rooms/r-club/messages');
});

test('a spoiler can name the film it is about', async () => {
  const api = room({
    'GET /api/films?q=perfect': json({
      films: [
        {
          id: 976893,
          title: 'Perfect Days',
          original_title: 'Perfect Days',
          genres: [],
          release_year: 2023,
        },
      ],
      page: 0,
      has_more: false,
    }),
    'POST /api/rooms/r-club/messages': json(
      { ...text('m5', ada, 'The trees!'), spoiler: { film: 976893 } },
      201,
    ),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  await user.click(screen.getByRole('button', { name: 'Spoiler' }));
  expect(screen.getByRole('button', { name: 'Spoiler' })).toHaveAttribute('aria-pressed', 'true');
  await user.type(screen.getByRole('searchbox', { name: 'Which film? (optional)' }), 'perfect');
  await user.click(screen.getByRole('button', { name: 'Search films' }));
  await user.click(await screen.findByRole('button', { name: 'Perfect Days (2023)' }));
  expect(screen.getByText('About Perfect Days')).toBeInTheDocument();
  await user.type(screen.getByRole('textbox', { name: 'Message' }), 'The trees!');
  await user.click(screen.getByRole('button', { name: 'Send' }));

  await vi.waitFor(() =>
    expect(api.bodyOf('POST /api/rooms/r-club/messages')).toEqual({
      text: 'The trees!',
      spoiler: { film: 976893 },
    }),
  );
  // The tag is off again for the next message.
  expect(screen.getByRole('button', { name: 'Spoiler' })).toHaveAttribute('aria-pressed', 'false');
});

test('a refused message keeps its text and says why', async () => {
  room({
    'POST /api/rooms/r-club/messages': failure(422, 'validation', 'This site is blocked.'),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  const box = screen.getByRole('textbox', { name: 'Message' });
  await user.type(box, 'look at bad.example{Enter}');

  expect(
    await screen.findByText(
      "This message can't be sent: This site is blocked. Your text is still here.",
    ),
  ).toBeInTheDocument();
  expect(box).toHaveValue('look at bad.example');
});

test('sending too fast says how long to wait', async () => {
  room({
    'POST /api/rooms/r-club/messages': failure(429, 'rate_limited', 'Slow down.', {
      'Retry-After': '42',
    }),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  await user.type(screen.getByRole('textbox', { name: 'Message' }), 'hello{Enter}');

  expect(await screen.findByText('Too many tries. Try again in 0:42.')).toBeInTheDocument();
});

test('a message over 2,000 characters cannot be sent', async () => {
  room({});
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  await user.click(screen.getByRole('textbox', { name: 'Message' }));
  await user.paste('x'.repeat(2001));

  expect(screen.getByText('Messages can be up to 2,000 characters.')).toBeInTheDocument();
  expect(screen.getByText('2,001 / 2,000')).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Send' })).toBeDisabled();
});

test('a message that could not reach the server can be retried', async () => {
  let attempts = 0;
  const api = room({
    'POST /api/rooms/r-club/messages': () => {
      attempts += 1;
      if (attempts === 1) throw new TypeError('network down');
      return Response.json(text('m5', ada, 'hello'), { status: 201 });
    },
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  await user.type(screen.getByRole('textbox', { name: 'Message' }), 'hello{Enter}');
  expect(await screen.findByText(/Not sent\./)).toBeInTheDocument();
  await user.click(screen.getByRole('button', { name: 'Retry' }));

  const items = within(await timeline()).getAllByRole('listitem');
  await vi.waitFor(() => expect(items.at(-1)).toHaveTextContent('hello'));
  expect(api.keys().filter((key) => key === 'POST /api/rooms/r-club/messages')).toHaveLength(2);
});

test('a user removed while inside the room is told and can no longer write', async () => {
  room({ 'POST /api/rooms/r-club/messages': failure(404, 'not_found') });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await timeline();

  await user.type(screen.getByRole('textbox', { name: 'Message' }), 'hello{Enter}');

  expect(
    await screen.findByText(
      "You were removed from this room. You can't send messages here any more.",
    ),
  ).toBeInTheDocument();
  expect(screen.queryByRole('textbox', { name: 'Message' })).not.toBeInTheDocument();
});

// Deleting (FR-11.10)

test('a member deletes their own message after confirming, but not others', async () => {
  const api = room({ 'DELETE /api/rooms/r-club/messages/m1': noContent() });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const items = within(await timeline()).getAllByRole('listitem');

  expect(
    within(items[3]).queryByRole('button', { name: 'Delete message' }),
  ).not.toBeInTheDocument();
  await user.click(within(items[0]).getByRole('button', { name: 'Delete message' }));
  const dialog = screen.getByRole('dialog', { name: 'Delete this message?' });
  expect(dialog).toHaveTextContent('Everyone will see "Message deleted".');
  await user.click(within(dialog).getByRole('button', { name: 'Delete' }));

  await vi.waitFor(() => expect(items[0]).toHaveTextContent('Message deleted'));
  expect(api.keys()).toContain('DELETE /api/rooms/r-club/messages/m1');
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test('the owner can delete any message; cancelling keeps it', async () => {
  const api = room({}, clubDetails);
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const items = within(await timeline()).getAllByRole('listitem');

  await user.click(within(items[3]).getByRole('button', { name: 'Delete message' }));
  await user.click(screen.getByRole('button', { name: 'Cancel' }));

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(api.keys().some((key) => key.startsWith('DELETE'))).toBe(false);
});

// Spoiler marks (FR-11.17)

const plain = text('m5', deniz, 'The top keeps spinning');
const marked: Message = { ...plain, spoiler: { film: null }, spoiler_marked: true };

test('the owner marks a message as a spoiler and it is hidden without a film', async () => {
  const api = room(
    {
      'GET /api/rooms/r-club/messages': json([plain, ...history]),
      'PUT /api/rooms/r-club/messages/m5/spoiler-mark': noContent(),
    },
    clubDetails,
  );
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const items = within(await timeline()).getAllByRole('listitem');

  // Not one's own message, and not one the author tagged already.
  expect(within(items[0]).queryByRole('button', { name: 'Mark as spoiler' })).toBeNull();
  expect(within(items[3]).queryByRole('button', { name: 'Mark as spoiler' })).toBeNull();
  await user.click(within(items[4]).getByRole('button', { name: 'Mark as spoiler' }));

  expect(api.keys()).toContain('PUT /api/rooms/r-club/messages/m5/spoiler-mark');
  await vi.waitFor(() => expect(items[4]).toHaveTextContent('Marked as spoiler'));
  expect(items[4]).not.toHaveTextContent('The top keeps spinning');
  expect(within(items[4]).getByRole('button', { name: 'Show spoiler' })).toBeInTheDocument();
  expect(within(items[4]).getByRole('button', { name: 'Remove spoiler mark' })).toBeInTheDocument();
});

test('a room moderator removes a spoiler mark', async () => {
  const api = room(
    {
      'GET /api/rooms/r-club/messages': json([marked, ...history]),
      'DELETE /api/rooms/r-club/messages/m5/spoiler-mark': noContent(),
    },
    { ...clubDetails, role: 'moderator' },
  );
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const items = within(await timeline()).getAllByRole('listitem');

  await user.click(within(items[4]).getByRole('button', { name: 'Remove spoiler mark' }));

  expect(api.keys()).toContain('DELETE /api/rooms/r-club/messages/m5/spoiler-mark');
  await vi.waitFor(() => expect(items[4]).toHaveTextContent('The top keeps spinning'));
  expect(items[4]).not.toHaveTextContent('Marked as spoiler');
  expect(within(items[4]).getByRole('button', { name: 'Mark as spoiler' })).toBeInTheDocument();
});

test('a member sees a marked message hidden and cannot mark or unmark', async () => {
  room({ 'GET /api/rooms/r-club/messages': json([marked, ...history]) });
  renderAt('/rooms/r-club');
  const items = within(await timeline()).getAllByRole('listitem');

  expect(items[4]).toHaveTextContent('Marked as spoiler');
  expect(items[4]).not.toHaveTextContent('The top keeps spinning');
  expect(screen.queryByRole('button', { name: 'Mark as spoiler' })).toBeNull();
  expect(screen.queryByRole('button', { name: 'Remove spoiler mark' })).toBeNull();
});

test('a mark that fails says so and changes nothing', async () => {
  room(
    {
      'GET /api/rooms/r-club/messages': json([plain, ...history]),
      'PUT /api/rooms/r-club/messages/m5/spoiler-mark': failure(403, 'forbidden', 'Forbidden.'),
    },
    clubDetails,
  );
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const items = within(await timeline()).getAllByRole('listitem');

  await user.click(within(items[4]).getByRole('button', { name: 'Mark as spoiler' }));

  expect(
    await screen.findByText("Couldn't mark the message as a spoiler. Try again."),
  ).toHaveAttribute('role', 'alert');
  expect(items[4]).toHaveTextContent('The top keeps spinning');
});

test('a removal that fails says so and keeps the mark', async () => {
  room(
    {
      'GET /api/rooms/r-club/messages': json([marked, ...history]),
      'DELETE /api/rooms/r-club/messages/m5/spoiler-mark': failure(500, 'internal', 'Internal.'),
    },
    { ...clubDetails, role: 'moderator' },
  );
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const items = within(await timeline()).getAllByRole('listitem');

  await user.click(within(items[4]).getByRole('button', { name: 'Remove spoiler mark' }));

  expect(await screen.findByText("Couldn't remove the spoiler mark. Try again.")).toHaveAttribute(
    'role',
    'alert',
  );
  expect(items[4]).toHaveTextContent('Marked as spoiler');
});

test("a room moderator's own marked message has no mark controls", async () => {
  // The author never removes a mark (FR-11.17), also when they moderate the room.
  const own: Message = {
    ...text('m5', ada, 'The twist is in the title'),
    spoiler: { film: null },
    spoiler_marked: true,
  };
  room(
    { 'GET /api/rooms/r-club/messages': json([own, ...history]) },
    { ...clubDetails, role: 'moderator' },
  );
  renderAt('/rooms/r-club');
  const items = within(await timeline()).getAllByRole('listitem');

  expect(items[4]).toHaveTextContent('Marked as spoiler');
  expect(within(items[4]).queryByRole('button', { name: 'Remove spoiler mark' })).toBeNull();
  expect(within(items[4]).queryByRole('button', { name: 'Mark as spoiler' })).toBeNull();
});

test('a room without messages says so', async () => {
  room({ 'GET /api/rooms/r-club/messages': json([]) });

  renderAt('/rooms/r-club');

  expect(await screen.findByText('No messages yet. Say hello.')).toBeInTheDocument();
});

// Movie Night and Film Event cards open their page (FR-11.15, W-NIGHT-01, W-EVENT-03)

test('a Movie Night card opens the night', async () => {
  room({});

  renderAt('/rooms/r-club');

  const items = within(await timeline()).getAllByRole('listitem');
  const link = within(items[1]).getByRole('link', { name: /Movie Night/ });
  expect(link).toHaveAttribute('href', '/movie-nights/n1');
  expect(link).toHaveAttribute('data-testid', 'W-NIGHT-01.card-n1');
});

test('a Film Event card opens the event', async () => {
  room({
    'GET /api/rooms/r-club/messages': json([
      {
        id: 'm9',
        room: 'r-club',
        author: ada,
        kind: 'card',
        card: { type: 'film_event', id: 'e1' },
        created_at: '2026-11-28T19:57:00Z',
      },
    ]),
  });

  renderAt('/rooms/r-club');

  const link = within(await timeline()).getByRole('link', { name: /Film Event/ });
  expect(link).toHaveAttribute('href', '/film-events/e1');
  expect(link).toHaveAttribute('data-testid', 'W-EVENT-03.card-e1');
});
