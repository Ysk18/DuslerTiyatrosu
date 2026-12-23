import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { empty, failure, fakeApi, json, user } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import {
  cinemaRoutes,
  DENIZ_ID,
  INCEPTION,
  INTERSTELLAR,
  LONG_NAME,
  PAST_LIVES,
  watched,
} from '../testData.ts';

afterEach(() => vi.unstubAllGlobals());

const ada = () => user();
const thisYear = new Date().getFullYear();

describe('W-PROFILE-01 visited cinema', () => {
  test('a guest sees the lobby, every film is a link and there is no owner or safety control', async () => {
    fakeApi(cinemaRoutes('deniz'));
    renderApp('/u/deniz');
    const page = await screen.findByTestId('W-PROFILE-01');
    expect(within(page).getByTestId('W-PROFILE-01.name')).toHaveTextContent('Deniz Aydın');
    expect(within(page).getByTestId('W-PROFILE-01.username')).toHaveTextContent('@deniz');
    expect(within(page).getByTestId('W-PROFILE-01.bio')).toHaveTextContent('Film club');
    expect(
      within(page).getByRole('img', { name: 'deniz has no profile photo' }),
    ).toBeInTheDocument();
    // The favorites are film links.
    const favorites = await within(page).findByTestId('W-PROFILE-01.favorites');
    expect(within(favorites).getAllByRole('link')[0]).toHaveAttribute(
      'href',
      `/film/${PAST_LIVES.id}`,
    );
    // Shelves are film links too.
    const shelf = await within(page).findByTestId('W-PROFILE-01.watched');
    expect(
      within(shelf)
        .getAllByRole('link')
        .some((a) => a.getAttribute('href') === `/film/${PAST_LIVES.id}`),
    ).toBe(true);
    expect(screen.queryByTestId('W-PROFILE-01.more')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-PROFILE-05.edit-cinema')).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Change your profile photo' })).toBeNull();
  });

  test('a hidden or unknown cinema is the not-found page and shows nothing of it', async () => {
    fakeApi({ 'GET /api/profiles/ghost': failure(404, 'not_found') });
    renderApp('/u/ghost', { as: ada() });
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
    expect(screen.queryByTestId('W-PROFILE-01.name')).not.toBeInTheDocument();
  });

  test('sections the owner keeps private are simply missing, with no lock or text', async () => {
    // A lobby that does not know its sections yet (all false): each one is asked, 404 hides it.
    const unknown = { diary: false, reviews: false, lists: false, watchlist: false, stats: false };
    fakeApi(
      cinemaRoutes(
        'deniz',
        {
          'GET /api/profiles/deniz/diary?page=1': failure(404, 'not_found'),
          'GET /api/profiles/deniz/lists?page=1': failure(404, 'not_found'),
          [`GET /api/profiles/deniz/stats?year=${new Date().getFullYear()}`]: failure(
            404,
            'not_found',
          ),
        },
        { sections: unknown },
      ),
    );
    renderApp('/u/deniz', { as: ada() });
    expect(await screen.findByTestId('W-PROFILE-01.watched')).toBeInTheDocument();
    await waitFor(() => expect(screen.queryByTestId('W-PROFILE-01.lists')).not.toBeInTheDocument());
    expect(screen.queryByTestId('W-PROFILE-01.diary')).not.toBeInTheDocument();
    expect(screen.queryByText(/private/i)).not.toBeInTheDocument();
  });

  test('a twin who is a match shows the match percent and Message', async () => {
    const api = fakeApi(
      cinemaRoutes('deniz', {
        [`GET /api/matches/relation/${DENIZ_ID}`]: json({ relation: 'matched' }),
        [`GET /api/matches/twins/${DENIZ_ID}`]: json({
          user: { id: DENIZ_ID, username: 'deniz', verified: false },
          match_percent: 87,
          relation: 'matched',
          films_hidden: false,
          shared_favorites: [],
          loved_unseen: [],
        }),
        'POST /api/conversations': json({
          room: 'room-1',
          kind: 'direct',
          role: 'member',
          created: false,
        }),
      }),
    );
    renderApp('/u/deniz', { as: ada() });
    expect(await screen.findByRole('img', { name: '87 percent match' })).toBeInTheDocument();
    await userEvent.click(await screen.findByTestId('W-PROFILE-01.message'));
    await waitFor(() => expect(api.count('POST /api/conversations')).toBe(1));
    expect(api.bodies('POST /api/conversations')[0]).toEqual({ user_id: DENIZ_ID });
  });

  test('the relation comes from its own route, also past the bounded match lists', async () => {
    // `GET /api/matches` stops at 200 matches: a match beyond it must still show as matched.
    fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/matches': json({ matches: [] }),
        'GET /api/matches/requests': json({ received: [], sent: [] }),
        [`GET /api/matches/relation/${DENIZ_ID}`]: json({ relation: 'matched' }),
      }),
    );
    renderApp('/u/deniz', { as: ada() });
    await waitFor(() =>
      expect(screen.getByTestId('W-PROFILE-01.message')).not.toHaveAttribute(
        'aria-disabled',
        'true',
      ),
    );
    expect(screen.queryByTestId('C-RELATION-BUTTON.send')).not.toBeInTheDocument();
  });

  test('a received request shows Accept from the relation route', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        [`GET /api/matches/relation/${DENIZ_ID}`]: json({ relation: 'request_received' }),
      }),
    );
    renderApp('/u/deniz', { as: ada() });
    expect(await screen.findByTestId('C-RELATION-BUTTON.accept')).toBeInTheDocument();
  });

  test('a sent request shows Request sent and Withdraw from the relation route', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        [`GET /api/matches/relation/${DENIZ_ID}`]: json({ relation: 'request_sent' }),
      }),
    );
    renderApp('/u/deniz', { as: ada() });
    expect(await screen.findByTestId('C-RELATION-BUTTON.withdraw')).toBeInTheDocument();
    expect(screen.getByText('Request sent')).toBeInTheDocument();
    expect(screen.queryByTestId('C-RELATION-BUTTON.send')).not.toBeInTheDocument();
  });

  test('without a match Message waits with its reason, and Send request sends one', async () => {
    const api = fakeApi(
      cinemaRoutes('deniz', {
        'POST /api/matches/requests': json({ outcome: 'requested' }),
      }),
    );
    renderApp('/u/deniz', { as: ada() });
    const message = await screen.findByTestId('W-PROFILE-01.message');
    expect(message).toHaveAttribute('aria-disabled', 'true');
    // The route answered none: the button does not come from the error fallback.
    await waitFor(() => expect(api.count(`GET /api/matches/relation/${DENIZ_ID}`)).toBe(1));
    expect(screen.getByText('Available after you both approve the match')).toBeInTheDocument();
    await userEvent.click(await screen.findByTestId('C-RELATION-BUTTON.send'));
    await waitFor(() =>
      expect(api.bodies('POST /api/matches/requests')).toEqual([{ user_id: DENIZ_ID }]),
    );
    expect(await screen.findByText('Request sent')).toBeInTheDocument();
  });

  test('the ⋯ menu shares the cinema link and says when copying failed', async () => {
    fakeApi(cinemaRoutes('deniz'));
    const writeText = vi
      .fn()
      .mockResolvedValueOnce(undefined)
      .mockRejectedValueOnce(new Error('no'));
    vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText }, locks: undefined });
    renderApp('/u/deniz', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-01.more'));
    await userEvent.click(screen.getByTestId('W-PROFILE-01.more.share'));
    expect(await screen.findByText('Link copied')).toBeInTheDocument();
    expect(writeText).toHaveBeenCalledWith(expect.stringMatching(/\/u\/deniz$/));
    await userEvent.click(screen.getByTestId('W-PROFILE-01.more'));
    await userEvent.click(screen.getByTestId('W-PROFILE-01.more.share'));
    expect(await screen.findByText('Couldn’t copy the link.')).toBeInTheDocument();
  });

  test('after blocking, the blocker is told and pointed to Blocked users', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        [`PUT /api/users/me/blocks/${DENIZ_ID}`]: empty(204),
      }),
    );
    renderApp('/u/deniz', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-01.more'));
    await userEvent.click(screen.getByTestId('W-PROFILE-01.more.block'));
    const dialog = await screen.findByRole('dialog');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Block' }));
    expect(await screen.findByTestId('W-PROFILE-01.blocked')).toHaveTextContent(
      'You blocked @deniz',
    );
    expect(screen.getByRole('link', { name: /Blocked users/ })).toHaveAttribute(
      'href',
      '/settings/blocked',
    );
  });

  // RR-008: on a phone the name is centred like @username and the bio under it.
  test("on a phone the owner's name is centred with the rest of the header", async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada', { as: ada(), width: 390, touch: true });
    const name = await screen.findByTestId('W-PROFILE-05.name');
    expect(name).toHaveClass('justify-center');
    expect(name).toHaveClass('tablet:justify-start');
  });

  test('a 40+ character name without spaces wraps instead of overflowing', async () => {
    fakeApi(cinemaRoutes('deniz', {}, { display_name: LONG_NAME }));
    renderApp('/u/deniz', { width: 360 });
    const name = await screen.findByTestId('W-PROFILE-01.name');
    expect(name).toHaveTextContent(LONG_NAME);
    expect(name.className).toMatch(/overflow-wrap:anywhere|break-words/);
  });
});

describe('W-PROFILE-05 my cinema', () => {
  test('the owner gets Edit cinema, Share and the photo button, not the safety menu', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada', { as: ada() });
    const page = await screen.findByTestId('W-PROFILE-05');
    expect(within(page).getByTestId('W-PROFILE-05.edit-cinema')).toBeInTheDocument();
    expect(within(page).getByTestId('W-PROFILE-05.share')).toBeInTheDocument();
    expect(
      within(page).getByRole('button', { name: 'Change your profile photo' }),
    ).toBeInTheDocument();
    expect(screen.queryByTestId('W-PROFILE-01.more')).not.toBeInTheDocument();
  });

  // RR-041: the Watchlist and Watched shelves page with ‹ › from 1024 px, as C-SHELF does.
  test('the Watchlist and Watched shelves have paging arrows when they overflow', async () => {
    vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(2000);
    vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(800);
    try {
      fakeApi(cinemaRoutes('ada'));
      renderApp('/u/ada', { as: ada(), width: 1280 });

      const watched = await screen.findByTestId('W-PROFILE-05.watched');
      expect(
        await within(watched).findByRole('button', { name: 'Scroll Watched right' }),
      ).toBeInTheDocument();
      const watchlist = screen.getByTestId('W-PROFILE-05.watchlist');
      expect(
        await within(watchlist).findByRole('button', { name: 'Scroll Watchlist right' }),
      ).toBeInTheDocument();
    } finally {
      vi.restoreAllMocks();
    }
  });

  // RR-044: the lobby's Watched selects use the Watched page's words.
  test('the Watched shelf sorts and filters in the Watched page’s words', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada', { as: ada() });

    const sort = await screen.findByLabelText('Sort watched films');
    expect(within(sort).getByRole('option', { name: 'Release year' })).toBeInTheDocument();
    const year = screen.getByLabelText('Watched in');
    expect(within(year).getByRole('option', { name: 'Any year' })).toBeInTheDocument();
    expect(
      within(year).getByRole('option', { name: `Watched in ${new Date().getFullYear()}` }),
    ).toBeInTheDocument();
  });

  test('without a bio the owner sees where it goes; a visitor sees no bio line', async () => {
    fakeApi({
      ...cinemaRoutes('ada', {}, { bio: null }),
      ...cinemaRoutes('deniz', {}, { bio: null }),
    });
    renderApp('/u/ada', { as: ada() });
    const page = await screen.findByTestId('W-PROFILE-05');
    expect(within(page).getByTestId('W-PROFILE-05.bio')).toHaveTextContent(
      'Add a line about your taste',
    );

    renderApp('/u/deniz', { as: ada() });
    const visited = await screen.findByTestId('W-PROFILE-01');
    expect(within(visited).queryByTestId('W-PROFILE-01.bio')).not.toBeInTheDocument();
  });

  test('an empty lobby invites to set it up and its frames open the picker', async () => {
    fakeApi(
      cinemaRoutes(
        'ada',
        {
          'GET /api/profiles/ada/watchlist?page=1': json({ films: [], has_more: false, page: 1 }),
          'GET /api/profiles/ada/shelves?page=1': json({
            films: [],
            has_more: false,
            page: 1,
          }),
          'GET /api/profiles/ada/lists?page=1': json({ lists: [], has_more: false, page: 1 }),
          'GET /api/profiles/ada/diary?page=1': json({ entries: [], has_more: false, page: 1 }),
        },
        { favorites: [], display_name: null, bio: null },
      ),
    );
    renderApp('/u/ada', { as: ada() });
    expect(
      await screen.findByText('Your lobby is empty. Pick the four films that define you.'),
    ).toBeInTheDocument();
    expect(screen.getByTestId('W-PROFILE-05.set-up')).toBeInTheDocument();
    expect(await screen.findByText('Log a film and it lands on this shelf.')).toBeInTheDocument();
    expect(await screen.findByTestId('W-PROFILE-05.new-list')).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-PROFILE-05.favorite-3'));
    expect(await screen.findByTestId('W-PROFILE-03')).toBeInTheDocument();
  });

  test('edit mode saves the name and bio and says the lobby is saved', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', {
        'PUT /api/profiles/me/about': json({ display_name: 'Ada L.', bio: 'Slow films.' }),
      }),
    );
    renderApp('/u/ada', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.edit-cinema'));
    const name = screen.getByTestId('W-PROFILE-05.edit.name');
    await userEvent.clear(name);
    await userEvent.type(name, 'Ada L.');
    const bio = screen.getByTestId('W-PROFILE-05.edit.bio');
    await userEvent.clear(bio);
    await userEvent.type(bio, 'Slow films.');
    expect(screen.getByText('Unsaved changes')).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-PROFILE-05.edit.save'));
    await waitFor(() =>
      expect(api.bodies('PUT /api/profiles/me/about')).toEqual([
        { display_name: 'Ada L.', bio: 'Slow films.' },
      ]),
    );
    expect(await screen.findByText('Your lobby is saved')).toBeInTheDocument();
    expect(api.count('PUT /api/profiles/me/favorites')).toBe(0);
  });

  test('an unset display name stays unset: the username is only a placeholder (UI-173)', async () => {
    const api = fakeApi(
      cinemaRoutes(
        'ada',
        { 'PUT /api/profiles/me/about': json({ display_name: null, bio: 'More.' }) },
        { display_name: null },
      ),
    );
    renderApp('/u/ada', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.edit-cinema'));
    const name = screen.getByTestId('W-PROFILE-05.edit.name');
    expect(name).toHaveValue('');
    expect(name).toHaveAttribute('placeholder', 'ada');
    expect(screen.queryByText('Write a display name.')).not.toBeInTheDocument();
    // BG-PROF-06: a bio is saved without a name; the cinema keeps showing the username.
    await userEvent.type(screen.getByTestId('W-PROFILE-05.edit.bio'), ' More.');
    expect(screen.queryByText('Write a display name first')).not.toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-PROFILE-05.edit.save'));
    await waitFor(() =>
      expect(api.bodies('PUT /api/profiles/me/about')).toEqual([
        { display_name: null, bio: 'Film club organiser in Ankara. More.' },
      ]),
    );
    expect(await screen.findByTestId('W-PROFILE-05.name')).toHaveTextContent('ada');
  });

  test('clearing the display name removes it and the cinema shows the username (BG-PROF-06)', async () => {
    const api = fakeApi(
      cinemaRoutes('ada', {
        'PUT /api/profiles/me/about': json({ display_name: null, bio: 'Film club' }),
      }),
    );
    renderApp('/u/ada', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.edit-cinema'));
    await userEvent.clear(screen.getByTestId('W-PROFILE-05.edit.name'));
    await userEvent.click(screen.getByTestId('W-PROFILE-05.edit.save'));
    await waitFor(() =>
      expect(api.bodies('PUT /api/profiles/me/about')[0]).toMatchObject({
        display_name: null,
      }),
    );
    expect(await screen.findByTestId('W-PROFILE-05.name')).toHaveTextContent('ada');
  });

  test('a refused bio keeps the text and says why', async () => {
    fakeApi(
      cinemaRoutes('ada', {
        'PUT /api/profiles/me/about': failure(
          422,
          'validation',
          'This text links to a blocked site.',
        ),
      }),
    );
    renderApp('/u/ada', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.edit-cinema'));
    await userEvent.type(screen.getByTestId('W-PROFILE-05.edit.bio'), ' http://bad.example');
    await userEvent.click(screen.getByTestId('W-PROFILE-05.edit.save'));
    expect(await screen.findByRole('alert')).toHaveTextContent(/links to a blocked site/);
    expect(screen.getByTestId('W-PROFILE-05.edit.bio')).toHaveValue(
      'Film club organiser in Ankara. http://bad.example',
    );
  });

  test('Cancel with changes asks before leaving edit mode', async () => {
    fakeApi(cinemaRoutes('ada'));
    renderApp('/u/ada', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.edit-cinema'));
    await userEvent.type(screen.getByTestId('W-PROFILE-05.edit.name'), 'x');
    await userEvent.click(screen.getByTestId('W-PROFILE-05.edit.cancel'));
    expect(await screen.findByText('Leave without saving?')).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-PROFILE-05.leave-dialog.cancel'));
    expect(screen.getByTestId('W-PROFILE-05.edit')).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-PROFILE-05.edit.cancel'));
    await userEvent.click(screen.getByTestId('W-PROFILE-05.leave-dialog.confirm'));
    expect(screen.queryByTestId('W-PROFILE-05.edit')).not.toBeInTheDocument();
  });

  test('the favorites picker adds from the search, moves and saves the four in order', async () => {
    const api = fakeApi(
      cinemaRoutes(
        'ada',
        {
          'GET /api/films?q=Inter': json({
            films: [{ ...INTERSTELLAR, genres: [], original_title: 'Interstellar' }],
            has_more: false,
            page: 1,
          }),
          'PUT /api/profiles/me/favorites': empty(204),
        },
        { favorites: [INCEPTION] },
      ),
    );
    renderApp('/u/ada', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.edit-favorites'));
    const picker = await screen.findByTestId('W-PROFILE-03');
    await userEvent.type(within(picker).getByTestId('W-PROFILE-03.search'), 'Inter');
    await userEvent.click(await within(picker).findByTestId('W-PROFILE-03.result-157336'));
    expect(
      within(picker).getByRole('button', { name: 'Remove favorite: Interstellar' }),
    ).toBeInTheDocument();
    // The search is cleared after a pick.
    expect(within(picker).getByTestId('W-PROFILE-03.search')).toHaveValue('');
    await userEvent.click(within(picker).getByRole('button', { name: 'Move left: Interstellar' }));
    await userEvent.click(within(picker).getByTestId('W-PROFILE-03.save'));
    await waitFor(() =>
      expect(api.bodies('PUT /api/profiles/me/favorites')).toEqual([
        { films: [INTERSTELLAR.id, INCEPTION.id] },
      ]),
    );
  });

  test('when the four are full the picker asks which one to replace', async () => {
    fakeApi(
      cinemaRoutes(
        'ada',
        {
          'GET /api/films?q=Inter': json({
            films: [{ ...INTERSTELLAR, genres: [], original_title: 'Interstellar' }],
            has_more: false,
            page: 1,
          }),
        },
        {
          favorites: [1, 2, 3, 4].map((id) => ({ ...INCEPTION, id, title: `Film ${id}` })),
        },
      ),
    );
    renderApp('/u/ada', { as: ada() });
    await userEvent.click(await screen.findByTestId('W-PROFILE-05.edit-favorites'));
    const picker = await screen.findByTestId('W-PROFILE-03');
    await userEvent.type(within(picker).getByTestId('W-PROFILE-03.search'), 'Inter');
    await userEvent.click(await within(picker).findByTestId('W-PROFILE-03.result-157336'));
    expect(
      await within(picker).findByText('Your four are full. Pick a frame to swap for Interstellar.'),
    ).toBeInTheDocument();
    await userEvent.click(
      within(picker).getByRole('button', { name: 'Replace Film 2 with Interstellar' }),
    );
    expect(
      within(picker).getByRole('button', { name: 'Remove favorite: Interstellar' }),
    ).toBeInTheDocument();
    expect(within(picker).queryByRole('button', { name: 'Remove favorite: Film 2' })).toBeNull();
  });
});

describe('W-PROFILE-04 watched shelf', () => {
  test('a grid of watched films, each a link, with the way back to the cinema', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      'GET /api/profiles/deniz/shelves?page=1': json(watched()),
    });
    renderApp('/u/deniz/watched');
    const page = await screen.findByTestId('W-PROFILE-04');
    expect(within(page).getByRole('link', { name: /Deniz Aydın’s cinema/ })).toHaveAttribute(
      'href',
      '/u/deniz',
    );
    const links = await within(page).findAllByRole('link', { name: /Past Lives/ });
    expect(links[0]).toHaveAttribute('href', `/film/${PAST_LIVES.id}`);
  });

  test('the caption gives the shelf total (BG-PROF-03)', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      'GET /api/profiles/deniz/shelves?page=1': json({ ...watched(), has_more: true, total: 412 }),
    });
    renderApp('/u/deniz/watched');
    const page = await screen.findByTestId('W-PROFILE-04');
    expect(await within(page).findByText('412 films')).toBeInTheDocument();
  });

  test('a hidden shelf is the not-found page', async () => {
    fakeApi({
      ...cinemaRoutes('deniz'),
      'GET /api/profiles/deniz/shelves?page=1': failure(404, 'not_found'),
    });
    renderApp('/u/deniz/watched');
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });
});

describe('W-PROFILE-01/05 backend gaps contract (BG-PROF-01..04)', () => {
  test('the counts line shows films, reviews and lists and leaves out a hidden count', async () => {
    fakeApi(cinemaRoutes('deniz', {}, { film_count: 412, review_count: 1, list_count: null }));
    renderApp('/u/deniz', { as: ada() });
    const counts = await screen.findByTestId('W-PROFILE-01.counts');
    expect(counts).toHaveTextContent('412 films · 1 review');
    expect(counts).not.toHaveTextContent(/list/i);
  });

  test('without counts there is no counts line', async () => {
    fakeApi(cinemaRoutes('deniz'));
    renderApp('/u/deniz', { as: ada() });
    await screen.findByTestId('W-PROFILE-01.name');
    expect(screen.queryByTestId('W-PROFILE-01.counts')).not.toBeInTheDocument();
  });

  test('sections the lobby says are hidden are neither asked nor shown', async () => {
    const api = fakeApi(
      cinemaRoutes(
        'deniz',
        {},
        {
          sections: { diary: false, reviews: true, lists: false, watchlist: true, stats: false },
        },
      ),
    );
    renderApp('/u/deniz', { as: ada() });
    expect(await screen.findByTestId('W-PROFILE-01.watchlist')).toBeInTheDocument();
    expect(screen.queryByTestId('W-PROFILE-01.watched')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-PROFILE-01.lists')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-PROFILE-01.diary')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-PROFILE-01.year-in-film')).not.toBeInTheDocument();
    expect(api.count('GET /api/profiles/deniz/shelves?page=1')).toBe(0);
    expect(api.count('GET /api/profiles/deniz/lists?page=1')).toBe(0);
    expect(api.count('GET /api/profiles/deniz/diary?page=1')).toBe(0);
    expect(api.count(`GET /api/profiles/deniz/stats?year=${thisYear}`)).toBe(0);
  });

  test('a lobby with every section false (not known yet) still asks each section', async () => {
    const api = fakeApi(
      cinemaRoutes(
        'deniz',
        {},
        {
          sections: { diary: false, reviews: false, lists: false, watchlist: false, stats: false },
        },
      ),
    );
    renderApp('/u/deniz', { as: ada() });
    expect(await screen.findByTestId('W-PROFILE-01.watched')).toBeInTheDocument();
    expect(await screen.findByTestId('W-PROFILE-01.lists')).toBeInTheDocument();
    expect(api.count('GET /api/profiles/deniz/lists?page=1')).toBe(1);
  });

  test('a verified cinema names its account type next to the tick', async () => {
    fakeApi(cinemaRoutes('deniz', {}, { verified: true, account_type: 'film_club' }));
    renderApp('/u/deniz', { as: ada() });
    expect(await screen.findByTestId('W-PROFILE-01.account-type')).toHaveTextContent('Film club');
    expect(screen.getByRole('img', { name: 'Verified' })).toHaveAttribute(
      'title',
      'Verified film club. This account was verified by the Solaris team.',
    );
  });

  test('a tick without an account type has no type line', async () => {
    fakeApi(cinemaRoutes('deniz', {}, { verified: true }));
    renderApp('/u/deniz', { as: ada() });
    expect(await screen.findByTestId('W-PROFILE-01.verified')).toBeInTheDocument();
    expect(screen.queryByTestId('W-PROFILE-01.account-type')).not.toBeInTheDocument();
  });

  test('shelf kickers give the exact total; a total of 0 next to films is unknown', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1': json({
          films: [INTERSTELLAR],
          has_more: true,
          page: 1,
          total: 24,
        }),
        'GET /api/profiles/deniz/shelves?page=1': json({ ...watched(), total: 0 }),
      }),
    );
    renderApp('/u/deniz', { as: ada() });
    const watchlist = await screen.findByTestId('W-PROFILE-01.watchlist');
    expect(await within(watchlist).findByText('24 films · Newest first')).toBeInTheDocument();
    const shelf = await screen.findByTestId('W-PROFILE-01.watched');
    expect(await within(shelf).findByText('2 films')).toBeInTheDocument();
  });

  test('unreleased watchlist films carry "Coming soon" with their date', async () => {
    fakeApi(
      cinemaRoutes('deniz', {
        'GET /api/profiles/deniz/watchlist?page=1': json({
          films: [
            { ...INTERSTELLAR, release_date: '2099-12-12', turkish_date: true },
            { ...INCEPTION, release_date: '2099-12-19', turkish_date: false },
            { ...PAST_LIVES, release_date: '2023-06-02', turkish_date: true },
          ],
          has_more: false,
          page: 1,
          total: 3,
        }),
      }),
    );
    renderApp('/u/deniz', { as: ada() });
    const soon = await screen.findByTestId(`W-PROFILE-01.watchlist-${INTERSTELLAR.id}.soon`);
    expect(soon).toHaveTextContent('Coming soon');
    expect(soon).toHaveTextContent('12 Dec');
    expect(soon).not.toHaveTextContent('Worldwide date');
    expect(screen.getByTestId(`W-PROFILE-01.watchlist-${INCEPTION.id}.soon`)).toHaveTextContent(
      '19 Dec · Worldwide date',
    );
    expect(
      screen.queryByTestId(`W-PROFILE-01.watchlist-${PAST_LIVES.id}.soon`),
    ).not.toBeInTheDocument();
  });
});
