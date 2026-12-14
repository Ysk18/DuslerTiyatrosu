import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally, startSessionWith } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { empty, FakeChannel, failure, fakeApi, json, tokenResponse } from './testing.ts';

type Blocked = Schemas['BlockedUser'];

const PAGE_1 = 'GET /api/users/me/blocks?page=1';
const PAGE_2 = 'GET /api/users/me/blocks?page=2';

function blocked(username: string, id: string, at = '2026-11-03T12:00:00Z'): Blocked {
  return { id, username, blocked_at: at };
}
const mert = blocked('mertkareler', '0190e6c0-0000-7000-8000-0000000000b1');
const spoiler = blocked(
  'spoilerking',
  '0190e6c0-0000-7000-8000-0000000000b2',
  '2026-10-21T12:00:00Z',
);
const reel = blocked(
  'reel_talk_99',
  '0190e6c0-0000-7000-8000-0000000000b3',
  '2026-09-02T12:00:00Z',
);

const page = (items: Blocked[], number = 1, has_more = false): Schemas['BlockedPage'] => ({
  items,
  page: number,
  has_more,
});

function renderBlocked() {
  startSessionWith(tokenResponse('t'));
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/settings/blocked'] });
  render(<RouterProvider router={router} />);
  return screen.findByTestId('W-SAFETY-01');
}

const rows = () => screen.queryAllByTestId('W-SAFETY-01.blocked-user');

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => signOutLocally());

describe('W-SAFETY-01 · Blocked users', () => {
  test('lists the blocked users, newest first, with the day each was blocked', async () => {
    fakeApi({ [PAGE_1]: json(page([mert, spoiler, reel])) });
    const root = await renderBlocked();

    expect(
      within(root).getByRole('heading', { level: 1, name: 'Blocked users' }),
    ).toBeInTheDocument();
    expect(
      within(root).getByText(
        "People you block can't see your cinema, reviews or messages, and you won't see theirs. They aren't told.",
      ),
    ).toBeInTheDocument();
    await screen.findByText('@mertkareler');
    expect(rows().map((row) => row.textContent)).toEqual([
      expect.stringContaining('@mertkareler'),
      expect.stringContaining('@spoilerking'),
      expect.stringContaining('@reel_talk_99'),
    ]);
    expect(rows()[0]).toHaveTextContent('Blocked 3 Nov 2026');
    expect(rows()[2]).toHaveTextContent('Blocked 2 Sep 2026');
    expect(within(rows()[1]).getByTestId('W-SAFETY-01.unblock')).toHaveAccessibleName(
      'Unblock @spoilerking',
    );
    expect(screen.getByRole('link', { name: 'Blocked users' })).toHaveAttribute(
      'aria-current',
      'page',
    );
  });

  test('says so when nobody is blocked', async () => {
    fakeApi({ [PAGE_1]: json(page([])) });
    await renderBlocked();

    expect(await screen.findByTestId('W-SAFETY-01.empty')).toHaveTextContent(
      "You haven't blocked anyone.",
    );
  });

  test('Load more reads the next page and shows each user once', async () => {
    // A full page of 50 (the server's page size); a block made elsewhere pushed the last one down.
    const others = Array.from({ length: 48 }, (_, n) =>
      blocked(`other${n}`, `0190e6c0-0000-7000-8000-${String(900 + n).padStart(12, '0')}`),
    );
    const server = fakeApi({
      [PAGE_1]: json(page([mert, spoiler, ...others], 1, true)),
      [PAGE_2]: json(page([others[47], reel], 2, false)),
    });
    await renderBlocked();
    await screen.findByText('@mertkareler');

    await userEvent.click(screen.getByTestId('W-SAFETY-01.load-more'));

    await screen.findByText('@reel_talk_99');
    expect(rows()).toHaveLength(51);
    expect(server.count(PAGE_2)).toBe(1);
    expect(screen.queryByTestId('W-SAFETY-01.load-more')).not.toBeInTheDocument();
  });

  test('unblock asks first, then removes the row and says so', async () => {
    const remove = `DELETE /api/users/me/blocks/${spoiler.id}`;
    const server = fakeApi({ [PAGE_1]: json(page([mert, spoiler])), [remove]: empty(204) });
    await renderBlocked();
    await screen.findByText('@spoilerking');

    await userEvent.click(within(rows()[1]).getByTestId('W-SAFETY-01.unblock'));
    const dialog = screen.getByRole('dialog', { name: 'Unblock @spoilerking?' });
    expect(dialog).toBe(screen.getByTestId('W-SAFETY-01.unblock-dialog'));
    expect(
      within(dialog).getByText(
        "They'll be able to find your cinema and contact you again, as your privacy settings allow.",
      ),
    ).toBeInTheDocument();
    // Decision 6 (spec section 25): matches come back on unblock, so the design's "won't come back" is not said.
    expect(dialog).not.toHaveTextContent("won't come back");
    expect(server.count(remove)).toBe(0);
    await userEvent.click(within(dialog).getByRole('button', { name: 'Unblock' }));

    expect(await screen.findByTestId('W-SAFETY-01.toast')).toHaveTextContent(
      '@spoilerking is unblocked.',
    );
    expect(server.count(remove)).toBe(1);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(rows()).toHaveLength(1);
  });

  test('Cancel keeps the block', async () => {
    const remove = `DELETE /api/users/me/blocks/${mert.id}`;
    const server = fakeApi({ [PAGE_1]: json(page([mert])), [remove]: empty(204) });
    await renderBlocked();
    await screen.findByText('@mertkareler');

    await userEvent.click(screen.getByTestId('W-SAFETY-01.unblock'));
    await userEvent.click(screen.getByRole('button', { name: 'Cancel' }));

    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(server.count(remove)).toBe(0);
    expect(rows()).toHaveLength(1);
  });

  test('a failed unblock keeps the row and the dialog, with the reason', async () => {
    const remove = `DELETE /api/users/me/blocks/${mert.id}`;
    fakeApi({ [PAGE_1]: json(page([mert])), [remove]: failure(503, 'unknown') });
    await renderBlocked();
    await screen.findByText('@mertkareler');

    await userEvent.click(screen.getByTestId('W-SAFETY-01.unblock'));
    await userEvent.click(screen.getByRole('button', { name: 'Unblock' }));

    expect(await screen.findByRole('alert')).toHaveTextContent("Couldn't send. Try again.");
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    expect(rows()).toHaveLength(1);
  });

  test('a failed load says so and loads again on Try again', async () => {
    fakeApi({ [PAGE_1]: [failure(503, 'unknown'), json(page([mert]))] });
    const root = await renderBlocked();

    expect(await within(root).findByRole('alert')).toHaveTextContent(
      "Couldn't load this. Check your connection and try again.",
    );
    await userEvent.click(within(root).getByRole('button', { name: 'Try again' }));

    expect(await screen.findByText('@mertkareler')).toBeInTheDocument();
  });
});

describe('W-SAFETY-01 · Blocked users after an unblock (review fixes)', () => {
  const many = (from: number, to: number) =>
    Array.from({ length: to - from }, (_, n) =>
      blocked(`user${from + n}`, `0190e6c0-0000-7000-8000-${String(from + n).padStart(12, '0')}`),
    );

  test('Load more after an unblock still shows the user who moved up to the earlier page', async () => {
    // The server pages by offset: unblocking one of the first 50 moves user50 onto page 1.
    const first = many(0, 50);
    const remove = `DELETE /api/users/me/blocks/${first[0].id}`;
    const server = fakeApi({
      [PAGE_1]: [json(page(first, 1, true)), json(page(many(1, 51), 1, true))],
      [PAGE_2]: json(page(many(51, 53), 2, false)),
      [remove]: empty(204),
    });
    await renderBlocked();
    await screen.findByText('@user0');

    await userEvent.click(within(rows()[0]).getByTestId('W-SAFETY-01.unblock'));
    await userEvent.click(screen.getByTestId('W-SAFETY-01.confirm-unblock'));
    await screen.findByTestId('W-SAFETY-01.toast');
    await userEvent.click(screen.getByTestId('W-SAFETY-01.load-more'));
    expect(await screen.findByText('@user50')).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-SAFETY-01.load-more'));

    expect(await screen.findByText('@user52')).toBeInTheDocument();
    expect(rows()).toHaveLength(52);
    expect(server.count(PAGE_1)).toBe(2);
    expect(server.count(PAGE_2)).toBe(1);
  });

  test('unblocking every user shown while more exist does not say nobody is blocked', async () => {
    const remove = `DELETE /api/users/me/blocks/${mert.id}`;
    fakeApi({ [PAGE_1]: json(page([mert], 1, true)), [remove]: empty(204) });
    await renderBlocked();
    await screen.findByText('@mertkareler');

    await userEvent.click(screen.getByTestId('W-SAFETY-01.unblock'));
    await userEvent.click(screen.getByTestId('W-SAFETY-01.confirm-unblock'));
    await screen.findByTestId('W-SAFETY-01.toast');

    expect(screen.queryByTestId('W-SAFETY-01.empty')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-SAFETY-01.load-more')).toBeInTheDocument();
  });

  test('after an unblock the focus goes to the page heading, not to the removed row', async () => {
    const remove = `DELETE /api/users/me/blocks/${mert.id}`;
    fakeApi({ [PAGE_1]: json(page([mert, spoiler])), [remove]: empty(204) });
    await renderBlocked();
    await screen.findByText('@mertkareler');

    await userEvent.click(within(rows()[0]).getByTestId('W-SAFETY-01.unblock'));
    await userEvent.click(screen.getByTestId('W-SAFETY-01.confirm-unblock'));
    await screen.findByTestId('W-SAFETY-01.toast');

    expect(screen.getByRole('heading', { level: 1, name: 'Blocked users' })).toHaveFocus();
  });
});
