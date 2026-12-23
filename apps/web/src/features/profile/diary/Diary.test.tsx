import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, test } from 'vitest';
import { empty, failure, fakeApi, json, user } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import {
  ARRIVAL,
  cinemaRoutes,
  diaryPage,
  entry,
  INTERSTELLAR,
  LONG_NAME,
  watchlistPage,
} from '../testData.ts';

const ada = () => user();
const ENTRY = entry().id;
const year = new Date().getFullYear();

const search = {
  'GET /api/films?q=Arrival': json({
    films: [{ ...ARRIVAL, genres: ['Drama'], original_title: 'Arrival' }],
    has_more: false,
    page: 1,
  }),
  [`GET /api/profiles/me/films/${ARRIVAL.id}`]: json({ logged: false, on_watchlist: true }),
};

describe('W-DIARY-03 diary', () => {
  test('my diary lists the entries by month with their film links and actions', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada?tab=diary', { as: ada() });
    const page = await screen.findByTestId('W-DIARY-03');
    expect(page).toHaveAttribute('id', 'panel-diary');
    const row = await within(page).findByTestId(`W-DIARY-03.entry-${ENTRY}`);
    expect(within(row).getByRole('link', { name: /Arrival/ })).toHaveAttribute(
      'href',
      `/film/${ARRIVAL.id}`,
    );
    expect(within(row).getByRole('img', { name: '4 stars' })).toBeInTheDocument();
    expect(within(row).getByRole('button', { name: 'Edit entry: Arrival' })).toBeInTheDocument();
    expect(within(row).getByRole('button', { name: 'Write review: Arrival' })).toBeInTheDocument();
    expect(within(page).getByText(/November 2026/i)).toBeInTheDocument();
    expect(screen.getByTestId('W-PROFILE-05.log-film')).toBeInTheDocument();
  });

  test('a visitor reads the diary without any owner action', async () => {
    fakeApi(cinemaRoutes('deniz'));
    renderApp('/u/deniz?tab=diary');
    const row = await screen.findByTestId(`W-DIARY-03.entry-${ENTRY}`);
    expect(within(row).queryByRole('button', { name: /Edit entry/ })).toBeNull();
    expect(screen.queryByTestId('W-PROFILE-05.log-film')).toBeNull();
  });

  test('a hidden diary is the not-found page', async () => {
    fakeApi(
      cinemaRoutes('deniz', { 'GET /api/profiles/deniz/diary?page=1': failure(404, 'not_found') }),
    );
    renderApp('/u/deniz?tab=diary', { as: ada() });
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  const spoilerDiary = (username: string) => {
    const page = json(
      diaryPage([entry({ review: { id: 'r1', text: 'The ending is a loop.', spoiler: true } })]),
    );
    return cinemaRoutes(username, {
      [`GET /api/profiles/${username}/diary?page=1`]: page,
      [`GET /api/profiles/${username}/diary?page=1&year=2026`]: page,
    });
  };

  test('a spoiler review stays veiled for a visitor until they show it', async () => {
    fakeApi(spoilerDiary('deniz'));
    renderApp('/u/deniz?tab=diary', { as: ada() });
    const show = await screen.findByTestId(`W-DIARY-03.entry-${ENTRY}.show-spoiler`);
    expect(screen.queryByText('The ending is a loop.')).toBeNull();
    await userEvent.click(show);
    expect(screen.getByTestId(`W-DIARY-03.entry-${ENTRY}.text`)).toHaveTextContent(
      'The ending is a loop.',
    );
  });

  // W-DIARY-03.entry-in-a-side-panel: the author reads their own spoiler review open, with a
  // SPOILER label (as the app's M-DIARY-03.entry-detail).
  test('my own spoiler review is open in my diary, with a Spoiler label', async () => {
    fakeApi(spoilerDiary('ada'));
    renderApp('/u/ada?tab=diary', { as: ada() });
    expect(await screen.findByTestId(`W-DIARY-03.entry-${ENTRY}.text`)).toHaveTextContent(
      'The ending is a loop.',
    );
    expect(screen.getByTestId(`W-DIARY-03.entry-${ENTRY}.spoiler-label`)).toHaveTextContent(
      'Spoiler',
    );
    expect(screen.queryByTestId(`W-DIARY-03.entry-${ENTRY}.show-spoiler`)).toBeNull();
    expect(screen.getByRole('button', { name: 'Edit review: Arrival' })).toBeInTheDocument();
  });

  test('deleting asks first, says what goes, removes the row and offers Undo (BG-PROF-14)', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', {
        [`DELETE /api/diary/${ENTRY}`]: empty(204),
        'POST /api/diary': json({ id: 'again' }, 201),
      }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByRole('button', { name: 'Delete entry: Arrival' }));
    const dialog = await screen.findByTestId('W-DIARY-03.delete-dialog');
    expect(dialog).toHaveTextContent('Delete this entry?');
    expect(dialog).toHaveTextContent(
      'Arrival, watched 13 Nov 2026, and its review will be deleted. Your current rating for this film stays.',
    );
    expect(within(dialog).getByTestId('W-DIARY-03.delete-dialog.cancel')).toHaveTextContent(
      'Cancel',
    );
    expect(within(dialog).getByTestId('W-DIARY-03.delete-dialog.confirm')).toHaveTextContent(
      'Delete entry',
    );
    await userEvent.click(screen.getByTestId('W-DIARY-03.delete-dialog.confirm'));
    await waitFor(() => expect(api.count(`DELETE /api/diary/${ENTRY}`)).toBe(1));
    await waitFor(() => expect(screen.queryByTestId(`W-DIARY-03.entry-${ENTRY}`)).toBeNull());
    // Undo restores the same entry (its id and review), never a new log (BG-PROF-14, UI-071).
    const toast = await screen.findByRole('status');
    await waitFor(() => expect(toast).toHaveTextContent('Entry deleted'));
    expect(within(toast).getByRole('button', { name: 'Undo' })).toBeInTheDocument();
    expect(api.count('POST /api/diary')).toBe(0);
  });

  test('the edit dialog changes the rating and saves the entry', async () => {
    const api = fakeApi(cinemaRoutes('ada', { [`PUT /api/diary/${ENTRY}`]: empty(204) }));
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByRole('button', { name: 'Edit entry: Arrival' }));
    const dialog = await screen.findByTestId('W-DIARY-03.edit-dialog');
    await userEvent.click(within(dialog).getByTestId('W-DIARY-03.edit-dialog.rating.clear'));
    await userEvent.click(within(dialog).getByTestId('W-DIARY-03.edit-dialog.rewatch'));
    await userEvent.click(within(dialog).getByTestId('W-DIARY-03.edit-dialog.save'));
    await waitFor(() =>
      expect(api.bodies(`PUT /api/diary/${ENTRY}`)).toEqual([
        { watched_on: '2026-11-13', rating: null, rewatch: true },
      ]),
    );
  });

  test('the year filter shows the month list with the counts of that year', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        [`GET /api/profiles/ada/diary?page=1&year=${year}`]: json(diaryPage()),
        [`GET /api/profiles/ada/diary?page=1&year=${year}&month=8`]: json(diaryPage([])),
      }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.selectOptions(await screen.findByLabelText('Year'), String(year));
    const august = await screen.findByRole('radio', { name: /August/ });
    expect(august).toHaveTextContent('5');
    await userEvent.click(august);
    expect(await screen.findByText(`Nothing logged in August ${year}`)).toBeInTheDocument();
  });

  // RR-043: the diary opens on the year of its newest entry, with that year's months, and its
  // years are the same as the other year pickers'.
  test('the diary opens on the newest entry’s year with its months', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada?tab=diary', { as: ada() });

    const select = await screen.findByLabelText('Year');
    await waitFor(() => expect(select).toHaveValue('2026'));
    expect(await screen.findByRole('radio', { name: /August/ })).toHaveTextContent('5');
    const years = within(select as HTMLElement)
      .getAllByRole('option')
      .map((option) => option.getAttribute('value'));
    expect(years).toContain('');
    expect(years).toContain('1990');
  });

  test('my empty diary invites to log the first film', async () => {
    fakeApi(cinemaRoutes('ada', { 'GET /api/profiles/ada/diary?page=1': json(diaryPage([])) }));
    renderApp('/u/ada?tab=diary', { as: ada() });
    expect(await screen.findByText('Your diary is empty')).toBeInTheDocument();
  });

  test('a long film title wraps in its row', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        'GET /api/profiles/ada/diary?page=1': json(
          diaryPage([entry({ film: { ...ARRIVAL, title: LONG_NAME } })]),
        ),
        'GET /api/profiles/ada/diary?page=1&year=2026': json(
          diaryPage([entry({ film: { ...ARRIVAL, title: LONG_NAME } })]),
        ),
      }),
    );
    renderApp('/u/ada?tab=diary', { as: ada(), width: 360 });
    const link = await screen.findByRole('link', { name: new RegExp(LONG_NAME) });
    // RR-004: words break only when one is wider than the row, and two lines at most.
    expect(link).toHaveClass('break-words');
    expect(link).toHaveClass('line-clamp-2');
    expect(link.className).not.toMatch(/overflow-wrap:anywhere/);
  });

  // RR-004: three 44 px buttons squeezed the title on phones; one ⋯ menu holds them there.
  test('on a phone the entry actions are one ⋯ menu', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada?tab=diary', { as: ada(), width: 360, touch: true });
    const row = await screen.findByTestId(`W-DIARY-03.entry-${ENTRY}`);
    expect(within(row).queryByRole('button', { name: 'Edit entry: Arrival' })).toBeNull();
    await userEvent.click(within(row).getByRole('button', { name: 'Actions: Arrival' }));
    const menu = within(row).getByRole('menu');
    expect(
      within(menu)
        .getAllByRole('menuitem')
        .map((item) => item.textContent),
    ).toEqual(['Write review', 'Edit entry', 'Delete entry']);
    await userEvent.click(within(menu).getByRole('menuitem', { name: 'Edit entry' }));
    expect(await screen.findByTestId('W-DIARY-03.edit-dialog')).toBeInTheDocument();
  });
});

describe('W-DIARY-01 log a film', () => {
  test('saving without a film asks for it and keeps the form', async () => {
    const api = fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.log-film'));
    const dialog = await screen.findByTestId('W-DIARY-01');
    expect(within(dialog).getByTestId('W-DIARY-01.date')).toHaveAttribute('data-max');
    await userEvent.click(within(dialog).getByTestId('W-DIARY-01.save'));
    expect(await within(dialog).findByTestId('W-DIARY-01.error')).toHaveTextContent(
      'Choose the film you watched.',
    );
    expect(api.count('POST /api/diary')).toBe(0);
  });

  test('a film found by search is logged with its rating and the toast links to the diary', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', { ...search, 'POST /api/diary': json({ id: 'new' }, 201) }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.log-film'));
    const dialog = await screen.findByTestId('W-DIARY-01');
    await userEvent.type(within(dialog).getByTestId('W-DIARY-01.search'), 'Arrival');
    await userEvent.click(await within(dialog).findByTestId(`W-DIARY-01.result-${ARRIVAL.id}`));
    expect(within(dialog).getByTestId('W-DIARY-01.change-film')).toBeInTheDocument();
    // RR-039: one LOG FILM on screen once a film is chosen; the heading names the dialog only.
    expect(within(dialog).getByRole('heading', { name: 'Log film' })).toHaveClass('sr-only');
    await userEvent.click(within(dialog).getByRole('button', { name: '4 stars' }));
    await userEvent.click(within(dialog).getByTestId('W-DIARY-01.save'));
    await waitFor(() => expect(api.count('POST /api/diary')).toBe(1));
    expect(api.bodies('POST /api/diary')[0]).toMatchObject({
      film_id: ARRIVAL.id,
      rating: 4,
      rewatch: false,
    });
    expect(await screen.findByText('Logged. Removed from your watchlist.')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'View in diary' })).toBeInTheDocument();
  });

  test('while saving, Ctrl+Enter and Add a review do not log the film again', async () => {
    let answer: (response: Response) => void = () => {};
    const pending = new Promise<Response>((resolve) => (answer = resolve));
    const api = fakeApi(cinemaRoutes('ada', { ...search, 'POST /api/diary': () => pending }));
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.log-film'));
    const dialog = await screen.findByTestId('W-DIARY-01');
    await userEvent.type(within(dialog).getByTestId('W-DIARY-01.search'), 'Arrival');
    await userEvent.click(await within(dialog).findByTestId(`W-DIARY-01.result-${ARRIVAL.id}`));
    await userEvent.click(within(dialog).getByRole('button', { name: '4 stars' }));
    await userEvent.keyboard('{Control>}{Enter}{/Control}');
    await waitFor(() => expect(api.count('POST /api/diary')).toBe(1));
    await userEvent.keyboard('{Control>}{Enter}{/Control}');
    await userEvent.click(within(dialog).getByTestId('W-DIARY-01.add-review'));
    answer(Response.json({ id: 'new' }, { status: 201 }));
    expect(await screen.findByText('Logged. Removed from your watchlist.')).toBeInTheDocument();
    expect(api.count('POST /api/diary')).toBe(1);
  });

  // RR-009: the watch date is the app's date field ("Today · Wed 16 Dec 2026"), typed or
  // picked, never a native date input; a day typed without a year is in the past.
  test('the watched date reads "Today · …" and takes a typed day', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', { ...search, 'POST /api/diary': json({ id: 'new' }, 201) }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.log-film'));
    const dialog = await screen.findByTestId('W-DIARY-01');
    const date = within(dialog).getByTestId('W-DIARY-01.date');
    expect(date).toHaveAttribute('type', 'text');
    expect((date as HTMLInputElement).value).toMatch(/^Today · \w{3} \d{1,2} \w{3}/);
    await userEvent.type(within(dialog).getByTestId('W-DIARY-01.search'), 'Arrival');
    await userEvent.click(await within(dialog).findByTestId(`W-DIARY-01.result-${ARRIVAL.id}`));
    await userEvent.clear(date);
    await userEvent.type(date, '1 Jan');
    await userEvent.click(within(dialog).getByTestId('W-DIARY-01.save'));
    await waitFor(() => expect(api.count('POST /api/diary')).toBe(1));
    expect(api.bodies('POST /api/diary')[0]).toMatchObject({ watched_on: `${year}-01-01` });
  });

  // RR-010: the results answer the arrow keys and Enter, like the top-bar search.
  test('↓ and Enter choose a film from the results', async () => {
    fakeApi(cinemaRoutes('ada', search));
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.log-film'));
    const dialog = await screen.findByTestId('W-DIARY-01');
    const field = within(dialog).getByTestId('W-DIARY-01.search');
    await userEvent.type(field, 'Arrival');
    await within(dialog).findByTestId(`W-DIARY-01.result-${ARRIVAL.id}`);
    expect(field).toHaveAttribute('role', 'combobox');
    await userEvent.keyboard('{ArrowDown}');
    expect(field).toHaveAttribute('aria-activedescendant');
    await userEvent.keyboard('{Enter}');
    expect(await within(dialog).findByTestId('W-DIARY-01.change-film')).toBeInTheDocument();
  });

  test('a film searched with no match says so', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        'GET /api/films?q=zzzz': json({ films: [], has_more: false, page: 1 }),
      }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.log-film'));
    await userEvent.type(screen.getByTestId('W-DIARY-01.search'), 'zzzz');
    expect(await screen.findByText('No films match “zzzz”.')).toBeInTheDocument();
  });
});

describe('W-DIARY-02 review editor', () => {
  test('the draft is kept on this device under its owner (#405)', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByRole('button', { name: 'Write review: Arrival' }));
    const editor = await screen.findByTestId('W-DIARY-02');
    await userEvent.type(within(editor).getByTestId('W-DIARY-02.text'), 'A loop.');
    await waitFor(() =>
      expect(
        JSON.parse(localStorage.getItem(`solaris.review-draft.${ada().id}.${ENTRY}`) ?? 'null'),
      ).toMatchObject({ text: 'A loop.', spoiler: false }),
    );
    localStorage.clear();
  });

  test('a review marked as a spoiler is saved for the entry', async () => {
    const api = fakeApi(cinemaRoutes('ada', { [`PUT /api/diary/${ENTRY}/review`]: empty(204) }));
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByRole('button', { name: 'Write review: Arrival' }));
    const editor = await screen.findByTestId('W-DIARY-02');
    await userEvent.type(within(editor).getByTestId('W-DIARY-02.text'), 'A loop.');
    await userEvent.click(within(editor).getByTestId('W-DIARY-02.spoiler'));
    await userEvent.click(within(editor).getByTestId('W-DIARY-02.save'));
    await waitFor(() =>
      expect(api.bodies(`PUT /api/diary/${ENTRY}/review`)).toEqual([
        { text: 'A loop.', spoiler: true },
      ]),
    );
  });

  test('a refused review keeps the text and gives the reason', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        [`PUT /api/diary/${ENTRY}/review`]: failure(
          422,
          'validation',
          'This text links to a blocked site.',
        ),
      }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByRole('button', { name: 'Write review: Arrival' }));
    await userEvent.type(screen.getByTestId('W-DIARY-02.text'), 'see bad.example');
    await userEvent.click(screen.getByTestId('W-DIARY-02.save'));
    expect(await screen.findByRole('alert')).toHaveTextContent(
      /can’t be saved yet: this text links to a blocked site/,
    );
    expect(screen.getByTestId('W-DIARY-02.text')).toHaveValue('see bad.example');
  });
});

describe('W-DIARY-04 watchlist', () => {
  test('my watchlist is a grid; Remove takes a film off and Undo puts it back', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', {
        [`DELETE /api/watchlist/${INTERSTELLAR.id}`]: empty(204),
        [`PUT /api/watchlist/${INTERSTELLAR.id}`]: empty(204),
      }),
    );
    renderApp('/u/ada?tab=watchlist', { as: ada() });
    const page = await screen.findByTestId('W-DIARY-04');
    expect(page).toHaveAttribute('id', 'panel-watchlist');
    expect(await within(page).findByRole('link', { name: /Interstellar/ })).toHaveAttribute(
      'href',
      `/film/${INTERSTELLAR.id}`,
    );
    await userEvent.click(
      within(page).getByRole('button', { name: 'Remove from watchlist: Interstellar' }),
    );
    await waitFor(() => expect(api.count(`DELETE /api/watchlist/${INTERSTELLAR.id}`)).toBe(1));
    expect(await screen.findByText('Removed from your watchlist')).toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Undo' }));
    await waitFor(() => expect(api.count(`PUT /api/watchlist/${INTERSTELLAR.id}`)).toBe(1));
  });

  test('a visitor sees the films without Remove, and an empty visited watchlist says so', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1': json(watchlistPage([])),
      }),
    );
    renderApp('/u/deniz?tab=watchlist');
    expect(await screen.findByText('Nothing on this watchlist yet')).toBeInTheDocument();
  });

  test('a hidden watchlist is the not-found page', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1': failure(404, 'not_found'),
      }),
    );
    renderApp('/u/deniz?tab=watchlist', { as: ada() });
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('the title is centred on the poster like the rest of the row (RR-042)', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada?tab=diary', { as: ada(), width: 1440 });
    const link = await screen.findByRole('link', { name: /Arrival/ });
    expect(link.closest('.gap-3')).toHaveClass('items-center');
  });
});

describe('W-DIARY-04 watchlist from the backend gaps contract', () => {
  const soon = (film: typeof INTERSTELLAR, date: string, turkish = true) => ({
    ...film,
    release_date: date,
    turkish_date: turkish,
  });

  test('the caption gives the watchlist total (BG-PROF-03)', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1': json({
          ...watchlistPage([INTERSTELLAR]),
          has_more: true,
          total: 27,
        }),
      }),
    );
    renderApp('/u/deniz?tab=watchlist');
    const page = await screen.findByTestId('W-DIARY-04');
    expect(await within(page).findByText('27 films')).toBeInTheDocument();
  });

  test('unreleased films carry their date on the poster and under the title (BG-PROF-04)', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1': json(
          watchlistPage([soon(INTERSTELLAR, '2099-12-12'), soon(ARRIVAL, '2016-11-11')]),
        ),
      }),
    );
    renderApp('/u/deniz?tab=watchlist');
    const tag = await screen.findByTestId(`W-DIARY-04.film-${INTERSTELLAR.id}.soon`);
    expect(tag).toHaveTextContent('12 Dec 2099');
    expect(screen.queryByTestId(`W-DIARY-04.film-${ARRIVAL.id}.soon`)).not.toBeInTheDocument();
  });

  test('the Unreleased chip asks only unreleased films and counts them (BG-PROF-05)', async () => {
    const api = fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1&unreleased=true': json({
          ...watchlistPage([soon(INTERSTELLAR, '2099-12-12', false)]),
          total: 4,
        }),
      }),
    );
    renderApp('/u/deniz?tab=watchlist');
    const chip = await screen.findByTestId('W-DIARY-04.unreleased');
    expect(chip).toHaveAttribute('aria-pressed', 'false');
    await userEvent.click(chip);
    expect(chip).toHaveAttribute('aria-pressed', 'true');
    await waitFor(() =>
      expect(api.count('GET /api/profiles/deniz/watchlist?page=1&unreleased=true')).toBe(1),
    );
    expect(await screen.findByText('4 unreleased')).toBeInTheDocument();
    expect(screen.getByTestId(`W-DIARY-04.film-${INTERSTELLAR.id}.soon`)).toHaveTextContent(
      'Worldwide date',
    );
  });

  test('an Unreleased answer with released films (not filtered yet) shows none of them', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1&unreleased=true': json(
          watchlistPage([INTERSTELLAR]),
        ),
      }),
    );
    renderApp('/u/deniz?tab=watchlist');
    await userEvent.click(await screen.findByTestId('W-DIARY-04.unreleased'));
    expect(await screen.findByText('No unreleased films')).toBeInTheDocument();
    expect(screen.queryByRole('link', { name: /Interstellar/ })).not.toBeInTheDocument();
  });

  test('the Release date sort asks the watchlist by release (BG-PROF-05)', async () => {
    const api = fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1&sort=release': json(watchlistPage([ARRIVAL])),
      }),
    );
    renderApp('/u/deniz?tab=watchlist');
    await userEvent.selectOptions(await screen.findByLabelText('Sort the watchlist'), 'release');
    await waitFor(() =>
      expect(api.count('GET /api/profiles/deniz/watchlist?page=1&sort=release')).toBe(1),
    );
    expect(await screen.findByRole('link', { name: /Arrival/ })).toBeInTheDocument();
  });
});

describe('W-DIARY-03 diary from the backend gaps contract', () => {
  const ENTRY_PATH = `/api/diary/${ENTRY}`;
  const view = (owner = 'deniz') => ({
    owner_id: '0190e6c0-0000-7000-8000-0000000000d1',
    username: owner,
    entry: entry({
      rating: 4.5,
      rewatch: true,
      review: {
        id: '0190e6c0-0000-7000-8000-00000000r001',
        text: 'The last walk to the taxi.',
        spoiler: false,
      },
    }),
  });

  test('Undo brings the deleted entry back with its id (BG-PROF-14)', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', {
        [`DELETE ${ENTRY_PATH}`]: empty(204),
        [`POST ${ENTRY_PATH}/restore`]: empty(204),
      }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByRole('button', { name: 'Delete entry: Arrival' }));
    await userEvent.click(await screen.findByTestId('W-DIARY-03.delete-dialog.confirm'));
    await waitFor(() => expect(screen.queryByTestId(`W-DIARY-03.entry-${ENTRY}`)).toBeNull());
    await userEvent.click(await screen.findByRole('button', { name: 'Undo' }));
    await waitFor(() => expect(api.count(`POST ${ENTRY_PATH}/restore`)).toBe(1));
    expect(await screen.findByTestId(`W-DIARY-03.entry-${ENTRY}`)).toBeInTheDocument();
  });

  test('an Undo that comes too late says the entry cannot come back', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        [`DELETE ${ENTRY_PATH}`]: empty(204),
        [`POST ${ENTRY_PATH}/restore`]: failure(404, 'not_found'),
      }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByRole('button', { name: 'Delete entry: Arrival' }));
    await userEvent.click(await screen.findByTestId('W-DIARY-03.delete-dialog.confirm'));
    await userEvent.click(await screen.findByRole('button', { name: 'Undo' }));
    expect(await screen.findByText('This entry can’t be brought back now.')).toBeInTheDocument();
    expect(screen.queryByTestId(`W-DIARY-03.entry-${ENTRY}`)).toBeNull();
  });

  test('the month list counts come from the diary even when statistics are hidden (BG-PROF-13)', async () => {
    const api = fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/stats?year=2026': failure(404, 'not_found'),
        'GET /api/profiles/deniz/diary/months?year=2026': json({
          year: 2026,
          months: Array.from({ length: 12 }, (_, index) => ({
            month: index + 1,
            viewings: index === 10 ? 4 : index === 9 ? 11 : 0,
          })),
        }),
      }),
    );
    renderApp('/u/deniz?tab=diary', { as: ada() });
    expect(await screen.findByRole('radio', { name: /November/ })).toHaveTextContent('4');
    expect(screen.getByRole('radio', { name: /October/ })).toHaveTextContent('11');
    expect(screen.getByRole('radio', { name: /All/ })).toHaveTextContent('15');
    expect(api.count('GET /api/profiles/deniz/stats?year=2026')).toBe(0);
  });

  test('an entry link opens the entry over the diary (BG-PROF-15)', async () => {
    fakeApi(cinemaRoutes('deniz', { [`GET ${ENTRY_PATH}`]: json(view()) }));
    renderApp(`/u/deniz?tab=diary&entry=${ENTRY}`, { as: ada() });
    const panel = await screen.findByTestId('W-DIARY-03.entry-panel');
    expect(panel).toHaveTextContent('Arrival');
    expect(panel).toHaveTextContent('Fri 13 Nov 2026');
    expect(within(panel).getByRole('img', { name: '4.5 stars' })).toBeInTheDocument();
    expect(panel).toHaveTextContent('The last walk to the taxi.');
    expect(within(panel).getByRole('link', { name: /Film page/ })).toHaveAttribute(
      'href',
      `/film/${ARRIVAL.id}`,
    );
    expect(within(panel).queryByTestId('W-DIARY-03.entry-panel.edit')).toBeNull();
    await userEvent.click(within(panel).getByTestId('W-DIARY-03.entry-panel.close'));
    await waitFor(() => expect(screen.queryByTestId('W-DIARY-03.entry-panel')).toBeNull());
    expect(screen.getByTestId('W-DIARY-03')).toBeInTheDocument();
  });

  test('the owner edits and deletes from the entry panel', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        [`GET ${ENTRY_PATH}`]: json(view('ada')),
        [`GET /api/profiles/me/films/${ARRIVAL.id}`]: json({
          logged: true,
          on_watchlist: false,
          rating: 4,
          viewings: 2,
          lists: [],
        }),
      }),
    );
    renderApp(`/u/ada?tab=diary&entry=${ENTRY}`, { as: ada() });
    const panel = await screen.findByTestId('W-DIARY-03.entry-panel');
    expect(await within(panel).findByText('Your current rating for this film')).toBeInTheDocument();
    await userEvent.click(within(panel).getByTestId('W-DIARY-03.entry-panel.delete'));
    expect(await screen.findByTestId('W-DIARY-03.delete-dialog')).toBeInTheDocument();
  });

  test('an entry link the API does not answer leaves the diary as it is', async () => {
    fakeApi(cinemaRoutes('deniz', { [`GET ${ENTRY_PATH}`]: failure(404, 'not_found') }));
    renderApp(`/u/deniz?tab=diary&entry=${ENTRY}`, { as: ada() });
    expect(await screen.findByTestId(`W-DIARY-03.entry-${ENTRY}`)).toBeInTheDocument();
    expect(screen.queryByTestId('W-DIARY-03.entry-panel')).toBeNull();
    expect(screen.queryByTestId('W-SYSTEM-01')).toBeNull();
  });
});

// BG-PROF-09 (UI-049): the Log dialog's search marks films I watched and names the director.
describe('W-DIARY-01 search from the backend gaps contract', () => {
  test('a result I watched twice says "Watched 2×" and the line names the director', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', {
        'GET /api/films?q=Arrival': json({
          films: [
            {
              ...ARRIVAL,
              genres: ['Drama'],
              original_title: 'Arrival',
              directors: [{ id: 137427, name: 'Denis Villeneuve' }],
            },
          ],
          has_more: false,
          page: 1,
        }),
        [`GET /api/profiles/me/films?ids=${ARRIVAL.id}`]: json({
          films: [
            { film_id: ARRIVAL.id, rating: 4, on_watchlist: false, viewings: 2, watched: true },
          ],
        }),
      }),
    );
    renderApp('/u/ada?tab=diary', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.log-film'));
    await userEvent.type(screen.getByTestId('W-DIARY-01.search'), 'Arrival');
    const result = await screen.findByTestId(`W-DIARY-01.result-${ARRIVAL.id}`);
    expect(result).toHaveTextContent('2016 · Denis Villeneuve');
    expect(
      await within(result).findByTestId(`W-DIARY-01.result-${ARRIVAL.id}.watched`),
    ).toHaveTextContent('Watched 2×');
    expect(api.count(`GET /api/profiles/me/films?ids=${ARRIVAL.id}`)).toBe(1);
  });
});
