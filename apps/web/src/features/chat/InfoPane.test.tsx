import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json } from '../../test/api.ts';
import { photo, photoIn, photoUrls } from '../../test/photo.ts';
import { renderApp } from '../../test/render.tsx';
import { ada, chatApi, club, deniz, details, kadikoy, me, members, selin } from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const CLUB = '/api/rooms/r-club';
const inAWeek = () => new Date(Date.now() + 7 * 86_400_000 - 60_000).toISOString();

async function openInfo() {
  await userEvent.click(await screen.findByTestId('W-CHAT-07.info'));
  return screen.findByTestId('W-CHAT-07.room-info');
}

describe('W-CHAT-07 room info', () => {
  test('the owner sees the room, Edit room, Members, Invite codes, Removed users, Leave and Report', async () => {
    chatApi({
      extra: {
        [`GET ${CLUB}/invites`]: json([
          { code: 'K7QM2X9P', room: 'r-club', expires_at: inAWeek() },
        ]),
        [`GET ${CLUB}/removals`]: json([]),
      },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    expect(pane).toHaveTextContent('Slow Cinema Club');
    expect(pane).toHaveTextContent('Long takes, longer conversations.');
    expect(within(pane).getByRole('button', { name: 'Edit room' })).toBeInTheDocument();
    expect(within(pane).getByTestId('W-CHAT-07.info-members')).toHaveTextContent('3 / 100');
    expect(within(pane).getByTestId('W-CHAT-07.info-invites')).toHaveTextContent('1 active');
    expect(within(pane).getByTestId('W-CHAT-07.info-removed')).toBeInTheDocument();
    expect(within(pane).getByRole('button', { name: 'Leave room' })).toBeInTheDocument();
    expect(within(pane).getByRole('button', { name: 'Report room' })).toBeInTheDocument();
  });

  test('a member sees neither Edit room, Invite codes nor Removed users', async () => {
    chatApi({ room: kadikoy });
    renderApp('/rooms/r-kadikoy', { as: me, width: 1600 });

    const pane = await openInfo();
    expect(within(pane).queryByRole('button', { name: 'Edit room' })).not.toBeInTheDocument();
    expect(within(pane).queryByTestId('W-CHAT-07.info-invites')).not.toBeInTheDocument();
    expect(within(pane).queryByTestId('W-CHAT-07.info-removed')).not.toBeInTheDocument();
  });

  test('Esc closes the pane over the timeline', async () => {
    chatApi();
    renderApp('/rooms/r-club', { as: me, width: 1280 });

    await openInfo();
    await userEvent.keyboard('{Escape}');
    expect(screen.queryByTestId('W-CHAT-07.room-info')).not.toBeInTheDocument();
  });

  // RR-058: below 1600 px the pane over the timeline takes the focus, and gives it back to the
  // Room info button when × or a click outside closes it.
  test('the pane over the timeline takes focus and gives it back when it closes', async () => {
    chatApi();
    renderApp('/rooms/r-club', { as: me, width: 1280 });

    const pane = await openInfo();
    const toggle = screen.getByTestId('W-CHAT-07.info');
    await waitFor(() =>
      expect(pane.closest('aside')).toContainElement(document.activeElement as HTMLElement),
    );
    await userEvent.click(within(pane).getByRole('button', { name: 'Close' }));
    expect(screen.queryByTestId('W-CHAT-07.room-info')).not.toBeInTheDocument();
    expect(toggle).toHaveFocus();

    await openInfo();
    await userEvent.click(screen.getByTestId('W-CHAT-07.room-name'));
    expect(screen.queryByTestId('W-CHAT-07.room-info')).not.toBeInTheDocument();
    expect(toggle).toHaveFocus();
  });

  test('the owner edits the name and description', async () => {
    const api = chatApi({
      extra: { [`PATCH ${CLUB}`]: json(details(club, { name: 'Slower Cinema Club' })) },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByRole('button', { name: 'Edit room' }));
    const name = screen.getByTestId('W-CHAT-07.edit-name');
    await userEvent.clear(name);
    await userEvent.type(name, 'Slower Cinema Club');
    await userEvent.click(screen.getByRole('button', { name: 'Save' }));

    await waitFor(() =>
      expect(screen.getByTestId('W-CHAT-07.room-name')).toHaveTextContent('Slower Cinema Club'),
    );
    expect(api.bodies(`PATCH ${CLUB}`)[0]).toMatchObject({ name: 'Slower Cinema Club' });
  });

  test('leaving as the owner names the next owner; leaving goes back to Rooms', async () => {
    const api = chatApi({
      extra: {
        [`GET ${CLUB}`]: json(details(club, { successor: deniz })),
        [`POST ${CLUB}/leave`]: empty(204),
      },
    });
    const router = renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByRole('button', { name: 'Leave room' }));
    const dialog = await screen.findByRole('dialog', { name: 'Leave Slow Cinema Club?' });
    expect(dialog).toHaveTextContent(
      'deniz will become the owner, as the longest-standing room moderator.',
    );
    await userEvent.click(within(dialog).getByRole('button', { name: 'Leave' }));

    await waitFor(() => expect(router.state.location.pathname).toBe('/rooms'));
    expect(api.count(`POST ${CLUB}/leave`)).toBe(1);
  });

  test('the last member is told the room will be closed', async () => {
    chatApi({ roomMembers: [{ user: ada, role: 'owner', joined_at: '2026-09-01T10:00:00Z' }] });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByRole('button', { name: 'Leave room' }));
    expect(
      await screen.findByRole('dialog', { name: 'Leave Slow Cinema Club?' }),
    ).toHaveTextContent('The room will be closed.');
  });
});

describe('W-CHAT-05 members', () => {
  test('lists the members with their roles; the count and my role on top', async () => {
    chatApi();
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-members'));
    const list = await screen.findByTestId('W-CHAT-05');
    expect(list).toHaveTextContent('3 / 100 members · You: Owner');
    expect(within(list).getByTestId('W-CHAT-05.member-u-deniz')).toHaveTextContent('Room mod');
    expect(within(list).getByRole('link', { name: 'selin' })).toHaveAttribute('href', '/u/selin');
  });

  test('the owner removes a member after confirming', async () => {
    const api = chatApi({ extra: { [`DELETE ${CLUB}/members/u-selin`]: empty(204) } });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-members'));
    const row = await screen.findByTestId('W-CHAT-05.member-u-selin');
    await userEvent.click(within(row).getByRole('button', { name: 'Actions for selin' }));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Remove from room' }));
    const dialog = await screen.findByRole('dialog', {
      name: 'Remove selin from Slow Cinema Club?',
    });
    expect(dialog).toHaveTextContent("They can't rejoin until a moderator allows it.");
    await userEvent.click(within(dialog).getByRole('button', { name: 'Remove' }));

    await waitFor(() =>
      expect(screen.queryByTestId('W-CHAT-05.member-u-selin')).not.toBeInTheDocument(),
    );
    expect(api.count(`DELETE ${CLUB}/members/u-selin`)).toBe(1);
  });

  test('the owner appoints a room moderator', async () => {
    const api = chatApi({ extra: { [`PUT ${CLUB}/members/u-selin/role`]: empty(204) } });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-members'));
    const row = await screen.findByTestId('W-CHAT-05.member-u-selin');
    await userEvent.click(within(row).getByRole('button', { name: 'Actions for selin' }));
    await userEvent.click(
      await screen.findByRole('menuitem', { name: 'Appoint as room moderator' }),
    );

    // The row moves to the Room moderators section.
    await waitFor(() =>
      expect(screen.getByTestId('W-CHAT-05.member-u-selin')).toHaveTextContent('Room mod'),
    );
    expect(api.bodies(`PUT ${CLUB}/members/u-selin/role`)).toEqual([{ role: 'moderator' }]);
  });

  test('a room moderator cannot remove another moderator or change roles', async () => {
    chatApi({
      room: { ...club, role: 'moderator' },
      roomMembers: [
        { user: deniz, role: 'owner', joined_at: '2026-09-01T10:00:00Z' },
        { user: ada, role: 'moderator', joined_at: '2026-09-01T10:00:00Z' },
        { user: { ...selin }, role: 'moderator', joined_at: '2026-09-01T10:00:00Z' },
      ],
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-members'));
    const row = await screen.findByTestId('W-CHAT-05.member-u-selin');
    await userEvent.click(within(row).getByRole('button', { name: 'Actions for selin' }));
    expect(await screen.findByRole('menuitem', { name: 'View cinema' })).toBeInTheDocument();
    expect(screen.queryByRole('menuitem', { name: 'Remove from room' })).not.toBeInTheDocument();
    expect(screen.queryByRole('menuitem', { name: /room moderator/ })).not.toBeInTheDocument();
  });

  test('a 40-character name without spaces stays in its row', async () => {
    const long = {
      id: 'u-long',
      username: 'averyveryverylongusernamewithoutanyspaces',
      verified: false,
    };
    chatApi({
      roomMembers: [...members, { user: long, role: 'member', joined_at: '2026-09-01T10:00:00Z' }],
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-members'));
    const name = within(await screen.findByTestId('W-CHAT-05.member-u-long')).getByRole('link', {
      name: long.username,
    });
    expect(name.className).toContain('truncate');
  });
});

describe('W-CHAT-04 invite codes', () => {
  test('lists the active codes; Copy copies with a toast; New code adds one', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText } });
    const api = chatApi({
      extra: {
        [`GET ${CLUB}/invites`]: json([
          { code: 'K7QM2X9P', room: 'r-club', expires_at: inAWeek() },
        ]),
        [`POST ${CLUB}/invites`]: json(
          { code: 'ZZZZ1111', room: 'r-club', expires_at: inAWeek() },
          201,
        ),
      },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-invites'));
    const codes = await screen.findByTestId('W-CHAT-04');
    expect(codes).toHaveTextContent(
      'Share a code with people you want in the room. Codes work for 7 days. Owner and room moderators can make and revoke them.',
    );
    const code = await within(codes).findByTestId('W-CHAT-04.code-K7QM2X9P');
    expect(code).toHaveTextContent('Valid for 7 more days');
    await userEvent.click(within(code).getByRole('button', { name: 'Copy' }));
    expect(writeText).toHaveBeenCalledWith('K7QM2X9P');
    expect(await screen.findByText('Code copied')).toBeInTheDocument();

    await userEvent.click(within(codes).getByRole('button', { name: 'Create new code' }));
    expect(await within(codes).findByTestId('W-CHAT-04.code-ZZZZ1111')).toBeInTheDocument();
    expect(api.count(`POST ${CLUB}/invites`)).toBe(1);
  });

  test('revoking asks first', async () => {
    const api = chatApi({
      extra: {
        [`GET ${CLUB}/invites`]: json([
          { code: 'K7QM2X9P', room: 'r-club', expires_at: inAWeek() },
        ]),
        [`DELETE ${CLUB}/invites/K7QM2X9P`]: empty(204),
      },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-invites'));
    const code = await screen.findByTestId('W-CHAT-04.code-K7QM2X9P');
    await userEvent.click(within(code).getByRole('button', { name: 'Revoke' }));
    const dialog = await screen.findByRole('dialog', { name: 'Revoke this code?' });
    expect(dialog).toHaveTextContent("People who haven't joined yet can't use it.");
    await userEvent.click(within(dialog).getByRole('button', { name: 'Revoke' }));

    await waitFor(() =>
      expect(screen.queryByTestId('W-CHAT-04.code-K7QM2X9P')).not.toBeInTheDocument(),
    );
    expect(api.count(`DELETE ${CLUB}/invites/K7QM2X9P`)).toBe(1);
  });

  test('no codes yet: Create new code', async () => {
    chatApi({ extra: { [`GET ${CLUB}/invites`]: json([]) } });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-invites'));
    expect(await screen.findByRole('button', { name: 'Create new code' })).toBeInTheDocument();
  });

  test('too many codes: the server’s limit is shown', async () => {
    chatApi({
      extra: {
        [`GET ${CLUB}/invites`]: json([]),
        [`POST ${CLUB}/invites`]: failure(
          409,
          'conflict',
          'A room can have up to 10 active codes.',
        ),
      },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-invites'));
    await userEvent.click(await screen.findByRole('button', { name: 'Create new code' }));
    expect(await screen.findByText('A room can have up to 10 active codes.')).toBeInTheDocument();
  });
});

describe('W-CHAT-05 removed users', () => {
  test('lists removed people and Allow to rejoin takes one off', async () => {
    const api = chatApi({
      extra: {
        [`GET ${CLUB}/removals`]: json([
          {
            user: { id: 'u-x', username: 'xavier', verified: false },
            removed_at: '2026-11-10T12:00:00Z',
          },
        ]),
        [`DELETE ${CLUB}/removals/u-x`]: empty(204),
      },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-removed'));
    const list = await screen.findByTestId('W-CHAT-05.removed');
    expect(list).toHaveTextContent(
      "Removed people can't rejoin, even with a code, until you allow it.",
    );
    await userEvent.click(
      await within(list).findByRole('button', { name: 'Allow xavier to rejoin' }),
    );

    await waitFor(() => expect(within(list).queryByText('xavier')).not.toBeInTheDocument());
    expect(api.count(`DELETE ${CLUB}/removals/u-x`)).toBe(1);
  });
});

// BG-CHAT-01: member rows show the photo when the member has one.
describe('W-CHAT-05 member photos', () => {
  test('a member with a photo shows it; one without shows initials', async () => {
    photoUrls();
    chatApi({
      roomMembers: [
        members[0],
        { ...members[1], user: { ...deniz, photo_version: 'v2' } },
        members[2],
      ],
      extra: { 'GET /api/profiles/deniz/photo?v=v2': photo },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-members'));
    const row = await screen.findByTestId('W-CHAT-05.member-u-deniz');
    // #482: read with my session, not a plain address.
    await waitFor(() => expect(photoIn(row)).toHaveAttribute('src', 'blob:photo'));
    expect(screen.getByTestId('W-CHAT-05.member-u-selin').querySelector('img')).toBeNull();
  });
});

// BG-CHAT-04 (frame M-CHAT-08 "Since 2 Sep"; W-CHAT-05): member rows say since when.
describe('W-CHAT-05 join dates', () => {
  test('each member row says since when they are in the room', async () => {
    chatApi();
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-members'));
    expect(await screen.findByTestId('W-CHAT-05.member-u-selin')).toHaveTextContent(/Since 12 Oct/);
    expect(screen.getByTestId('W-CHAT-05.member-u-deniz')).toHaveTextContent(/Since 3 Sep/);
  });
});

// BG-CHAT-05 (frames W-CHAT-05.owner-leaving, M-CHAT-07.owner-leaving): the server names the
// next owner; without `successor` nobody may take the room, and it closes.
describe('W-CHAT-05 the next owner', () => {
  test('the leave confirmation names the server’s successor', async () => {
    chatApi({
      extra: { [`GET ${CLUB}`]: json(details(club, { successor: selin })) },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByRole('button', { name: 'Leave room' }));
    expect(
      await screen.findByRole('dialog', { name: 'Leave Slow Cinema Club?' }),
    ).toHaveTextContent('selin becomes the owner.');
  });

  test('with members left but no successor, the owner is told the room will be closed', async () => {
    // SR-42 (#518): only suspended members are left, so nobody may inherit; the list still shows
    // them, and naming one would promise what the server will not do.
    chatApi({
      extra: { [`GET ${CLUB}`]: json(details(club, { successor: null })) },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByRole('button', { name: 'Leave room' }));
    const dialog = await screen.findByRole('dialog', { name: 'Leave Slow Cinema Club?' });
    expect(dialog).toHaveTextContent('The room will be closed.');
    expect(dialog).not.toHaveTextContent('becomes the owner');
  });

  test('a successor who is a room moderator is named as the longest-standing one', async () => {
    chatApi({
      extra: { [`GET ${CLUB}`]: json(details(club, { successor: deniz })) },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByRole('button', { name: 'Leave room' }));
    expect(
      await screen.findByRole('dialog', { name: 'Leave Slow Cinema Club?' }),
    ).toHaveTextContent('deniz will become the owner, as the longest-standing room moderator.');
  });
});

// BG-CHAT-07 (frame W-CHAT-05.removed-users): "Removed {date} by {name | you}".
describe('W-CHAT-05 removed users: when and by whom', () => {
  const removal = (
    id: string,
    username: string,
    extra: Partial<{ removed_by: unknown; removed_by_name: string | null }> = {},
  ) => ({
    user: { id, username, verified: false },
    removed_at: '2026-11-12T12:00:00Z',
    ...extra,
  });

  test('names the remover, "you", a deleted remover, and nobody when unknown', async () => {
    chatApi({
      extra: {
        [`GET ${CLUB}/removals`]: json([
          removal('u-a', 'spoilerking', { removed_by: deniz, removed_by_name: 'deniz' }),
          removal('u-b', 'reel_talk_99', { removed_by: ada, removed_by_name: 'ada' }),
          removal('u-c', 'old_troll', { removed_by: null, removed_by_name: 'mert' }),
          removal('u-d', 'quiet_one', { removed_by: null, removed_by_name: null }),
        ]),
      },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-removed'));
    expect(await screen.findByTestId('W-CHAT-05.removed-u-a')).toHaveTextContent(
      'Removed 12 Nov by deniz',
    );
    expect(screen.getByTestId('W-CHAT-05.removed-u-b')).toHaveTextContent('Removed 12 Nov by you');
    expect(screen.getByTestId('W-CHAT-05.removed-u-c')).toHaveTextContent(
      'Removed 12 Nov by mert (deleted)',
    );
    const unknown = screen.getByTestId('W-CHAT-05.removed-u-d');
    expect(unknown).toHaveTextContent('Removed 12 Nov');
    expect(unknown).not.toHaveTextContent(/ by /);
  });
});

// BG-CHAT-08 (frame W-CHAT-04.invite-codes-in-the-right-pane): codes that no longer work.
describe('W-CHAT-04 earlier codes', () => {
  test('revoked and expired codes are listed struck through with why', async () => {
    chatApi({
      extra: {
        [`GET ${CLUB}/invites`]: json([]),
        [`GET ${CLUB}/earlier-invites`]: json([
          { code: 'B4TR8WQ1', room: 'r-club', ended: 'revoked', ended_at: '2026-11-10T09:00:00Z' },
          { code: 'Z2PL6YH3', room: 'r-club', ended: 'expired', ended_at: '2026-11-03T09:00:00Z' },
        ]),
      },
    });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-invites'));
    const earlier = await screen.findByTestId('W-CHAT-04.earlier');
    expect(earlier).toHaveTextContent(/Earlier codes/i);
    const revoked = within(earlier).getByTestId('W-CHAT-04.earlier-B4TR8WQ1');
    expect(revoked).toHaveTextContent('Revoked 10 Nov');
    expect(within(revoked).getByText('B4TR8WQ1').tagName).toBe('DEL');
    expect(within(earlier).getByTestId('W-CHAT-04.earlier-Z2PL6YH3')).toHaveTextContent(
      'Expired 3 Nov',
    );
  });

  test('no earlier codes (or no answer): no section', async () => {
    chatApi({ extra: { [`GET ${CLUB}/invites`]: json([]) } });
    renderApp('/rooms/r-club', { as: me, width: 1600 });

    const pane = await openInfo();
    await userEvent.click(within(pane).getByTestId('W-CHAT-07.info-invites'));
    expect(await screen.findByRole('button', { name: 'Create new code' })).toBeInTheDocument();
    expect(screen.queryByTestId('W-CHAT-04.earlier')).not.toBeInTheDocument();
  });
});
