import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test } from 'vitest';
import { appRoutes } from '../../app/router.tsx';
import {
  failure,
  reply,
  requestedPaths,
  sentBody,
  settings,
  signInAs,
  stubApi,
  word,
} from './testing.ts';

function open(path = '/moderation/words') {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

const WORDS = '/api/moderation/words';
const SETTINGS = '/api/moderation/settings';

const turkish = {
  list: 'tr',
  entries: [
    word('w1', 'bahis', { list: 'tr' }),
    word('w2', 'kumar', { list: 'tr', action: 'block', added_by_name: 'ayse' }),
  ],
};
const english = { list: 'en', entries: [word('w3', 'casino')] };

test('W-MOD-06: the Turkish list opens first, with each entry, its action and who added it', async () => {
  signInAs('moderator');
  stubApi({ [`${WORDS}?list=tr`]: turkish, [SETTINGS]: settings() });

  open();

  expect(await screen.findByTestId('W-MOD-06')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'Word lists' })).toBeInTheDocument();
  expect(screen.getByRole('tab', { name: /Turkish/ })).toHaveAttribute('aria-selected', 'true');
  const kumar = await screen.findByTestId('W-MOD-06.entry-w2');
  expect(kumar).toHaveTextContent('kumar');
  expect(kumar).toHaveTextContent('ayse');
  expect(within(kumar).getByRole('combobox', { name: 'Action for “kumar”' })).toHaveValue('block');
  expect(screen.getByTestId('W-MOD-06.count')).toHaveTextContent('2 entries');
});

test('the English tab loads the English list and keeps it in the address', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({
    [`${WORDS}?list=tr`]: turkish,
    [`${WORDS}?list=en`]: english,
    [SETTINGS]: settings(),
  });

  open();
  await user.click(await screen.findByRole('tab', { name: /English/ }));

  expect(await screen.findByTestId('W-MOD-06.entry-w3')).toHaveTextContent('casino');
  expect(screen.queryByTestId('W-MOD-06.entry-w1')).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock)).toContain(`${WORDS}?list=en`);
});

test('search narrows the list without asking the server', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  stubApi({ [`${WORDS}?list=tr`]: turkish, [SETTINGS]: settings() });

  open();
  await screen.findByTestId('W-MOD-06.entry-w1');
  await user.type(screen.getByTestId('W-MOD-06.search'), 'KUM');

  expect(screen.queryByTestId('W-MOD-06.entry-w1')).not.toBeInTheDocument();
  expect(screen.getByTestId('W-MOD-06.entry-w2')).toBeInTheDocument();
  expect(screen.getByTestId('W-MOD-06.count')).toHaveTextContent('1 of 2');
});

test('adding a word puts it first, marked as new, with the action chosen', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const added = word('w9', 'free tickets', { list: 'tr', action: 'block' });
  const fetchMock = stubApi({
    [`${WORDS}?list=tr`]: turkish,
    [`POST ${WORDS}`]: reply(201, added),
    [SETTINGS]: settings(),
  });

  open();
  await screen.findByTestId('W-MOD-06.entry-w1');
  await user.type(screen.getByTestId('W-MOD-06.word'), '  free tickets ');
  await user.click(screen.getByTestId('W-MOD-06.action-block'));
  await user.click(screen.getByTestId('W-MOD-06.add'));

  expect(sentBody(fetchMock, `POST ${WORDS}`)).toEqual({
    list: 'tr',
    word: 'free tickets',
    action: 'block',
  });
  expect(await screen.findByRole('status')).toHaveTextContent(
    '“free tickets” added to the Turkish list as Block. It applies to new content now.',
  );
  const rows = screen.getAllByTestId(/^W-MOD-06\.entry-/);
  expect(rows[0]).toHaveAttribute('data-testid', 'W-MOD-06.entry-w9');
  expect(rows[0]).toHaveAttribute('aria-current', 'true');
  expect(screen.getByTestId('W-MOD-06.word')).toHaveValue('');
});

test('a word already on the list shows the server’s reason and highlights the entry', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  stubApi({
    [`${WORDS}?list=tr`]: turkish,
    [`POST ${WORDS}`]: failure(409, 'conflict', '"kumar" is already on the Turkish list (Block).'),
    [SETTINGS]: settings(),
  });

  open();
  await screen.findByTestId('W-MOD-06.entry-w1');
  await user.type(screen.getByTestId('W-MOD-06.word'), 'Kumar');
  await user.click(screen.getByTestId('W-MOD-06.add'));

  expect(await screen.findByTestId('W-MOD-06.error')).toHaveTextContent(
    '"kumar" is already on the Turkish list (Block).',
  );
  expect(screen.getByTestId('W-MOD-06.word')).toHaveAttribute('aria-invalid', 'true');
  expect(screen.getByTestId('W-MOD-06.entry-w2')).toHaveAttribute('aria-current', 'true');
});

test('an empty word is refused before asking the server', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({ [`${WORDS}?list=tr`]: turkish, [SETTINGS]: settings() });

  open();
  await screen.findByTestId('W-MOD-06.entry-w1');
  await user.click(screen.getByTestId('W-MOD-06.add'));

  expect(screen.getByTestId('W-MOD-06.error')).toHaveTextContent('Type a word or phrase.');
  expect(requestedPaths(fetchMock)).not.toContain(`POST ${WORDS}`);
});

test('changing an entry’s action saves it at once', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({
    [`${WORDS}?list=tr`]: turkish,
    [`PATCH ${WORDS}/w1`]: word('w1', 'bahis', { list: 'tr', action: 'block' }),
    [SETTINGS]: settings(),
  });

  open();
  const bahis = await screen.findByTestId('W-MOD-06.entry-w1');
  await user.selectOptions(
    within(bahis).getByRole('combobox', { name: 'Action for “bahis”' }),
    'block',
  );

  expect(sentBody(fetchMock, `PATCH ${WORDS}/w1`)).toEqual({ action: 'block' });
  expect(await screen.findByRole('status')).toHaveTextContent(
    '“bahis” is now Block on the Turkish list.',
  );
});

test('removing a word asks first, then takes it off the list', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({
    [`${WORDS}?list=tr`]: turkish,
    [`DELETE ${WORDS}/w2`]: reply(204),
    [SETTINGS]: settings(),
  });

  open();
  const kumar = await screen.findByTestId('W-MOD-06.entry-w2');
  await user.click(within(kumar).getByRole('button', { name: 'Remove “kumar” from the list' }));

  const dialog = screen.getByRole('dialog', { name: 'Remove “kumar” from the Turkish list?' });
  expect(dialog).toHaveTextContent(
    'New content with this word will no longer be flagged. Items already in the queue stay there.',
  );
  await user.click(within(dialog).getByRole('button', { name: 'Remove word' }));

  expect(requestedPaths(fetchMock)).toContain(`DELETE ${WORDS}/w2`);
  expect(await screen.findByRole('status')).toHaveTextContent(
    '“kumar” removed from the Turkish list.',
  );
  expect(screen.queryByTestId('W-MOD-06.entry-w2')).not.toBeInTheDocument();
});

test('Cancel keeps the word', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({ [`${WORDS}?list=tr`]: turkish, [SETTINGS]: settings() });

  open();
  const kumar = await screen.findByTestId('W-MOD-06.entry-w2');
  await user.click(within(kumar).getByRole('button', { name: 'Remove “kumar” from the list' }));
  await user.click(screen.getByRole('button', { name: 'Cancel' }));

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.getByTestId('W-MOD-06.entry-w2')).toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain(`DELETE ${WORDS}/w2`);
});

test('a user who is not staff is told the page is for Moderators and Admins', async () => {
  stubApi({
    [`${WORDS}?list=tr`]: failure(403, 'forbidden', 'Forbidden.'),
    [SETTINGS]: failure(403, 'forbidden', 'Forbidden.'),
  });

  open();

  expect(await screen.findByRole('heading', { name: 'Moderators only' })).toBeInTheDocument();
  expect(screen.queryByRole('navigation', { name: 'Moderation' })).not.toBeInTheDocument();
});

test('staff get the moderation navigation on every moderation page', async () => {
  signInAs('moderator');
  stubApi({ [`${WORDS}?list=tr`]: turkish, [SETTINGS]: settings() });

  open();

  const nav = await screen.findByRole('navigation', { name: 'Moderation' });
  expect(within(nav).getByRole('link', { name: 'Queue' })).toHaveAttribute('href', '/moderation');
  expect(within(nav).getByRole('link', { name: 'Word lists' })).toHaveAttribute(
    'aria-current',
    'page',
  );
  expect(within(nav).getByRole('link', { name: 'Blocked domains' })).toHaveAttribute(
    'href',
    '/moderation/domains',
  );
  expect(within(nav).getByRole('link', { name: 'Settings' })).toHaveAttribute(
    'href',
    '/moderation/settings',
  );
});
