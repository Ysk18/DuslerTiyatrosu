import { render, screen } from '@testing-library/react';
import type { Schemas } from '@solaris/api-types';
import { MemoryRouter } from 'react-router';
import { afterEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../api/session.ts';
import HomePage from './HomePage.tsx';

const ada: Schemas['Me'] = {
  id: '0195f3a0-0000-7000-8000-000000000001',
  username: 'ada',
  email: 'ada@example.com',
  role: 'user',
  country: 'TR',
  created_at: '2026-11-01T00:00:00Z',
  google_linked: false,
  has_password: true,
  passkey_count: 0,
};

afterEach(() => {
  signOutLocally();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test.each([
  ['2026-12-15T08:30:00', 'Good morning, ada'],
  ['2026-12-15T13:00:00', 'Good afternoon, ada'],
  ['2026-12-15T21:00:00', 'Good evening, ada'],
  ['2026-12-15T02:00:00', 'Good evening, ada'],
])('at %s Home says "%s" with the date (W-HOME-01)', (now, greeting) => {
  vi.useFakeTimers({ toFake: ['Date'], now: new Date(now) });
  const fetch = vi.fn<typeof globalThis.fetch>(async () => new Response(null, { status: 404 }));
  vi.stubGlobal('fetch', fetch);
  signIn('token', ada);

  render(<HomePage />, { wrapper: MemoryRouter });

  expect(screen.getByRole('heading', { level: 1, name: greeting })).toBeInTheDocument();
  expect(screen.getByText('Tue 15 Dec')).toBeInTheDocument();
  // No developer diagnostics (UI-009).
  expect(screen.queryByText(/API/)).not.toBeInTheDocument();
  expect(fetch.mock.calls.map(([path]) => String(path))).not.toContain('/api/health');
});

test('a signed-in user also sees the For you and also-liked shelves (W-HOME-01)', async () => {
  signIn('token');
  try {
    const answers: Record<string, unknown> = {
      '/api/recommendations/for-you': {
        source: 'personal',
        reason: null,
        ratings: 30,
        ratings_needed: 0,
        films: [
          {
            id: 603,
            title: 'The Matrix',
            release_year: 1999,
            poster_path: null,
            predicted_rating: 4.4,
          },
        ],
      },
      '/api/recommendations/because-you-liked': {
        film: { id: 62, title: '2001: A Space Odyssey', release_year: 1968, poster_path: null },
        films: [{ id: 78, title: 'Blade Runner', release_year: 1982, poster_path: null }],
      },
    };
    vi.stubGlobal(
      'fetch',
      vi.fn(async (input: RequestInfo | URL) =>
        Response.json(answers[String(input)] ?? { status: 'ok', database: 'ok' }),
      ),
    );

    render(<HomePage />, { wrapper: MemoryRouter });

    expect(await screen.findByRole('heading', { name: 'For you' })).toBeInTheDocument();
    expect(screen.getByRole('img', { name: 'The Matrix (1999)' })).toBeInTheDocument();
    expect(
      await screen.findByRole('heading', {
        name: 'People who liked 2001: A Space Odyssey also liked',
      }),
    ).toBeInTheDocument();
    expect(screen.getByRole('img', { name: 'Blade Runner (1982)' })).toBeInTheDocument();
  } finally {
    signOutLocally();
  }
});
