import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { failure, json } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { chatApi, club, deniz, details, me } from './testing.ts';

afterEach(() => signOutLocally());

const lounge = {
  id: 'r-lounge',
  name: 'The foyer',
  members: 64,
  description: 'Weekly screening and talk after the credits.',
  owner: deniz,
};
const full = { ...lounge, id: 'r-full', name: 'Kadıköy Thursday Screenings', members: 100 };
const joined = {
  ...club,
  id: 'r-lounge',
  kind: 'public' as const,
  name: 'The foyer',
  role: 'member' as const,
  unread: 0,
};

describe('W-CHAT-02 discover public rooms', () => {
  test('lists public rooms sorted by members with their size; a full one says so', async () => {
    chatApi({ extra: { 'GET /api/rooms/public': json([lounge, full]) } });
    renderApp('/rooms/discover', { as: me });

    expect(await screen.findByTestId('W-CHAT-02')).toHaveTextContent('Discover public rooms');
    const card = await screen.findByTestId('W-CHAT-02.view-r-lounge');
    expect(card).toHaveTextContent('The foyer');
    expect(card).toHaveTextContent('64 / 100');
    expect(screen.getByTestId('W-CHAT-02.view-r-full')).toHaveTextContent('100 / 100');
    expect(screen.getByText('Sorted by members')).toBeInTheDocument();
  });

  test('the Discover button of the list shows it is the current page (RR-060)', async () => {
    chatApi({ extra: { 'GET /api/rooms/public': json([lounge, full]) } });
    renderApp('/rooms/discover', { as: me, width: 1600 });
    const button = await screen.findByTestId('W-CHAT-07.discover');
    expect(button).toHaveAttribute('aria-current', 'page');
    expect(button).toHaveClass('aria-[current=page]:border-accent-text');
  });

  // RR-057: the columns follow the pane's width, not the window's, so names keep whole words.
  test('the card grid counts columns by the pane width', async () => {
    chatApi({ extra: { 'GET /api/rooms/public': json([lounge, full]) } });
    renderApp('/rooms/discover', { as: me, width: 820, touch: true });

    const grid = (await screen.findByTestId('W-CHAT-02.view-r-lounge')).closest('ul')!;
    expect(grid.parentElement).toHaveClass('@container');
    expect(grid).toHaveClass('@xl:grid-cols-2', '@4xl:grid-cols-3');
    expect(grid.className).not.toMatch(/(^| )tablet:grid-cols-2/);
  });

  test('searching asks the server with the words', async () => {
    chatApi({
      extra: {
        'GET /api/rooms/public': json([lounge, full]),
        'GET /api/rooms/public?search=foyer': json([lounge]),
      },
    });
    const router = renderApp('/rooms/discover', { as: me });

    await userEvent.type(await screen.findByTestId('W-CHAT-02.search'), 'foyer');
    await userEvent.click(screen.getByTestId('W-CHAT-02.search-submit'));

    await waitFor(() =>
      expect(screen.queryByTestId('W-CHAT-02.view-r-full')).not.toBeInTheDocument(),
    );
    expect(screen.getByTestId('W-CHAT-02.view-r-lounge')).toBeInTheDocument();
    expect(router.state.location.search).toBe('?search=foyer');
  });

  test('no results: names the search and offers Create room', async () => {
    chatApi({ extra: { 'GET /api/rooms/public?search=bollywood': json([]) } });
    renderApp('/rooms/discover?search=bollywood', { as: me });

    expect(await screen.findByText('No public rooms for “bollywood”')).toBeInTheDocument();
    expect(
      screen.getByText('Try another name, or start a private room and invite people.'),
    ).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Create room' })).toHaveAttribute('href', '/rooms/new');
  });

  test('a room I am in opens directly', async () => {
    chatApi({ rooms: [joined], extra: { 'GET /api/rooms/public': json([lounge]) } });
    renderApp('/rooms/discover', { as: me });

    expect(await screen.findByTestId('W-CHAT-02.view-r-lounge')).toHaveAttribute(
      'href',
      '/rooms/r-lounge',
    );
  });
});

describe('W-CHAT-08 room preview', () => {
  test('shows the room and Join takes me in with a toast', async () => {
    const api = chatApi({
      room: joined,
      extra: {
        'GET /api/rooms/public': json([lounge]),
        'POST /api/rooms/r-lounge/join': json({ room: 'r-lounge', kind: 'public', role: 'member' }),
      },
    });
    const router = renderApp('/rooms/discover', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-02.view-r-lounge'));
    const preview = await screen.findByTestId('W-CHAT-08');
    expect(preview).toHaveTextContent('Public room · 64 / 100 members');
    expect(preview).toHaveTextContent('Join to read and send messages.');
    expect(within(preview).getByRole('link', { name: 'deniz' })).toHaveAttribute(
      'href',
      '/u/deniz',
    );
    await userEvent.click(screen.getByTestId('W-CHAT-08.join'));

    await waitFor(() => expect(router.state.location.pathname).toBe('/rooms/r-lounge'));
    expect(api.count('POST /api/rooms/r-lounge/join')).toBe(1);
    expect(await screen.findByText('You joined the room')).toBeInTheDocument();
  });

  test('a full room cannot be joined', async () => {
    chatApi({ extra: { 'GET /api/rooms/public': json([full]) } });
    renderApp('/rooms/discover', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-02.view-r-full'));
    const preview = await screen.findByTestId('W-CHAT-08');
    expect(preview).toHaveTextContent('This room is full (100 / 100).');
    expect(screen.getByTestId('W-CHAT-08.join')).toHaveAttribute('aria-disabled', 'true');
  });

  test('a room that filled up meanwhile says so; Cancel closes', async () => {
    chatApi({
      extra: {
        'GET /api/rooms/public': json([lounge]),
        'POST /api/rooms/r-lounge/join': failure(409, 'conflict', 'room is full'),
      },
    });
    renderApp('/rooms/discover', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-02.view-r-lounge'));
    await userEvent.click(await screen.findByTestId('W-CHAT-08.join'));
    expect(await screen.findByTestId('W-CHAT-08.error')).toHaveTextContent(
      'This room is full (100 / 100).',
    );
    await userEvent.click(screen.getByTestId('W-CHAT-08.cancel'));
    expect(screen.queryByTestId('W-CHAT-08')).not.toBeInTheDocument();
  });
});

describe('W-CHAT-01 create a room', () => {
  const created = details({
    ...club,
    id: 'r-new',
    name: 'Sunday Noir',
    role: 'owner',
    members: 1,
    unread: 0,
  });

  test('a private room is created and opens', async () => {
    const api = chatApi({
      room: { ...club, id: 'r-new', name: 'Sunday Noir', members: 1, unread: 0 },
      extra: {
        'GET /api/verification/me': json({ application: null }),
        'POST /api/rooms': json(created, 201),
      },
    });
    const router = renderApp('/rooms/new', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-01');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-01.name'), 'Sunday Noir');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-01.description'), 'Shadows and rain.');
    expect(within(dialog).getByText('11 / 50')).toBeInTheDocument();
    await userEvent.click(within(dialog).getByTestId('W-CHAT-01.private'));
    await userEvent.click(within(dialog).getByTestId('W-CHAT-01.create'));

    await waitFor(() => expect(router.state.location.pathname).toBe('/rooms/r-new'));
    expect(api.bodies('POST /api/rooms')).toEqual([
      { kind: 'private', name: 'Sunday Noir', description: 'Shadows and rain.' },
    ]);
  });

  test('an unverified account is told public rooms need verification, and nothing is sent', async () => {
    const api = chatApi({ extra: { 'GET /api/verification/me': json({ application: null }) } });
    renderApp('/rooms/new', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-01');
    expect(dialog).toHaveTextContent('Only verified accounts can create public rooms.');
    expect(within(dialog).getByRole('link', { name: /Get verified/ })).toHaveAttribute(
      'href',
      '/settings/verified',
    );
    // UI-033: Public is shown but cannot be chosen; its reason is read with it.
    const publicChoice = within(dialog).getByTestId('W-CHAT-01.public');
    await waitFor(() => expect(publicChoice).toHaveAttribute('aria-disabled', 'true'));
    expect(publicChoice).toHaveAccessibleDescription(
      /Only verified accounts can create public rooms\./,
    );
    await userEvent.type(within(dialog).getByTestId('W-CHAT-01.name'), 'Open Noir');
    await userEvent.click(publicChoice);
    expect(publicChoice).not.toBeChecked();
    expect(within(dialog).getByTestId('W-CHAT-01.private')).toBeChecked();
    expect(within(dialog).queryByTestId('W-CHAT-01.error')).toBeNull();
    expect(api.count('POST /api/rooms')).toBe(0);
  });

  test('a verified account can choose Public', async () => {
    const api = chatApi({
      extra: {
        'GET /api/verification/me': json({ application: { status: 'approved' } }),
        'POST /api/rooms': json({ ...created, kind: 'public' }, 201),
      },
    });
    renderApp('/rooms/new', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-01');
    await waitFor(() =>
      expect(dialog).toHaveTextContent('Listed in Discover; anyone can join, up to 100 members.'),
    );
    await userEvent.type(within(dialog).getByTestId('W-CHAT-01.name'), 'Open Noir');
    await userEvent.click(within(dialog).getByTestId('W-CHAT-01.public'));
    await userEvent.click(within(dialog).getByTestId('W-CHAT-01.create'));

    await waitFor(() => expect(api.bodies('POST /api/rooms')[0]).toMatchObject({ kind: 'public' }));
  });

  test('a refused name says why under the field', async () => {
    chatApi({
      extra: {
        'GET /api/verification/me': json({ application: null }),
        'POST /api/rooms': failure(
          422,
          'validation',
          'This text contains a word that is not allowed.',
        ),
      },
    });
    renderApp('/rooms/new', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-01');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-01.name'), 'Bad words');
    await userEvent.click(within(dialog).getByTestId('W-CHAT-01.create'));

    expect(
      await within(dialog).findByText(
        /This name can't be used: it contains a word that is not allowed\./,
      ),
    ).toBeInTheDocument();
  });

  test('on a phone it is a page with a way back (WSO-018)', async () => {
    chatApi({ extra: { 'GET /api/verification/me': json({ application: null }) } });
    const router = renderApp('/rooms/new', { as: me, width: 360 });

    const page = await screen.findByTestId('W-CHAT-01');
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(within(page).getByRole('heading', { name: 'Create a room' })).toBeInTheDocument();
    expect(page).toHaveTextContent('Anyone can create one.');
    await userEvent.click(within(page).getByRole('button', { name: 'Back' }));
    await waitFor(() => expect(router.state.location.pathname).toBe('/rooms'));
  });

  test('the new room says I created it, and when (WSO-025)', async () => {
    chatApi({
      extra: {
        'GET /api/verification/me': json({ application: null }),
        'POST /api/rooms': json(details(club), 201),
      },
    });
    renderApp('/rooms/new', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-01');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-01.name'), 'Slow Cinema Club');
    await userEvent.click(within(dialog).getByTestId('W-CHAT-01.create'));
    expect(await screen.findByTestId('W-CHAT-07.created')).toHaveTextContent(
      /^You created Slow Cinema Club · today \d\d:\d\d$/,
    );
  });

  test('a name under 3 characters is not sent', async () => {
    const api = chatApi({ extra: { 'GET /api/verification/me': json({ application: null }) } });
    renderApp('/rooms/new', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-01');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-01.name'), 'ab');
    await userEvent.click(within(dialog).getByTestId('W-CHAT-01.create'));

    expect(await within(dialog).findByText('Names are 3 to 50 characters.')).toBeInTheDocument();
    expect(api.count('POST /api/rooms')).toBe(0);
  });
});

describe('W-CHAT-08 a full room', () => {
  test('says only that it is full, without the invitation to join (WSO-019)', async () => {
    chatApi({ extra: { 'GET /api/rooms/public': json([full]) } });
    renderApp('/rooms/discover', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-02.view-r-full'));
    const preview = await screen.findByRole('dialog', { name: full.name });
    expect(preview).toHaveTextContent('This room is full (100 / 100).');
    expect(preview).not.toHaveTextContent('Join to read and send messages.');
  });
});

describe('W-CHAT-03 join with a code', () => {
  test('a valid code takes me into the room', async () => {
    const api = chatApi({
      extra: {
        'POST /api/invites/join': json({ room: 'r-club', kind: 'private', role: 'member' }),
      },
    });
    const router = renderApp('/rooms/join', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-03');
    expect(dialog).toHaveTextContent('Enter the 8-character code you were given.');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-03.code'), 'k7qm-2x9p');
    expect(within(dialog).getByTestId('W-CHAT-03.code')).toHaveValue('K7QM2X9P');
    await userEvent.click(within(dialog).getByTestId('W-CHAT-03.join'));

    await waitFor(() => expect(router.state.location.pathname).toBe('/rooms/r-club'));
    expect(api.bodies('POST /api/invites/join')).toEqual([{ code: 'K7QM2X9P' }]);
  });

  test('an invalid code says so in copy.md words', async () => {
    chatApi({
      extra: { 'POST /api/invites/join': failure(422, 'validation', 'Invalid invite code.') },
    });
    renderApp('/rooms/join', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-03');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-03.code'), 'AAAABBBB');
    await userEvent.click(within(dialog).getByTestId('W-CHAT-03.join'));

    expect(await within(dialog).findByTestId('W-CHAT-03.error')).toHaveTextContent(
      'Invalid invite code. Check it with the person who sent it.',
    );
  });

  test('a code for a full room says the room is full', async () => {
    chatApi({ extra: { 'POST /api/invites/join': failure(409, 'conflict', 'room is full') } });
    renderApp('/rooms/join', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-03');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-03.code'), 'AAAABBBB');
    await userEvent.click(within(dialog).getByTestId('W-CHAT-03.join'));

    expect(await within(dialog).findByTestId('W-CHAT-03.error')).toHaveTextContent(
      'This room is full (100 / 100).',
    );
  });

  test('Join waits for all 8 characters', async () => {
    const api = chatApi();
    renderApp('/rooms/join', { as: me });

    const dialog = await screen.findByTestId('W-CHAT-03');
    await userEvent.type(within(dialog).getByTestId('W-CHAT-03.code'), 'AAAA');
    await userEvent.click(within(dialog).getByTestId('W-CHAT-03.join'));
    expect(api.count('POST /api/invites/join')).toBe(0);
    expect(within(dialog).getByTestId('W-CHAT-03.error')).toHaveTextContent(
      'Enter all 8 characters.',
    );
  });

  test('Join looks off until all 8 are in (WSO-016)', async () => {
    chatApi();
    renderApp('/rooms/join', { as: me });

    const dialog = await screen.findByRole('dialog', { name: 'Join with code' });
    const join = within(dialog).getByTestId('W-CHAT-03.join');
    expect(join).toHaveAttribute('aria-disabled', 'true');
    await userEvent.type(within(dialog).getByLabelText('Invite code'), 'K7QM2X9P');
    expect(join).not.toHaveAttribute('aria-disabled');
  });

  describe('a code in the clipboard', () => {
    function clipboard(text: string, state: 'granted' | 'prompt') {
      const readText = vi.fn(() => Promise.resolve(text));
      const own = (name: string, value: unknown) =>
        Object.defineProperty(navigator, name, { configurable: true, enumerable: true, value });
      own('clipboard', { readText });
      own('permissions', { query: () => Promise.resolve({ state }) });
      return readText;
    }
    afterEach(() => {
      Reflect.deleteProperty(navigator, 'clipboard');
      Reflect.deleteProperty(navigator, 'permissions');
    });

    test('is offered by name and pasted (W-CHAT-03.paste)', async () => {
      clipboard('k7qm2x9p', 'granted');
      chatApi();
      renderApp('/rooms/join', { as: me });

      const dialog = await screen.findByTestId('W-CHAT-03');
      await waitFor(() => expect(dialog).toHaveTextContent('Paste K7QM2X9P from your clipboard?'));
      fireEvent.click(within(dialog).getByRole('button', { name: 'Paste' }));
      await waitFor(() =>
        expect(within(dialog).getByTestId('W-CHAT-03.code')).toHaveValue('K7QM2X9P'),
      );
    });

    test('that is not a code is never shown', async () => {
      const readText = clipboard('my secret text', 'granted');
      chatApi();
      renderApp('/rooms/join', { as: me });

      const dialog = await screen.findByTestId('W-CHAT-03');
      await waitFor(() => expect(readText).toHaveBeenCalled());
      expect(dialog).toHaveTextContent('Paste from your clipboard?');
      expect(dialog).not.toHaveTextContent(/secret/i);
    });

    // Codes have no 0, O, 1 or I (`INVITE_ALPHABET`): this may be a password.
    test.each(['Passw0rd', 'horizons', 'hunter21'])(
      '%s is no code and is not shown',
      async (text) => {
        const readText = clipboard(text, 'granted');
        chatApi();
        renderApp('/rooms/join', { as: me });

        const dialog = await screen.findByTestId('W-CHAT-03');
        await waitFor(() => expect(readText).toHaveBeenCalled());
        await act(() => new Promise((done) => setTimeout(done, 20)));
        expect(dialog).toHaveTextContent('Paste from your clipboard?');
        expect(dialog).not.toHaveTextContent(new RegExp(text, 'i'));
      },
    );

    test('is not read before the browser allows it', async () => {
      const readText = clipboard('K7QM2X9P', 'prompt');
      chatApi();
      renderApp('/rooms/join', { as: me });

      await screen.findByTestId('W-CHAT-03');
      await act(() => new Promise((done) => setTimeout(done, 20)));
      expect(readText).not.toHaveBeenCalled();
    });
  });

  test('closing goes back to the rooms page', async () => {
    chatApi();
    const router = renderApp('/rooms/join', { as: me });

    await userEvent.click(await screen.findByRole('button', { name: 'Cancel' }));
    await waitFor(() => expect(router.state.location.pathname).toBe('/rooms'));
  });

  test('a code too long without spaces is cut to 8', async () => {
    chatApi();
    renderApp('/rooms/join', { as: me });

    const field = await screen.findByTestId('W-CHAT-03.code');
    await userEvent.type(field, 'ABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNOP');
    expect(field).toHaveValue('ABCDEFGH');
  });
});

// BG-CHAT-09 (UI-032; frames W-CHAT-08.join, M-CHAT-03): a shared room link opened by someone
// who is not a member shows the public room's preview; anything else stays Not found.
describe('W-CHAT-08 a room link for a non-member', () => {
  test('a public room’s link shows its preview, and Join opens the room', async () => {
    const api = chatApi({
      room: joined,
      extra: {
        'GET /api/rooms/r-lounge': [failure(404, 'not_found'), json(details(joined))],
        'GET /api/rooms/r-lounge/messages': [failure(404, 'not_found'), json([])],
        'GET /api/rooms/r-lounge/preview': json(lounge),
        'POST /api/rooms/r-lounge/join': json({ room: 'r-lounge', kind: 'public', role: 'member' }),
      },
    });
    const router = renderApp('/rooms/r-lounge', { as: me });

    const preview = await screen.findByTestId('W-CHAT-08');
    expect(preview).toHaveTextContent('The foyer');
    expect(preview).toHaveTextContent('Public room · 64 / 100 members');
    expect(screen.queryByTestId('W-SYSTEM-01')).not.toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-CHAT-08.join'));

    expect(await screen.findByTestId('W-CHAT-07.composer')).toBeInTheDocument();
    expect(router.state.location.pathname).toBe('/rooms/r-lounge');
    expect(api.count('POST /api/rooms/r-lounge/join')).toBe(1);
  });

  test('Cancel goes back to Rooms', async () => {
    chatApi({
      extra: {
        'GET /api/rooms/r-lounge': failure(404, 'not_found'),
        'GET /api/rooms/r-lounge/preview': json(lounge),
      },
    });
    const router = renderApp('/rooms/r-lounge', { as: me });

    await userEvent.click(await screen.findByTestId('W-CHAT-08.cancel'));
    await waitFor(() => expect(router.state.location.pathname).toBe('/rooms'));
  });

  test('without a preview (private, closed, unknown) the link stays Not found', async () => {
    chatApi({ extra: { 'GET /api/rooms/r-lounge': failure(404, 'not_found') } });
    renderApp('/rooms/r-lounge', { as: me });

    expect(await screen.findByTestId('W-SYSTEM-01')).toHaveTextContent('Nothing here');
    expect(screen.queryByTestId('W-CHAT-08')).not.toBeInTheDocument();
  });
});
