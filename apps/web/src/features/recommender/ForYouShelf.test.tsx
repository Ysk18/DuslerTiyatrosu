import type { Schemas } from '@solaris/api-types';
import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import ForYouShelf from './ForYouShelf.tsx';

const cure: Schemas['RecommendedFilm'] = {
  id: 36095,
  title: 'Cure',
  release_year: 1997,
  poster_path: '/cure.jpg',
  predicted_rating: 4.6,
};
const yiYi: Schemas['RecommendedFilm'] = {
  id: 25538,
  title: 'Yi Yi',
  release_year: 2000,
  poster_path: null,
  predicted_rating: 4.5,
};
const popular = (film: Schemas['RecommendedFilm']) => ({ ...film, predicted_rating: null });

function answer(list: Schemas['RecommendedFilms'] | 'fail') {
  const fetch = vi.fn(async (input: RequestInfo | URL) => {
    if (String(input) !== '/api/recommendations/for-you')
      return new Response(null, { status: 404 });
    return list === 'fail'
      ? Response.json({ error: { code: 'internal', message: 'boom' } }, { status: 500 })
      : Response.json(list);
  });
  vi.stubGlobal('fetch', fetch);
  render(<ForYouShelf />, { wrapper: MemoryRouter });
  return fetch;
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

test('enough ratings: For you, based on the rating count, with each prediction', async () => {
  answer({
    source: 'personal',
    reason: null,
    ratings: 212,
    ratings_needed: 0,
    films: [cure, yiYi],
  });

  expect(await screen.findByRole('heading', { name: 'For you' })).toBeInTheDocument();
  expect(screen.getByText('Based on 212 ratings')).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Cure (1997)' })).toHaveAttribute(
    'src',
    'https://image.tmdb.org/t/p/w185/cure.jpg',
  );
  // A film without a poster still shows its title.
  expect(screen.getByRole('img', { name: 'Yi Yi (2000)' })).toBeInTheDocument();
  // The label on the poster, and what a screen reader hears instead.
  expect(screen.getByText('For you 4.6★')).toBeInTheDocument();
  expect(screen.getByText('Your predicted rating: 4.6 stars')).toBeInTheDocument();
  expect(screen.getByText('For you 4.5★')).toBeInTheDocument();
});

test('one rating reads in the singular', async () => {
  answer({ source: 'personal', reason: null, ratings: 1, ratings_needed: 0, films: [cure] });

  expect(await screen.findByText('Based on 1 rating')).toBeInTheDocument();
});

test('too few ratings: Popular on Solaris says how many more films to rate', async () => {
  answer({
    source: 'popular',
    reason: 'too_few_ratings',
    ratings: 3,
    ratings_needed: 7,
    films: [popular(cure)],
  });

  expect(await screen.findByRole('heading', { name: 'Popular on Solaris' })).toBeInTheDocument();
  expect(screen.getByText('Rate 7 more films and this becomes For you.')).toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: 'For you' })).not.toBeInTheDocument();
  expect(screen.queryByText(/Based on/)).not.toBeInTheDocument();
  expect(screen.queryByText(/For you \d/)).not.toBeInTheDocument();
});

test('one film to go reads in the singular', async () => {
  answer({
    source: 'popular',
    reason: 'too_few_ratings',
    ratings: 9,
    ratings_needed: 1,
    films: [popular(cure)],
  });

  expect(await screen.findByText('Rate 1 more film and this becomes For you.')).toBeInTheDocument();
});

test('while the engine cannot answer, popular films come without the hint', async () => {
  answer({
    source: 'popular',
    reason: 'unavailable',
    ratings: 40,
    ratings_needed: 0,
    films: [popular(cure)],
  });

  expect(await screen.findByRole('heading', { name: 'Popular on Solaris' })).toBeInTheDocument();
  expect(screen.queryByText(/Rate \d+ more/)).not.toBeInTheDocument();
});

test('the arrows scroll the shelf', async () => {
  const scrollBy = vi.fn();
  Element.prototype.scrollBy = scrollBy;
  answer({
    source: 'personal',
    reason: null,
    ratings: 212,
    ratings_needed: 0,
    films: [cure, yiYi],
  });

  fireEvent.click(await screen.findByRole('button', { name: 'Next films in For you' }));
  fireEvent.click(screen.getByRole('button', { name: 'Previous films in For you' }));

  expect(scrollBy).toHaveBeenCalledTimes(2);
  expect(scrollBy.mock.calls[0][0].left).toBeGreaterThan(0);
  expect(scrollBy.mock.calls[1][0].left).toBeLessThan(0);
});

test('an empty list shows no shelf', async () => {
  const fetch = answer({
    source: 'popular',
    reason: 'unavailable',
    ratings: 0,
    ratings_needed: 0,
    films: [],
  });

  await vi.waitFor(() => expect(fetch).toHaveBeenCalled());
  expect(screen.queryByRole('heading')).not.toBeInTheDocument();
});

test('a failed list says so', async () => {
  answer('fail');

  expect(
    await screen.findByText('Something went wrong. Please try again in a moment.'),
  ).toBeInTheDocument();
});

test('a signed-out visitor gets no shelf and no request', () => {
  signOutLocally();
  const fetch = answer({
    source: 'personal',
    reason: null,
    ratings: 1,
    ratings_needed: 0,
    films: [cure],
  });

  expect(screen.queryByRole('heading')).not.toBeInTheDocument();
  expect(fetch).not.toHaveBeenCalled();
});
