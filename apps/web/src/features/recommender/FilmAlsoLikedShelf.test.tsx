import type { Schemas } from '@solaris/api-types';
import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { afterEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import FilmAlsoLikedShelf from './FilmAlsoLikedShelf.tsx';

const aftersun: Schemas['FilmCard'] = {
  id: 965150,
  title: 'Aftersun',
  release_year: 2022,
  poster_path: '/aftersun.jpg',
};
const fallenLeaves: Schemas['FilmCard'] = {
  id: 986280,
  title: 'Fallen Leaves',
  release_year: 2023,
  poster_path: null,
};

const PAST_LIVES = 666277;

function answer(body: Schemas['AlsoLikedFilms'] | 'fail' | 'not-found') {
  const fetch = vi.fn(async (input: RequestInfo | URL) => {
    if (String(input) !== `/api/recommendations/films/${PAST_LIVES}/also-liked`) {
      return new Response(null, { status: 500 });
    }
    if (body === 'fail') {
      return Response.json({ error: { code: 'internal', message: 'boom' } }, { status: 500 });
    }
    if (body === 'not-found') {
      return Response.json({ error: { code: 'not_found', message: 'nope' } }, { status: 404 });
    }
    return Response.json(body);
  });
  vi.stubGlobal('fetch', fetch);
  render(
    <MemoryRouter>
      <FilmAlsoLikedShelf filmId={PAST_LIVES} />
    </MemoryRouter>,
  );
  return fetch;
}

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

test('shows what fans of the film also liked, each opening its film page (W-FILM-01, FR-10.2)', async () => {
  answer({ films: [aftersun, fallenLeaves] });

  const shelf = await screen.findByTestId('W-FILM-01.also-liked');
  expect(
    screen.getByRole('heading', { name: 'People who liked this also liked' }),
  ).toBeInTheDocument();
  expect(shelf).toContainElement(screen.getByRole('link', { name: 'Aftersun (2022)' }));
  expect(screen.getByRole('link', { name: 'Aftersun (2022)' })).toHaveAttribute(
    'href',
    '/film/965150',
  );
  // Each tile carries the film's id, so an acceptance test can open one.
  expect(screen.getByTestId('W-FILM-01.also-liked.965150')).toBe(
    screen.getByRole('link', { name: 'Aftersun (2022)' }),
  );
  // A film without a poster still has a tile and a link.
  expect(screen.getByRole('link', { name: 'Fallen Leaves (2023)' })).toHaveAttribute(
    'href',
    '/film/986280',
  );
});

test('a visitor who is not signed in sees it too: the list is the same for everyone', async () => {
  signOutLocally();
  answer({ films: [aftersun] });

  expect(await screen.findByTestId('W-FILM-01.also-liked')).toBeInTheDocument();
});

test('a signed-in user gets the same shelf', async () => {
  signIn('token');
  answer({ films: [aftersun] });

  expect(await screen.findByRole('link', { name: 'Aftersun (2022)' })).toBeInTheDocument();
});

test('an empty list shows no shelf', async () => {
  const fetch = answer({ films: [] });

  await vi.waitFor(() => expect(fetch).toHaveBeenCalled());
  expect(screen.queryByTestId('W-FILM-01.also-liked')).not.toBeInTheDocument();
  expect(screen.queryByRole('heading')).not.toBeInTheDocument();
});

test('a failed or unknown film shows no shelf and no error: the rest of the page still works', async () => {
  for (const outcome of ['fail', 'not-found'] as const) {
    const fetch = answer(outcome);

    await vi.waitFor(() => expect(fetch).toHaveBeenCalled());
    expect(screen.queryByTestId('W-FILM-01.also-liked')).not.toBeInTheDocument();
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
    vi.unstubAllGlobals();
  }
});
