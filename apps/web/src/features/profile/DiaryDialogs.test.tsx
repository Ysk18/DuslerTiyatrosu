import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { card, me, reply, requestedPaths, stubApi } from './testing.ts';

// UI-074 and UI-084: the diary dialogs keep what the user typed, ask before deleting a review,
// keep the focus inside and give it back; the author reads their own spoiler review.

const DUNE = card(438631, 'Dune', 2021);
const lobby = { username: 'deniz', favorites: [] };
const emptyShelf = { films: [], page: 1, has_more: false };
const review = { id: 'r1', text: 'Paul drinks the water.', spoiler: true };
const entry = {
  id: 'e1',
  film: DUNE,
  watched_on: '2026-11-02',
  rating: 4,
  rewatch: false,
  review: null,
};
const diary = (entries: object[]) => ({ entries, page: 1, has_more: false });

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

function open(path: string) {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

function ownDiary(entries: object[], more: Record<string, unknown> = {}) {
  return stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/diary?page=1': diary(entries),
    ...more,
  });
}

test('W-DIARY-02: Escape with typed text asks "Discard this review?" and Keep writing keeps the text', async () => {
  const fetchMock = ownDiary([entry]);
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  const opener = await screen.findByRole('button', { name: 'Write review: Dune' });
  await user.click(opener);
  const dialog = screen.getByRole('dialog', { name: 'Review of Dune' });
  await user.type(within(dialog).getByLabelText('Review'), 'Slow and loud.');
  await user.keyboard('{Escape}');

  const ask = screen.getByRole('dialog', { name: 'Discard this review?' });
  expect(ask).toHaveAttribute('data-testid', 'W-DIARY-02.discard-dialog');
  expect(ask).toHaveTextContent("You'll lose what you wrote.");
  // Cancel is focused first (C-CONFIRMATION): the safe answer.
  expect(within(ask).getByRole('button', { name: 'Keep writing' })).toHaveFocus();
  await user.click(within(ask).getByTestId('W-DIARY-02.discard-dialog.cancel'));

  const again = screen.getByRole('dialog', { name: 'Review of Dune' });
  expect(within(again).getByLabelText('Review')).toHaveValue('Slow and loud.');

  // Cancel asks as well; Discard closes and gives the focus back to the opener.
  await user.click(within(again).getByRole('button', { name: 'Cancel' }));
  await user.click(
    within(screen.getByRole('dialog', { name: 'Discard this review?' })).getByTestId(
      'W-DIARY-02.discard-dialog.confirm',
    ),
  );
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Write review: Dune' })).toHaveFocus();
  expect(requestedPaths(fetchMock)).not.toContain('PUT /api/diary/e1/review');
});

test('a review dialog without changes closes on Escape at once', async () => {
  ownDiary([{ ...entry, review: { ...review, spoiler: false } }]);
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Edit review: Dune' }));
  expect(screen.getByRole('dialog', { name: 'Review of Dune' })).toBeInTheDocument();
  await user.keyboard('{Escape}');

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test('W-DIARY-02: "Delete review" asks first, and Cancel keeps the review', async () => {
  const fetchMock = ownDiary([{ ...entry, review }], {
    'DELETE /api/diary/e1/review': reply(204),
  });
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Edit review: Dune' }));
  await user.click(screen.getByTestId('W-DIARY-02.delete'));

  const confirm = screen.getByRole('dialog', { name: 'Delete this review?' });
  expect(confirm).toHaveAttribute('data-testid', 'W-DIARY-02.delete-dialog');
  expect(confirm).toHaveTextContent(
    'Your review of Dune will be removed. The diary entry and your rating stay.',
  );
  expect(within(confirm).getByRole('button', { name: 'Cancel' })).toHaveFocus();
  expect(requestedPaths(fetchMock)).not.toContain('DELETE /api/diary/e1/review');

  await user.click(within(confirm).getByTestId('W-DIARY-02.delete-dialog.cancel'));
  const editor = screen.getByRole('dialog', { name: 'Review of Dune' });
  expect(within(editor).getByLabelText('Review')).toHaveValue('Paul drinks the water.');

  await user.click(within(editor).getByTestId('W-DIARY-02.delete'));
  await user.click(screen.getByTestId('W-DIARY-02.delete-dialog.confirm'));

  expect(await screen.findByRole('status')).toHaveTextContent('Review deleted');
  expect(requestedPaths(fetchMock)).toContain('DELETE /api/diary/e1/review');
});

test('the author reads their own spoiler review without the veil', async () => {
  ownDiary([{ ...entry, review }]);
  open('/u/deniz?tab=diary');

  expect(await screen.findByTestId('W-DIARY-03.entry-e1.text')).toHaveTextContent(
    'Paul drinks the water.',
  );
  expect(screen.queryByText('Contains spoilers')).not.toBeInTheDocument();
});

test('a visitor still gets the spoiler veil on the diary', async () => {
  stubApi({
    '/api/auth/me': me('ece'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/diary?page=1': diary([{ ...entry, review }]),
  });
  open('/u/deniz?tab=diary');

  expect(
    await screen.findByRole('button', { name: 'Contains spoilers · show' }),
  ).toBeInTheDocument();
  expect(screen.queryByText('Paul drinks the water.')).not.toBeInTheDocument();
});

test('W-DIARY-01: leaving a log with a rating asks first and keeps the rating', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
  });
  const user = userEvent.setup();
  open('/u/deniz');

  await user.click(await screen.findByRole('button', { name: 'Log a film' }));
  const dialog = screen.getByRole('dialog', { name: 'Log a film' });
  await user.selectOptions(within(dialog).getByLabelText('Rating'), '4.5');
  await user.click(within(dialog).getByTestId('W-DIARY-01.close'));

  const ask = screen.getByRole('dialog', { name: 'Leave without saving?' });
  expect(ask).toHaveAttribute('data-testid', 'W-DIARY-01.discard-dialog');
  expect(ask).toHaveTextContent('Your changes will be lost.');
  await user.keyboard('{Escape}');

  const again = screen.getByRole('dialog', { name: 'Log a film' });
  expect(within(again).getByLabelText('Rating')).toHaveValue('4.5');
  await user.keyboard('{Escape}');
  await user.click(
    within(screen.getByRole('dialog', { name: 'Leave without saving?' })).getByRole('button', {
      name: 'Leave',
    }),
  );

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Log a film' })).toHaveFocus();
  expect(requestedPaths(fetchMock)).not.toContain('POST /api/diary');
});

test('an untouched log closes on Escape at once', async () => {
  stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
  });
  const user = userEvent.setup();
  open('/u/deniz');

  await user.click(await screen.findByRole('button', { name: 'Log a film' }));
  await user.keyboard('{Escape}');

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test('W-DIARY-03: Edit entry with a changed rating asks before Cancel throws it away', async () => {
  ownDiary([entry]);
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Edit entry: Dune' }));
  const dialog = screen.getByRole('dialog', { name: 'Edit entry' });
  await user.selectOptions(within(dialog).getByLabelText('Rating'), '2');
  await user.click(within(dialog).getByTestId('W-DIARY-03.edit-dialog.close'));

  const ask = screen.getByRole('dialog', { name: 'Leave without saving?' });
  await user.click(within(ask).getByTestId('W-DIARY-03.edit-dialog.discard-dialog.cancel'));
  expect(
    within(screen.getByRole('dialog', { name: 'Edit entry' })).getByLabelText('Rating'),
  ).toHaveValue('2');
});

test('UI-084: Tab stays inside a profile dialog and Escape works wherever the focus is', async () => {
  ownDiary([entry]);
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Edit entry: Dune' }));
  const dialog = screen.getByRole('dialog', { name: 'Edit entry' });
  for (let step = 0; step < 12; step += 1) {
    await user.tab();
    expect(dialog).toContainElement(document.activeElement as HTMLElement);
  }
  await user.tab({ shift: true });
  expect(dialog).toContainElement(document.activeElement as HTMLElement);

  await user.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Edit entry: Dune' })).toHaveFocus();
});

test('the close button in the corner leaves like Escape: with typed text it asks first', async () => {
  ownDiary([entry]);
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Write review: Dune' }));
  const dialog = screen.getByRole('dialog', { name: 'Review of Dune' });
  await user.type(within(dialog).getByLabelText('Review'), 'Slow and loud.');
  await user.click(within(dialog).getByRole('button', { name: 'Close' }));

  const ask = screen.getByRole('dialog', { name: 'Discard this review?' });
  // The question has the corner button too; it keeps writing.
  await user.click(within(ask).getByRole('button', { name: 'Close' }));
  expect(
    within(screen.getByRole('dialog', { name: 'Review of Dune' })).getByLabelText('Review'),
  ).toHaveValue('Slow and loud.');
});

test('W-DIARY-02: "Delete this review?" is drawn like the delete confirmation of the frame', async () => {
  const fetchMock = ownDiary([{ ...entry, review }]);
  const user = userEvent.setup();
  open('/u/deniz?tab=diary');

  await user.click(await screen.findByRole('button', { name: 'Edit review: Dune' }));
  await user.click(screen.getByTestId('W-DIARY-02.delete'));
  const confirm = screen.getByRole('dialog', { name: 'Delete this review?' });

  // Cancel first (focused), then the outlined destructive verb; the close button last.
  const buttons = within(confirm).getAllByRole('button');
  expect(buttons.map((button) => button.textContent || button.getAttribute('aria-label'))).toEqual([
    'Cancel',
    'Delete',
    'Close',
  ]);
  expect(buttons[1].className).toContain('border-danger-text');
  expect(buttons[1].className).not.toContain('bg-danger-text');

  await user.click(within(confirm).getByRole('button', { name: 'Close' }));
  expect(screen.getByRole('dialog', { name: 'Review of Dune' })).toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain('DELETE /api/diary/e1/review');
});
