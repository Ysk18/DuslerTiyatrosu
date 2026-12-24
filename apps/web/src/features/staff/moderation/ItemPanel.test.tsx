import type { Schemas } from '@solaris/api-types';
import { screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, test } from 'vitest';
import userEvent from '@testing-library/user-event';
import { signOutLocally } from '../../../api/session.ts';
import { admin, fakeApi, type Handler, json, moderator } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { photo, photoIn, photoUrls } from '../../../test/photo.ts';
import { ITEM_ID, itemDetail, MERT_ID, moderatedUser, queueItem, staffShell } from '../testing.ts';

afterEach(() => signOutLocally());

const QUEUE = 'GET /api/moderation/queue';
const ITEM = `GET /api/moderation/queue/${ITEM_ID}`;
const ROOM_ID = '01900000-0000-7000-8000-0000000000d7';
const MESSAGE = queueItem({
  target: { kind: 'message', id: '01900000-0000-7000-8000-0000000000e3' },
  text: 'a rude word here',
  report_count: 1,
  flag_count: 1,
  report_reasons: ['harassment'],
  filter_reasons: ['flagged_word'],
});
const REVIEW = queueItem({
  target: { kind: 'review', id: '01900000-0000-7000-8000-0000000000e4' },
  author_name: 'spoilerking',
  text: 'He was dead all along.',
  report_reasons: ['spoiler'],
});

function message(
  overrides: Partial<Schemas['ContextMessage']> & { id: string },
): Schemas['ContextMessage'] {
  return {
    author_id: '01900000-0000-7000-8000-0000000000a5',
    author_name: 'selin',
    sent_at: '2026-11-12T22:14:00Z',
    text: 'Cure next week?',
    deleted: false,
    removed: false,
    target: false,
    ...overrides,
  };
}

async function openItem(
  item: Schemas['QueueItem'],
  detail: Schemas['QueueItemDetail'],
  as = moderator(),
  more: Record<string, Handler | Handler[]> = {},
) {
  const api = fakeApi({
    ...staffShell(),
    [QUEUE]: json({ items: [item], next: null }),
    [ITEM]: json(detail),
    ...more,
  });
  renderApp('/moderation', { as });
  await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
  return { api, panel: await screen.findByTestId('W-MOD-01.panel') };
}

const PHOTO = 'GET /api/profiles/mertkaya/photo?v=p1';

describe('W-MOD-01 item panel: the author card (BG-STAFF-04)', () => {
  test('shows the display name over @username, the role, member since and earlier decisions', async () => {
    const author = moderatedUser({
      display_name: 'Mert Kaya',
      photo_version: 'p1',
      removals: 1,
      suspensions: 1,
    });
    photoUrls();
    const { api, panel } = await openItem(MESSAGE, itemDetail(MESSAGE, { author }), moderator(), {
      [PHOTO]: photo,
    });

    const card = await within(panel).findByTestId('W-MOD-01.author');
    expect(within(card).getByRole('link', { name: 'Mert Kaya' })).toHaveAttribute(
      'href',
      '/u/mertkaya',
    );
    expect(card).toHaveTextContent('@mertkaya');
    expect(card).toHaveTextContent('User');
    expect(card).toHaveTextContent(
      'Member since Jun 2025 · 1 earlier removal · 1 earlier suspension',
    );
    // #484: the photo is read with the session.
    await waitFor(() => expect(photoIn(card)).toHaveAttribute('src', 'blob:photo'));
    const [{ init }] = api.calls(PHOTO);
    expect(new Headers(init.headers).get('Authorization')).toMatch(/^Bearer /);
    expect(within(card).getByRole('link', { name: 'Moderation history' })).toHaveAttribute(
      'href',
      `/moderation/users/${MERT_ID}`,
    );
  });

  test('a profile hidden from staff shows the username only; no earlier decisions says so', async () => {
    const { panel } = await openItem(MESSAGE, itemDetail(MESSAGE, { author: moderatedUser() }));

    const card = await within(panel).findByTestId('W-MOD-01.author');
    expect(within(card).getByRole('link', { name: '@mertkaya' })).toHaveAttribute(
      'href',
      '/u/mertkaya',
    );
    expect(card).toHaveTextContent('Member since Jun 2025 · no earlier decisions');
    expect(card.querySelector('img')).toBeNull();
  });

  test('an author under a suspension now says so', async () => {
    const author = moderatedUser({ suspensions: 2, suspended_now: true });
    const { panel } = await openItem(MESSAGE, itemDetail(MESSAGE, { author }));

    const card = await within(panel).findByTestId('W-MOD-01.author');
    expect(card).toHaveTextContent('2 earlier suspensions · suspended now');
    // WST-018: the API hides a suspended person's cinema from staff too, so no link to it.
    expect(within(card).queryByRole('link', { name: '@mertkaya' })).not.toBeInTheDocument();
    expect(within(card).getByRole('link', { name: 'Moderation history' })).toBeInTheDocument();
  });

  test('for a Moderator a staff author cannot be suspended, from the card alone', async () => {
    const author = moderatedUser({ username: 'can_ozturk', role: 'moderator' });
    const { api } = await openItem(MESSAGE, itemDetail(MESSAGE, { author }));

    await waitFor(() =>
      expect(screen.getByTestId('W-MOD-01.suspend-author')).toHaveAttribute(
        'aria-disabled',
        'true',
      ),
    );
    expect(
      screen.getByText("Moderators and Admins can't be suspended from the queue. Ask an Admin."),
    ).toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-01.author')).toHaveTextContent('Moderator');
    expect(api.count(`GET /api/admin/users/${MERT_ID}`)).toBe(0);
  });

  test('an Admin reads the role from the card, not from the admin user page', async () => {
    const { api } = await openItem(
      MESSAGE,
      itemDetail(MESSAGE, { author: moderatedUser() }),
      admin(),
    );

    await screen.findByTestId('W-MOD-01.author');
    expect(screen.getByTestId('W-MOD-01.suspend-author')).not.toHaveAttribute('aria-disabled');
    expect(screen.getByRole('link', { name: 'Admin user page' })).toHaveAttribute(
      'href',
      `/admin/users/${MERT_ID}`,
    );
    expect(api.count(`GET /api/admin/users/${MERT_ID}`)).toBe(0);
  });
});

describe('W-MOD-01 item panel: the context (BG-STAFF-05)', () => {
  test('a message shows its room and the messages around it, the reported one veiled', async () => {
    const detail = itemDetail(MESSAGE, {
      context: {
        room: { id: ROOM_ID, kind: 'private', name: 'Horror Thursdays' },
        around: [
          message({ id: 'm-1' }),
          message({
            id: 'm-2',
            author_id: MERT_ID,
            author_name: 'mertkaya',
            sent_at: '2026-11-12T22:16:00Z',
            text: 'a rude word here',
            target: true,
          }),
          message({ id: 'm-3', author_name: null, author_id: null, text: null, deleted: true }),
          message({
            id: 'm-4',
            author_name: 'zeynep',
            sent_at: '2026-11-12T22:19:00Z',
            text: 'Can we keep it about the films, please.',
            removed: true,
          }),
        ],
        review: null,
        screening: null,
      },
    });
    const { panel } = await openItem(MESSAGE, detail);

    const context = await within(panel).findByTestId('W-MOD-01.context');
    expect(within(panel).getByRole('heading', { level: 2 })).toHaveTextContent(
      'Message in Horror Thursdays',
    );
    expect(context).toHaveTextContent('Horror Thursdays');
    expect(context).toHaveTextContent('Private room · staff view');
    expect(context).toHaveTextContent('Cure next week?');
    expect(context).toHaveTextContent('Message deleted');
    expect(context).toHaveTextContent('Can we keep it about the films, please.');
    expect(context).toHaveTextContent('Removed');
    const reported = within(context).getByTestId('W-MOD-01.context-target');
    expect(reported).toHaveTextContent('mertkaya');
    expect(reported).toHaveTextContent('Reported');
    expect(reported).not.toHaveTextContent('a rude word here');
    await userEvent.click(within(reported).getByRole('button', { name: /Reveal/ }));
    expect(reported).toHaveTextContent('a rude word here');
    // Staff cannot browse a private room: no link to it.
    expect(within(panel).queryByRole('link', { name: /Open the room/ })).not.toBeInTheDocument();
  });

  test('a message in a public room links to the room', async () => {
    const inPublic = itemDetail(MESSAGE, {
      context: {
        room: { id: ROOM_ID, kind: 'public', name: 'Horror Thursdays' },
        around: [message({ id: 'm-2', target: true, text: 'a rude word here' })],
        review: null,
        screening: null,
      },
    });
    const { panel } = await openItem(MESSAGE, inPublic);

    await within(panel).findByTestId('W-MOD-01.context');
    expect(panel).toHaveTextContent('Public room · staff view');
    expect(within(panel).getByRole('link', { name: /Open the room/ })).toHaveAttribute(
      'href',
      `/rooms/${ROOM_ID}`,
    );
  });

  test('a private conversation shows the reported message only', async () => {
    const direct = itemDetail(MESSAGE, {
      context: {
        room: { id: ROOM_ID, kind: 'direct', name: null },
        around: [message({ id: 'm-2', target: true, text: 'a rude word here' })],
        review: null,
        screening: null,
      },
    });
    const { panel } = await openItem(MESSAGE, direct);

    const context = await within(panel).findByTestId('W-MOD-01.context');
    expect(context).toHaveTextContent('Private conversation · staff view');
    expect(within(panel).queryByRole('link', { name: /Open the room/ })).not.toBeInTheDocument();
  });

  test('a review shows the film, the rating and that the author did not mark a spoiler', async () => {
    const detail = itemDetail(REVIEW, {
      context: {
        room: null,
        around: [],
        review: {
          diary_entry_id: '01900000-0000-7000-8000-0000000000f4',
          film_id: 666277,
          film_title: 'Past Lives',
          release_year: 2023,
          rating: 3.5,
          spoiler: false,
          watched_on: '2026-11-11',
        },
        screening: null,
      },
    });
    const { panel } = await openItem(REVIEW, detail);

    const context = await within(panel).findByTestId('W-MOD-01.context');
    expect(within(panel).getByRole('heading', { level: 2 })).toHaveTextContent(
      'Review of Past Lives',
    );
    expect(within(context).getByRole('link', { name: /Past Lives/ })).toHaveAttribute(
      'href',
      '/film/666277',
    );
    expect(context).toHaveTextContent('(2023)');
    expect(within(context).getByRole('img', { name: '3.5 stars' })).toBeInTheDocument();
    expect(context).toHaveTextContent('Spoiler, not marked by the author');
    expect(context).not.toHaveTextContent('He was dead all along.');
    expect(
      within(panel).getByRole('link', { name: /Open the diary entry of @spoilerking/ }),
    ).toHaveAttribute(
      'href',
      '/u/spoilerking?tab=diary&entry=01900000-0000-7000-8000-0000000000f4',
    );
  });

  test('a review the author marked as a spoiler says so', async () => {
    const detail = itemDetail(REVIEW, {
      context: {
        room: null,
        around: [],
        review: {
          diary_entry_id: '01900000-0000-7000-8000-0000000000f4',
          film_id: 666277,
          film_title: 'Past Lives',
          release_year: null,
          rating: null,
          spoiler: true,
          watched_on: '2026-11-11',
        },
        screening: null,
      },
    });
    const { panel } = await openItem(REVIEW, detail);

    const context = await within(panel).findByTestId('W-MOD-01.context');
    expect(context).toHaveTextContent('Spoiler, marked by the author');
    expect(context).toHaveTextContent('Not rated');
  });

  // #468: the frame's CTX_NIGHT line, "Movie Night in Slow Cinema Club · Sun 22 Nov 21:00 ·
  // 7 PARTICIPANTS".
  test('a Movie Night shows its room, when it starts and its participants', async () => {
    const night = queueItem({
      target: { kind: 'movie_night', id: '01900000-0000-7000-8000-0000000000e5' },
      text: 'Sunday double feature?',
    });
    const detail = itemDetail(night, {
      context: {
        room: { id: ROOM_ID, kind: 'public', name: 'Slow Cinema Club' },
        around: [],
        review: null,
        screening: { starts_at: '2026-11-22T21:00:00Z', participants: 7 },
      },
    });
    const { panel } = await openItem(night, detail);

    const context = await within(panel).findByTestId('W-MOD-01.context');
    expect(within(panel).getByRole('heading', { level: 2 })).toHaveTextContent(
      'Movie Night in Slow Cinema Club',
    );
    expect(context).toHaveTextContent('Movie Night in Slow Cinema Club · Sun 22 Nov 21:00');
    expect(context).toHaveTextContent('7 participants');
    expect(context).toHaveTextContent('Sunday double feature?');
  });

  test('a Film Event shows its room, when it starts and who is going', async () => {
    const event = queueItem({
      target: { kind: 'film_event', id: '01900000-0000-7000-8000-0000000000e6' },
      text: 'Free screening!! Tickets at http://tix-free.example',
    });
    const detail = itemDetail(event, {
      context: {
        room: { id: ROOM_ID, kind: 'private', name: 'Kadıköy Thursday Screenings' },
        around: [],
        review: null,
        screening: { starts_at: '2026-11-26T19:30:00Z', participants: 1 },
      },
    });
    const { panel } = await openItem(event, detail);

    const context = await within(panel).findByTestId('W-MOD-01.context');
    expect(within(panel).getByRole('heading', { level: 2 })).toHaveTextContent(
      'Film Event in Kadıköy Thursday Screenings',
    );
    expect(context).toHaveTextContent(
      'Film Event in Kadıköy Thursday Screenings · Thu 26 Nov 19:30',
    );
    expect(context).toHaveTextContent('1 going');
  });

  test('a Movie Night of a private conversation names only the kind of room', async () => {
    const night = queueItem({
      target: { kind: 'movie_night', id: '01900000-0000-7000-8000-0000000000e5' },
      text: 'Just us',
    });
    const detail = itemDetail(night, {
      context: {
        room: { id: ROOM_ID, kind: 'direct', name: null },
        around: [],
        review: null,
        screening: null,
      },
    });
    const { panel } = await openItem(night, detail);

    const context = await within(panel).findByTestId('W-MOD-01.context');
    expect(context).toHaveTextContent('Movie Night in a private conversation');
    expect(context).toHaveTextContent('Private conversation · staff view');
    expect(context).not.toHaveTextContent('participants');
    expect(within(panel).queryByRole('link', { name: /Open the room/ })).not.toBeInTheDocument();
  });

  test('without a context (closed item or the contract placeholder) the stored text is shown', async () => {
    const { panel } = await openItem(MESSAGE, itemDetail(MESSAGE));

    await within(panel).findByText('zeynep');
    expect(within(panel).queryByTestId('W-MOD-01.context')).not.toBeInTheDocument();
    expect(within(panel).getByRole('heading', { level: 2 })).toHaveTextContent(
      'Message by @mertkaya',
    );
    expect(within(panel).queryByTestId('W-MOD-01.author')).toBeInTheDocument();
    await userEvent.click(within(panel).getByRole('button', { name: /Reveal/ }));
    expect(panel).toHaveTextContent('a rude word here');
  });
});

describe('W-MOD-01 item panel: a reported profile (WST-063)', () => {
  test('shows what the person wrote, not the stored field names', async () => {
    const profile = queueItem({
      target: { kind: 'user', id: MERT_ID },
      text: 'Display name: Free Movies HD\nBio: Watch every film\nfor free\nPhoto: (none)',
    });
    const { panel } = await openItem(profile, itemDetail(profile));

    expect(panel).toHaveTextContent('Bio and links');
    expect(panel).toHaveTextContent('Watch every film for free');
    expect(panel).toHaveTextContent('Display name: Free Movies HD · no photo');
    expect(panel).not.toHaveTextContent('Bio: ');
    const row = screen.getByTestId(`W-MOD-01.item-${ITEM_ID}`);
    expect(row).toHaveTextContent('Watch every film');
    expect(row).not.toHaveTextContent('Display name');
  });
});

describe('W-MOD-01 item panel: what the content filter matched (#467)', () => {
  test('names the list, the masked entry, how it matched and the action', async () => {
    const detail = itemDetail(MESSAGE, {
      reports: [],
      flags: [
        {
          reasons: ['flagged_word'],
          text: 'You idiot, bedava bilet here',
          created_at: '2026-11-12T22:16:00Z',
          matches: [
            { list: 'en', entry: 'idiot', how: 'whole_word', action: 'flag' },
            { list: 'tr', entry: 'bedava bilet', how: 'phrase', action: 'block' },
          ],
        },
      ],
    });
    await openItem(MESSAGE, detail);

    const lines = screen.getAllByTestId('W-MOD-01.flag-match').map((line) => line.textContent);
    expect(lines).toEqual([
      'English list · matched “i***t” (whole word) · Flag',
      'Turkish list · matched “b****a b***t” (phrase) · Block',
    ]);
  });

  test('a flag stored before matches were kept shows no match line', async () => {
    const detail = itemDetail(MESSAGE, {
      reports: [],
      flags: [
        {
          reasons: ['flagged_word'],
          text: 'a rude word here',
          created_at: '2026-11-12T22:16:00Z',
          matches: [],
        },
      ],
    });
    const { panel } = await openItem(MESSAGE, detail);

    expect(panel).toHaveTextContent('Content filter');
    expect(screen.queryByTestId('W-MOD-01.flag-match')).not.toBeInTheDocument();
  });
});
