import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, onTestFinished, test } from 'vitest';
import { endSession, signIn } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import {
  decision,
  detail,
  failure,
  item,
  page,
  requestedPaths,
  sentBody,
  stubApi,
} from './testing.ts';

function open(path = '/moderation') {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

const QUEUE = '/api/moderation/queue';

test('W-MOD-01: the queue lists open items with the author, reasons and counts', async () => {
  stubApi({
    [QUEUE]: page([
      item('i1', {
        report_reasons: ['spam'],
        filter_reasons: ['insecure_link'],
        report_count: 2,
        flag_count: 1,
      }),
      item('i2', { target: { kind: 'review', id: 'r1' }, author_name: 'cem' }),
    ]),
  });

  open();

  expect(await screen.findByTestId('W-MOD-01')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'Queue' })).toBeInTheDocument();
  const first = screen.getByTestId('W-MOD-01.item-i1');
  expect(first).toHaveTextContent('Message');
  expect(first).toHaveTextContent('@ada');
  expect(first).toHaveTextContent('buy cheap tickets');
  expect(first).toHaveTextContent('Spam');
  expect(first).toHaveTextContent('Insecure link');
  expect(first).toHaveTextContent('2 reports · 1 flag');
  expect(screen.getByTestId('W-MOD-01.item-i2')).toHaveTextContent('Review');
  expect(screen.getByTestId('W-MOD-01.item-i2')).toHaveTextContent('1 report');
});

test('offensive text and spoilers stay veiled until revealed', async () => {
  const user = userEvent.setup();
  stubApi({
    [QUEUE]: page([item('i1', { report_reasons: ['harassment'], text: 'a nasty insult' })]),
  });

  open();

  const row = await screen.findByTestId('W-MOD-01.item-i1');
  expect(row).not.toHaveTextContent('a nasty insult');
  expect(row).toHaveTextContent('Hidden: harassment');
  await user.click(within(row).getByRole('button', { name: 'Reveal text' }));
  expect(row).toHaveTextContent('a nasty insult');
});

test('the kind filter asks the server again', async () => {
  const user = userEvent.setup();
  const fetchMock = stubApi({
    [QUEUE]: page([item('i1')]),
    [`${QUEUE}?kind=review`]: page([]),
  });

  open();
  await screen.findByTestId('W-MOD-01.item-i1');
  await user.selectOptions(screen.getByTestId('W-MOD-01.kind'), 'review');

  expect(await screen.findByText('Nothing to review')).toBeInTheDocument();
  expect(requestedPaths(fetchMock)).toContain(`${QUEUE}?kind=review`);
});

test('W-MOD-01.empty-queue: nothing to review', async () => {
  stubApi({ [QUEUE]: page([]) });

  open();

  expect(await screen.findByText('Nothing to review')).toBeInTheDocument();
  expect(
    screen.getByText('New reports and filter flags appear here, oldest first.'),
  ).toBeInTheDocument();
});

test('a user who is not staff is told the queue is for moderators', async () => {
  stubApi({ [QUEUE]: failure(403, 'forbidden', 'Forbidden.') });

  open();

  expect(await screen.findByRole('heading', { name: 'Moderators only' })).toBeInTheDocument();
  expect(screen.queryByTestId('W-MOD-01.item-i1')).not.toBeInTheDocument();
});

test('the next page loads after the last item', async () => {
  const user = userEvent.setup();
  stubApi({
    [QUEUE]: page([item('i1')], 'i1'),
    [`${QUEUE}?after=i1`]: page([item('i2')]),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.load-more'));

  expect(await screen.findByTestId('W-MOD-01.item-i2')).toBeInTheDocument();
  expect(screen.getByTestId('W-MOD-01.item-i1')).toBeInTheDocument();
  expect(screen.queryByTestId('W-MOD-01.load-more')).not.toBeInTheDocument();
});

test('a Load more answer that arrives after the kind changed is dropped', async () => {
  // #141 review: the old kind's next page must not land in the new list.
  const user = userEvent.setup();
  let answerLate: (value: unknown) => void = () => {};
  stubApi({
    [QUEUE]: page([item('i1')], 'i1'),
    [`${QUEUE}?after=i1`]: new Promise((resolve) => {
      answerLate = resolve;
    }),
    [`${QUEUE}?kind=review`]: page([item('r1', { target: { kind: 'review', id: 'rv1' } })]),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.load-more'));
  await user.selectOptions(screen.getByTestId('W-MOD-01.kind'), 'review');
  await screen.findByTestId('W-MOD-01.item-r1');
  answerLate(page([item('i2')]));

  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(screen.queryByTestId('W-MOD-01.item-i2')).not.toBeInTheDocument();
  expect(screen.getByTestId('W-MOD-01.item-r1')).toBeInTheDocument();
});

test('opening an item shows its reports, flags and history links', async () => {
  const user = userEvent.setup();
  const open1 = item('i1', { filter_reasons: ['flagged_word'], flag_count: 1 });
  stubApi({
    [QUEUE]: page([open1]),
    [`${QUEUE}/i1`]: detail(open1, [
      { reasons: ['flagged_word'], text: 'buy cheap tickets', created_at: '2026-12-01T09:00:00Z' },
    ]),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));

  const panel = await screen.findByTestId('W-MOD-01.panel');
  expect(panel).toHaveTextContent('bob');
  expect(panel).toHaveTextContent('Sells tickets in every room.');
  expect(panel).toHaveTextContent('Flagged word');
  expect(within(panel).getByRole('link', { name: 'Content history' })).toHaveAttribute(
    'href',
    '/moderation/content/message/m-i1',
  );
  expect(within(panel).getByRole('link', { name: 'History of @ada' })).toHaveAttribute(
    'href',
    '/moderation/users/u-ada',
  );
});

test('FR-15.12: a user item shows the spoiler marks with who marked each and when', async () => {
  const user = userEvent.setup();
  const spoilers = item('i1', {
    target: { kind: 'user', id: 'u-ada' },
    text: 'Room moderators marked messages of this user as spoilers.',
    report_reasons: [],
    report_count: 0,
    spoiler_mark_count: 2,
  });
  stubApi({
    [QUEUE]: page([spoilers]),
    [`${QUEUE}/i1`]: {
      ...detail(
        spoilers,
        [],
        [
          {
            message_id: 'm1',
            room_id: 'r1',
            room_name: 'Friday Club',
            text: 'The top keeps spinning.',
            marked_by: 'u-deniz',
            marked_by_name: 'deniz',
            marked_at: '2026-12-01T09:00:00Z',
          },
          {
            message_id: 'm2',
            room_id: 'r1',
            room_name: 'Friday Club',
            text: 'Rosebud is the sled.',
            marked_by: null,
            marked_by_name: 'ece',
            marked_at: '2026-12-02T09:00:00Z',
          },
        ],
      ),
      reports: [],
    },
  });

  open();
  expect(await screen.findByText(/2 spoiler marks/)).toBeInTheDocument();
  await user.click(screen.getByTestId('W-MOD-01.open-i1'));

  const marks = await screen.findByTestId('W-MOD-01.spoiler-marks');
  const rows = within(marks).getAllByRole('listitem');
  expect(rows).toHaveLength(2);
  expect(rows[0]).toHaveTextContent('deniz · in Friday Club');
  expect(rows[1]).toHaveTextContent('ece · in Friday Club');
  // The marked text stays veiled until revealed, like any spoiler.
  expect(marks).not.toHaveTextContent('The top keeps spinning.');
  await user.click(within(rows[0]).getByRole('button', { name: 'Reveal text' }));
  expect(rows[0]).toHaveTextContent('The top keeps spinning.');
});

test('an item without spoiler marks has no spoiler marks section', async () => {
  const user = userEvent.setup();
  const open1 = item('i1');
  stubApi({ [QUEUE]: page([open1]), [`${QUEUE}/i1`]: detail(open1) });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));

  await screen.findByTestId('W-MOD-01.panel');
  expect(screen.queryByTestId('W-MOD-01.spoiler-marks')).not.toBeInTheDocument();
});

test('an item about my own content is left to another moderator (D9)', async () => {
  const user = userEvent.setup();
  signIn('token', {
    id: 'u-deniz',
    email: 'deniz@solaris.test',
    username: 'deniz',
    role: 'moderator',
    country: 'TR',
    created_at: '2026-11-01T00:00:00Z',
    google_linked: false,
    has_password: true,
    passkey_count: 0,
  });
  onTestFinished(endSession);
  const mine = item('i1', { author_id: 'u-deniz', author_name: 'deniz' });
  stubApi({ [QUEUE]: page([mine]), [`${QUEUE}/i1`]: detail(mine) });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));

  expect(await screen.findByTestId('W-MOD-01.own-content')).toHaveTextContent(
    'This is about your own content. Another moderator decides.',
  );
  for (const control of ['dismiss', 'remove', 'suspend-author']) {
    expect(screen.getByTestId(`W-MOD-01.${control}`)).toBeDisabled();
  }
});

test('dismissing keeps the content and takes the item off the queue', async () => {
  const user = userEvent.setup();
  const open1 = item('i1');
  const fetchMock = stubApi({
    [QUEUE]: page([open1, item('i2')]),
    [`${QUEUE}/i1`]: detail(open1),
    [`POST ${QUEUE}/i1/decision`]: decision('i1', {
      action: 'dismiss',
      reason: null,
      details: null,
    }),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));
  await user.click(await screen.findByTestId('W-MOD-01.dismiss'));

  expect(await screen.findByRole('status')).toHaveTextContent('Dismissed. The message stays.');
  expect(sentBody(fetchMock, `POST ${QUEUE}/i1/decision`)).toEqual({ action: 'dismiss' });
  expect(screen.queryByTestId('W-MOD-01.item-i1')).not.toBeInTheDocument();
  expect(screen.getByTestId('W-MOD-01.item-i2')).toBeInTheDocument();
});

test('W-MOD-02: removing needs a reason, which the author sees', async () => {
  const user = userEvent.setup();
  const open1 = item('i1');
  const fetchMock = stubApi({
    [QUEUE]: page([open1]),
    [`${QUEUE}/i1`]: detail(open1),
    [`POST ${QUEUE}/i1/decision`]: decision('i1'),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));
  await user.click(await screen.findByTestId('W-MOD-01.remove'));

  const dialog = await screen.findByRole('dialog', { name: 'Remove this message?' });
  expect(dialog).toHaveTextContent('It is hidden from everyone except staff.');
  await user.click(within(dialog).getByTestId('W-MOD-02.confirm'));
  expect(within(dialog).getByText('Choose a reason. The author sees it.')).toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain(`POST ${QUEUE}/i1/decision`);

  await user.click(within(dialog).getByRole('radio', { name: 'Spam' }));
  await user.type(within(dialog).getByTestId('W-MOD-02.details'), 'Ticket spam.');
  expect(dialog).toHaveTextContent('12 / 500');
  await user.click(within(dialog).getByTestId('W-MOD-02.confirm'));

  expect(await screen.findByRole('status')).toHaveTextContent(
    'Message removed. The author was told.',
  );
  expect(sentBody(fetchMock, `POST ${QUEUE}/i1/decision`)).toEqual({
    action: 'remove',
    reason: 'spam',
    details: 'Ticket spam.',
  });
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.queryByTestId('W-MOD-01.item-i1')).not.toBeInTheDocument();
});

test('W-MOD-02: removing a profile says what is cleared and that the account stays', async () => {
  // #141 review: profile's AboutSource clears the name, bio and photo; it hides no account.
  const user = userEvent.setup();
  const profile = item('p1', { target: { kind: 'user', id: 'u-ada' }, text: 'Ada · bio' });
  stubApi({ [QUEUE]: page([profile]), [`${QUEUE}/p1`]: detail(profile) });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-p1'));
  await user.click(await screen.findByTestId('W-MOD-01.remove'));

  const dialog = await screen.findByRole('dialog');
  expect(dialog).toHaveTextContent('Their display name, bio and photo are cleared.');
  expect(dialog).toHaveTextContent('The account stays.');
  expect(dialog).not.toHaveTextContent('hidden from everyone except staff');
});

test('W-MOD-01.already-closed-by-another-moderator: a conflict changes nothing', async () => {
  const user = userEvent.setup();
  const open1 = item('i1');
  stubApi({
    [QUEUE]: page([open1]),
    [`${QUEUE}/i1`]: detail(open1),
    [`POST ${QUEUE}/i1/decision`]: failure(
      409,
      'conflict',
      'Already closed: emre chose "remove". Nothing was changed by you.',
    ),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));
  await user.click(await screen.findByTestId('W-MOD-01.dismiss'));

  const closed = await screen.findByTestId('W-MOD-01.already-closed');
  expect(closed).toHaveTextContent('Already closed by another moderator');
  expect(closed).toHaveTextContent('emre chose "remove"');
  expect(screen.queryByTestId('W-MOD-01.dismiss')).not.toBeInTheDocument();
});
