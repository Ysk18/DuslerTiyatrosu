import type { Schemas } from '@solaris/api-types';
import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import BecauseYouLikedShelf from './BecauseYouLikedShelf.tsx';

const pastLives: Schemas['FilmCard'] = {
  id: 666277,
  title: 'Past Lives',
  release_year: 2023,
  poster_path: '/past-lives.jpg',
};
const aftersun: Schemas['FilmCard'] = {
  id: 965150,
  title: 'Aftersun',
  release_year: 2022,
  poster_path: '/aftersun.jpg',
};

function answer(body: Schemas['BecauseYouLiked'] | 'fail') {
  const fetch = vi.fn(async (input: RequestInfo | URL) => {
    if (String(input) !== '/api/recommendations/because-you-liked') {
      return new Response(null, { status: 404 });
    }
    return body === 'fail'
      ? Response.json({ error: { code: 'internal', message: 'boom' } }, { status: 500 })
      : Response.json(body);
  });
  vi.stubGlobal('fetch', fetch);
  render(<BecauseYouLikedShelf />, { wrapper: MemoryRouter });
  return fetch;
}

beforeEach(() => signIn('token'));
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

test('names the film the user liked and shows what its fans also liked (W-HOME-01)', async () => {
  answer({ film: pastLives, films: [aftersun] });

  expect(
    await screen.findByRole('heading', { name: 'People who liked Past Lives also liked' }),
  ).toBeInTheDocument();
  expect(screen.getByRole('img', { name: 'Aftersun (2022)' })).toBeInTheDocument();
  // Every film opens its page, the liked one from the title (UI-002).
  expect(screen.getByRole('link', { name: 'Aftersun (2022)' })).toHaveAttribute(
    'href',
    '/film/965150',
  );
  expect(screen.getByRole('link', { name: 'Past Lives' })).toHaveAttribute('href', '/film/666277');
  // The liked film itself is not a tile of the shelf.
  expect(screen.queryByRole('img', { name: 'Past Lives (2023)' })).not.toBeInTheDocument();
});

test('without a liked film there is no shelf', async () => {
  const fetch = answer({ film: null, films: [] });

  await vi.waitFor(() => expect(fetch).toHaveBeenCalled());
  expect(screen.queryByRole('heading')).not.toBeInTheDocument();
});

test('a failed request shows no shelf: For you already says when something is wrong', async () => {
  const fetch = answer('fail');

  await vi.waitFor(() => expect(fetch).toHaveBeenCalled());
  expect(screen.queryByRole('heading')).not.toBeInTheDocument();
  expect(screen.queryByText(/Something went wrong/)).not.toBeInTheDocument();
});

test('a signed-out visitor gets no shelf and no request', () => {
  signOutLocally();
  const fetch = answer({ film: pastLives, films: [aftersun] });

  expect(screen.queryByRole('heading')).not.toBeInTheDocument();
  expect(fetch).not.toHaveBeenCalled();
});
