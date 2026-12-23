import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { admin, fakeApi, failure, json, moderator } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import {
  adminUser,
  decision,
  ITEM_ID,
  itemDetail,
  LONG,
  MERT_ID,
  queueItem,
  staffShell,
} from '../testing.ts';

const panelHeading = async () =>
  within(await screen.findByTestId('W-MOD-01.panel')).getByRole('heading', { level: 2 });

afterEach(() => {
  vi.useRealTimers();
  signOutLocally();
});

const QUEUE = 'GET /api/moderation/queue';
const ITEM = `/api/moderation/queue/${ITEM_ID}`;
const LIST_ITEM = queueItem();
const NIGHT = queueItem({
  id: '01900000-0000-7000-8000-0000000000c2',
  target: { kind: 'movie_night', id: '01900000-0000-7000-8000-0000000000e2' },
  author_id: '01900000-0000-7000-8000-0000000000a2',
  author_name: 'promo_night',
  text: 'Sunday double feature?',
  report_reasons: ['spam'],
});
const FLAGGED = queueItem({
  id: '01900000-0000-7000-8000-0000000000c3',
  target: { kind: 'message', id: '01900000-0000-7000-8000-0000000000e3' },
  author_name: 'can_ozturk',
  author_id: '01900000-0000-7000-8000-0000000000a3',
  text: 'a rude word here',
  report_count: 0,
  flag_count: 1,
  report_reasons: [],
  filter_reasons: ['flagged_word'],
});

function queue(items = [LIST_ITEM, NIGHT, FLAGGED], next: string | null = null) {
  return json({ items, next });
}

describe('W-MOD-01 Queue', () => {
  test('lists open items with their target, author, reasons and counts', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue() });
    renderApp('/moderation', { as: moderator() });

    const row = await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`);
    expect(row).toHaveTextContent('List');
    expect(row).toHaveTextContent('Films for people with taste');
    expect(row).toHaveTextContent('Spam');
    expect(row).toHaveTextContent('1 report');
    expect(within(row).getByRole('link', { name: '@mertkaya' })).toHaveAttribute(
      'href',
      '/u/mertkaya',
    );
    expect(within(row).getByRole('link', { name: /Open the list/ })).toHaveAttribute(
      'href',
      `/lists/${LIST_ITEM.target.id}`,
    );
    expect(screen.getByTestId(`W-MOD-01.item-${NIGHT.id}`)).toHaveTextContent('Movie Night');
    // WST-001: staff outside the room cannot open its night (404), so there is no link.
    expect(
      within(screen.getByTestId(`W-MOD-01.item-${NIGHT.id}`)).queryByRole('link', {
        name: /Open the/,
      }),
    ).not.toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-01.count')).toHaveTextContent('3 open · oldest first');
  });

  test('offensive text is veiled in the list until revealed', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue() });
    renderApp('/moderation', { as: moderator() });

    const row = await screen.findByTestId(`W-MOD-01.item-${FLAGGED.id}`);
    expect(row).not.toHaveTextContent('a rude word here');
    await userEvent.click(within(row).getByRole('button', { name: /flagged word\. Reveal/i }));

    expect(row).toHaveTextContent('a rude word here');
  });

  test('J opens the first item when none is open; X reveals its veiled text (RR-069)', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue([FLAGGED, LIST_ITEM]),
      [`GET /api/moderation/queue/${FLAGGED.id}`]: json(itemDetail(FLAGGED)),
    });
    renderApp('/moderation', { as: moderator() });
    await screen.findByTestId(`W-MOD-01.item-${FLAGGED.id}`);

    await userEvent.keyboard('j');
    const panel = await screen.findByTestId('W-MOD-01.panel');
    await within(panel).findByRole('button', { name: /flagged word\. Reveal/i });
    expect(panel).not.toHaveTextContent('a rude word here');
    await userEvent.keyboard('x');
    expect(panel).toHaveTextContent('a rude word here');
  });

  test('opening an item shows its reports, the author and the history links', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue(), [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)) });
    renderApp('/moderation', { as: moderator() });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));

    const panel = await screen.findByTestId('W-MOD-01.panel');
    expect(panel).toHaveTextContent('Item 1 of 3');
    expect(within(panel).getByRole('link', { name: 'zeynep' })).toHaveAttribute(
      'href',
      '/u/zeynep',
    );
    expect(panel).toHaveTextContent('Ticket spam again.');
    expect(within(panel).getByRole('link', { name: 'Moderation history' })).toHaveAttribute(
      'href',
      `/moderation/users/${MERT_ID}`,
    );
    expect(within(panel).getByRole('link', { name: 'Content history' })).toHaveAttribute(
      'href',
      `/moderation/content/list/${LIST_ITEM.target.id}`,
    );
    expect(within(panel).queryByRole('link', { name: 'Admin user page' })).not.toBeInTheDocument();
  });

  test('Dismiss closes the item with an Undo toast and sends the decision when the toast ends', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const api = fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`POST ${ITEM}/decision`]: json(decision({ action: 'dismiss', reason: null })),
    });
    renderApp('/moderation', { as: moderator() });

    await user.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await user.click(await screen.findByTestId('W-MOD-01.dismiss'));

    expect(screen.getByTestId('W-MOD-01.status')).toHaveTextContent('Dismissed. The list stays.');
    // RR-070: the toast shows it; the status line is for screen readers only.
    expect(screen.getByTestId('W-MOD-01.status')).toHaveClass('sr-only');
    expect(screen.queryByTestId(`W-MOD-01.item-${ITEM_ID}`)).not.toBeInTheDocument();
    expect(api.count(`POST ${ITEM}/decision`)).toBe(0);
    act(() => vi.advanceTimersByTime(7000));

    await waitFor(() =>
      expect(api.bodies(`POST ${ITEM}/decision`)).toEqual([{ action: 'dismiss' }]),
    );
  });

  // RR-019: there is no reopen API, so a dismissal waiting for its Undo is sent at once when
  // the tab is hidden or closed (keepalive), instead of being lost.
  test('closing the tab during the Undo time still sends the dismissal', async () => {
    const user = userEvent.setup();
    const api = fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`POST ${ITEM}/decision`]: json(decision({ action: 'dismiss', reason: null })),
    });
    renderApp('/moderation', { as: moderator() });

    await user.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await user.click(await screen.findByTestId('W-MOD-01.dismiss'));
    expect(api.count(`POST ${ITEM}/decision`)).toBe(0);
    act(() => {
      window.dispatchEvent(new Event('pagehide'));
    });

    await waitFor(() => expect(api.count(`POST ${ITEM}/decision`)).toBe(1));
    expect(api.calls(`POST ${ITEM}/decision`)[0].init.keepalive).toBe(true);
  });

  test('Undo brings the dismissed item back and sends nothing', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const api = fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`POST ${ITEM}/decision`]: json(decision({ action: 'dismiss', reason: null })),
    });
    renderApp('/moderation', { as: moderator() });

    await user.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await user.click(await screen.findByTestId('W-MOD-01.dismiss'));
    await user.click(screen.getByRole('button', { name: 'Undo' }));
    act(() => vi.advanceTimersByTime(7000));

    expect(await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`)).toBeInTheDocument();
    expect(api.count(`POST ${ITEM}/decision`)).toBe(0);
  });

  // #377 review: holding D repeats the key; each repeat would dismiss the next item, and Undo
  // brings back only the last one.
  test('holding D dismisses one item: a repeated key is ignored', async () => {
    const user = userEvent.setup();
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`GET /api/moderation/queue/${NIGHT.id}`]: json(itemDetail(NIGHT)),
    });
    renderApp('/moderation', { as: moderator() });

    await user.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await panelHeading();
    act(() => {
      document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'd', bubbles: true }));
    });
    act(() => {
      document.body.dispatchEvent(
        new KeyboardEvent('keydown', { key: 'd', repeat: true, bubbles: true }),
      );
    });

    expect(screen.queryByTestId(`W-MOD-01.item-${ITEM_ID}`)).not.toBeInTheDocument();
    expect(screen.getByTestId(`W-MOD-01.item-${NIGHT.id}`)).toBeInTheDocument();
  });

  // #377 review: the failure was only in the screen-reader line.
  test('a dismissal that was not saved says so in a toast and brings the item back', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`POST ${ITEM}/decision`]: failure(500, 'internal', 'Something went wrong.'),
    });
    renderApp('/moderation', { as: moderator() });

    await user.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await user.click(await screen.findByTestId('W-MOD-01.dismiss'));
    act(() => vi.advanceTimersByTime(7000));

    expect(await screen.findByTestId('W-MOD-01.dismiss-failed-toast')).toHaveTextContent(
      "The dismissal wasn't saved: Something went wrong.",
    );
    expect(await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`)).toBeInTheDocument();
  });

  test('Remove needs a reason, removes the item and tells who was told', async () => {
    const api = fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`GET /api/moderation/queue/${NIGHT.id}`]: json(itemDetail(NIGHT)),
      [`POST ${ITEM}/decision`]: json(decision()),
    });
    renderApp('/moderation', { as: moderator() });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.remove'));
    const dialog = screen.getByTestId('W-MOD-02');
    expect(dialog).toHaveTextContent('Remove this list?');
    expect(dialog).toHaveTextContent('It is hidden from everyone except staff.');
    await userEvent.click(within(dialog).getByTestId('W-MOD-02.confirm'));
    expect(screen.getByText('Choose a reason. The author sees it.')).toBeInTheDocument();

    await userEvent.click(within(dialog).getByTestId('W-MOD-02.reason-spam'));
    await userEvent.type(within(dialog).getByTestId('W-MOD-02.details'), 'Ticket spam.');
    await userEvent.click(within(dialog).getByTestId('W-MOD-02.confirm'));

    expect(await screen.findByTestId('W-MOD-01.status')).toHaveTextContent(
      'List removed. The author and 1 reporter were told.',
    );
    expect(api.bodies(`POST ${ITEM}/decision`)).toEqual([
      { action: 'remove', reason: 'spam', details: 'Ticket spam.' },
    ]);
    expect(screen.queryByTestId(`W-MOD-01.item-${ITEM_ID}`)).not.toBeInTheDocument();
    // The next item opens.
    expect(await screen.findByTestId('W-MOD-01.panel')).toHaveTextContent('promo_night');
  });

  test('removing a Movie Night says it cancels the night', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue([NIGHT]),
      [`GET /api/moderation/queue/${NIGHT.id}`]: json(itemDetail(NIGHT)),
    });
    renderApp('/moderation', { as: moderator() });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${NIGHT.id}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.remove'));

    expect(screen.getByTestId('W-MOD-02.confirm')).toHaveTextContent('Remove and cancel night');
    expect(screen.getByTestId('W-MOD-02')).toHaveTextContent('Removing it cancels the night.');
  });

  test('Suspend author removes the content and suspends for 1, 7 or 30 days', async () => {
    const api = fakeApi({
      ...staffShell(),
      [QUEUE]: queue([LIST_ITEM]),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`POST ${ITEM}/decision`]: json(decision()),
    });
    renderApp('/moderation', { as: moderator() });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.suspend-author'));
    const dialog = screen.getByTestId('W-MOD-03');
    expect(dialog).toHaveTextContent('Suspend @mertkaya?');
    expect(dialog).toHaveTextContent('For longer or indefinite suspensions, ask an Admin.');
    await userEvent.click(within(dialog).getByTestId('W-MOD-03.duration-30'));
    await userEvent.click(within(dialog).getByTestId('W-MOD-03.reason-harassment'));
    expect(within(dialog).getByTestId('W-MOD-03.confirm')).toHaveTextContent('Suspend for 30 days');
    await userEvent.click(within(dialog).getByTestId('W-MOD-03.confirm'));

    await waitFor(() =>
      expect(api.bodies(`POST ${ITEM}/decision`)).toEqual([
        { action: 'remove', reason: 'harassment', suspend_days: 30 },
      ]),
    );
    expect(await screen.findByTestId('W-MOD-01.status')).toHaveTextContent(
      '@mertkaya is suspended for 30 days',
    );
  });

  test('an item another moderator closed first says so and offers the next item', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`POST ${ITEM}/decision`]: failure(
        409,
        'conflict',
        'Already closed by another moderator: deniz removed this list at 10:11. Nothing was changed by you.',
      ),
    });
    renderApp('/moderation', { as: moderator() });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.remove'));
    await userEvent.click(screen.getByTestId('W-MOD-02.reason-spam'));
    await userEvent.click(screen.getByTestId('W-MOD-02.confirm'));

    expect(await screen.findByTestId('W-MOD-01.already-closed')).toHaveTextContent(
      'deniz removed this list at 10:11',
    );
    await userEvent.click(screen.getByTestId('W-MOD-01.next-item'));
    expect(await screen.findByTestId('W-MOD-01.panel')).toHaveTextContent('promo_night');
  });

  test('a moderator cannot decide on their own content', async () => {
    const own = queueItem({ author_id: moderator().id, author_name: 'modmira' });
    fakeApi({ ...staffShell(), [QUEUE]: queue([own]), [`GET ${ITEM}`]: json(itemDetail(own)) });
    renderApp('/moderation', { as: moderator() });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));

    expect(await screen.findByTestId('W-MOD-01.own-content')).toHaveTextContent(
      'This is about your own content. Another moderator decides.',
    );
    expect(screen.getByTestId('W-MOD-01.remove')).toHaveAttribute('aria-disabled', 'true');
    expect(screen.getByTestId('W-MOD-01.dismiss')).toHaveAttribute('aria-disabled', 'true');
  });

  test('for an Admin a staff author cannot be suspended from the queue', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue([LIST_ITEM]),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`GET /api/admin/users/${MERT_ID}`]: json({ user: adminUser({ role: 'moderator' }) }),
    });
    renderApp('/moderation', { as: admin() });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));

    await waitFor(() =>
      expect(screen.getByTestId('W-MOD-01.suspend-author')).toHaveAttribute(
        'aria-disabled',
        'true',
      ),
    );
    expect(
      screen.getByText("Moderators and Admins can't be suspended from the queue. Ask an Admin."),
    ).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Admin user page' })).toHaveAttribute(
      'href',
      `/admin/users/${MERT_ID}`,
    );
  });

  test('an author who deleted their account has no link and cannot be suspended', async () => {
    const gone = queueItem({ author_id: null, author_name: 'oldname' });
    fakeApi({ ...staffShell(), [QUEUE]: queue([gone]), [`GET ${ITEM}`]: json(itemDetail(gone)) });
    renderApp('/moderation', { as: moderator() });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));

    const panel = await screen.findByTestId('W-MOD-01.panel');
    expect(panel).toHaveTextContent('The author deleted their account.');
    expect(within(panel).queryByRole('link', { name: 'oldname' })).not.toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-01.suspend-author')).toHaveAttribute('aria-disabled', 'true');
  });

  test('the Type filter asks the API for one kind', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      'GET /api/moderation/queue?kind=movie_night': queue([NIGHT]),
    });
    renderApp('/moderation', { as: moderator() });
    await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`);

    await userEvent.click(screen.getByTestId('W-MOD-01.kind'));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Movie Night' }));

    await waitFor(() =>
      expect(screen.queryByTestId(`W-MOD-01.item-${ITEM_ID}`)).not.toBeInTheDocument(),
    );
    expect(screen.getByTestId(`W-MOD-01.item-${NIGHT.id}`)).toBeInTheDocument();
  });

  test('the Source filter keeps the content filter flags only, also while the server ignores it', async () => {
    // The contract placeholder parses the filters and ignores them: every item comes back.
    fakeApi({ ...staffShell(), [QUEUE]: queue(), [`${QUEUE}?source=filter`]: queue() });
    renderApp('/moderation', { as: moderator() });
    await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`);

    await userEvent.click(screen.getByTestId('W-MOD-01.source'));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Content filter' }));

    expect(await screen.findByTestId(`W-MOD-01.item-${FLAGGED.id}`)).toBeInTheDocument();
    expect(screen.queryByTestId(`W-MOD-01.item-${ITEM_ID}`)).not.toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-01.count')).toHaveTextContent('1 open');
  });

  test('Source and Reason ask the API; the header shows the server total (BG-STAFF-03)', async () => {
    const api = fakeApi({
      ...staffShell(),
      [QUEUE]: json({ items: [LIST_ITEM, NIGHT, FLAGGED], next: null, total: 3 }),
      [`${QUEUE}?source=filter`]: json({ items: [FLAGGED], next: null, total: 1 }),
      [`${QUEUE}?source=filter&filter_reason=flagged_word`]: json({
        items: [FLAGGED],
        next: null,
        total: 1,
      }),
    });
    const router = renderApp('/moderation', { as: moderator() });
    await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`);

    await userEvent.click(screen.getByTestId('W-MOD-01.source'));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Content filter' }));
    await waitFor(() => expect(api.count(`${QUEUE}?source=filter`)).toBe(1));
    await userEvent.click(await screen.findByTestId('W-MOD-01.reason'));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Flagged word' }));

    await waitFor(() =>
      expect(api.count(`${QUEUE}?source=filter&filter_reason=flagged_word`)).toBe(1),
    );
    expect(await screen.findByTestId(`W-MOD-01.item-${FLAGGED.id}`)).toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-01.count')).toHaveTextContent('1 open');
    expect(router.state.location.search).toBe('?source=filter&reason=flagged_word');
  });

  test('a report reason asks report_reason; Spoiler marks asks its source', async () => {
    const api = fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`${QUEUE}?report_reason=spam`]: json({ items: [LIST_ITEM, NIGHT], next: null, total: 2 }),
      [`${QUEUE}?source=spoiler_marks&report_reason=spam`]: json({
        items: [],
        next: null,
        total: 0,
      }),
    });
    renderApp('/moderation', { as: moderator() });
    await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`);

    await userEvent.click(screen.getByTestId('W-MOD-01.reason'));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Spam' }));
    await waitFor(() => expect(api.count(`${QUEUE}?report_reason=spam`)).toBe(1));
    expect(await screen.findByTestId('W-MOD-01.count')).toHaveTextContent('2 open');
    await userEvent.click(screen.getByTestId('W-MOD-01.source'));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Spoiler marks' }));

    expect(await screen.findByTestId('W-MOD-01.empty')).toHaveTextContent(
      'No items match these filters',
    );
    expect(api.count(`${QUEUE}?source=spoiler_marks&report_reason=spam`)).toBe(1);
  });

  test('the header counts every page from the server total (BG-STAFF-03)', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: json({ items: [LIST_ITEM], next: NIGHT.id, total: 8 }) });
    renderApp('/moderation', { as: moderator() });

    expect(await screen.findByTestId('W-MOD-01.count')).toHaveTextContent('8 open · oldest first');
  });

  test('a total of 0 next to items is unknown: the loaded items are counted', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: json({ items: [LIST_ITEM], next: NIGHT.id, total: 0 }) });
    renderApp('/moderation', { as: moderator() });

    expect(await screen.findByTestId('W-MOD-01.count')).toHaveTextContent('1+ open · oldest first');
  });

  test('rows link a public room, a diary entry and the current username (BG-STAFF-06)', async () => {
    const room = (kind: 'public' | 'private' | 'direct', name: string | null) => ({
      id: '01900000-0000-7000-8000-0000000000d7',
      kind,
      name,
    });
    const inPublic = queueItem({
      ...FLAGGED,
      room: room('public', 'Horror Thursdays'),
      author_username: 'can_ozturk',
    });
    const inClub = queueItem({
      ...FLAGGED,
      id: '01900000-0000-7000-8000-0000000000c5',
      target: { kind: 'message', id: '01900000-0000-7000-8000-0000000000e5' },
      room: room('private', 'Slow Cinema Club'),
    });
    const clubRoom = queueItem({
      id: '01900000-0000-7000-8000-0000000000c6',
      target: { kind: 'room', id: '01900000-0000-7000-8000-0000000000e6' },
      room: room('private', 'Slow Cinema Club'),
    });
    const review = queueItem({
      id: '01900000-0000-7000-8000-0000000000c4',
      target: { kind: 'review', id: '01900000-0000-7000-8000-0000000000e4' },
      author_name: 'spoiler_old',
      author_username: 'spoilerking',
      diary_entry_id: '01900000-0000-7000-8000-0000000000f4',
    });
    fakeApi({ ...staffShell(), [QUEUE]: queue([inPublic, inClub, clubRoom, review]) });
    renderApp('/moderation', { as: moderator() });

    const publicRow = await screen.findByTestId(`W-MOD-01.item-${inPublic.id}`);
    expect(within(publicRow).getByRole('link', { name: /Open the room/ })).toHaveAttribute(
      'href',
      '/rooms/01900000-0000-7000-8000-0000000000d7',
    );
    // Staff cannot browse private rooms and conversations: those rows open the panel only.
    const clubRow = screen.getByTestId(`W-MOD-01.item-${inClub.id}`);
    expect(within(clubRow).queryByRole('link', { name: /Open the/ })).not.toBeInTheDocument();
    const clubRoomRow = screen.getByTestId(`W-MOD-01.item-${clubRoom.id}`);
    expect(within(clubRoomRow).queryByRole('link', { name: /Open the/ })).not.toBeInTheDocument();
    const reviewRow = screen.getByTestId(`W-MOD-01.item-${review.id}`);
    expect(
      within(reviewRow).getByRole('link', { name: /Open the diary entry of @spoilerking/ }),
    ).toHaveAttribute(
      'href',
      '/u/spoilerking?tab=diary&entry=01900000-0000-7000-8000-0000000000f4',
    );
    expect(within(reviewRow).getByRole('link', { name: '@spoilerking' })).toHaveAttribute(
      'href',
      '/u/spoilerking',
    );
  });

  test('without the links (contract placeholder) a review opens the diary and a room its page', async () => {
    const review = queueItem({
      id: '01900000-0000-7000-8000-0000000000c4',
      target: { kind: 'review', id: '01900000-0000-7000-8000-0000000000e4' },
    });
    const room = queueItem({
      id: '01900000-0000-7000-8000-0000000000c6',
      target: { kind: 'room', id: '01900000-0000-7000-8000-0000000000e6' },
    });
    fakeApi({ ...staffShell(), [QUEUE]: queue([review, room, FLAGGED]) });
    renderApp('/moderation', { as: moderator() });

    const reviewRow = await screen.findByTestId(`W-MOD-01.item-${review.id}`);
    expect(
      within(reviewRow).getByRole('link', { name: /Open the diary of @mertkaya/ }),
    ).toHaveAttribute('href', '/u/mertkaya?tab=diary');
    expect(
      within(screen.getByTestId(`W-MOD-01.item-${room.id}`)).getByRole('link', {
        name: /Open the room/,
      }),
    ).toHaveAttribute('href', '/rooms/01900000-0000-7000-8000-0000000000e6');
    expect(
      within(screen.getByTestId(`W-MOD-01.item-${FLAGGED.id}`)).queryByRole('link', {
        name: /Open the/,
      }),
    ).not.toBeInTheDocument();
  });

  test('Load more reads the next page', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue([LIST_ITEM], NIGHT.id),
      [`GET /api/moderation/queue?after=${NIGHT.id}`]: queue([NIGHT]),
    });
    renderApp('/moderation', { as: moderator() });

    await userEvent.click(await screen.findByTestId('W-MOD-01.load-more'));

    expect(await screen.findByTestId(`W-MOD-01.item-${NIGHT.id}`)).toBeInTheDocument();
    expect(screen.queryByTestId('W-MOD-01.load-more')).not.toBeInTheDocument();
  });

  test('an empty queue says there is nothing to review', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue([]) });
    renderApp('/moderation', { as: moderator() });

    const empty = await screen.findByTestId('W-MOD-01.empty');
    expect(empty).toHaveTextContent('Nothing to review');
    expect(empty).toHaveTextContent('New reports and filter flags appear here, oldest first.');
  });

  test('a failed load says so; Reload tries again', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: [failure(500, 'internal'), queue()] });
    renderApp('/moderation', { as: moderator() });

    const error = await screen.findByTestId('W-MOD-01.error');
    await userEvent.click(within(error).getByRole('button', { name: 'Reload' }));

    expect(await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`)).toBeInTheDocument();
  });

  test('a long text without spaces renders in the list and the panel', async () => {
    const long = queueItem({ text: LONG, report_reasons: ['other'] });
    fakeApi({ ...staffShell(), [QUEUE]: queue([long]), [`GET ${ITEM}`]: json(itemDetail(long)) });
    renderApp('/moderation', { as: moderator() });

    expect(await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`)).toHaveTextContent(LONG);
    await userEvent.click(screen.getByTestId(`W-MOD-01.open-${ITEM_ID}`));
    expect(await screen.findByTestId('W-MOD-01.panel')).toHaveTextContent(LONG);
  });

  test('on a phone an open item replaces the list and Back returns to it', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue(), [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)) });
    renderApp('/moderation', { as: moderator(), width: 390, touch: true });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    expect(await screen.findByTestId('W-MOD-01.panel')).toBeInTheDocument();
    expect(screen.queryByTestId(`W-MOD-01.item-${NIGHT.id}`)).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Back to the queue' }));
    expect(await screen.findByTestId(`W-MOD-01.item-${NIGHT.id}`)).toBeInTheDocument();
  });

  // RR-068: after a decision the next item takes the focus.
  test('after a decision the next item has the focus', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue(),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`GET /api/moderation/queue/${NIGHT.id}`]: json(itemDetail(NIGHT)),
      [`POST ${ITEM}/decision`]: json(decision()),
    });
    renderApp('/moderation', { as: moderator(), width: 1440 });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.remove'));
    await userEvent.click(screen.getByTestId('W-MOD-02.reason-spam'));
    await userEvent.click(screen.getByTestId('W-MOD-02.confirm'));

    await waitFor(async () => expect(await panelHeading()).toHaveTextContent('promo_night'));
    await waitFor(async () => expect(await panelHeading()).toHaveFocus());
  });

  // RR-068: on a narrow screen the opened item replaces the list and takes the focus.
  test('on a tablet an opened item takes the focus', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue(), [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)) });
    renderApp('/moderation', { as: moderator(), width: 820, touch: true });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await waitFor(async () => expect(await panelHeading()).toHaveFocus());
  });

  // RR-071: who closed it, what they did, when and why, in words; no Next item when none is left.
  test('already closed: the decision in words, and no Next item when nothing is left', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue([LIST_ITEM]),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`POST ${ITEM}/decision`]: failure(
        409,
        'conflict',
        'Already closed: deniz chose "remove". Nothing was changed by you.',
      ),
      [`GET /api/moderation/content/list/${LIST_ITEM.target.id}/history`]: json([
        {
          item: LIST_ITEM,
          closed_at: '2026-11-14T10:11:00Z',
          decision: decision({ action: 'remove', reason: 'spam', details: null }),
        },
      ]),
    });
    renderApp('/moderation', { as: moderator(), width: 1440 });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.remove'));
    await userEvent.click(screen.getByTestId('W-MOD-02.reason-spam'));
    await userEvent.click(screen.getByTestId('W-MOD-02.confirm'));

    const banner = await screen.findByTestId('W-MOD-01.already-closed');
    await waitFor(() =>
      expect(banner).toHaveTextContent(
        /deniz removed this list at \d\d:\d\d · Spam\. Nothing was changed by you\./,
      ),
    );
    expect(banner).not.toHaveTextContent('"remove"');
    expect(screen.queryByTestId('W-MOD-01.next-item')).toBeNull();
  });

  test('already closed without a history: the server sentence without the raw action', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue([LIST_ITEM, NIGHT]),
      [`GET ${ITEM}`]: json(itemDetail(LIST_ITEM)),
      [`POST ${ITEM}/decision`]: failure(
        409,
        'conflict',
        'Already closed: deniz chose "dismiss". Nothing was changed by you.',
      ),
      [`GET /api/moderation/content/list/${LIST_ITEM.target.id}/history`]: failure(500, 'internal'),
    });
    renderApp('/moderation', { as: moderator(), width: 1440 });

    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.remove'));
    await userEvent.click(screen.getByTestId('W-MOD-02.reason-spam'));
    await userEvent.click(screen.getByTestId('W-MOD-02.confirm'));

    expect(await screen.findByTestId('W-MOD-01.already-closed')).toHaveTextContent(
      'deniz dismissed this list. Nothing was changed by you.',
    );
    expect(screen.getByTestId('W-MOD-01.next-item')).toBeInTheDocument();
  });
});

/** Every item answers its detail, so any of them can be opened. */
const details = (items: ReturnType<typeof queueItem>[]) =>
  Object.fromEntries(
    items.map((item) => [`GET /api/moderation/queue/${item.id}`, json(itemDetail(item))]),
  );
const ALL = [LIST_ITEM, NIGHT, FLAGGED];

describe('W-MOD-01 keyboard: one current item (WST-002)', () => {
  test('J and K open the next and previous row and take the focus with them', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue(ALL), ...details(ALL) });
    renderApp('/moderation', { as: moderator(), width: 1440 });
    const first = await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`);
    act(() => first.focus());

    await userEvent.keyboard('j');
    expect(first).toHaveAttribute('aria-selected', 'true');
    expect(first).toHaveFocus();

    await userEvent.keyboard('j');
    const second = screen.getByTestId(`W-MOD-01.item-${NIGHT.id}`);
    expect(second).toHaveAttribute('aria-selected', 'true');
    expect(second).toHaveFocus();

    await userEvent.keyboard('k');
    expect(first).toHaveAttribute('aria-selected', 'true');
    expect(first).toHaveFocus();
  });

  test('with an item open the arrows open the row they reach', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue(ALL), ...details(ALL) });
    renderApp('/moderation', { as: moderator(), width: 1440 });
    const first = await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`);
    act(() => first.focus());
    await userEvent.keyboard('j{ArrowDown}');

    const second = screen.getByTestId(`W-MOD-01.item-${NIGHT.id}`);
    expect(second).toHaveFocus();
    expect(second).toHaveAttribute('aria-selected', 'true');
  });

  test('with nothing open the arrows only move the focus, and J opens the focused row', async () => {
    fakeApi({ ...staffShell(), [QUEUE]: queue(ALL), ...details(ALL) });
    renderApp('/moderation', { as: moderator(), width: 1440 });
    const first = await screen.findByTestId(`W-MOD-01.item-${ITEM_ID}`);
    act(() => first.focus());
    await userEvent.keyboard('{ArrowDown}');
    expect(screen.queryByTestId('W-MOD-01.panel')).not.toBeInTheDocument();
    const second = screen.getByTestId(`W-MOD-01.item-${NIGHT.id}`);
    expect(second).toHaveFocus();

    await userEvent.keyboard('j');
    expect(second).toHaveAttribute('aria-selected', 'true');
  });
});

describe('W-MOD-01 already closed by another moderator', () => {
  async function conflictOnSecond() {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue(ALL),
      ...details(ALL),
      [`POST /api/moderation/queue/${NIGHT.id}/decision`]: failure(
        409,
        'conflict',
        'Already closed: deniz chose "remove". Nothing was changed by you.',
      ),
    });
    renderApp('/moderation', { as: moderator(), width: 1440 });
    await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${NIGHT.id}`));
    await userEvent.click(await screen.findByTestId('W-MOD-01.remove'));
    await userEvent.click(screen.getByTestId('W-MOD-02.reason-spam'));
    await userEvent.click(screen.getByTestId('W-MOD-02.confirm'));
    return screen.findByTestId('W-MOD-01.already-closed');
  }

  // WST-015: the notice stands under a long item, so the focus brings it into view.
  test('the notice takes the focus', async () => {
    const notice = await conflictOnSecond();
    await waitFor(() => expect(notice).toHaveFocus());
  });

  // WST-016: the next item is the one after the closed one, not the first of the list.
  test('Next item opens the item after the closed one', async () => {
    await conflictOnSecond();
    await userEvent.click(screen.getByTestId('W-MOD-01.next-item'));
    await waitFor(async () => expect(await panelHeading()).toHaveTextContent('can_ozturk'));
  });

  test('J opens the item after the closed one', async () => {
    await conflictOnSecond();
    await userEvent.keyboard('j');
    await waitFor(async () => expect(await panelHeading()).toHaveTextContent('can_ozturk'));
  });
});

describe('W-MOD-01 rows and counts', () => {
  // WST-004: with an item open the row still says whose it is, where, and how often reported.
  test('rows with an open item keep the place, the author and the counts', async () => {
    const inRoom = queueItem({
      ...FLAGGED,
      report_count: 2,
      report_reasons: ['harassment'],
      room: { id: 'r-1', kind: 'private', name: 'Horror Thursdays' },
    });
    fakeApi({ ...staffShell(), [QUEUE]: queue([inRoom]), ...details([inRoom]) });
    renderApp('/moderation', { as: moderator(), width: 1440 });
    const row = await screen.findByTestId(`W-MOD-01.item-${inRoom.id}`);
    expect(row).toHaveTextContent('Horror Thursdays · room');
    await userEvent.click(screen.getByTestId(`W-MOD-01.open-${inRoom.id}`));

    expect(row).toHaveTextContent('Horror Thursdays · room · @can_ozturk');
    expect(row).toHaveTextContent(/2 reports · 1 flag · \d+ d ago/);
  });

  // WST-057: the button goes away with the last page; the focus goes to the first new row.
  test('Load more moves the focus to the first new row', async () => {
    fakeApi({
      ...staffShell(),
      [QUEUE]: queue([LIST_ITEM], 'c-2'),
      [`${QUEUE}?after=c-2`]: queue([NIGHT, FLAGGED]),
    });
    renderApp('/moderation', { as: moderator(), width: 1440 });
    await userEvent.click(await screen.findByTestId('W-MOD-01.load-more'));

    await waitFor(() => expect(screen.getByTestId(`W-MOD-01.item-${NIGHT.id}`)).toHaveFocus());
  });
});
