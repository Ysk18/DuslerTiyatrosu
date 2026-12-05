import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { getSession, signOutLocally, startSessionWith } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { FakeChannel, failure, fakeApi, json, tokenResponse, user } from './testing.ts';

function renderRegion(country = 'TR') {
  startSessionWith(tokenResponse('t', user({ country })));
  render(
    <RouterProvider
      router={createMemoryRouter(appRoutes, { initialEntries: ['/settings/region'] })}
    />,
  );
  return screen.findByTestId('W-SETTINGS-01');
}

beforeEach(() => {
  signOutLocally();
  vi.stubGlobal('navigator', { ...navigator, locks: undefined });
  vi.stubGlobal('BroadcastChannel', FakeChannel);
});

afterEach(() => signOutLocally());

test('W-SETTINGS-01: shows the current country, Turkey first as the default', async () => {
  fakeApi({});
  const page = await renderRegion('DE');

  expect(within(page).getByRole('heading', { level: 1, name: 'Region' })).toBeInTheDocument();
  expect(
    within(page).getByText('Your country decides what "Where to watch" shows on every film page.'),
  ).toBeInTheDocument();
  const select = within(page).getByLabelText('Country');
  expect(select).toHaveValue('DE');
  const options = within(select).getAllByRole('option');
  expect(options[0]).toHaveTextContent('Turkey (default)');
  expect(options.map((option) => option.getAttribute('value')).sort()).toEqual([
    'DE',
    'ES',
    'FR',
    'GB',
    'IT',
    'NL',
    'TR',
    'US',
  ]);
});

test('W-SETTINGS-01: choosing a country saves it at once and says Saved.', async () => {
  const server = fakeApi({ 'PATCH /api/users/me/country': json(user({ country: 'GB' })) });
  const page = await renderRegion();

  await userEvent.selectOptions(within(page).getByLabelText('Country'), 'GB');

  expect(await screen.findByRole('status')).toHaveTextContent('Saved.');
  expect(server.bodies('PATCH /api/users/me/country')).toEqual([{ country: 'GB' }]);
  expect(getSession()).toMatchObject({ user: { country: 'GB' } });
});

test('W-SETTINGS-01: a failed save keeps the choice and offers Try again', async () => {
  const server = fakeApi({
    'PATCH /api/users/me/country': [failure(503, 'unknown'), json(user({ country: 'US' }))],
  });
  const page = await renderRegion();

  await userEvent.selectOptions(within(page).getByLabelText('Country'), 'US');

  expect(await within(page).findByRole('alert')).toHaveTextContent(
    "Couldn't save. Your changes are still here.",
  );
  expect(within(page).getByLabelText('Country')).toHaveValue('US');
  expect(getSession()).toMatchObject({ user: { country: 'TR' } });
  await userEvent.click(within(page).getByRole('button', { name: 'Try again' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Saved.');
  expect(server.bodies('PATCH /api/users/me/country')).toEqual([
    { country: 'US' },
    { country: 'US' },
  ]);
});
