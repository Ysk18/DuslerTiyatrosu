import { render, screen } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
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
