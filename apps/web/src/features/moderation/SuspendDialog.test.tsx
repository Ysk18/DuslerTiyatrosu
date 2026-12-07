import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test } from 'vitest';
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

const QUEUE = '/api/moderation/queue';

function open() {
  render(
    <RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: ['/moderation'] })} />,
  );
}

test('W-MOD-03: suspending removes the content and suspends the author for 1, 7 or 30 days', async () => {
  const user = userEvent.setup();
  const reported = item('i1');
  const fetchMock = stubApi({
    [QUEUE]: page([reported]),
    [`${QUEUE}/i1`]: detail(reported),
    [`POST ${QUEUE}/i1/decision`]: decision('i1', {
      reason: 'harassment',
      suspended_until: '2026-12-31T10:00:00Z',
    }),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));
  await user.click(await screen.findByTestId('W-MOD-01.suspend-author'));

  const dialog = await screen.findByRole('dialog', { name: 'Suspend @ada?' });
  expect(within(dialog).getByRole('radio', { name: '7 days' })).toBeChecked();
  expect(dialog).toHaveTextContent('For longer or indefinite suspensions, ask an Admin.');
  expect(dialog).toHaveTextContent('The message is removed too.');
  await user.click(within(dialog).getByTestId('W-MOD-03.confirm'));
  expect(within(dialog).getByRole('alert')).toHaveTextContent(
    'Choose a reason. The author sees it.',
  );
  await user.click(within(dialog).getByRole('radio', { name: 'Harassment' }));
  await user.click(within(dialog).getByTestId('W-MOD-03.confirm'));
  expect(within(dialog).getByRole('alert')).toHaveTextContent(
    'Add a reason. The user sees it on the suspended screen.',
  );
  expect(requestedPaths(fetchMock)).not.toContain(`POST ${QUEUE}/i1/decision`);

  await user.click(within(dialog).getByRole('radio', { name: '30 days' }));
  await user.type(within(dialog).getByTestId('W-MOD-03.details'), 'Insults after two warnings.');
  expect(within(dialog).getByTestId('W-MOD-03.confirm')).toHaveTextContent('Suspend for 30 days');
  await user.click(within(dialog).getByTestId('W-MOD-03.confirm'));

  expect(await screen.findByRole('status')).toHaveTextContent(
    'Message removed and @ada suspended until',
  );
  expect(sentBody(fetchMock, `POST ${QUEUE}/i1/decision`)).toEqual({
    action: 'remove',
    reason: 'harassment',
    details: 'Insults after two warnings.',
    suspend_days: 30,
  });
  expect(screen.queryByTestId('W-MOD-01.item-i1')).not.toBeInTheDocument();
});

test('W-MOD-03: a refused suspension shows the server reason and keeps the item', async () => {
  const user = userEvent.setup();
  const byStaff = item('i1', { author_name: 'mia' });
  stubApi({
    [QUEUE]: page([byStaff]),
    [`${QUEUE}/i1`]: detail(byStaff),
    [`POST ${QUEUE}/i1/decision`]: failure(
      422,
      'validation',
      'Staff and your own account cannot be suspended from the queue. Decide without a suspension.',
    ),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));
  await user.click(await screen.findByTestId('W-MOD-01.suspend-author'));
  const dialog = await screen.findByRole('dialog', { name: 'Suspend @mia?' });
  await user.click(within(dialog).getByRole('radio', { name: 'Spam' }));
  await user.type(within(dialog).getByTestId('W-MOD-03.details'), 'Ticket spam.');
  await user.click(within(dialog).getByTestId('W-MOD-03.confirm'));

  expect(await within(dialog).findByRole('alert')).toHaveTextContent(
    'Decide without a suspension.',
  );
  expect(within(dialog).getByTestId('W-MOD-03.confirm')).toBeEnabled();
  await user.click(within(dialog).getByTestId('W-MOD-03.cancel'));
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.getByTestId('W-MOD-01.item-i1')).toBeInTheDocument();
});

test('an author who deleted their account cannot be suspended', async () => {
  const user = userEvent.setup();
  const orphan = item('i1', { author_id: null, author_name: 'gone' });
  stubApi({ [QUEUE]: page([orphan]), [`${QUEUE}/i1`]: detail(orphan) });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));

  expect(await screen.findByTestId('W-MOD-01.suspend-author')).toBeDisabled();
  expect(screen.getByText('The author deleted their account.')).toBeInTheDocument();
});

test('W-MOD-03: an author already suspended is told in the dialog, not as a closed item', async () => {
  const user = userEvent.setup();
  const reported = item('i1');
  stubApi({
    [QUEUE]: page([reported]),
    [`${QUEUE}/i1`]: detail(reported),
    [`POST ${QUEUE}/i1/decision`]: failure(
      409,
      'conflict',
      'This user is already suspended. Decide without a suspension.',
    ),
  });

  open();
  await user.click(await screen.findByTestId('W-MOD-01.open-i1'));
  await user.click(await screen.findByTestId('W-MOD-01.suspend-author'));
  const dialog = await screen.findByRole('dialog', { name: 'Suspend @ada?' });
  await user.click(within(dialog).getByRole('radio', { name: 'Spam' }));
  await user.type(within(dialog).getByTestId('W-MOD-03.details'), 'Ticket spam.');
  await user.click(within(dialog).getByTestId('W-MOD-03.confirm'));

  expect(await within(dialog).findByRole('alert')).toHaveTextContent('already suspended');
  expect(screen.queryByTestId('W-MOD-01.already-closed')).not.toBeInTheDocument();
});
