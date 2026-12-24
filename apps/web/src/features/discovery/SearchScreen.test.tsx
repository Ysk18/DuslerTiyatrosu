import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json, user } from '../../test/api.ts';
import { renderApp } from '../../test/render.tsx';
import { card, discoveryApi, inception, reviews, scrolledTo } from './testing.ts';

beforeEach(() => localStorage.clear());
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const GENRES = json([
  { id: 18, name: 'Drama' },
  { id: 878, name: 'Science Fiction' },
]);
const NOLAN = {
  id: 525,
  name: 'Christopher Nolan',
  known_for_department: 'Directing',
  profile_path: null,
};
const page = (films = [card()], more = false, number = 1) =>
  json({ films, page: number, has_more: more });

/** The filters sit in a dialog at every width: open it from the toolbar. */
async function openFilters() {
  fireEvent.click(await screen.findByTestId('W-SEARCH-02.filters'));
  return screen.findByRole('dialog', { name: 'Filters' });
}

const closeFilters = () => fireEvent.keyDown(document, { key: 'Escape' });

function results(routes: Parameters<typeof discoveryApi>[0] = {}) {
  return discoveryApi({
    'GET /api/genres': GENRES,
    'GET /api/films?q=incep&page=1': page(),
    'GET /api/people?q=incep': json([NOLAN]),
    ...routes,
  });
}

describe('W-SEARCH-02 results page', () => {
  test('films and people for the words, with the heading', async () => {
    results();
    renderApp('/search?q=incep');

    expect(await screen.findByTestId('W-SEARCH-02.film.27205')).toHaveAttribute(
      'href',
      '/film/27205',
    );
    expect(await screen.findByTestId('W-SEARCH-02.person.525')).toHaveAttribute(
      'href',
      '/person/525',
    );
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('Results for “incep”');
  });

  test('nothing found says so', async () => {
    results({
      'GET /api/films?q=zzzz&page=1': page([]),
      'GET /api/people?q=zzzz': json([]),
    });
    renderApp('/search?q=zzzz');

    const none = await screen.findByTestId('W-SEARCH-02.no-results');
    expect(none).toHaveTextContent('Nothing for “zzzz”');
  });

  test('a genre narrows the films; no match offers Clear filters', async () => {
    const calls = results({ 'GET /api/films?q=incep&genre=18&page=1': page([]) });
    const router = renderApp('/search?q=incep');

    await screen.findByTestId('W-SEARCH-02.film.27205');
    await openFilters();
    const drama = await screen.findByTestId('W-SEARCH-02.genre.18');
    fireEvent.click(drama);
    await waitFor(() => expect(router.state.location.search).toBe('?q=incep&genre=18'));
    expect(drama).toHaveAttribute('aria-pressed', 'true');
    closeFilters();
    const none = await screen.findByTestId('W-SEARCH-02.no-film-matches');
    expect(none).toHaveTextContent('No films match');
    expect(calls.count('GET /api/films?q=incep&genre=18&page=1')).toBe(1);
    expect(screen.getByRole('button', { name: 'Remove Drama' })).toBeInTheDocument();

    fireEvent.click(within(none).getByRole('button', { name: 'Clear filters' }));
    await waitFor(() => expect(router.state.location.search).toBe('?q=incep'));
    expect(await screen.findByTestId('W-SEARCH-02.film.27205')).toBeInTheDocument();
  });

  test('a year range is sent; an impossible one is refused before asking', async () => {
    const calls = results({
      'GET /api/films?q=incep&year_from=2000&year_to=2010&page=1': page(),
    });
    renderApp('/search?q=incep&year_from=2000&year_to=2010');

    await screen.findByTestId('W-SEARCH-02.film.27205');
    expect(calls.count('GET /api/films?q=incep&year_from=2000&year_to=2010&page=1')).toBe(1);
    expect(screen.getByRole('button', { name: 'Remove 2000–2010' })).toBeInTheDocument();

    await openFilters();
    const from = screen.getByRole('spinbutton', { name: 'From' });
    fireEvent.change(from, { target: { value: '2020' } });
    fireEvent.blur(from);
    expect(
      await screen.findByText('The first year must not be after the last.'),
    ).toBeInTheDocument();
    expect(calls.keys().some((key) => key.includes('year_from=2020'))).toBe(false);
  });

  // RR-006: applying a year must not remount the fields: the focus moves on to To.
  test('a range is typed in one go: the focus stays in the year fields', async () => {
    results({ 'GET /api/films?q=incep&year_from=2015&page=1': page() });
    const router = renderApp('/search?q=incep');

    await openFilters();
    const from = await screen.findByRole('spinbutton', { name: 'From' });
    await userEvent.type(from, '2015');
    await userEvent.tab();
    await waitFor(() => expect(router.state.location.search).toContain('year_from=2015'));
    const to = screen.getByRole('spinbutton', { name: 'To' });
    expect(to).toHaveFocus();
    expect(screen.getByRole('spinbutton', { name: 'From' })).toBe(from);
  });

  test('the list view is kept in the address', async () => {
    results();
    const router = renderApp('/search?q=incep');

    await screen.findByTestId('W-SEARCH-02.film.27205');
    fireEvent.click(screen.getByRole('radio', { name: 'List' }));
    await waitFor(() => expect(router.state.location.search).toBe('?q=incep&view=list'));
    const row = await screen.findByTestId('W-SEARCH-02.film.27205');
    expect(row).toHaveTextContent('Science Fiction');
  });

  // #408
  test('Back from a film shows the same results at the same place, without asking again', async () => {
    const calls = results({
      'GET /api/films?q=incep&page=1': page([card()], true),
      'GET /api/films?q=incep&page=2': page([card({ id: 64956, title: 'Cobol Job' })], false, 2),
      'GET /api/films/64956': json(inception({ id: 64956, title: 'Cobol Job' })),
      'GET /api/films/64956/reviews': json(reviews()),
    });
    const scroll = scrolledTo();
    const router = renderApp('/search?q=incep');
    await screen.findByTestId('W-SEARCH-02.person.525');
    fireEvent.click(await screen.findByRole('button', { name: 'Load more' }));
    await screen.findByTestId('W-SEARCH-02.film.64956');
    // The view is part of the address: the place belongs to the address that was left.
    fireEvent.click(screen.getByRole('radio', { name: 'List' }));
    await waitFor(() => expect(router.state.location.search).toBe('?q=incep&view=list'));
    scroll.at(1500);

    fireEvent.click(screen.getByTestId('W-SEARCH-02.film.64956'));
    await waitFor(() => expect(screen.queryByTestId('W-SEARCH-02')).not.toBeInTheDocument());
    await act(() => router.navigate(-1));

    // At once, with the people that sit above the films.
    expect(screen.getByTestId('W-SEARCH-02.film.27205')).toBeInTheDocument();
    expect(screen.getByTestId('W-SEARCH-02.film.64956')).toBeInTheDocument();
    expect(screen.getByTestId('W-SEARCH-02.person.525')).toBeInTheDocument();
    expect(scroll.y()).toBe(1500);
    expect(calls.count('GET /api/films?q=incep&page=1')).toBe(1);
    expect(calls.count('GET /api/films?q=incep&page=2')).toBe(1);
  });

  test('Back between two searches shows the first one again, and it can load more', async () => {
    const calls = results({
      'GET /api/films?q=incep&page=1': page([card()], true),
      'GET /api/films?q=incep&page=2': page([card({ id: 64956, title: 'Cobol Job' })], false, 2),
      'GET /api/films?q=tenet&page=1': page([card({ id: 577922, title: 'Tenet' })]),
      'GET /api/people?q=tenet': json([]),
    });
    const scroll = scrolledTo();
    const router = renderApp('/search?q=incep');
    await screen.findByTestId('W-SEARCH-02.film.27205');
    scroll.at(700);

    await act(() => router.navigate('/search?q=tenet'));
    await screen.findByTestId('W-SEARCH-02.film.577922');
    scroll.at(0);
    await act(() => router.navigate(-1));

    expect(screen.getByTestId('W-SEARCH-02.film.27205')).toBeInTheDocument();
    expect(screen.queryByTestId('W-SEARCH-02.film.577922')).not.toBeInTheDocument();
    expect(scroll.y()).toBe(700);
    fireEvent.click(screen.getByRole('button', { name: 'Load more' }));
    expect(await screen.findByTestId('W-SEARCH-02.film.64956')).toBeInTheDocument();
    expect(calls.count('GET /api/films?q=incep&page=1')).toBe(1);
  });

  test('Load more appends the next page; a failure keeps what is shown', async () => {
    results({
      'GET /api/films?q=incep&page=1': page([card()], true),
      'GET /api/films?q=incep&page=2': [
        failure(500, 'internal'),
        page([card({ id: 157336, title: 'Interstellar' })], false, 2),
      ],
    });
    renderApp('/search?q=incep');

    fireEvent.click(await screen.findByRole('button', { name: 'Load more' }));
    expect(await screen.findByText("Couldn't load more. Try again.")).toBeInTheDocument();
    expect(screen.getByTestId('W-SEARCH-02.film.27205')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Load more' }));
    expect(await screen.findByTestId('W-SEARCH-02.film.157336')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Load more' })).not.toBeInTheDocument();
  });

  test('a failed search offers Try again', async () => {
    results({ 'GET /api/films?q=incep&page=1': [failure(500, 'internal'), page()] });
    renderApp('/search?q=incep');

    const error = await screen.findByTestId('W-SEARCH-02.error');
    expect(error).toHaveTextContent("Couldn't load results");
    fireEvent.click(within(error).getByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-SEARCH-02.film.27205')).toBeInTheDocument();
  });

  test('a guest who presses Rate on a poster is asked to log in', async () => {
    results();
    renderApp('/search?q=incep');

    await screen.findByTestId('W-SEARCH-02.film.27205');
    fireEvent.click(screen.getByRole('button', { name: 'Rate Inception' }));
    expect(await screen.findByRole('dialog', { name: 'Log in to rate' })).toBeInTheDocument();
  });

  test('a member adds a film to the watchlist from its poster', async () => {
    const calls = results({
      'PUT /api/watchlist/27205': () => new Response(null, { status: 204 }),
    });
    renderApp('/search?q=incep', { as: user() });

    await screen.findByTestId('W-SEARCH-02.film.27205');
    fireEvent.click(screen.getByRole('button', { name: 'Add Inception to watchlist' }));
    expect(await screen.findByText('Added to your watchlist.')).toBeInTheDocument();
    expect(calls.count('PUT /api/watchlist/27205')).toBe(1);
  });

  test('on a phone the filters open in a sheet with their count', async () => {
    results({ 'GET /api/films?q=incep&genre=18&page=1': page() });
    renderApp('/search?q=incep&genre=18', { width: 390, touch: true });

    expect(await screen.findByTestId('W-SEARCH-02.field')).toHaveValue('incep');
    fireEvent.click(screen.getByRole('button', { name: 'Filters · 1' }));
    const sheet = await screen.findByRole('dialog', { name: 'Filters' });
    expect(within(sheet).getByTestId('W-SEARCH-02.genre.18')).toHaveAttribute(
      'aria-pressed',
      'true',
    );
  });

  // RR-030: as in W-SEARCH-02.phone, three posters a row, and Filters, the chips, the count and
  // the view toggle share one toolbar row.
  test('on a phone the results are three a row and the toolbar is one row', async () => {
    results({ 'GET /api/films?q=incep&genre=18&page=1': page() });
    renderApp('/search?q=incep&genre=18', { width: 390, touch: true });

    const poster = await screen.findByTestId('W-SEARCH-02.film.27205');
    expect(poster.closest('ul')).toHaveClass('grid-cols-3');
    const toolbar = screen.getByTestId('W-SEARCH-02.toolbar');
    expect(within(toolbar).getByTestId('W-SEARCH-02.filters')).toBeInTheDocument();
    expect(within(toolbar).getByTestId('W-SEARCH-02.view')).toBeInTheDocument();
    expect(within(toolbar).getByText(/1 film/)).toBeInTheDocument();
  });

  // On a wide screen too the filters open in a dialog from the toolbar; no side panel.
  test('on a desktop the filters open in a dialog, not a side panel', async () => {
    results({ 'GET /api/films?q=incep&genre=18&page=1': page() });
    renderApp('/search?q=incep&genre=18', { width: 1440 });

    await screen.findByTestId('W-SEARCH-02.film.27205');
    expect(screen.queryByRole('complementary')).toBeNull();
    const toolbar = screen.getByTestId('W-SEARCH-02.toolbar');
    expect(within(toolbar).getByTestId('W-SEARCH-02.view')).toBeInTheDocument();
    fireEvent.click(within(toolbar).getByRole('button', { name: 'Filters · 1' }));
    const dialog = await screen.findByRole('dialog', { name: 'Filters' });
    expect(within(dialog).getByTestId('W-SEARCH-02.genre.18')).toHaveAttribute(
      'aria-pressed',
      'true',
    );
  });

  // RR-001: at 768–1023 px a member's app bar has no search, so the page has its own field.
  test('a member on a tablet types the search in the page field', async () => {
    results();
    renderApp('/search', { as: user(), width: 820, touch: true });

    const field = await screen.findByTestId('W-SEARCH-02.field');
    fireEvent.change(field, { target: { value: 'incep' } });
    fireEvent.submit(field.closest('form')!);
    expect(await screen.findByTestId('W-SEARCH-02.film.27205')).toBeInTheDocument();
    expect(screen.getAllByRole('searchbox', { name: 'Search films and people' })).toHaveLength(1);
  });

  test('a guest on a tablet gets one search field, not one in the bar and one on the page', async () => {
    results();
    renderApp('/search?q=incep', { width: 820, touch: true });

    expect(await screen.findByTestId('W-SEARCH-02.field')).toHaveValue('incep');
    expect(screen.queryByRole('combobox', { name: 'Search films and people' })).toBeNull();
  });

  test('a director filter shows the person as a removable chip', async () => {
    results({
      'GET /api/films?director=525&page=1': page(),
      'GET /api/people/525': json({
        id: 525,
        name: 'Christopher Nolan',
        biography: '',
        birthday: null,
        deathday: null,
        profile_path: null,
        directed: [],
        acted: [],
      }),
    });
    renderApp('/search?director=525');

    const chips = await screen.findAllByRole('button', { name: 'Remove Christopher Nolan' });
    expect(chips.length).toBeGreaterThan(0);
    expect(await screen.findByTestId('W-SEARCH-02.film.27205')).toBeInTheDocument();
  });

  test('a long title without spaces stays inside its card', async () => {
    const long = 'Supercalifragilisticexpialidociouslylongtitlewithnospaces';
    results({ 'GET /api/films?q=incep&page=1': page([card({ title: long })]) });
    renderApp('/search?q=incep', { width: 360, touch: true });

    const film = await screen.findByTestId('W-SEARCH-02.film.27205');
    expect(film).toHaveTextContent(long);
  });
});

describe('W-SEARCH-02 · backend gaps contract', () => {
  const counted = (films = [card()], total = 0, more = false) =>
    json({ films, page: 1, has_more: more, total });

  test('the count reads the server total, and the director shows in the list (BG-CAT-02, -03)', async () => {
    results({
      'GET /api/films?q=incep&page=1': counted(
        [card({ directors: [{ id: 525, name: 'Christopher Nolan' }] })],
        12,
        true,
      ),
    });
    renderApp('/search?q=incep&view=list');

    expect(await screen.findByTestId('W-SEARCH-02.film.27205.director')).toHaveTextContent(
      'Christopher Nolan ·',
    );
    expect(screen.getByTestId('W-SEARCH-02.count')).toHaveTextContent('12 films');
    expect(screen.getByTestId('W-SEARCH-02.showing')).toHaveTextContent('Showing 1 of 12');
  });

  test('without a total or director the page counts what it shows (placeholder)', async () => {
    results({ 'GET /api/films?q=incep&page=1': counted([card()], 0, true) });
    renderApp('/search?q=incep&view=list');

    expect(await screen.findByTestId('W-SEARCH-02.count')).toHaveTextContent('1+ films');
    expect(screen.queryByTestId('W-SEARCH-02.film.27205.director')).not.toBeInTheDocument();
  });

  test('the sort menu sends sort; several genres send genre_match=any (BG-CAT-03, -04)', async () => {
    const calls = results({
      'GET /api/films?q=incep&genre=18,878&genre_match=any&page=1': page(),
      'GET /api/films?q=incep&genre=18,878&sort=newest&genre_match=any&page=1': page(),
    });
    renderApp('/search?q=incep&genre=18,878');

    await userEvent.click(await screen.findByTestId('W-SEARCH-02.sort'));
    await userEvent.click(await screen.findByTestId('W-SEARCH-02.sort.newest'));

    await waitFor(() =>
      expect(
        calls.count('GET /api/films?q=incep&genre=18,878&sort=newest&genre_match=any&page=1'),
      ).toBe(1),
    );
  });

  test('a member sees "Watched 2×" on a rewatched film (BG-PROF-09)', async () => {
    results({
      'GET /api/profiles/me/films?ids=27205': json({
        films: [{ film_id: 27205, watched: true, viewings: 2, on_watchlist: false }],
      }),
    });
    renderApp('/search?q=incep&view=list', { as: user() });

    expect(await screen.findByTestId('W-SEARCH-02.film.27205.watched')).toHaveTextContent(
      'Watched 2×',
    );
  });

  test('the director filter searches directors only (BG-CAT-05)', async () => {
    const calls = results({ 'GET /api/people?q=nol&role=director': json([NOLAN]) });
    renderApp('/search?q=incep');

    await openFilters();
    await userEvent.type(await screen.findByTestId('W-SEARCH-02.director.field'), 'nol');

    await waitFor(() => expect(calls.count('GET /api/people?q=nol&role=director')).toBe(1));
  });
});

describe('W-SEARCH-02 · the page follows what I do on it', () => {
  const STATES = 'GET /api/profiles/me/films?ids=27205';
  const state = (overrides = {}) => ({
    film_id: 27205,
    watched: true,
    viewings: 1,
    on_watchlist: false,
    rating: 5,
    ...overrides,
  });
  const states = (overrides = {}) => json({ films: [state(overrides)] });

  test('rating from a poster starts at my rating and changes the card (WDI-004)', async () => {
    const calls = results({ [STATES]: states(), 'PUT /api/ratings/27205': empty(204) });
    renderApp('/search?q=incep', { as: user() });

    await waitFor(() =>
      expect(screen.getByTestId('W-SEARCH-02.film.27205')).toHaveAccessibleName(/rated 5/),
    );
    fireEvent.click(screen.getByRole('button', { name: 'Rate Inception' }));
    const slider = await screen.findByRole('slider', { name: 'Your rating' });
    expect(slider).toHaveAttribute('aria-valuetext', '5 stars');
    fireEvent.keyDown(slider, { key: '4', code: 'Digit4' });

    await waitFor(() =>
      expect(screen.getByTestId('W-SEARCH-02.film.27205')).toHaveAccessibleName(/rated 4/),
    );
    expect(calls.count('PUT /api/ratings/27205')).toBe(1);
  });

  test('my rating can be cleared from a poster (WDI-004)', async () => {
    results({ [STATES]: states(), 'DELETE /api/ratings/27205': empty(204) });
    renderApp('/search?q=incep', { as: user() });

    await waitFor(() =>
      expect(screen.getByTestId('W-SEARCH-02.film.27205')).toHaveAccessibleName(/rated 5/),
    );
    fireEvent.click(screen.getByRole('button', { name: 'Rate Inception' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Clear' }));
    await waitFor(() =>
      expect(screen.getByTestId('W-SEARCH-02.film.27205')).not.toHaveAccessibleName(/rated/),
    );
  });

  test('the bookmark shows the watchlist and takes the film off again (WDI-004)', async () => {
    const calls = results({
      [STATES]: states({ watched: false, rating: null, viewings: 0 }),
      'PUT /api/watchlist/27205': empty(204),
      'DELETE /api/watchlist/27205': empty(204),
    });
    renderApp('/search?q=incep', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Add Inception to watchlist' }));
    const remove = await screen.findByRole('button', { name: 'Remove Inception from watchlist' });
    expect(remove).toHaveAttribute('aria-pressed', 'true');
    fireEvent.click(remove);
    expect(await screen.findByText('Removed from your watchlist.')).toBeInTheDocument();
    expect(calls.count('DELETE /api/watchlist/27205')).toBe(1);
  });

  test('a log from a poster marks the film as watched (WDI-004)', async () => {
    results({
      [STATES]: [states({ watched: false, rating: null, viewings: 0 }), states({ rating: null })],
      'POST /api/diary': json({ id: 'entry-1' }, 201),
    });
    renderApp('/search?q=incep', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Log Inception' }));
    fireEvent.click(await screen.findByTestId('W-DIARY-01.save'));
    await waitFor(() =>
      expect(screen.getByTestId('W-SEARCH-02.film.27205')).toHaveAccessibleName(/watched/i),
    );
  });

  test('a guest who presses Log is asked to "log films" (WID-039)', async () => {
    results();
    renderApp('/search?q=incep');
    fireEvent.click(await screen.findByRole('button', { name: 'Log Inception' }));
    expect(await screen.findByRole('dialog', { name: 'Log in to log films' })).toBeInTheDocument();
  });

  test('in the list each film has a menu with the same actions (WDI-032)', async () => {
    results({ [STATES]: states(), 'PUT /api/watchlist/27205': empty(204) });
    renderApp('/search?q=incep&view=list', { as: user() });

    await userEvent.click(await screen.findByRole('button', { name: 'More for Inception' }));
    expect(screen.getByRole('menuitem', { name: 'Log' })).toBeInTheDocument();
    expect(screen.getByRole('menuitem', { name: 'Rate' })).toBeInTheDocument();
    await userEvent.click(screen.getByRole('menuitem', { name: 'Add to watchlist' }));
    expect(await screen.findByText('Added to your watchlist.')).toBeInTheDocument();
  });

  test('× clears the search, not only the field, and keeps the focus (WDI-010)', async () => {
    results();
    const router = renderApp('/search?q=incep', { width: 390, touch: true });

    await screen.findByTestId('W-SEARCH-02.film.27205');
    fireEvent.click(screen.getByRole('button', { name: 'Clear search' }));
    await waitFor(() => expect(router.state.location.search).toBe(''));
    expect(screen.queryByTestId('W-SEARCH-02.film.27205')).not.toBeInTheDocument();
    expect(screen.getByTestId('W-SEARCH-02.field')).toHaveValue('');
    expect(screen.getByTestId('W-SEARCH-02.field')).toHaveFocus();
  });

  test('"Single year" applies at once when a range is active (WDI-011)', async () => {
    results({
      'GET /api/films?q=incep&year_from=1990&year_to=2010&page=1': page(),
      'GET /api/films?q=incep&year_from=1990&year_to=1990&page=1': page([]),
    });
    const router = renderApp('/search?q=incep&year_from=1990&year_to=2010');

    await openFilters();
    fireEvent.click(await screen.findByRole('radio', { name: 'Single year' }));
    await waitFor(() =>
      expect(router.state.location.search).toBe('?q=incep&year_from=1990&year_to=1990'),
    );
  });

  test('the year slider sets the range when it is let go (WDI-032)', async () => {
    results({
      'GET /api/films?q=incep&year_from=2000&page=1': page(),
    });
    const router = renderApp('/search?q=incep');

    await openFilters();
    const from = await screen.findByRole('slider', { name: 'From year' });
    fireEvent.change(from, { target: { value: '2000' } });
    expect(screen.getByRole('spinbutton', { name: 'From' })).toHaveValue(2000);
    expect(router.state.location.search).toBe('?q=incep');
    fireEvent.pointerUp(from);
    await waitFor(() => expect(router.state.location.search).toBe('?q=incep&year_from=2000'));
  });

  test('the focus stays near a control that goes away (WDI-020)', async () => {
    results({
      'GET /api/people?q=nol&role=director': json([NOLAN]),
      'GET /api/films?q=incep&director=525&page=1': [failure(500, 'internal'), page()],
      'GET /api/people/525': json({ ...NOLAN, biography: '', directed: [], acted: [] }),
    });
    renderApp('/search?q=incep');

    await openFilters();
    await userEvent.type(await screen.findByTestId('W-SEARCH-02.director.field'), 'nol');
    await userEvent.click(await screen.findByTestId('W-SEARCH-02.director.option.525'));
    await waitFor(() => expect(document.activeElement).toHaveAccessibleName(/^Remove /));
    closeFilters();

    const error = await screen.findByTestId('W-SEARCH-02.error');
    await userEvent.click(within(error).getByRole('button', { name: 'Try again' }));
    await waitFor(() => expect(screen.getByRole('heading', { level: 1 })).toHaveFocus());
  });

  test('the last Load more moves the focus to the first new film (WDI-020)', async () => {
    results({
      'GET /api/films?q=incep&page=1': page([card()], true),
      'GET /api/films?q=incep&page=2': page(
        [card({ id: 157336, title: 'Interstellar' })],
        false,
        2,
      ),
    });
    renderApp('/search?q=incep');

    await userEvent.click(await screen.findByRole('button', { name: 'Load more' }));
    await waitFor(() => expect(screen.getByTestId('W-SEARCH-02.film.157336')).toHaveFocus());
  });

  test('the filter sheet says how many films it shows (WDI-032)', async () => {
    results({
      'GET /api/films?q=incep&page=1': json({
        films: [card()],
        page: 1,
        has_more: true,
        total: 12,
      }),
    });
    renderApp('/search?q=incep', { width: 390, touch: true });
    await screen.findByTestId('W-SEARCH-02.film.27205');
    fireEvent.click(screen.getByTestId('W-SEARCH-02.filters'));
    expect(await screen.findByRole('button', { name: 'Show 12 films' })).toBeInTheDocument();
  });

  test('while loading the page says "Searching…" (WDI-035)', async () => {
    results({ 'GET /api/films?q=incep&page=1': () => new Promise<Response>(() => {}) });
    renderApp('/search?q=incep');
    expect(await screen.findByTestId('W-SEARCH-02.count')).toHaveTextContent('Searching…');
  });
});
