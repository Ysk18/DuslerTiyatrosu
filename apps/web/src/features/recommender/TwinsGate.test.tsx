import type { Schemas } from '@solaris/api-types';
import { render, screen } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { recommenderRoutes } from './routes.tsx';

function answer(list: Schemas['TwinList']) {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL) =>
      String(input) === '/api/matches/twins'
        ? Response.json(list)
        : Response.json({ received: [], sent: [] }),
    ),
  );
  render(
    <RouterProvider
      router={createMemoryRouter(recommenderRoutes, { initialEntries: ['/twins'] })}
    />,
  );
}

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

test('a user with too few ratings is told how many films to rate (UC-09.1 A1)', async () => {
  answer({ status: 'too_few_ratings', ratings_needed: 3, twins: [] });

  expect(await screen.findByText('Rate 3 more films to find your film twins')).toBeInTheDocument();
});

test('one film to go reads in the singular', async () => {
  answer({ status: 'too_few_ratings', ratings_needed: 1, twins: [] });

  expect(await screen.findByText('Rate 1 more film to find your film twins')).toBeInTheDocument();
});

test('before the first taste model the list says it is coming', async () => {
  answer({ status: 'unavailable', ratings_needed: 0, twins: [] });

  expect(
    await screen.findByText('Film twins are being worked out. Check back in a little while.'),
  ).toBeInTheDocument();
});

test('an empty list with enough ratings explains that twins appear as people rate', async () => {
  answer({ status: 'ready', ratings_needed: 0, twins: [] });

  expect(await screen.findByText('No film twins yet')).toBeInTheDocument();
  expect(
    screen.getByText('Keep rating films; new twins show up as the community grows.'),
  ).toBeInTheDocument();
});
