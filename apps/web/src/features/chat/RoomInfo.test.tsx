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

type Member = Schemas['MemberView'];
type Details = Schemas['RoomDetails'];

const mert: Schemas['ChatUser'] = { id: 'u-mert', username: 'mert', verified: false };

/** A removed user as `/removals` answers them. */
const removal = (user: Schemas['ChatUser']): Schemas['RemovalView'] => ({
  user,
  removed_at: '2026-11-20T18:00:00Z',
});

// Longest-standing first, as the API answers.
const members: Member[] = [
  { user: ada, role: 'owner', joined_at: '2026-11-01T10:00:00Z' },
  { user: deniz, role: 'moderator', joined_at: '2026-11-02T10:00:00Z' },
  { user: cem, role: 'member', joined_at: '2026-11-03T10:00:00Z' },
  { user: mert, role: 'member', joined_at: '2026-11-04T10:00:00Z' },
];

const invite = (code: string): Schemas['Invite'] => ({
  code,
  room: 'r-club',
  expires_at: '2026-12-05T20:00:00Z',
});

function renderAt(path: string) {
  const router = createMemoryRouter(chatRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

/** The answers of an open room where the viewer has `details.role`. */
function room(routes: Record<string, Handler>, details: Details = clubDetails) {
  return fakeApi({
    'GET /api/auth/me': json(me),
    'GET /api/rooms/mine': json([filmClub]),
    'GET /api/rooms/r-club': json(details),
    'POST /api/rooms/r-club/read': noContent(),
    'GET /api/rooms/r-club/messages': json([]),
    'GET /api/rooms/r-club/members': json(members),
    'GET /api/rooms/r-club/removals?page=0': json([]),
    'GET /api/rooms/r-club/invites': json([invite('ABCD2345')]),
    ...routes,
  });
}

const asModerator: Details = { ...clubDetails, role: 'moderator' };
const asMember: Details = { ...clubDetails, role: 'member' };

async function info() {
  return screen.findByRole('complementary', { name: 'Room info' });
}

async function memberRow(name: string) {
  const list = await screen.findByRole('list', { name: 'Members' });
  const row = within(list)
    .getAllByRole('listitem')
    .find((item) => item.textContent?.includes(name));
  if (!row) throw new Error(`no member ${name}`);
  return row;
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

// Members (FR-11.5, FR-11.6, FR-11.16)

test('a member sees the members with their roles and the tick, and no actions', async () => {
  room({}, asMember);

  renderAt('/rooms/r-club');

  const list = await screen.findByRole('list', { name: 'Members' });
  const rows = within(list).getAllByRole('listitem');
  expect(rows.map((row) => row.textContent)).toEqual([
    expect.stringMatching(/ada.*Owner/),
    expect.stringMatching(/deniz.*Room moderator/),
    expect.stringContaining('cem'),
    expect.stringContaining('mert'),
  ]);
  expect(within(rows[1]).getByLabelText('Verified')).toBeInTheDocument();
  expect(within(list).queryAllByRole('button')).toEqual([]);
  expect(screen.queryByRole('heading', { name: 'Invite codes' })).not.toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: 'Removed users' })).not.toBeInTheDocument();
});

test('the owner makes a member a room moderator and takes the role back', async () => {
  const api = room({
    'PUT /api/rooms/r-club/members/u-cem/role': noContent(),
    'PUT /api/rooms/r-club/members/u-deniz/role': noContent(),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');

  await user.click(
    within(await memberRow('cem')).getByRole('button', { name: 'Make cem a room moderator' }),
  );
  await user.click(
    within(await memberRow('deniz')).getByRole('button', {
      name: 'Take the room moderator role from deniz',
    }),
  );

  expect(api.bodyOf('PUT /api/rooms/r-club/members/u-cem/role')).toEqual({ role: 'moderator' });
  expect(api.bodyOf('PUT /api/rooms/r-club/members/u-deniz/role')).toEqual({ role: 'member' });
  // The list is read again after each change.
  expect(api.keys().filter((key) => key === 'GET /api/rooms/r-club/members').length).toBe(3);
});

test('removing a member asks first, then lists them under removed users', async () => {
  let removed: Schemas['ChatUser'][] = [];
  const api = room({
    'DELETE /api/rooms/r-club/members/u-cem': () => {
      removed = [cem];
      return new Response(null, { status: 204 });
    },
    'GET /api/rooms/r-club/removals?page=0': () => Response.json(removed.map(removal)),
    'DELETE /api/rooms/r-club/removals/u-cem': noContent(),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');

  await user.click(within(await memberRow('cem')).getByRole('button', { name: 'Remove cem' }));
  const dialog = screen.getByRole('dialog', { name: 'Remove cem from Slow Cinema Club?' });
  expect(dialog).toHaveTextContent("They can't rejoin until a moderator allows it.");
  await user.click(within(dialog).getByRole('button', { name: 'Remove' }));

  const removals = await screen.findByRole('list', { name: 'Removed users' });
  expect(within(removals).getByText('cem')).toBeInTheDocument();
  expect(api.keys()).toContain('DELETE /api/rooms/r-club/members/u-cem');

  await user.click(within(removals).getByRole('button', { name: 'Allow cem back' }));

  await vi.waitFor(() => expect(api.keys()).toContain('DELETE /api/rooms/r-club/removals/u-cem'));
});

test('a room moderator removes members but not the owner or another moderator', async () => {
  room({}, asModerator);
  renderAt('/rooms/r-club');

  expect(within(await memberRow('cem')).getByRole('button', { name: 'Remove cem' })).toBeVisible();
  expect(within(await memberRow('ada')).queryByRole('button')).not.toBeInTheDocument();
  // deniz is the viewer's fellow moderator here (FR-11.5).
  expect(
    within(await memberRow('deniz')).queryByRole('button', { name: 'Remove deniz' }),
  ).not.toBeInTheDocument();
  expect(
    within(await memberRow('cem')).queryByRole('button', { name: /room moderator/ }),
  ).not.toBeInTheDocument();
});

test('the viewer is never offered an action on themselves', async () => {
  room({});
  renderAt('/rooms/r-club');

  expect(within(await memberRow('ada')).queryByRole('button')).not.toBeInTheDocument();
  expect(within(await memberRow('ada')).getByText('(you)')).toBeInTheDocument();
});

// Invite codes (FR-11.3)

test('the owner creates, copies and revokes invite codes', async () => {
  let codes = [invite('ABCD2345')];
  const api = room({
    'GET /api/rooms/r-club/invites': () => Response.json(codes),
    'POST /api/rooms/r-club/invites': () => {
      codes = [invite('WXYZ6789'), ...codes];
      return Response.json(invite('WXYZ6789'), { status: 201 });
    },
    'DELETE /api/rooms/r-club/invites/ABCD2345': () => {
      codes = codes.filter((code) => code.code !== 'ABCD2345');
      return new Response(null, { status: 204 });
    },
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');

  const list = await screen.findByRole('list', { name: 'Invite codes' });
  expect(within(list).getByText('ABCD2345')).toBeInTheDocument();

  await user.click(screen.getByRole('button', { name: 'New code' }));
  expect(await within(list).findByText('WXYZ6789')).toBeInTheDocument();

  await user.click(within(list).getByRole('button', { name: 'Copy ABCD2345' }));
  expect(await navigator.clipboard.readText()).toBe(
    'Join "Slow Cinema Club" on Solaris: open Rooms, choose Join with code and enter ABCD2345.',
  );
  expect(screen.getByText('Code copied')).toBeInTheDocument();

  await user.click(within(list).getByRole('button', { name: 'Revoke ABCD2345' }));
  const dialog = screen.getByRole('dialog', { name: 'Revoke this code?' });
  // The copy of the hand-off (copy.md, W-CHAT-04).
  expect(dialog).toHaveTextContent("People who haven't joined yet can't use it.");
  await user.click(within(dialog).getByRole('button', { name: 'Revoke' }));

  await vi.waitFor(() => expect(within(list).queryByText('ABCD2345')).not.toBeInTheDocument());
  expect(api.keys()).toContain('DELETE /api/rooms/r-club/invites/ABCD2345');
});

test('the tenth active code is the last one', async () => {
  room({
    'POST /api/rooms/r-club/invites': failure(
      409,
      'conflict',
      'A room has at most 10 active invite codes. Revoke one first.',
    ),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');

  await user.click(await screen.findByRole('button', { name: 'New code' }));

  expect(
    await screen.findByText('A room has at most 10 active invite codes. Revoke one first.'),
  ).toBeInTheDocument();
});

test('a public room has no invite codes', async () => {
  room({}, { ...clubDetails, kind: 'public' });
  renderAt('/rooms/r-club');

  await screen.findByRole('list', { name: 'Members' });

  expect(screen.queryByRole('heading', { name: 'Invite codes' })).not.toBeInTheDocument();
});

// Leaving (FR-11.5, FR-11.7)

test('a member leaves after confirming and goes back to the list', async () => {
  const api = room({ 'POST /api/rooms/r-club/leave': noContent() }, asMember);
  const user = userEvent.setup();
  const router = renderAt('/rooms/r-club');

  await user.click(await within(await info()).findByRole('button', { name: 'Leave room' }));
  const dialog = screen.getByRole('dialog', { name: 'Leave Slow Cinema Club?' });
  await user.click(within(dialog).getByRole('button', { name: 'Leave' }));

  await vi.waitFor(() => expect(router.state.location.pathname).toBe('/rooms'));
  expect(api.keys()).toContain('POST /api/rooms/r-club/leave');
});

test('the owner is told who becomes the owner', async () => {
  room({});
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await screen.findByRole('list', { name: 'Members' });

  await user.click(await within(await info()).findByRole('button', { name: 'Leave room' }));

  expect(screen.getByRole('dialog', { name: 'Leave Slow Cinema Club?' })).toHaveTextContent(
    'deniz will become the owner, as the longest-standing room moderator.',
  );
});

test('without a room moderator the longest-standing member becomes the owner', async () => {
  room({
    'GET /api/rooms/r-club/members': json([
      { user: ada, role: 'owner' },
      { user: cem, role: 'member' },
      { user: mert, role: 'member' },
    ]),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await screen.findByRole('list', { name: 'Members' });

  await user.click(await within(await info()).findByRole('button', { name: 'Leave room' }));

  expect(screen.getByRole('dialog')).toHaveTextContent(
    'cem will become the owner, as the longest-standing member.',
  );
});

test('the last member is told the room will be closed', async () => {
  room({
    'GET /api/rooms/r-club': json({ ...clubDetails, members: 1 }),
    'GET /api/rooms/r-club/members': json([{ user: ada, role: 'owner' }]),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await screen.findByRole('list', { name: 'Members' });

  await user.click(await within(await info()).findByRole('button', { name: 'Leave room' }));

  expect(screen.getByRole('dialog')).toHaveTextContent('The room will be closed.');
});

test('a private conversation has no members list and cannot be left', async () => {
  fakeApi({
    'GET /api/auth/me': json(me),
    'GET /api/rooms/mine': json([]),
    'GET /api/rooms/r-deniz': json({
      id: 'r-deniz',
      kind: 'direct',
      name: null,
      role: 'member',
      members: 2,
    }),
    'POST /api/rooms/r-deniz/read': noContent(),
    'GET /api/rooms/r-deniz/messages': json([]),
  });
  renderAt('/rooms/r-deniz');

  const pane = await info();

  expect(within(pane).queryByRole('button', { name: 'Leave room' })).not.toBeInTheDocument();
  expect(within(pane).queryByRole('list', { name: 'Members' })).not.toBeInTheDocument();
});

// Editing (FR-11.6)

test('the owner renames the room', async () => {
  const api = room({
    'PATCH /api/rooms/r-club': json({ ...clubDetails, name: 'Slower Cinema Club' }),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');

  await user.click(within(await info()).getByRole('button', { name: 'Edit room' }));
  const name = screen.getByRole('textbox', { name: 'Name' });
  await user.clear(name);
  await user.type(name, 'Slower Cinema Club');
  await user.click(screen.getByRole('button', { name: 'Save' }));

  expect(
    await within(await info()).findByRole('heading', { name: 'Slower Cinema Club' }),
  ).toBeInTheDocument();
  expect(api.bodyOf('PATCH /api/rooms/r-club')).toEqual({
    name: 'Slower Cinema Club',
    description: 'Long takes, Fridays at nine',
  });
});

test('only the owner can edit the room', async () => {
  room({}, asModerator);
  renderAt('/rooms/r-club');

  await screen.findByRole('list', { name: 'Members' });

  expect(screen.queryByRole('button', { name: 'Edit room' })).not.toBeInTheDocument();
});

// Review on #108

test('New code creates one code however often it is clicked', async () => {
  const created = held(json(invite('WXYZ6789'), 201));
  const api = room({ 'POST /api/rooms/r-club/invites': created.handler });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  await screen.findByRole('list', { name: 'Invite codes' });

  const button = screen.getByRole('button', { name: 'New code' });
  await user.click(button);
  expect(button).toBeDisabled();
  await user.click(button);
  created.release();

  await vi.waitFor(() => expect(button).toBeEnabled());
  expect(api.keys().filter((key) => key === 'POST /api/rooms/r-club/invites')).toHaveLength(1);
});

test('allowing a user back reads the removed users again from the first page', async () => {
  const page = Array.from({ length: 50 }, (_, i) => ({
    id: `u-r${i}`,
    username: `removed${i}`,
    verified: false,
  }));
  let removed = page;
  const api = room({
    'GET /api/rooms/r-club/removals?page=0': () => Response.json(removed.slice(0, 50).map(removal)),
    'GET /api/rooms/r-club/removals?page=1': () => Response.json(removed.slice(50).map(removal)),
    'DELETE /api/rooms/r-club/removals/u-r0': () => {
      removed = removed.filter((user) => user.id !== 'u-r0');
      return new Response(null, { status: 204 });
    },
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const list = await screen.findByRole('list', { name: 'Removed users' });

  await user.click(within(list).getByRole('button', { name: 'Allow removed0 back' }));

  await vi.waitFor(() =>
    expect(api.keys().filter((key) => key.endsWith('removals?page=0'))).toHaveLength(2),
  );
  const again = await screen.findByRole('list', { name: 'Removed users' });
  await vi.waitFor(() => expect(within(again).getAllByRole('listitem')).toHaveLength(49));
  expect(within(again).queryByText('removed0')).not.toBeInTheDocument();
});

test('removed users that failed to load can be loaded again', async () => {
  let fail = true;
  room({
    'GET /api/rooms/r-club/removals?page=0': () =>
      fail
        ? Response.json({ error: { code: 'internal', message: 'x' } }, { status: 500 })
        : Response.json([removal(cem)]),
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  const section = (await screen.findByRole('heading', { name: 'Removed users' })).closest(
    'section',
  );
  if (!section) throw new Error('no removed users section');

  // Wait for the failed load before the API recovers: the section's heading shows before the
  // removals request is answered, so recovering earlier lets the first load succeed and no
  // "Try again" ever shows (flaky on CI, #211 and #235).
  const retry = await within(section).findByRole('button', { name: 'Try again' });
  fail = false;
  await user.click(retry);

  expect(await within(section).findByText('cem')).toBeInTheDocument();
});

test('the member count follows a removal', async () => {
  let current = members;
  room({
    'GET /api/rooms/r-club/members': () => Response.json(current),
    'DELETE /api/rooms/r-club/members/u-cem': () => {
      current = members.filter((member) => member.user.id !== 'u-cem');
      return new Response(null, { status: 204 });
    },
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');
  expect(await within(await info()).findByText(/4 members/)).toBeInTheDocument();

  await user.click(within(await memberRow('cem')).getByRole('button', { name: 'Remove cem' }));
  await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Remove' }));

  expect(await within(await info()).findByText(/3 members/)).toBeInTheDocument();
});

test('the room list shows the new name after the owner renames the room', async () => {
  let name = 'Slow Cinema Club';
  room({
    'GET /api/rooms/mine': () => Response.json([{ ...filmClub, name }]),
    'PATCH /api/rooms/r-club': () => {
      name = 'Slower Cinema Club';
      return Response.json({ ...clubDetails, name });
    },
  });
  const user = userEvent.setup();
  renderAt('/rooms/r-club');

  await user.click(within(await info()).getByRole('button', { name: 'Edit room' }));
  const field = screen.getByRole('textbox', { name: 'Name' });
  await user.clear(field);
  await user.type(field, 'Slower Cinema Club');
  await user.click(screen.getByRole('button', { name: 'Save' }));

  const list = await screen.findByRole('list', { name: 'Your rooms' });
  expect(await within(list).findByText('Slower Cinema Club')).toBeInTheDocument();
});
