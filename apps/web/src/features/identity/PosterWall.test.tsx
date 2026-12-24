import { act, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, test } from 'vitest';
import { failure, fakeApi, json } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { forgetPopularPosters } from './popularPosters.ts';

afterEach(forgetPopularPosters);

const guest = { 'POST /api/auth/refresh': failure(401, 'unauthorized') };
const films = Array.from({ length: 20 }, (_, index) => ({
  id: index + 1,
  title: `Film ${index + 1}`,
  original_title: `Film ${index + 1}`,
  // One popular film has no poster: the wall skips it.
  poster_path: index === 3 ? null : `/p${index + 1}.jpg`,
  genres: [],
  directors: [],
}));
const popular = json({ films, page: 1, has_more: false, total: 20 });

const pictures = (page: HTMLElement) =>
  [...page.querySelectorAll<HTMLImageElement>('[aria-hidden="true"] img')].filter((image) =>
    image.src.startsWith('https://image.tmdb.org/'),
  );

describe('the poster wall', () => {
  test('shows popular films on the landing page, for the eye only, with the TMDB credit', async () => {
    const server = fakeApi({ ...guest, 'GET /api/films': popular });
    renderApp('/');

    const page = await screen.findByTestId('W-AUTH-01');
    await waitFor(() => expect(pictures(page).length).toBeGreaterThan(0));
    const shown = pictures(page);
    expect(new Set(shown.map((image) => image.src)).size).toBe(19);
    expect(shown.every((image) => image.alt === '')).toBe(true);
    expect(server.count('GET /api/films')).toBe(1);
    expect(screen.getByTestId('W-AUTH-01.attribution')).toHaveTextContent('uses the TMDB API');
  });

  test.each([
    { width: 1440, sizes: ['w342'], walls: 5 },
    { width: 800, sizes: ['w185'], walls: 8 },
  ])(
    'on the sign-in pages at $width px only the wall in sight is drawn',
    async ({ width, sizes, walls }) => {
      const server = fakeApi({ ...guest, 'GET /api/films': popular });
      renderApp('/login', { width });

      await screen.findByTestId('W-AUTH-02');
      await waitFor(() => expect(pictures(document.body).length).toBeGreaterThan(0));
      expect(document.querySelectorAll('.wall-drift')).toHaveLength(walls);
      const loaded = pictures(document.body).map((image) => image.src.split('/').at(-2));
      expect([...new Set(loaded)]).toEqual(sizes);
      expect(server.count('GET /api/films')).toBe(1);
    },
  );

  test('a phone has no wall on the sign-in pages, so it asks for no films', async () => {
    const server = fakeApi({ ...guest, 'GET /api/films': popular });
    renderApp('/login', { width: 390, touch: true });

    await screen.findByTestId('W-AUTH-02');
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(document.querySelectorAll('.wall-drift')).toHaveLength(0);
    expect(server.count('GET /api/films')).toBe(0);
  });

  test('the films are asked for once in a tab, and again only after a failure', async () => {
    const server = fakeApi({
      ...guest,
      'GET /api/films': [failure(429, 'rate_limited'), popular],
    });
    const router = renderApp('/login');
    await screen.findByTestId('W-AUTH-02');
    await waitFor(() => expect(server.count('GET /api/films')).toBe(1));

    await act(() => router.navigate('/register'));
    await screen.findByTestId('W-AUTH-03');
    await waitFor(() => expect(pictures(document.body).length).toBeGreaterThan(0));
    await act(() => router.navigate('/'));
    await waitFor(() => expect(pictures(screen.getByTestId('W-AUTH-01'))).not.toHaveLength(0));
    expect(server.count('GET /api/films')).toBe(2);
  });

  test('a column is made of equal copies, so its loop has no seam', async () => {
    fakeApi({ ...guest, 'GET /api/films': json({ films, page: 1, has_more: false, total: 20 }) });
    renderApp('/');

    const page = await screen.findByTestId('W-AUTH-01');
    await waitFor(() => expect(pictures(page).length).toBeGreaterThan(0));
    for (const column of page.querySelectorAll<HTMLElement>('.wall-drift')) {
      const shown = [...column.querySelectorAll('img')].map((image) => image.src);
      const once = shown.length / Number(column.style.getPropertyValue('--wall-copies'));
      expect(once).toBe(5);
      expect(shown).toEqual(shown.map((_, index) => shown[index % once]));
    }
  });

  test('keeps its coloured tiles when the films cannot be read', async () => {
    const server = fakeApi({ ...guest, 'GET /api/films': failure(500, 'internal') });
    renderApp('/');

    const page = await screen.findByTestId('W-AUTH-01');
    await waitFor(() => expect(server.count('GET /api/films')).toBe(1));
    expect(page.querySelectorAll('.wall-drift')).toHaveLength(6);
    expect(pictures(page)).toHaveLength(0);
    expect(screen.getByTestId('W-AUTH-01.create-account')).toBeInTheDocument();
  });
});
