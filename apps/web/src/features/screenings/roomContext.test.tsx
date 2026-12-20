import { screen } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { json, user } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { deniz, room, ROOM, ROOM_GET, screeningsApi } from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

// BG-CHAT-06: W-NIGHT-03 names the other person from `GET /api/rooms/{id}` (`other`) instead
// of the extra members call; the members call stays the fallback while `other` is absent.
describe('W-NIGHT-03 · the other person of a private conversation', () => {
  test('the room’s `other` names them, without asking for the members', async () => {
    const api = screeningsApi({
      [ROOM_GET]: json(room({ kind: 'direct', name: null, other: deniz })),
    });
    renderApp(`/rooms/${ROOM}/movie-nights/new`, { as: user() });

    expect(await screen.findByText('With deniz')).toBeInTheDocument();
    expect(
      screen.getByText('Only you and deniz can see and join this Movie Night.'),
    ).toBeInTheDocument();
    expect(api.count(`GET /api/rooms/${ROOM}/members`)).toBe(0);
  });
});
