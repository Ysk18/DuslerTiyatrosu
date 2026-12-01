import type { Schemas } from '@solaris/api-types';
import { render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import ForYouShelf from './ForYouShelf.tsx';

const inception: Schemas['FilmCard'] = {
  id: 27205,
  title: 'Inception',
  release_year: 2010,
  poster_path: '/inception.jpg',
};
const interstellar: Schemas['FilmCard'] = {
  id: 157336,
  title: 'Interstellar',
  release_year: 2014,
  poster_path: null,
};

function answer(list: Schemas['RecommendedFilms'] | 'fail') {
  const fetch = vi.fn(async (input: RequestInfo | URL) => {
    if (String(input) !== '/api/recommendations/for-you')
      return new Response(null, { status: 404 });
    return list === 'fail'
      ? Response.json({ error: { code: 'internal', message: 'boom' } }, { status: 500 })
      : Response.json(list);
  });
  vi.stubGlobal('fetch', fetch);
  render(<ForYouShelf />);
  return fetch;
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

test('a user with enough ratings sees For you with the films they have not watched', async () => {
  answer({
    ratings: 0,
    ratings_needed: 0,
    source: 'personal',
    reason: null,
    films: [inception, interstellar],
  });

  expect(await screen.findByRole('heading', { name: 'For you' })).toBeInTheDocument();
  expect(screen.getByText('Not watched yet')).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Inception (2010)' })).toHaveAttribute(
    'src',
    'https://image.tmdb.org/t/p/w185/inception.jpg',
  );
  // A film without a poster still shows its title.
  expect(screen.getByRole('img', { name: 'Interstellar (2014)' })).toBeInTheDocument();
});

test('with too few ratings the shelf is Popular on Solaris and says how to get For you', async () => {
  answer({
    ratings: 0,
    ratings_needed: 0,
    source: 'popular',
    reason: 'too_few_ratings',
    films: [inception],
  });

  expect(await screen.findByRole('heading', { name: 'Popular on Solaris' })).toBeInTheDocument();
  expect(screen.getByText('Rate a few more films and this becomes For you.')).toBeInTheDocument();
  expect(screen.queryByRole('heading', { name: 'For you' })).not.toBeInTheDocument();
});

test('while the engine cannot answer, popular films come without the rating hint', async () => {
  answer({
    ratings: 0,
    ratings_needed: 0,
    source: 'popular',
    reason: 'unavailable',
    films: [inception],
  });

  expect(await screen.findByRole('heading', { name: 'Popular on Solaris' })).toBeInTheDocument();
  expect(screen.queryByText(/Rate a few more films/)).not.toBeInTheDocument();
});

test('an empty list shows no shelf', async () => {
  const fetch = answer({
    ratings: 0,
    ratings_needed: 0,
    source: 'popular',
    reason: 'unavailable',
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
    ratings: 0,
    ratings_needed: 0,
    source: 'personal',
    reason: null,
    films: [inception],
  });

  expect(screen.queryByRole('heading')).not.toBeInTheDocument();
  expect(fetch).not.toHaveBeenCalled();
});
