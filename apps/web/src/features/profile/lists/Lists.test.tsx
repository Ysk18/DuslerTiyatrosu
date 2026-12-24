import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, test } from 'vitest';
import { empty, failure, fakeApi, json, user } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import {
  cinemaRoutes,
  DENIZ_ID,
  INCEPTION,
  INTERSTELLAR,
  listsPage,
  LONG_NAME,
  summary,
} from '../testData.ts';

const ada = () => user();
const LIST = summary().id;

/** A list as the contract placeholder answers it: no display name, photo or update time. */
const list = (overrides: Record<string, unknown> = {}) => {
  const username = (overrides.username as string | undefined) ?? 'ada';
  return {
    id: LIST,
    title: 'Slow cinema starter pack',
    description: 'Films that take their time.',
    username,
    owner: {
      id: username === 'ada' ? user().id : DENIZ_ID,
      username,
      display_name: null,
      photo_version: null,
      verified: false,
    },
    updated_at: '1970-01-01T00:00:00Z',
    films: [INCEPTION, INTERSTELLAR],
    has_more: false,
    page: 1,
    ...overrides,
  };
};

/** Add to a list for Interstellar, from its ⋯ menu on a phone's watchlist. */
async function openAddToList() {
  renderApp('/u/ada?tab=watchlist', { as: ada(), width: 390, touch: true });
  await userEvent.click(await screen.findByRole('button', { name: 'Actions: Interstellar' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Add to a list' }));
  return screen.findByTestId('W-LISTS-01');
}

const search = (query: string, film: typeof INCEPTION) => ({
  [`GET /api/films?q=${query}`]: json({
    films: [{ ...film, genres: [], original_title: film.title }],
    has_more: false,
    page: 1,
  }),
});

describe('W-LISTS-02 lists of a cinema', () => {
  test('my lists link to their pages and offer a new one', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada?tab=lists', { as: ada() });
    const page = await screen.findByTestId('W-LISTS-02');
    expect(page).toHaveAttribute('id', 'panel-lists');
    expect(
      await within(page).findByRole('link', { name: /Slow cinema starter pack/ }),
    ).toHaveAttribute('href', `/lists/${LIST}`);
    expect(within(page).getByTestId('W-LISTS-02.new-list')).toHaveAttribute('href', '/lists/new');
    // RR-040: one list is "1 list".
    expect(page).toHaveTextContent(/1 list(?!s)/);
    expect(page.textContent).not.toMatch(/1 lists/);
  });

  test('a visitor sees no New list, and hidden lists are not found', async () => {
    fakeApi(cinemaRoutes('deniz', { 'GET /api/profiles/deniz/lists?page=1': json(listsPage([])) }));
    renderApp('/u/deniz?tab=lists', { as: ada() });
    expect(await screen.findByText('No lists yet')).toBeInTheDocument();
    expect(screen.queryByTestId('W-LISTS-02.new-list')).toBeNull();
  });

  test('a hidden lists page is the not-found page', async () => {
    fakeApi(
      cinemaRoutes('deniz', { 'GET /api/profiles/deniz/lists?page=1': failure(404, 'not_found') }),
    );
    renderApp('/u/deniz?tab=lists');
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });
});

describe('W-LISTS-03 a list', () => {
  test('the owner sees the numbered films as links and Edit list', async () => {
    fakeApi({ ...cinemaRoutes('ada'), [`GET /api/lists/${LIST}?page=1`]: json(list()) });
    renderApp(`/lists/${LIST}`, { as: ada() });
    const page = await screen.findByTestId('W-LISTS-03');
    expect(
      within(page).getByRole('heading', { name: 'Slow cinema starter pack' }),
    ).toBeInTheDocument();
    const rows = within(page).getAllByRole('listitem');
    expect(rows[0]).toHaveTextContent('1');
    expect(within(rows[0]).getByRole('link', { name: /Inception/ })).toHaveAttribute(
      'href',
      `/film/${INCEPTION.id}`,
    );
    expect(within(page).getByTestId('W-LISTS-03.edit')).toHaveAttribute(
      'href',
      `/lists/${LIST}/edit`,
    );
    expect(within(page).getByRole('link', { name: /’s cinema/ })).toHaveAttribute('href', '/u/ada');
    expect(screen.queryByTestId('W-LISTS-03.more')).toBeNull();
  });

  test('Add films ticks several results and adds them at once', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ films: [] })),
      ...search('Inception', INCEPTION),
      ...search('Interstellar', INTERSTELLAR),
      [`POST /api/lists/${LIST}/films`]: empty(204),
    });
    renderApp(`/lists/${LIST}`, { as: ada() });
    expect(await screen.findByText('This list is empty')).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-LISTS-03.add-films'));
    const dialog = await screen.findByTestId('W-LISTS-03.add-dialog');
    const field = within(dialog).getByTestId('W-LISTS-03.add-dialog.search');
    await userEvent.type(field, 'Inception');
    await userEvent.click(
      await within(dialog).findByTestId(`W-LISTS-03.add-dialog.result-${INCEPTION.id}`),
    );
    await userEvent.clear(field);
    await userEvent.type(field, 'Interstellar');
    await userEvent.click(
      await within(dialog).findByTestId(`W-LISTS-03.add-dialog.result-${INTERSTELLAR.id}`),
    );
    const done = within(dialog).getByTestId('W-LISTS-03.add-dialog.done');
    expect(done).toHaveTextContent('Add 2 films');
    await userEvent.click(done);
    await waitFor(() =>
      expect(api.bodies(`POST /api/lists/${LIST}/films`)).toEqual([
        { film_id: INCEPTION.id },
        { film_id: INTERSTELLAR.id },
      ]),
    );
  });

  test('a signed-in visitor adds a film to their watchlist and can report the list', async () => {
    const api = fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ username: 'deniz' })),
      [`PUT /api/watchlist/${INCEPTION.id}`]: empty(204),
    });
    renderApp(`/lists/${LIST}`, { as: ada() });
    await userEvent.click(
      await screen.findByRole('button', { name: 'Add to my watchlist: Inception' }),
    );
    // RR-045: the owner link is a 44 px target.
    expect(await screen.findByRole('link', { name: 'Deniz Aydın' })).toHaveClass('py-3', '-my-3');
    await waitFor(() => expect(api.count(`PUT /api/watchlist/${INCEPTION.id}`)).toBe(1));
    expect(
      await screen.findByRole('button', { name: 'In watchlist: Inception' }),
    ).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-LISTS-03.more'));
    expect(screen.getByTestId('W-LISTS-03.more.report')).toHaveTextContent('Report list');
    expect(screen.queryByTestId('W-LISTS-03.edit')).toBeNull();
  });

  // RR-004: on a phone a visitor's row keeps the title readable: its actions are one ⋯ menu.
  test('on a phone a visitor adds to the watchlist or a list from one ⋯ menu', async () => {
    const api = fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ username: 'deniz' })),
      [`GET /api/profiles/me/films/${INCEPTION.id}`]: json({ logged: false, on_watchlist: false }),
      [`PUT /api/watchlist/${INCEPTION.id}`]: empty(204),
    });
    renderApp(`/lists/${LIST}`, { as: ada(), width: 360, touch: true });
    await screen.findByTestId('W-LISTS-03');
    expect(screen.queryByRole('button', { name: 'Add to my watchlist: Inception' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Add to a list: Inception' })).toBeNull();
    await userEvent.click(await screen.findByRole('button', { name: 'Actions: Inception' }));
    const menu = screen.getByRole('menu');
    expect(within(menu).getByRole('menuitem', { name: 'Add to a list' })).toBeInTheDocument();
    await userEvent.click(
      await within(menu).findByRole('menuitem', { name: 'Add to my watchlist' }),
    );
    await waitFor(() => expect(api.count(`PUT /api/watchlist/${INCEPTION.id}`)).toBe(1));
  });

  test('a guest reads the list without the safety menu', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ username: 'deniz' })),
    });
    renderApp(`/lists/${LIST}`);
    expect(await screen.findByTestId('W-LISTS-03')).toBeInTheDocument();
    expect(screen.queryByTestId('W-LISTS-03.more')).toBeNull();
  });

  test('a hidden list is the not-found page', async () => {
    fakeApi({ [`GET /api/lists/${LIST}?page=1`]: failure(404, 'not_found') });
    renderApp(`/lists/${LIST}`, { as: ada() });
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a long title wraps', async () => {
    fakeApi({
      ...cinemaRoutes('ada'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ title: LONG_NAME })),
    });
    renderApp(`/lists/${LIST}`, { as: ada(), width: 360 });
    const title = await screen.findByRole('heading', { name: LONG_NAME });
    expect(title.className).toMatch(/overflow-wrap:anywhere/);
  });
});

describe('W-LISTS-04 list editor', () => {
  test('a new list needs a title and opens its page once saved', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      'POST /api/lists': json({ id: 'new-list' }, 201),
      'GET /api/lists/new-list?page=1': json(
        list({ id: 'new-list', title: 'Rainy days', films: [] }),
      ),
    });
    const router = renderApp('/lists/new', { as: ada() });
    const editor = await screen.findByTestId('W-LISTS-04');
    expect(within(editor).getByTestId('W-LISTS-04.save')).toHaveAttribute('aria-disabled', 'true');
    await userEvent.type(within(editor).getByTestId('W-LISTS-04.title'), 'Rainy days');
    await userEvent.click(within(editor).getByTestId('W-LISTS-04.save'));
    await waitFor(() =>
      expect(api.bodies('POST /api/lists')).toEqual([{ title: 'Rainy days', description: null }]),
    );
    await waitFor(() => expect(router.state.location.pathname).toBe('/lists/new-list'));
  });

  test('when the films fail to save, trying again keeps the created list', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      ...search('Inception', INCEPTION),
      'POST /api/lists': [json({ id: 'new-list' }, 201), json({ id: 'second-list' }, 201)],
      'PUT /api/lists/new-list/films': [failure(500, 'internal'), empty(204)],
      'PUT /api/lists/new-list': empty(204),
      'GET /api/lists/new-list?page=1': json(
        list({ id: 'new-list', title: 'Rainy days', films: [INCEPTION] }),
      ),
    });
    const router = renderApp('/lists/new', { as: ada() });
    const editor = await screen.findByTestId('W-LISTS-04');
    await userEvent.type(within(editor).getByTestId('W-LISTS-04.title'), 'Rainy days');
    await userEvent.type(within(editor).getByTestId('W-LISTS-04.add.search'), 'Inception');
    await userEvent.click(
      await within(editor).findByTestId(`W-LISTS-04.add.result-${INCEPTION.id}`),
    );
    await userEvent.click(within(editor).getByTestId('W-LISTS-04.add.done'));
    await userEvent.click(within(editor).getByTestId('W-LISTS-04.save'));
    expect(await within(editor).findByRole('alert')).toHaveTextContent('Couldn’t save');
    await userEvent.click(within(editor).getByTestId('W-LISTS-04.save'));
    await waitFor(() => expect(router.state.location.pathname).toBe('/lists/new-list'));
    expect(api.count('POST /api/lists')).toBe(1);
    expect(api.bodies('PUT /api/lists/new-list/films')).toEqual([
      { films: [INCEPTION.id] },
      { films: [INCEPTION.id] },
    ]);
  });

  test('moving and removing films is saved once, with the new order', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      [`GET /api/lists/${LIST}?page=1`]: json(list()),
      [`PUT /api/lists/${LIST}/films`]: empty(204),
    });
    renderApp(`/lists/${LIST}/edit`, { as: ada() });
    const editor = await screen.findByTestId('W-LISTS-04');
    await userEvent.click(
      await within(editor).findByRole('button', { name: 'Move up: Interstellar' }),
    );
    await userEvent.click(
      within(editor).getByRole('button', { name: 'Remove from list: Inception' }),
    );
    expect(api.count(`PUT /api/lists/${LIST}/films`)).toBe(0);
    await userEvent.click(within(editor).getByTestId('W-LISTS-04.save'));
    // BG-PROF-11: the whole new list in one call, no per-film adds, removes or order.
    await waitFor(() =>
      expect(api.bodies(`PUT /api/lists/${LIST}/films`)).toEqual([{ films: [INTERSTELLAR.id] }]),
    );
    expect(api.count(`DELETE /api/lists/${LIST}/films/${INCEPTION.id}`)).toBe(0);
    expect(api.count(`PUT /api/lists/${LIST}/order`)).toBe(0);
    expect(api.count(`PUT /api/lists/${LIST}`)).toBe(0);
  });

  // RR-004: on a phone Move up, Move down and Remove sit in one ⋯ menu per film.
  test('on a phone a film is moved and removed from its ⋯ menu', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      [`GET /api/lists/${LIST}?page=1`]: json(list()),
      [`PUT /api/lists/${LIST}/films`]: empty(204),
    });
    renderApp(`/lists/${LIST}/edit`, { as: ada(), width: 360, touch: true });
    const editor = await screen.findByTestId('W-LISTS-04');
    expect(within(editor).queryByRole('button', { name: 'Move up: Interstellar' })).toBeNull();
    await userEvent.click(
      await within(editor).findByRole('button', { name: 'Actions: Interstellar' }),
    );
    await userEvent.click(within(editor).getByRole('menuitem', { name: 'Move up' }));
    await userEvent.click(within(editor).getByRole('button', { name: 'Actions: Inception' }));
    await userEvent.click(within(editor).getByRole('menuitem', { name: 'Remove from list' }));
    await userEvent.click(within(editor).getByTestId('W-LISTS-04.save'));
    await waitFor(() =>
      expect(api.bodies(`PUT /api/lists/${LIST}/films`)).toEqual([{ films: [INTERSTELLAR.id] }]),
    );
  });

  test('Delete list asks first and goes back to my cinema', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      [`GET /api/lists/${LIST}?page=1`]: json(list()),
      [`DELETE /api/lists/${LIST}`]: empty(204),
    });
    const router = renderApp(`/lists/${LIST}/edit`, { as: ada() });
    await userEvent.click(await screen.findByTestId('W-LISTS-04.delete'));
    const confirm = await screen.findByTestId('W-LISTS-04.delete-dialog');
    expect(confirm).toHaveTextContent('The films stay in your diary and watchlist.');
    await userEvent.click(screen.getByTestId('W-LISTS-04.delete-dialog.confirm'));
    await waitFor(() => expect(api.count(`DELETE /api/lists/${LIST}`)).toBe(1));
    await waitFor(() => expect(router.state.location.pathname).toBe('/u/ada'));
  });

  test('someone else’s list cannot be edited: not found', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ username: 'deniz' })),
    });
    renderApp(`/lists/${LIST}/edit`, { as: ada() });
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('signed out, the editor asks to log in', async () => {
    fakeApi({});
    const router = renderApp('/lists/new');
    await waitFor(() => expect(router.state.location.pathname).toBe('/login'));
  });
});

describe('W-LISTS-01 add to list', () => {
  test('ticking a list adds the film at once and says so', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ films: [INCEPTION] })),
      [`POST /api/lists/${LIST}/films`]: empty(204),
    });
    const dialog = await openAddToList();
    const box = await within(dialog).findByRole('checkbox', { name: /Slow cinema starter pack/ });
    expect(box).not.toBeChecked();
    await userEvent.click(box);
    await waitFor(() =>
      expect(api.bodies(`POST /api/lists/${LIST}/films`)).toEqual([{ film_id: INTERSTELLAR.id }]),
    );
    expect(await screen.findByText('Added to Slow cinema starter pack')).toBeInTheDocument();
  });
});

describe('W-LISTS backend gaps contract', () => {
  const owned = {
    id: DENIZ_ID,
    username: 'deniz',
    display_name: 'Deniz Aydın',
    photo_version: null,
    verified: true,
  };

  test('the list names its owner with the tick and its last update (BG-PROF-10)', async () => {
    const api = fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(
        list({ username: 'deniz', owner: owned, updated_at: '2026-11-03T10:00:00Z' }),
      ),
    });
    renderApp(`/lists/${LIST}`, { as: ada() });
    const by = await screen.findByTestId('W-LISTS-03.owner');
    expect(within(by).getByRole('link', { name: 'Deniz Aydın' })).toHaveAttribute(
      'href',
      '/u/deniz',
    );
    expect(within(by).getByRole('img', { name: 'Verified' })).toBeInTheDocument();
    expect(by).toHaveTextContent('updated 3 Nov 2026');
    expect(api.count('GET /api/profiles/deniz')).toBe(0);
  });

  test('without an update time the line names only the owner', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ username: 'deniz' })),
    });
    renderApp(`/lists/${LIST}`, { as: ada() });
    const by = await screen.findByTestId('W-LISTS-03.owner');
    expect(await within(by).findByRole('link', { name: 'Deniz Aydın' })).toBeInTheDocument();
    expect(by).not.toHaveTextContent('updated');
  });

  test('a visitor can block the list’s owner from its ⋯ menu (BG-PROF-10)', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ username: 'deniz', owner: owned })),
    });
    renderApp(`/lists/${LIST}`, { as: ada() });
    await userEvent.click(await screen.findByTestId('W-LISTS-03.more'));
    expect(screen.getByTestId('W-LISTS-03.more.block')).toHaveTextContent('Block @deniz');
  });

  test('list rows name the directors as person links (BG-PROF-04)', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(
        list({
          username: 'deniz',
          films: [{ ...INCEPTION, directors: [{ id: 525, name: 'Christopher Nolan' }] }],
        }),
      ),
    });
    renderApp(`/lists/${LIST}`, { as: ada() });
    expect(await screen.findByRole('link', { name: 'Christopher Nolan' })).toHaveAttribute(
      'href',
      '/person/525',
    );
  });

  test('the lists page gives the total (BG-PROF-03)', async () => {
    fakeApi({
      ...cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/lists?page=1': json({ ...listsPage(), has_more: true, total: 6 }),
      }),
    });
    renderApp('/u/deniz?tab=lists');
    expect(await screen.findByText('6 lists')).toBeInTheDocument();
  });

  test('Add to list ticks the lists that hold the film from one read (BG-PROF-08)', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      [`GET /api/profiles/me/films/${INTERSTELLAR.id}`]: json({
        logged: false,
        on_watchlist: true,
        viewings: 0,
        lists: [LIST],
      }),
      [`DELETE /api/lists/${LIST}/films/${INTERSTELLAR.id}`]: empty(204),
    });
    const dialog = await openAddToList();
    const box = await within(dialog).findByRole('checkbox', { name: /Slow cinema starter pack/ });
    await waitFor(() => expect(box).toBeChecked());
    expect(api.count(`GET /api/lists/${LIST}?page=1`)).toBe(0);
    await userEvent.click(box);
    await waitFor(() =>
      expect(api.count(`DELETE /api/lists/${LIST}/films/${INTERSTELLAR.id}`)).toBe(1),
    );
  });
});

describe('W-LISTS (UI audit)', () => {
  test('films ticked in Add films are saved with the list (WPR-010)', async () => {
    const api = fakeApi({
      ...cinemaRoutes('ada'),
      ...search('Inception', INCEPTION),
      'POST /api/lists': json({ id: 'new-list' }, 201),
      'PUT /api/lists/new-list/films': empty(204),
    });
    renderApp('/lists/new', { as: ada() });
    await userEvent.type(await screen.findByTestId('W-LISTS-04.title'), 'Rainy days');
    await userEvent.type(screen.getByTestId('W-LISTS-04.add.search'), 'Inception');
    await userEvent.click(await screen.findByTestId(`W-LISTS-04.add.result-${INCEPTION.id}`));
    await userEvent.click(screen.getByTestId('W-LISTS-04.save'));
    await waitFor(() =>
      expect(api.bodies('PUT /api/lists/new-list/films')).toEqual([{ films: [INCEPTION.id] }]),
    );
  });

  test('a ticked film stays in sight in a new search; Add keeps the keyboard in the panel (WPR-029, WPR-046)', async () => {
    fakeApi({
      ...cinemaRoutes('ada'),
      ...search('Inception', INCEPTION),
      ...search('Interstellar', INTERSTELLAR),
    });
    renderApp('/lists/new', { as: ada() });
    const field = await screen.findByTestId('W-LISTS-04.add.search');
    await userEvent.type(field, 'Inception');
    await userEvent.click(await screen.findByTestId(`W-LISTS-04.add.result-${INCEPTION.id}`));
    await userEvent.clear(field);
    await userEvent.type(field, 'Interstellar');
    await screen.findByTestId(`W-LISTS-04.add.result-${INTERSTELLAR.id}`);
    expect(screen.getByRole('checkbox', { name: /Inception/ })).toBeChecked();
    await userEvent.click(screen.getByTestId('W-LISTS-04.add.done'));
    expect(field).toHaveFocus();
    // Removing the only film goes back to the search, not to the top of the page.
    await userEvent.click(screen.getByRole('button', { name: 'Remove from list: Inception' }));
    expect(field).toHaveFocus();
  });

  test('Add to list offers every list and counts the added film (WPR-011, WPR-030)', async () => {
    const late = summary({ id: 'late', title: 'List 35', film_count: 0 });
    fakeApi({
      ...cinemaRoutes('ada', {
        'GET /api/profiles/ada/lists?page=1': json({ ...listsPage(), has_more: true }),
        'GET /api/profiles/ada/lists?page=2': json(listsPage([late])),
      }),
      'POST /api/lists/late/films': empty(204),
    });
    const dialog = await openAddToList();
    const box = await within(dialog).findByRole('checkbox', { name: /List 35/ });
    expect(box.closest('label')).toHaveTextContent('0 films');
    await waitFor(() => expect(box).toBeEnabled());
    await userEvent.click(box);
    await waitFor(() => expect(box.closest('label')).toHaveTextContent(/1 film$/));
  });

  test('a list of several pages gives its whole size (WPR-027)', async () => {
    fakeApi({
      ...cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/lists?page=1': json(listsPage([summary({ film_count: 35 })])),
      }),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ username: 'deniz', has_more: true })),
    });
    renderApp(`/lists/${LIST}`);
    expect(await screen.findByText('35 films')).toBeInTheDocument();
  });

  test('reporting a list names it and its owner (WID-017, WID-035)', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      [`GET /api/lists/${LIST}?page=1`]: json(list({ username: 'deniz' })),
    });
    renderApp(`/lists/${LIST}`, { as: ada() });
    await userEvent.click(await screen.findByTestId('W-LISTS-03.more'));
    await userEvent.click(screen.getByTestId('W-LISTS-03.more.report'));
    expect(await screen.findByRole('dialog')).toHaveTextContent(
      'List by @deniz: Slow cinema starter pack',
    );
  });

  test('my own list belongs to Profile in the navigation (WPR-055)', async () => {
    fakeApi({ ...cinemaRoutes('ada'), [`GET /api/lists/${LIST}?page=1`]: json(list()) });
    renderApp(`/lists/${LIST}`, { as: ada() });
    await screen.findByTestId('W-LISTS-03');
    await waitFor(() =>
      expect(screen.getByRole('link', { name: 'Profile' })).toHaveAttribute('aria-current', 'page'),
    );
    // Only Edit list in the header; the films are added there or on an empty list (WPR-056).
    expect(screen.queryByTestId('W-LISTS-03.add-films')).toBeNull();
    expect(screen.getByRole('button', { name: 'Actions: Inception' })).toBeInTheDocument();
  });
});
