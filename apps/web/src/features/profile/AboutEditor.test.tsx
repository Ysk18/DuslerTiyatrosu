import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { me, reply, requestedPaths, sentBody, stubApi } from './testing.ts';

const shelf = { films: [], page: 1, has_more: false };
const named = {
  username: 'deniz',
  display_name: 'Deniz Kaya',
  bio: 'Slow cinema and loud popcorn.',
  favorites: [],
};
const bare = { username: 'deniz', favorites: [] };
const SAVED = { display_name: 'Deniz K.', bio: 'Only Tarkovsky.' };

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

function open(path = '/u/deniz') {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

function stubOwner(lobby: object, answers: Record<string, unknown> = {}) {
  return stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': lobby,
    '/api/profiles/deniz/shelves?page=1&sort=watched': shelf,
    ...answers,
  });
}

async function openEditor() {
  const user = userEvent.setup();
  open();
  await user.click(await screen.findByRole('button', { name: 'Edit name and bio' }));
  const dialog = screen.getByRole('dialog', { name: 'Name and bio' });
  return { user, dialog };
}

test('W-PROFILE-01: the lobby shows the display name, the @username and the bio', async () => {
  stubApi({
    '/api/auth/me': me('ece'),
    '/api/profiles/deniz': named,
    '/api/profiles/deniz/shelves?page=1&sort=watched': shelf,
  });
  open();

  expect(await screen.findByRole('heading', { level: 1, name: 'Deniz Kaya' })).toBeInTheDocument();
  expect(screen.getByTestId('W-PROFILE-01.username')).toHaveTextContent('@deniz');
  expect(screen.getByTestId('W-PROFILE-01.bio')).toHaveTextContent('Slow cinema and loud popcorn.');
  expect(screen.queryByRole('button', { name: 'Edit name and bio' })).not.toBeInTheDocument();
});

test('without a display name the username is the name, and a visitor sees no empty bio', async () => {
  stubApi({
    '/api/profiles/deniz': bare,
    '/api/profiles/deniz/shelves?page=1&sort=watched': shelf,
  });
  open();

  expect(await screen.findByRole('heading', { level: 1, name: 'deniz' })).toBeInTheDocument();
  expect(screen.getByText('@deniz')).toBeInTheDocument();
  expect(screen.queryByTestId('W-PROFILE-01.bio')).not.toBeInTheDocument();
});

test('W-PROFILE-05: the owner without a bio is invited to write one', async () => {
  stubOwner(bare);
  open();

  expect(await screen.findByTestId('W-PROFILE-05.bio')).toHaveTextContent(
    'Add a line about your taste',
  );
});

test('the owner edits name and bio: the texts are sent trimmed and the lobby is read again', async () => {
  const fetchMock = stubOwner(named, { 'PUT /api/profiles/me/about': SAVED });
  const { user, dialog } = await openEditor();

  const name = within(dialog).getByLabelText('Display name');
  const bio = within(dialog).getByLabelText('Bio');
  expect(name).toHaveValue('Deniz Kaya');
  expect(bio).toHaveValue('Slow cinema and loud popcorn.');
  await user.clear(name);
  await user.type(name, '  Deniz K.  ');
  await user.clear(bio);
  await user.type(bio, 'Only Tarkovsky.');
  await user.click(within(dialog).getByRole('button', { name: 'Save' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Name and bio saved');
  expect(sentBody(fetchMock, 'PUT /api/profiles/me/about')).toEqual({
    display_name: 'Deniz K.',
    bio: 'Only Tarkovsky.',
  });
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock).filter((p) => p === '/api/profiles/deniz')).toHaveLength(2);
});

test('the editor starts from the username when no display name is set, and a blank bio is sent as none', async () => {
  const fetchMock = stubOwner(
    { ...bare, bio: 'Old bio' },
    { 'PUT /api/profiles/me/about': { display_name: 'deniz', bio: null } },
  );
  const { user, dialog } = await openEditor();

  expect(within(dialog).getByLabelText('Display name')).toHaveValue('deniz');
  await user.clear(within(dialog).getByLabelText('Bio'));
  await user.type(within(dialog).getByLabelText('Bio'), '   ');
  await user.click(within(dialog).getByRole('button', { name: 'Save' }));

  expect(await screen.findByText('Name and bio saved')).toBeInTheDocument();
  expect(sentBody(fetchMock, 'PUT /api/profiles/me/about')).toEqual({
    display_name: 'deniz',
    bio: null,
  });
});

test('Save waits for a display name of 1 to 50 characters, with counters', async () => {
  stubOwner(named);
  const { user, dialog } = await openEditor();
  const name = within(dialog).getByLabelText('Display name');
  const save = within(dialog).getByRole('button', { name: 'Save' });

  expect(within(dialog).getByText('10 / 50')).toBeInTheDocument();
  expect(within(dialog).getByText('29 / 300')).toBeInTheDocument();
  await user.clear(name);
  await user.type(name, '   ');
  expect(save).toBeDisabled();
  await user.clear(name);
  await user.click(name);
  await user.paste('x'.repeat(60));
  expect(name).toHaveValue('x'.repeat(50));
  expect(within(dialog).getByText('50 / 50')).toBeInTheDocument();
  expect(save).toBeEnabled();
});

test('the bio stops at 300 characters', async () => {
  stubOwner(bare);
  const { user, dialog } = await openEditor();
  const bio = within(dialog).getByLabelText('Bio');

  await user.click(bio);
  await user.paste('y'.repeat(320));

  expect(bio).toHaveValue('y'.repeat(300));
  expect(within(dialog).getByText('300 / 300')).toBeInTheDocument();
});

test('a refusal of the content filter shows its reason and keeps the texts', async () => {
  stubOwner(named, {
    'PUT /api/profiles/me/about': reply(422, {
      error: {
        code: 'validation',
        message: 'This bio can’t be saved: it contains offensive language.',
      },
    }),
  });
  const { user, dialog } = await openEditor();
  await user.type(within(dialog).getByLabelText('Bio'), ' Rude words.');
  await user.click(within(dialog).getByRole('button', { name: 'Save' }));

  expect(await within(dialog).findByRole('alert')).toHaveTextContent(
    'This bio can’t be saved: it contains offensive language.',
  );
  expect(within(dialog).getByLabelText('Bio')).toHaveValue(
    'Slow cinema and loud popcorn. Rude words.',
  );
  expect(within(dialog).getByRole('button', { name: 'Save' })).toBeEnabled();
});

test('a failed save keeps the edits and offers Try again', async () => {
  stubOwner(named, {
    'PUT /api/profiles/me/about': reply(500, { error: { code: 'internal', message: 'x' } }),
  });
  const { user, dialog } = await openEditor();
  await user.type(within(dialog).getByLabelText('Display name'), '!');
  await user.click(within(dialog).getByRole('button', { name: 'Save' }));

  expect(await within(dialog).findByRole('alert')).toHaveTextContent(
    "Couldn't save. Your changes are still here. Try again.",
  );
  expect(within(dialog).getByLabelText('Display name')).toHaveValue('Deniz Kaya!');
  expect(within(dialog).getByRole('button', { name: 'Try again' })).toBeEnabled();
});

test('Cancel with changes asks before discarding them', async () => {
  const fetchMock = stubOwner(named);
  const { user, dialog } = await openEditor();
  await user.type(within(dialog).getByLabelText('Display name'), '!');
  await user.click(within(dialog).getByRole('button', { name: 'Cancel' }));

  const ask = screen.getByRole('dialog', { name: 'Discard changes?' });
  expect(ask).toHaveTextContent('You changed your name or bio. Leave without saving?');
  await user.click(within(ask).getByRole('button', { name: 'Keep editing' }));
  const again = screen.getByRole('dialog', { name: 'Name and bio' });
  expect(within(again).getByLabelText('Display name')).toHaveValue('Deniz Kaya!');

  await user.keyboard('{Escape}');
  await user.click(
    within(screen.getByRole('dialog', { name: 'Discard changes?' })).getByRole('button', {
      name: 'Discard',
    }),
  );
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain('PUT /api/profiles/me/about');
});

test('Cancel without changes closes at once', async () => {
  stubOwner(named);
  const { user, dialog } = await openEditor();
  await user.click(within(dialog).getByRole('button', { name: 'Cancel' }));

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});
