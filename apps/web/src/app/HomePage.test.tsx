import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../api/session.ts';
import HomePage from './HomePage.tsx';

test('shows the API status from /api/health', async () => {
  const fetch = vi.fn().mockResolvedValue(Response.json({ status: 'ok', database: 'ok' }));
  vi.stubGlobal('fetch', fetch);

  render(<HomePage />, { wrapper: MemoryRouter });

  expect(await screen.findByText('ok (database: ok)')).toBeInTheDocument();
  expect(fetch).toHaveBeenCalledWith('/api/health');
});

test('says the API is unreachable when the request fails', async () => {
  vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('network down')));

  render(<HomePage />, { wrapper: MemoryRouter });

  expect(await screen.findByText('unreachable')).toBeInTheDocument();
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
