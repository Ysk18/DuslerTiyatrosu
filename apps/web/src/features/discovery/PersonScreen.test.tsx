import { fireEvent, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { failure, json, user } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { card, discoveryApi, nolan } from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const PERSON = 'GET /api/people/525';

describe('W-PERSON-01 person page', () => {
  test('a guest sees the name, the filmography by role and the TMDB attribution', async () => {
    discoveryApi({ [PERSON]: json(nolan()) });
    renderApp('/person/525');

    expect(await screen.findByTestId('W-PERSON-01.name')).toHaveTextContent('Christopher Nolan');
    expect(screen.getByText('Born 30 Jul 1970')).toBeInTheDocument();
    const interstellar = screen.getByTestId('W-PERSON-01.directed.157336');
    expect(interstellar).toHaveAttribute('href', '/film/157336');
    expect(interstellar).toHaveTextContent('Interstellar');
    expect(interstellar).toHaveTextContent('2014');
    expect(screen.getByTestId('W-PERSON-01.acted.27205')).toHaveAttribute('href', '/film/27205');
    expect(screen.getByTestId('W-PERSON-01.attribution')).toBeInTheDocument();
    expect(screen.getByText('Directing')).toBeInTheDocument();
  });

  test('Oldest first reverses the filmography', async () => {
    discoveryApi({ [PERSON]: json(nolan()) });
    renderApp('/person/525', { as: user() });

    const directed = await screen.findByTestId('W-PERSON-01.directed');
    const titles = () =>
      within(directed)
        .getAllByRole('link')
        .map((link) => link.getAttribute('href'));
    expect(titles()).toEqual(['/film/157336', '/film/27205']);
    fireEvent.click(screen.getByRole('button', { name: 'Order: Newest first' }));
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Oldest first' }));
    expect(titles()).toEqual(['/film/27205', '/film/157336']);
  });

  test('without a photo or a biography: initials and "No biography yet."', async () => {
    discoveryApi({
      [PERSON]: json(nolan({ profile_path: null, biography: '', name: 'Maria Dominguez' })),
    });
    renderApp('/person/525');

    expect(await screen.findByTestId('W-PERSON-01.photo')).toHaveTextContent('MD');
    expect(screen.getByText('No biography yet.')).toBeInTheDocument();
  });

  test('with no stored film the page says so without talking about caching', async () => {
    discoveryApi({ [PERSON]: json(nolan({ directed: [], acted: [] })) });
    renderApp('/person/525');

    expect(
      await screen.findByText('No films listed for Christopher Nolan yet.'),
    ).toBeInTheDocument();
  });

  test('an actor with a character', async () => {
    discoveryApi({
      'GET /api/people/6193': json(
        nolan({
          id: 6193,
          name: 'Leonardo DiCaprio',
          directed: [],
          acted: [{ film: card(), character: 'Cobb' }],
        }),
      ),
    });
    renderApp('/person/6193');

    const row = await screen.findByTestId('W-PERSON-01.acted.27205');
    expect(row).toHaveTextContent('Cobb');
    expect(screen.getByText('Acting')).toBeInTheDocument();
  });

  test('a missing person shows Nothing here', async () => {
    discoveryApi({ [PERSON]: failure(404, 'not_found') });
    renderApp('/person/525');

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a person address that is not an id shows Nothing here', async () => {
    discoveryApi({});
    renderApp('/person/nolan');

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a failed load offers Try again', async () => {
    discoveryApi({ [PERSON]: [failure(500, 'internal'), json(nolan())] });
    renderApp('/person/525');

    fireEvent.click(await screen.findByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-PERSON-01.name')).toBeInTheDocument();
  });

  test('a long name without spaces wraps in its column', async () => {
    const long = 'MariaDelCarmenDominguezEcheverriaWithoutSpaces';
    discoveryApi({ [PERSON]: json(nolan({ name: long })) });
    renderApp('/person/525', { width: 360, touch: true });

    const name = await screen.findByTestId('W-PERSON-01.name');
    expect(name).toHaveTextContent(long);
    expect(name.className).toMatch(/overflow-wrap:anywhere|break-words/);
  });
});

describe('W-PERSON-01 · backend gaps contract', () => {
  test('known for comes from the server (BG-CAT-06)', async () => {
    discoveryApi({ [PERSON]: json(nolan({ known_for_department: 'Writing' })) });
    renderApp('/person/525');

    expect(await screen.findByText('Writing')).toBeInTheDocument();
  });

  test('my watched films are marked and counted (BG-PROF-09)', async () => {
    const calls = discoveryApi({
      [PERSON]: json(nolan()),
      'GET /api/profiles/me/films?ids=157336,27205': json({
        films: [
          { film_id: 157336, watched: true, viewings: 2, on_watchlist: false, rating: 4 },
          { film_id: 27205, watched: false, viewings: 0, on_watchlist: true },
        ],
      }),
    });
    renderApp('/person/525', { as: user() });

    expect(await screen.findByTestId('W-PERSON-01.watched-count')).toHaveTextContent(
      "You've watched 1 of their 2 films",
    );
    expect(screen.getByText('Some of their films may not be listed yet.')).toBeInTheDocument();
    expect(screen.getByTestId('W-PERSON-01.directed.157336.watched')).toHaveTextContent(
      'Watched 2×',
    );
    expect(screen.queryByTestId('W-PERSON-01.directed.27205.watched')).not.toBeInTheDocument();
    expect(calls.count('GET /api/profiles/me/films?ids=157336,27205')).toBe(1);
  });

  test('without states nothing is marked', async () => {
    discoveryApi({
      [PERSON]: json(nolan()),
      'GET /api/profiles/me/films?ids=157336,27205': json({ films: [] }),
    });
    renderApp('/person/525', { as: user() });

    await screen.findByTestId('W-PERSON-01.name');
    expect(screen.queryByTestId('W-PERSON-01.watched-count')).not.toBeInTheDocument();
  });
});
