import { screen, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { json, user } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { discoveryApi, inception, review, reviews } from '../testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

function film(items: ReturnType<typeof review>[]) {
  return discoveryApi({
    'GET /api/films/27205?country=TR': json(inception()),
    'GET /api/films/27205/reviews': json(reviews(items)),
    'GET /api/recommendations/films/27205/also-liked': json({ films: [] }),
    'GET /api/profiles/me/films/27205': json({ logged: false, on_watchlist: false, rating: null }),
  });
}

// BG-PROF-18: a review card names its author by display name, with the tick (W-VERIFIED-04).
describe('W-FILM-01 review cards from the backend gaps contract', () => {
  test('a review card shows the author’s display name and tick, linking to the cinema', async () => {
    film([review({ display_name: 'Kadıköy Film Club', verified: true })]);
    renderApp('/film/27205', { as: user() });
    const card = await screen.findByTestId('W-FILM-01.review.0190e6c0-0000-7000-8000-0000000000r1');
    const author = within(card).getByRole('link', { name: /Kadıköy Film Club/ });
    expect(author).toHaveAttribute('href', '/u/deniz');
    expect(within(card).getByRole('img', { name: 'Verified' })).toBeInTheDocument();
    expect(card).not.toHaveTextContent('@deniz');
  });

  test('without a display name the card shows the username', async () => {
    film([review()]);
    renderApp('/film/27205', { as: user() });
    const card = await screen.findByTestId('W-FILM-01.review.0190e6c0-0000-7000-8000-0000000000r1');
    expect(within(card).getByRole('link', { name: /@deniz/ })).toHaveAttribute('href', '/u/deniz');
  });
});
