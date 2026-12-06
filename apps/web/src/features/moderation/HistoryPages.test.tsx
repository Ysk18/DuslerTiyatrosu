import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test } from 'vitest';
import { appRoutes } from '../../app/router.tsx';
import { decision, failure, item, stubApi } from './testing.ts';

function open(path: string) {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

test('W-MOD-05: a content item shows every item, newest first, with its decision', async () => {
  stubApi({
    '/api/moderation/content/message/m1/history': [
      { item: item('i2', { report_reasons: ['harassment'] }), closed_at: null, decision: null },
      {
        item: item('i1'),
        closed_at: '2026-12-01T11:00:00Z',
        decision: decision('i1', { action: 'dismiss', reason: null, details: null }),
      },
    ],
  });

  open('/moderation/content/message/m1');

  expect(await screen.findByTestId('W-MOD-05')).toBeInTheDocument();
  const items = screen.getAllByTestId(/^W-MOD-05\.item-/);
  expect(items[0]).toHaveTextContent('Open');
  expect(items[0]).toHaveTextContent('Harassment');
  expect(items[1]).toHaveTextContent('Dismissed by deniz');
});

test('W-MOD-05: content that was never reported has no history', async () => {
  stubApi({ '/api/moderation/content/message/m1/history': [] });

  open('/moderation/content/message/m1');

  expect(await screen.findByText('No reports or flags for this content.')).toBeInTheDocument();
});

test('W-MOD-04: a user history lists decisions about their content, in pages', async () => {
  const user = userEvent.setup();
  const entry = (id: string, action: 'dismiss' | 'remove') => ({
    decision: decision(id, { action }),
    target: { kind: 'message', id: `m-${id}` },
    author_name: 'ada',
    text: `text of ${id}`,
  });
  stubApi({
    '/api/moderation/users/u-ada/decisions': { decisions: [entry('i2', 'remove')], next: 'd-i2' },
    '/api/moderation/users/u-ada/decisions?before=d-i2': {
      decisions: [entry('i1', 'dismiss')],
      next: null,
    },
  });

  open('/moderation/users/u-ada');

  expect(await screen.findByTestId('W-MOD-04')).toBeInTheDocument();
  expect(await screen.findByText('Message removed')).toBeInTheDocument();
  expect(screen.getByText('Spam · Ticket spam.')).toBeInTheDocument();
  await user.click(screen.getByTestId('W-MOD-04.load-more'));
  expect(await screen.findByText('Message dismissed')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'History of @ada' })).toBeInTheDocument();
});

test('W-MOD-04: an unknown user is not found, and non-staff are refused', async () => {
  stubApi({
    '/api/moderation/users/nobody/decisions': failure(404, 'not_found', 'Not found.'),
    '/api/moderation/users/u-ada/decisions': failure(403, 'forbidden', 'Forbidden.'),
  });

  open('/moderation/users/nobody');
  expect(await screen.findByRole('heading', { name: 'User not found' })).toBeInTheDocument();
});

test('the histories are for moderators only', async () => {
  stubApi({ '/api/moderation/users/u-ada/decisions': failure(403, 'forbidden', 'Forbidden.') });

  open('/moderation/users/u-ada');

  expect(await screen.findByRole('heading', { name: 'Moderators only' })).toBeInTheDocument();
});
