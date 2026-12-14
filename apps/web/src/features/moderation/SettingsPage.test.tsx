import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test } from 'vitest';
import { appRoutes } from '../../app/router.tsx';
import { failure, page, requestedPaths, sentBody, settings, signInAs, stubApi } from './testing.ts';

function open(path = '/moderation/settings') {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

const SETTINGS = '/api/moderation/settings';
const on = settings({
  flag_only: true,
  changed_by_name: 'burak',
  changed_at: '2026-11-14T10:20:00Z',
});
const off = settings({
  flag_only: false,
  changed_by_name: 'deniz',
  changed_at: '2026-11-15T09:00:00Z',
});

test('W-MOD-08: an Admin sees flag-only mode off, and content that breaks the lists refused', async () => {
  signInAs('admin');
  stubApi({ [SETTINGS]: settings() });

  open();

  expect(await screen.findByTestId('W-MOD-08')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'Moderation settings' })).toBeInTheDocument();
  const toggle = screen.getByRole('switch', { name: 'Flag-only mode' });
  expect(toggle).toHaveAttribute('aria-checked', 'false');
  expect(toggle).not.toHaveAttribute('aria-disabled', 'true');
  expect(screen.getByTestId('W-MOD-08.state')).toHaveTextContent(
    'Off · content that breaks the lists is refused, with the reason shown to the author',
  );
  expect(screen.queryByTestId('C-BANNER.flag-only')).not.toBeInTheDocument();
});

test('turning it on asks first, then shows the banner on the page', async () => {
  const user = userEvent.setup();
  signInAs('admin');
  const fetchMock = stubApi({ [SETTINGS]: settings(), [`PUT ${SETTINGS}`]: on });

  open();
  await user.click(await screen.findByRole('switch', { name: 'Flag-only mode' }));

  const dialog = screen.getByRole('dialog', { name: 'Turn on flag-only mode?' });
  expect(dialog).toHaveTextContent(
    'Nothing is refused: blocked words, blocked domains and insecure links are published.',
  );
  expect(dialog).toHaveTextContent('Every match is flagged and sent to the queue instead.');
  expect(requestedPaths(fetchMock)).not.toContain(`PUT ${SETTINGS}`);
  await user.click(within(dialog).getByRole('button', { name: 'Turn on' }));

  expect(sentBody(fetchMock, `PUT ${SETTINGS}`)).toEqual({ flag_only: true });
  expect(await screen.findByTestId('C-BANNER.flag-only')).toHaveTextContent(
    'Flag-only mode is on.',
  );
  expect(screen.getByRole('switch', { name: 'Flag-only mode' })).toHaveAttribute(
    'aria-checked',
    'true',
  );
  expect(screen.getByTestId('W-MOD-08.state')).toHaveTextContent(/turned on by burak/);
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test('Cancel leaves it off', async () => {
  const user = userEvent.setup();
  signInAs('admin');
  const fetchMock = stubApi({ [SETTINGS]: settings() });

  open();
  await user.click(await screen.findByRole('switch', { name: 'Flag-only mode' }));
  await user.click(screen.getByRole('button', { name: 'Cancel' }));

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.getByRole('switch', { name: 'Flag-only mode' })).toHaveAttribute(
    'aria-checked',
    'false',
  );
  expect(requestedPaths(fetchMock)).not.toContain(`PUT ${SETTINGS}`);
});

test('an Admin turns it off at once, from the switch', async () => {
  const user = userEvent.setup();
  signInAs('admin');
  const fetchMock = stubApi({ [SETTINGS]: on, [`PUT ${SETTINGS}`]: off });

  open();
  await user.click(await screen.findByRole('switch', { name: 'Flag-only mode' }));

  expect(sentBody(fetchMock, `PUT ${SETTINGS}`)).toEqual({ flag_only: false });
  expect(await screen.findByTestId('W-MOD-08.state')).toHaveTextContent(/^Off/);
  expect(screen.queryByTestId('C-BANNER.flag-only')).not.toBeInTheDocument();
});

test('the banner is on every moderation page, and an Admin can turn it off there', async () => {
  const user = userEvent.setup();
  signInAs('admin');
  const fetchMock = stubApi({
    '/api/moderation/queue': page([]),
    [SETTINGS]: on,
    [`PUT ${SETTINGS}`]: off,
  });

  open('/moderation');

  const banner = await screen.findByTestId('C-BANNER.flag-only');
  expect(banner).toHaveTextContent(
    'Flag-only mode is on. Nothing is refused: content with blocked words, blocked domains or insecure links is published and flagged to this queue.',
  );
  expect(banner).toHaveTextContent(/Turned on by burak/);
  await user.click(within(banner).getByRole('button', { name: 'Turn off' }));

  expect(sentBody(fetchMock, `PUT ${SETTINGS}`)).toEqual({ flag_only: false });
  expect(await screen.findByTestId('W-MOD-01')).toBeInTheDocument();
  expect(screen.queryByTestId('C-BANNER.flag-only')).not.toBeInTheDocument();
});

test('a Moderator sees the mode but cannot change it', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({ [SETTINGS]: on });

  open();

  const toggle = await screen.findByRole('switch', { name: 'Flag-only mode' });
  expect(toggle).toHaveAttribute('aria-checked', 'true');
  expect(toggle).toHaveAttribute('aria-disabled', 'true');
  expect(screen.getByTestId('W-MOD-08.state')).toHaveTextContent(
    'Only Admins can change this. You can see its current state.',
  );
  expect(
    within(screen.getByTestId('C-BANNER.flag-only')).queryByRole('button', { name: 'Turn off' }),
  ).not.toBeInTheDocument();
  await user.click(toggle);
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain(`PUT ${SETTINGS}`);
});

test('a failed change keeps the mode and says why', async () => {
  const user = userEvent.setup();
  signInAs('admin');
  stubApi({
    [SETTINGS]: on,
    [`PUT ${SETTINGS}`]: failure(503, 'unavailable', 'The service is busy. Try again.'),
  });

  open();
  await user.click(await screen.findByRole('switch', { name: 'Flag-only mode' }));

  expect(await screen.findByRole('alert')).toHaveTextContent('The service is busy. Try again.');
  expect(screen.getByRole('switch', { name: 'Flag-only mode' })).toHaveAttribute(
    'aria-checked',
    'true',
  );
});

test('a user who is not staff is told the page is for Moderators and Admins', async () => {
  stubApi({ [SETTINGS]: failure(403, 'forbidden', 'Forbidden.') });

  open();

  expect(await screen.findByRole('heading', { name: 'Moderators only' })).toBeInTheDocument();
  expect(screen.queryByRole('switch')).not.toBeInTheDocument();
});
