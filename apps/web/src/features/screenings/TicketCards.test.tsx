import { render, screen, within } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import TicketCards from './TicketCards.tsx';
import { fakeApi, festivalEvent, json } from './testing.ts';

function renderCards() {
  const router = createMemoryRouter([{ path: '/', element: <TicketCards /> }]);
  render(<RouterProvider router={router} />);
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test("shows the viewer's ticket cards, soonest first, until the end of the event's day", async () => {
  vi.useFakeTimers({ toFake: ['Date'] });
  // Local time: the second event was yesterday, so its card is hidden (FR-14.4).
  vi.setSystemTime(new Date(2026, 11, 12, 9, 0));
  const today = {
    ...festivalEvent,
    id: 'e-today',
    starts_at: new Date(2026, 11, 12, 20, 30).toISOString(),
  };
  const yesterday = {
    ...festivalEvent,
    id: 'e-past',
    starts_at: new Date(2026, 11, 11, 20, 30).toISOString(),
  };
  fakeApi({ 'GET /api/film-events/tickets': json([yesterday, today]) });

  renderCards();

  expect(await screen.findByRole('heading', { name: 'Your tickets' })).toBeInTheDocument();
  const list = screen.getByRole('list', { name: 'Your tickets' });
  const cards = within(list).getAllByTestId('C-TICKET-CARD');
  expect(cards).toHaveLength(1);
  expect(within(cards[0]).getByText('Winter Sleep')).toBeInTheDocument();
  expect(within(cards[0]).getByText('Today · Film event')).toBeInTheDocument();
  // The stub of the ticket: weekday, day and time.
  expect(within(cards[0]).getByText('Sat')).toBeInTheDocument();
  expect(within(cards[0]).getByText('12')).toBeInTheDocument();
  expect(within(cards[0]).getByText('20:30')).toBeInTheDocument();
  expect(within(cards[0]).getByRole('link', { name: 'Winter Sleep' })).toHaveAttribute(
    'href',
    '/film-events/e-today',
  );
  expect(
    within(cards[0]).getByRole('link', { name: 'Ticket (opens in a new tab)' }),
  ).toHaveAttribute('href', 'https://biletinial.com/atlas');
});

test('shows nothing without tickets or without a session', async () => {
  const calls = fakeApi({ 'GET /api/film-events/tickets': json([]) });
  renderCards();
  await vi.waitFor(() => expect(calls.keys()).toEqual(['GET /api/film-events/tickets']));
  expect(screen.queryByRole('list', { name: 'Your tickets' })).not.toBeInTheDocument();

  signOutLocally();
  expect(screen.queryByTestId('C-TICKET-CARD')).not.toBeInTheDocument();
});

test('an answer that is not a list shows no cards and keeps the page', async () => {
  // The home page stays useful without its ticket cards: an unreadable answer must not throw
  // while rendering, which would take the whole page down.
  const calls = fakeApi({ 'GET /api/film-events/tickets': json({ status: 'ok' }) });
  const router = createMemoryRouter([
    {
      path: '/',
      element: (
        <main>
          <h1>Home</h1>
          <TicketCards />
        </main>
      ),
    },
  ]);
  render(<RouterProvider router={router} />);

  await vi.waitFor(() => expect(calls.keys()).toEqual(['GET /api/film-events/tickets']));
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(screen.getByRole('heading', { name: 'Home' })).toBeInTheDocument();
  expect(screen.queryByTestId('C-TICKET-CARD')).not.toBeInTheDocument();
});
