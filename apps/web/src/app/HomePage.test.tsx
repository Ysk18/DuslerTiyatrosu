import { render, screen } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../api/session.ts';
import HomePage from './HomePage.tsx';

test('shows the API status from /api/health', async () => {
  const fetch = vi.fn().mockResolvedValue(Response.json({ status: 'ok', database: 'ok' }));
  vi.stubGlobal('fetch', fetch);

  render(<HomePage />);

  expect(await screen.findByText('ok (database: ok)')).toBeInTheDocument();
  expect(fetch).toHaveBeenCalledWith('/api/health');
});

test('says the API is unreachable when the request fails', async () => {
  vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('network down')));

  render(<HomePage />);

  expect(await screen.findByText('unreachable')).toBeInTheDocument();
});

test('a signed-in user also sees the For you shelf (W-HOME-01)', async () => {
  signIn('token');
  try {
    vi.stubGlobal(
      'fetch',
      vi.fn(async (input: RequestInfo | URL) =>
        String(input) === '/api/recommendations/for-you'
          ? Response.json({
              source: 'personal',
              reason: null,
              films: [{ id: 603, title: 'The Matrix', release_year: 1999, poster_path: null }],
            })
          : Response.json({ status: 'ok', database: 'ok' }),
      ),
    );

    render(<HomePage />);

    expect(await screen.findByRole('heading', { name: 'For you' })).toBeInTheDocument();
    expect(screen.getByRole('img', { name: 'The Matrix (1999)' })).toBeInTheDocument();
  } finally {
    signOutLocally();
  }
});
