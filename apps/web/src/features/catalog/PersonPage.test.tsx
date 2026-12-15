import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { me } from '../profile/testing.ts';
import { card, requested, stubApi } from './testing.ts';

const CEYLAN: Schemas['PersonPageDto'] = {
  id: 1203,
  name: 'Nuri Bilge Ceylan',
  profile_path: '/ceylan.jpg',
  birthday: '1959-01-26',
  deathday: null,
  biography: 'Turkish director, screenwriter and photographer, born in Istanbul in 1959.',
  directed: [
    card(1, 'About Dry Grasses', 2023),
    card(2, 'Winter Sleep', 2014),
    card(3, 'Climates', 2006),
  ],
  acted: [{ film: card(3, 'Climates', 2006), character: 'Isa' }],
};

function open(path: string) {
  const router = createMemoryRouter(appRoutes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

function titles(section: HTMLElement) {
  return within(section)
    .getAllByRole('link')
    .map((link) => link.textContent);
}

test('W-PERSON-01: the person, their dates, biography and filmography (FR-05.4)', async () => {
  const fetchMock = stubApi({ '/api/people/1203': CEYLAN });

  open('/person/1203');

  expect(
    await screen.findByRole('heading', { level: 1, name: 'Nuri Bilge Ceylan' }),
  ).toBeInTheDocument();
  expect(requested(fetchMock)).toEqual(['/api/people/1203']);
  expect(screen.getByRole('img', { name: 'Nuri Bilge Ceylan' })).toHaveAttribute(
    'src',
    'https://image.tmdb.org/t/p/w342/ceylan.jpg',
  );
  expect(screen.getByText('Director · Actor')).toBeInTheDocument();
  expect(screen.getByText('Born 26 Jan 1959')).toBeInTheDocument();
  expect(screen.getByText(/Turkish director, screenwriter/)).toBeInTheDocument();

  const directed = screen.getByRole('region', { name: 'Directed 3' });
  expect(titles(directed)).toEqual(['About Dry Grasses', 'Winter Sleep', 'Climates']);
  expect(within(directed).getByRole('link', { name: 'Winter Sleep' })).toHaveAttribute(
    'href',
    '/film/2',
  );
  expect(within(directed).getByText('2014')).toBeInTheDocument();
  expect(within(directed).getAllByText('Director')).toHaveLength(3);

  const acted = screen.getByRole('region', { name: 'Acted in 1' });
  expect(within(acted).getByText('Isa')).toBeInTheDocument();

  expect(
    screen.getByText('This product uses the TMDB API but is not endorsed or certified by TMDB.'),
  ).toBeInTheDocument();
});

test('a person who died shows both dates', async () => {
  stubApi({
    '/api/people/1203': { ...CEYLAN, birthday: '1931-09-09', deathday: '2019-10-15' },
  });

  open('/person/1203');

  expect(await screen.findByText('9 Sep 1931 – 15 Oct 2019')).toBeInTheDocument();
});

test('the filmography can be shown oldest first', async () => {
  stubApi({ '/api/people/1203': CEYLAN });
  const user = userEvent.setup();
  open('/person/1203');

  await user.click(await screen.findByRole('button', { name: 'Newest first' }));

  expect(screen.getByRole('button', { name: 'Oldest first' })).toBeInTheDocument();
  expect(titles(screen.getByRole('region', { name: 'Directed 3' }))).toEqual([
    'Climates',
    'Winter Sleep',
    'About Dry Grasses',
  ]);
});

test('a long biography is cut and "Read more" shows it whole', async () => {
  stubApi({ '/api/people/1203': { ...CEYLAN, biography: 'A '.repeat(400) + 'END' } });
  const user = userEvent.setup();
  open('/person/1203');

  const more = await screen.findByRole('button', { name: 'Read more' });
  expect(more).toHaveAttribute('aria-expanded', 'false');
  await user.click(more);
  expect(screen.getByRole('button', { name: 'Show less' })).toHaveAttribute(
    'aria-expanded',
    'true',
  );
});

test('without a biography or credits in a role, those parts are left out', async () => {
  stubApi({ '/api/people/1203': { ...CEYLAN, biography: '', birthday: null, acted: [] } });

  open('/person/1203');

  expect(await screen.findByRole('region', { name: 'Directed 3' })).toBeInTheDocument();
  // Once in the header (no Actor) and once per directed film.
  expect(screen.getAllByText('Director')).toHaveLength(4);
  expect(screen.queryByText(/Actor/)).not.toBeInTheDocument();
  expect(screen.queryByRole('region', { name: /Acted in/ })).not.toBeInTheDocument();
  expect(screen.queryByText(/Born/)).not.toBeInTheDocument();
});

test('an unknown person shows "Nothing here"', async () => {
  stubApi({});

  open('/person/1');

  expect(await screen.findByRole('heading', { name: 'Nothing here' })).toBeInTheDocument();
});

test('an address that is not a person id shows "Nothing here" without asking the API', async () => {
  const fetchMock = stubApi({});

  open('/person/nuri-bilge-ceylan');

  expect(await screen.findByRole('heading', { name: 'Nothing here' })).toBeInTheDocument();
  expect(fetchMock).not.toHaveBeenCalled();
});

test('a failed load offers "Try again"', async () => {
  const fetchMock = vi
    .fn()
    .mockRejectedValueOnce(new TypeError('network down'))
    .mockResolvedValue(Response.json(CEYLAN));
  vi.stubGlobal('fetch', fetchMock);
  const user = userEvent.setup();
  open('/person/1203');

  await user.click(await screen.findByRole('button', { name: 'Try again' }));

  expect(
    await screen.findByRole('heading', { level: 1, name: 'Nuri Bilge Ceylan' }),
  ).toBeInTheDocument();
});

test('people in the search results link to their page', async () => {
  stubApi({
    '/api/genres': [],
    '/api/people?q=ceylan': [
      {
        id: 1203,
        name: 'Nuri Bilge Ceylan',
        known_for_department: 'Directing',
        profile_path: null,
      },
    ],
    '/api/films?q=ceylan': { films: [], page: 1, has_more: false },
    '/api/people/1203': CEYLAN,
  });
  const user = userEvent.setup();
  open('/search?q=ceylan');

  await user.click(await screen.findByRole('link', { name: /Nuri Bilge Ceylan/ }));

  expect(
    await screen.findByRole('heading', { level: 1, name: 'Nuri Bilge Ceylan' }),
  ).toBeInTheDocument();
});

test('a person without a photo shows their initials', async () => {
  stubApi({
    '/api/people/1203': {
      ...CEYLAN,
      name: 'Maria del Carmen Dominguez-Echeverría',
      profile_path: null,
    },
  });

  open('/person/1203');

  await screen.findByRole('heading', { level: 1, name: /Maria del Carmen/ });
  expect(screen.getByText('MC').closest('[aria-hidden="true"]')).not.toBeNull();
});

test('a signed-in viewer sees which of the films they watched', async () => {
  signIn('token', me('deniz'));
  const fetchMock = stubApi({
    '/api/people/1203': CEYLAN,
    '/api/profiles/me/watched?films=1,2,3': { films: [2, 3] },
  });

  open('/person/1203');

  expect(await screen.findByText("You've watched 2 of their 3 films")).toBeInTheDocument();
  const row = (id: number) => screen.getByTestId(`W-PERSON-01.directed.${id}`).closest('li')!;
  expect(within(row(2)).getByText('Watched')).toBeInTheDocument();
  expect(within(row(1)).queryByText('Watched')).not.toBeInTheDocument();
  expect(requested(fetchMock)).toContain('/api/profiles/me/watched?films=1,2,3');
  signOutLocally();
});

test('the filmography says that it may not be complete', async () => {
  stubApi({ '/api/people/1203': CEYLAN });
  open('/person/1203');
  expect(await screen.findByText('Some of their films may not be listed yet.')).toBeInTheDocument();
});
