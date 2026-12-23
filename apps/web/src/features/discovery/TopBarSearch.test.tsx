import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { json, user } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { card, discoveryApi } from './testing.ts';

beforeEach(() => localStorage.clear());
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const GENRES = json([
  { id: 18, name: 'Drama' },
  { id: 35, name: 'Comedy' },
  { id: 878, name: 'Science Fiction' },
]);
const NOLAN = {
  id: 525,
  name: 'Christopher Nolan',
  known_for_department: 'Directing',
  profile_path: null,
};

function search(routes: Parameters<typeof discoveryApi>[0] = {}) {
  return discoveryApi({
    'GET /api/genres': GENRES,
    'GET /api/films?q=incep': json({ films: [card()], page: 1, has_more: false }),
    'GET /api/people?q=incep': json([]),
    'GET /api/films?q=nolan': json({ films: [], page: 1, has_more: false }),
    'GET /api/people?q=nolan': json([NOLAN]),
    'GET /api/films?q=zzzz': json({ films: [], page: 1, has_more: false }),
    'GET /api/people?q=zzzz': json([]),
    ...routes,
  });
}

async function field() {
  return screen.findByTestId('W-SEARCH-01.field');
}

describe('W-SEARCH-01 top bar search', () => {
  test('focus opens suggestions: Coming soon and genres', async () => {
    search();
    const router = renderApp('/coming-soon', { as: user() });

    fireEvent.focus(await field());
    const box = await screen.findByTestId('W-SEARCH-01.dropdown');
    expect(await within(box).findByRole('option', { name: 'Drama' })).toHaveAttribute(
      'href',
      '/search?genre=18',
    );
    fireEvent.click(within(box).getByRole('option', { name: 'Coming soon' }));
    await waitFor(() => expect(router.state.location.pathname).toBe('/coming-soon'));
  });

  test('typing suggests films and people; a film opens its page', async () => {
    search();
    const router = renderApp('/coming-soon', { as: user() });

    const input = await field();
    fireEvent.focus(input);
    fireEvent.change(input, { target: { value: 'incep' } });
    const film = await screen.findByTestId('W-SEARCH-01.film.27205');
    expect(film).toHaveAttribute('href', '/film/27205');
    fireEvent.click(film);
    await waitFor(() => expect(router.state.location.pathname).toBe('/film/27205'));
  });

  test('a person is suggested with their role', async () => {
    search();
    renderApp('/coming-soon', { as: user() });

    const input = await field();
    fireEvent.focus(input);
    fireEvent.change(input, { target: { value: 'nolan' } });
    const person = await screen.findByTestId('W-SEARCH-01.person.525');
    expect(person).toHaveAttribute('href', '/person/525');
    expect(person).toHaveTextContent('Director');
  });

  test('arrows highlight a row with aria-selected, Enter opens it', async () => {
    search();
    const router = renderApp('/coming-soon', { as: user() });

    const input = await field();
    fireEvent.focus(input);
    fireEvent.change(input, { target: { value: 'incep' } });
    const film = await screen.findByTestId('W-SEARCH-01.film.27205');
    fireEvent.keyDown(input, { key: 'ArrowDown' });
    const option = film.closest('[role="option"]')!;
    expect(option).toHaveAttribute('aria-selected', 'true');
    expect(input).toHaveAttribute('aria-activedescendant', option.id);
    fireEvent.keyDown(input, { key: 'Enter' });
    await waitFor(() => expect(router.state.location.pathname).toBe('/film/27205'));
  });

  test('Enter without a highlighted row opens the results page and remembers the search', async () => {
    search({ 'GET /api/films?q=incep&page=1': json({ films: [], page: 1, has_more: false }) });
    const router = renderApp('/coming-soon', { as: user() });

    const input = await field();
    fireEvent.focus(input);
    fireEvent.change(input, { target: { value: 'incep' } });
    fireEvent.submit(input.closest('form')!);
    await waitFor(() => expect(router.state.location.search).toBe('?q=incep'));
    expect(router.state.location.pathname).toBe('/search');

    fireEvent.change(input, { target: { value: '' } });
    fireEvent.focus(input);
    const recent = await screen.findByTestId('W-SEARCH-01.recent');
    expect(within(recent).getByRole('option', { name: 'incep' })).toHaveAttribute(
      'href',
      '/search?q=incep',
    );
    fireEvent.click(
      within(recent).getByRole('button', { name: 'Remove incep from recent searches' }),
    );
    expect(screen.queryByTestId('W-SEARCH-01.recent')).not.toBeInTheDocument();
  });

  test('"See all results" opens the results page', async () => {
    search();
    renderApp('/coming-soon', { as: user() });

    const input = await field();
    fireEvent.focus(input);
    fireEvent.change(input, { target: { value: 'nolan' } });
    expect(await screen.findByTestId('W-SEARCH-01.see-all')).toHaveAttribute(
      'href',
      '/search?q=nolan',
    );
    expect(screen.getByTestId('W-SEARCH-01.see-all')).toHaveTextContent(
      'See all results for “nolan”',
    );
  });

  test('no match says so', async () => {
    search();
    renderApp('/coming-soon', { as: user() });

    const input = await field();
    fireEvent.focus(input);
    fireEvent.change(input, { target: { value: 'zzzz' } });
    const none = await screen.findByTestId('W-SEARCH-01.no-results');
    expect(none).toHaveTextContent('Nothing for “zzzz”');
    expect(none).toHaveTextContent('Check the spelling, or search for a director or actor.');
  });

  test('Escape closes the dropdown', async () => {
    search();
    renderApp('/coming-soon', { as: user() });

    const input = await field();
    fireEvent.focus(input);
    await screen.findByTestId('W-SEARCH-01.dropdown');
    fireEvent.keyDown(input, { key: 'Escape' });
    expect(screen.queryByTestId('W-SEARCH-01.dropdown')).not.toBeInTheDocument();
  });

  test('a results page opened from its address has its words in the field (WDI-001)', async () => {
    search({ 'GET /api/films?q=incep&page=1': json({ films: [], page: 1, has_more: false }) });
    renderApp('/search?q=incep', { as: user() });
    expect(await field()).toHaveValue('incep');
  });

  test('removing a recent search by keyboard goes back to the field (WDI-020)', async () => {
    localStorage.setItem('solaris.search.recent', JSON.stringify(['nolan']));
    search();
    renderApp('/coming-soon', { as: user() });
    fireEvent.focus(await field());
    const remove = await screen.findByRole('button', { name: 'Remove nolan from recent searches' });
    remove.focus();
    fireEvent.click(remove);
    expect(await field()).toHaveFocus();
    expect(remove).not.toBeInTheDocument();
  });
});
