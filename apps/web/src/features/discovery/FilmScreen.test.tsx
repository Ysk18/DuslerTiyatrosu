import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../api/session.ts';
import { empty, failure, json, user } from '../../test/api.ts';
import { photo, photoIn, photoUrls } from '../../test/photo.ts';
import { renderApp } from '../../test/render.tsx';
import { discoveryApi, inception, review, reviews } from './testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const FILM = 'GET /api/films/27205?country=TR';
const REVIEWS = 'GET /api/films/27205/reviews';
const ALSO = 'GET /api/recommendations/films/27205/also-liked';
const STATE = 'GET /api/profiles/me/films/27205';

function film(routes: Parameters<typeof discoveryApi>[0] = {}) {
  return discoveryApi({
    [FILM]: json(inception()),
    [REVIEWS]: json(reviews()),
    [ALSO]: json({ films: [] }),
    [STATE]: json({ logged: false, on_watchlist: false, rating: null }),
    ...routes,
  });
}

describe('W-FILM-01 film page', () => {
  test('a guest sees the film, its facts, links to its people and the TMDB attribution', async () => {
    film();
    renderApp('/film/27205');

    expect(await screen.findByTestId('W-FILM-01.title')).toHaveTextContent('Inception');
    const facts = screen.getByTestId('W-FILM-01.facts');
    expect(facts).toHaveTextContent('2010');
    expect(facts).toHaveTextContent('2 h 28 min');
    expect(facts).toHaveTextContent('Action, Science Fiction');
    expect(screen.getByTestId('W-FILM-01.overview')).toHaveTextContent('dream-sharing');
    expect(screen.getByTestId('W-FILM-01.director.525')).toHaveAttribute('href', '/person/525');
    expect(screen.getByTestId('W-FILM-01.cast.6193')).toHaveAttribute('href', '/person/6193');
    expect(screen.getByTestId('W-FILM-01.attribution')).toHaveTextContent(
      'This product uses the TMDB API but is not endorsed or certified by TMDB.',
    );
  });

  test('Where to watch follows the account country and links to the region setting', async () => {
    const calls = film({
      'GET /api/films/27205?country=DE': json(inception()),
    });
    renderApp('/film/27205', { as: user({ country: 'DE' }) });

    const where = await screen.findByTestId('W-FILM-01.where-to-watch');
    expect(calls.count('GET /api/films/27205?country=DE')).toBe(1);
    expect(within(where).getByText('Germany')).toBeInTheDocument();
    expect(within(where).getByRole('link', { name: 'Change' })).toHaveAttribute(
      'href',
      '/settings/region',
    );
    const netflix = within(where).getByRole('link', { name: /Netflix/ });
    expect(netflix).toHaveAttribute('href', 'https://www.netflix.com/search?q=Inception');
    expect(netflix).toHaveAttribute('target', '_blank');
    expect(netflix).toHaveAttribute('rel', expect.stringContaining('noopener'));
  });

  test('a guest sees Turkey with "Log in to change"', async () => {
    film();
    renderApp('/film/27205');

    const where = await screen.findByTestId('W-FILM-01.where-to-watch');
    expect(within(where).getByText('Turkey')).toBeInTheDocument();
    expect(within(where).getByRole('link', { name: 'Log in to change' })).toHaveAttribute(
      'href',
      '/login?next=%2Ffilm%2F27205',
    );
  });

  // RR-029 (decided): the section stays with one quiet line, so the region stays visible and
  // can be changed from the film page.
  test('no platform in the country: one quiet line, with the country and Change', async () => {
    film({
      'GET /api/films/27205?country=DE': json(inception({}, { platforms: [] })),
    });
    renderApp('/film/27205', { as: user({ country: 'DE' }) });

    const where = await screen.findByTestId('W-FILM-01.where-to-watch');
    expect(within(where).getByTestId('W-FILM-01.not-streaming')).toHaveTextContent(
      'Not streaming in Germany right now.',
    );
    expect(within(where).getByRole('link', { name: 'Change' })).toHaveAttribute(
      'href',
      '/settings/region',
    );
    expect(within(where).queryByText('Stream')).not.toBeInTheDocument();
  });

  test('without details the basics show with a notice and Try again', async () => {
    const calls = film({ [FILM]: [json(inception({}, null)), json(inception())] });
    renderApp('/film/27205');

    expect(await screen.findByTestId('W-FILM-01.details-unavailable')).toBeInTheDocument();
    expect(screen.getByTestId('W-FILM-01.title')).toHaveTextContent('Inception');
    fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-FILM-01.overview')).toBeInTheDocument();
    expect(calls.count(FILM)).toBe(2);
  });

  test('a guest who presses Rate, Log, Watchlist or Add to list is asked to log in', async () => {
    film();
    renderApp('/film/27205');

    fireEvent.click(await screen.findByTestId('W-FILM-01.rate'));
    expect(await screen.findByRole('dialog', { name: 'Log in to rate' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    fireEvent.click(screen.getByTestId('W-FILM-01.log-film'));
    expect(await screen.findByRole('dialog', { name: 'Log in to log films' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    fireEvent.click(screen.getByTestId('W-FILM-01.watchlist'));
    expect(await screen.findByRole('dialog', { name: 'Log in to save films' })).toBeInTheDocument();
  });

  test("a member's Log and Add to list open the profile area's dialogs for this film", async () => {
    film({ 'GET /api/profiles/ada/lists?page=1': json({ lists: [], has_more: false, page: 1 }) });
    renderApp('/film/27205', { as: user() });

    fireEvent.click(await screen.findByTestId('W-FILM-01.log-film'));
    const log = await screen.findByTestId('W-DIARY-01');
    expect(log).toHaveTextContent('Inception');
    // The film came with the page: closing untouched asks nothing.
    fireEvent.click(within(log).getByRole('button', { name: 'Close' }));
    expect(screen.queryByRole('dialog', { name: 'Discard this log?' })).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-DIARY-01')).not.toBeInTheDocument();

    fireEvent.click(screen.getByTestId('W-FILM-01.add-to-list'));
    expect(await screen.findByTestId('W-LISTS-01')).toBeInTheDocument();
  });

  test("a member's Log → Add a review saves the log, then the review, and refreshes the page", async () => {
    const calls = film({
      'POST /api/diary': json({ id: 'entry-1' }, 201),
      'PUT /api/diary/entry-1/review': empty(204),
    });
    renderApp('/film/27205', { as: user() });

    fireEvent.click(await screen.findByTestId('W-FILM-01.log-film'));
    const log = await screen.findByTestId('W-DIARY-01');
    await waitFor(() => expect(calls.count(STATE)).toBeGreaterThan(0));
    fireEvent.click(within(log).getByTestId('W-DIARY-01.add-review'));

    const editor = await screen.findByTestId('W-DIARY-02');
    expect(calls.count('POST /api/diary')).toBe(1);
    expect(screen.queryByTestId('W-DIARY-01')).not.toBeInTheDocument();
    expect(editor).toHaveTextContent('Inception');
    const before = calls.count(STATE);
    fireEvent.change(within(editor).getByTestId('W-DIARY-02.text'), {
      target: { value: 'A loop.' },
    });
    fireEvent.click(within(editor).getByTestId('W-DIARY-02.spoiler'));
    fireEvent.click(within(editor).getByTestId('W-DIARY-02.save'));

    await waitFor(() =>
      expect(calls.bodies('PUT /api/diary/entry-1/review')).toEqual([
        { text: 'A loop.', spoiler: true },
      ]),
    );
    await waitFor(() => expect(screen.queryByTestId('W-DIARY-02')).not.toBeInTheDocument());
    await waitFor(() => expect(calls.count(STATE)).toBeGreaterThan(before));
  });

  test('a member adds the film to the watchlist and takes it off again', async () => {
    const calls = film({
      'PUT /api/watchlist/27205': empty(204),
      'DELETE /api/watchlist/27205': empty(204),
    });
    renderApp('/film/27205', { as: user() });

    const button = await screen.findByTestId('W-FILM-01.watchlist');
    await waitFor(() => expect(button).toHaveAttribute('aria-pressed', 'false'));
    fireEvent.click(button);
    await waitFor(() => expect(button).toHaveAttribute('aria-pressed', 'true'));
    expect(calls.count('PUT /api/watchlist/27205')).toBe(1);
    expect(await screen.findByText('Added to your watchlist.')).toBeInTheDocument();
    fireEvent.click(button);
    await waitFor(() => expect(button).toHaveAttribute('aria-pressed', 'false'));
    expect(calls.count('DELETE /api/watchlist/27205')).toBe(1);
  });

  test('a member rates the film inline', async () => {
    const calls = film({ 'PUT /api/ratings/27205': empty(204) });
    renderApp('/film/27205', { as: user() });

    fireEvent.click(await screen.findByTestId('W-FILM-01.rate'));
    const slider = await screen.findByRole('slider', { name: 'Your rating' });
    act(() => {
      slider.focus();
    });
    fireEvent.keyDown(slider, { key: '4', code: 'Digit4' });
    await waitFor(() => expect(calls.bodies('PUT /api/ratings/27205')).toEqual([{ stars: 4 }]));
    expect(screen.getByTestId('W-FILM-01.rate')).toHaveTextContent('4');
  });

  test('a logged film shows the logs card with the current rating', async () => {
    film({ [STATE]: json({ logged: true, on_watchlist: false, rating: 4.5 }) });
    renderApp('/film/27205', { as: user() });

    const logs = await screen.findByTestId('W-FILM-01.my-logs');
    expect(logs).toHaveTextContent('You watched this');
    expect(logs).toHaveTextContent('4.5');
    expect(within(logs).getByRole('link', { name: /your diary/i })).toHaveAttribute(
      'href',
      '/u/ada?tab=diary',
    );
  });

  test('reviews: average, a veiled spoiler, Report for others and Edit in your diary for mine', async () => {
    film({
      [REVIEWS]: json(
        reviews([
          review({ id: 'r-1', username: 'deniz' }),
          review({ id: 'r-2', username: 'cem', spoiler: true, text: 'The top keeps spinning.' }),
          review({ id: 'r-3', username: 'ada', text: 'My own words.' }),
        ]),
      ),
    });
    renderApp('/film/27205', { as: user() });

    const section = await screen.findByTestId('W-FILM-01.reviews');
    expect(await within(section).findByText(/devastating/)).toBeInTheDocument();
    expect(screen.getByTestId('W-FILM-01.average')).toHaveTextContent('4.3');
    expect(within(section).queryByText('The top keeps spinning.')).not.toBeInTheDocument();
    fireEvent.click(within(section).getByRole('button', { name: 'Spoiler: Inception. Show' }));
    expect(within(section).getByText('The top keeps spinning.')).toBeInTheDocument();
    expect(within(section).getByTestId('W-FILM-01.review.r-1.more')).toBeInTheDocument();
    expect(within(section).queryByTestId('W-FILM-01.review.r-3.more')).not.toBeInTheDocument();
    expect(within(section).getByRole('link', { name: 'Edit in your diary' })).toHaveAttribute(
      'href',
      '/u/ada?tab=diary',
    );
    expect(within(section).getByRole('link', { name: /@deniz/ })).toHaveAttribute(
      'href',
      '/u/deniz',
    );
  });

  test('a guest gets no Report menu on reviews', async () => {
    film({ [REVIEWS]: json(reviews([review({ id: 'r-1' })])) });
    renderApp('/film/27205');

    const section = await screen.findByTestId('W-FILM-01.reviews');
    await within(section).findByText(/devastating/);
    expect(within(section).queryByTestId('W-FILM-01.review.r-1.more')).not.toBeInTheDocument();
  });

  test('"People who liked this also liked" links each film', async () => {
    film({
      [ALSO]: json({
        films: [{ id: 157336, title: 'Interstellar', release_year: 2014, poster_path: null }],
      }),
    });
    renderApp('/film/27205');

    expect(await screen.findByTestId('W-FILM-01.also-liked')).toBeInTheDocument();
    expect(screen.getByTestId('W-FILM-01.also-liked.157336')).toHaveAttribute(
      'href',
      '/film/157336',
    );
  });

  test('a missing or hidden film shows Nothing here', async () => {
    film({ [FILM]: failure(404, 'not_found') });
    renderApp('/film/27205');

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('an address that is not a film id shows Nothing here without calling the API', async () => {
    const calls = film();
    renderApp('/film/past-lives');

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
    expect(calls.keys().some((key) => key.startsWith('GET /api/films/'))).toBe(false);
  });

  test('a failed load offers Try again', async () => {
    film({ [FILM]: [failure(500, 'internal'), json(inception())] });
    renderApp('/film/27205');

    fireEvent.click(await screen.findByRole('button', { name: 'Try again' }));
    expect(await screen.findByTestId('W-FILM-01.title')).toHaveTextContent('Inception');
  });

  test('a long title without spaces wraps instead of overflowing', async () => {
    const long = 'Supercalifragilisticexpialidociouslylongtitlewithnospaces';
    film({ [FILM]: json(inception({ title: long })) });
    renderApp('/film/27205', { width: 360, touch: true });

    const title = await screen.findByTestId('W-FILM-01.title');
    expect(title).toHaveTextContent(long);
    expect(title.className).toMatch(/overflow-wrap:anywhere|break-words/);
  });
});

describe('W-FILM-01 · backend gaps contract', () => {
  const state = (overrides = {}) =>
    json({
      logged: true,
      on_watchlist: false,
      rating: 4,
      viewings: 0,
      lists: [],
      ...overrides,
    });

  test('an upcoming film says when it releases in Turkey (BG-CAT-01)', async () => {
    film({
      [FILM]: json(inception({ upcoming: true, release_date: '2026-12-25', turkish_date: true })),
    });
    renderApp('/film/27205');

    expect(await screen.findByTestId('W-FILM-01.release')).toHaveTextContent(
      'Releases in Turkey on Fri 25 Dec 2026',
    );
  });

  test('a released film has no release banner', async () => {
    film({ [FILM]: json(inception({ upcoming: false, release_date: '2010-07-16' })) });
    renderApp('/film/27205');

    await screen.findByTestId('W-FILM-01.title');
    expect(screen.queryByTestId('W-FILM-01.release')).not.toBeInTheDocument();
  });

  test('Where to watch groups platforms by stream, rent and buy, with logos (BG-CAT-08)', async () => {
    film({
      [FILM]: json(
        inception(
          {},
          {
            platforms: [
              {
                key: 'mubi',
                name: 'MUBI',
                kinds: ['stream'],
                logo_path: '/mubi.png',
                search_url: 'https://mubi.com/search?q=Inception',
              },
              {
                key: 'apple_tv',
                name: 'Apple TV',
                kinds: ['rent', 'buy'],
                logo_path: null,
                search_url: 'https://tv.apple.com/search?q=Inception',
              },
            ],
          },
        ),
      ),
    });
    renderApp('/film/27205');

    const where = await screen.findByTestId('W-FILM-01.where-to-watch');
    expect(where).toHaveTextContent('Stream');
    expect(where).toHaveTextContent('Rent');
    expect(where).toHaveTextContent('Buy');
    expect(
      screen.getByTestId('W-FILM-01.platform.mubi').querySelector('img')?.getAttribute('src'),
    ).toContain('/mubi.png');
    expect(screen.getByTestId('W-FILM-01.platform.apple_tv.rent')).toHaveTextContent('AT');
    expect(screen.getByTestId('W-FILM-01.platform.apple_tv.buy')).toBeInTheDocument();
  });

  test('a platform opens only an https address, as on mobile', async () => {
    film({
      [FILM]: json(
        inception(
          {},
          {
            platforms: [
              {
                key: 'mubi',
                name: 'MUBI',
                kinds: ['stream'],
                logo_path: null,
                search_url: 'https://mubi.com/search?q=Inception',
              },
              {
                key: 'odd',
                name: 'Odd',
                kinds: ['stream'],
                logo_path: null,
                search_url: 'javascript:alert(1)',
              },
            ],
          },
        ),
      ),
    });
    renderApp('/film/27205');

    const mubi = await screen.findByTestId('W-FILM-01.platform.mubi');
    expect(mubi).toHaveAttribute('href', 'https://mubi.com/search?q=Inception');
    expect(screen.getByTestId('W-FILM-01.platform.odd')).not.toHaveAttribute('href');
  });

  test('the rating distribution draws bars next to the average; none without it (BG-PROF-17)', async () => {
    film({
      [REVIEWS]: json(
        reviews([review({ id: 'r-1' })], {
          rating_distribution: [
            { stars: 4, ratings: 3 },
            { stars: 5, ratings: 1 },
          ],
        }),
      ),
    });
    renderApp('/film/27205');

    expect(await screen.findByTestId('W-FILM-01.distribution')).toHaveAccessibleName(
      '4 stars: 3, 5 stars: 1',
    );
  });

  test('my logs say how often and when, and link to the last entry (BG-PROF-08)', async () => {
    film({
      [STATE]: state({ viewings: 2, last_watched: '2026-11-03', last_entry_id: 'e-9' }),
      'GET /api/diary/e-9': failure(500, 'internal'),
    });
    renderApp('/film/27205', { as: user() });

    expect(await screen.findByTestId('W-FILM-01.my-logs.headline')).toHaveTextContent(
      'You watched this 2 times, last on 3 Nov 2026',
    );
    expect(await screen.findByRole('link', { name: 'Open the last entry' })).toHaveAttribute(
      'href',
      '/u/ada?tab=diary&entry=e-9',
    );
  });

  test('without the viewings my logs keep "You watched this"', async () => {
    film({ [STATE]: state() });
    renderApp('/film/27205', { as: user() });

    expect(await screen.findByTestId('W-FILM-01.my-logs.headline')).toHaveTextContent(
      /^You watched this$/,
    );
    expect(screen.getByRole('link', { name: 'Open your diary' })).toBeInTheDocument();
  });

  test("a review's ⋯ menu can block its author by id (BG-PROF-18)", async () => {
    film({ [REVIEWS]: json(reviews([review({ id: 'r-1', username: 'deniz', verified: true })])) });
    renderApp('/film/27205', { as: user() });

    fireEvent.click(await screen.findByTestId('W-FILM-01.review.r-1.more'));
    expect(await screen.findByTestId('W-FILM-01.review.r-1.more.block')).toHaveTextContent(
      'Block @deniz',
    );
    expect(
      within(screen.getByTestId('W-FILM-01.review.r-1')).getByRole('img', { name: 'Verified' }),
    ).toBeInTheDocument();
  });

  // #431 (FR-07.4): the photo is read with the session, so a matches-only author's photo shows
  // for their match; without a version (none, or hidden from me) the initial stays.
  test("a review shows its author's photo, and the initial without a version", async () => {
    const calls = film({
      [REVIEWS]: json(
        reviews([
          review({ id: 'r-1', username: 'deniz', photo_version: 'v1' }),
          review({ id: 'r-2', username: 'selin', photo_version: null }),
        ]),
      ),
      'GET /api/profiles/deniz/photo?v=v1': photo,
    });
    photoUrls();
    renderApp('/film/27205', { as: user() });

    const card = await screen.findByTestId('W-FILM-01.review.r-1');
    await waitFor(() => expect(photoIn(card)).toHaveAttribute('src', 'blob:photo'));
    const [{ init }] = calls.calls('GET /api/profiles/deniz/photo?v=v1');
    expect(new Headers(init.headers).get('Authorization')).toMatch(/^Bearer /);

    const other = screen.getByTestId('W-FILM-01.review.r-2');
    expect(photoIn(other)).toBeNull();
    expect(other).toHaveTextContent('SE@selin');
  });

  test('a photo that cannot be read leaves the initial', async () => {
    const calls = film({
      [REVIEWS]: json(reviews([review({ id: 'r-1', username: 'deniz', photo_version: 'v1' })])),
      'GET /api/profiles/deniz/photo?v=v1': failure(404, 'not_found'),
    });
    photoUrls();
    renderApp('/film/27205', { as: user() });

    const card = await screen.findByTestId('W-FILM-01.review.r-1');
    await waitFor(() => expect(calls.count('GET /api/profiles/deniz/photo?v=v1')).toBe(1));
    expect(photoIn(card)).toBeNull();
    expect(card).toHaveTextContent('DE@deniz');
  });
});

describe('W-FILM-01 · the page follows what I do on it', () => {
  const logged = json({ logged: true, on_watchlist: false, rating: null, viewings: 1, lists: [] });

  test('my rating changes the Solaris rating without a reload (WDI-002)', async () => {
    film({
      'PUT /api/ratings/27205': empty(204),
      [REVIEWS]: [
        json(reviews([], { average_rating: 4, rating_count: 3 })),
        json(reviews([], { average_rating: 4.25, rating_count: 4 })),
      ],
    });
    renderApp('/film/27205', { as: user() });

    expect(await screen.findByTestId('W-FILM-01.average')).toHaveTextContent('3 ratings');
    fireEvent.click(screen.getByTestId('W-FILM-01.rate'));
    const slider = await screen.findByRole('slider', { name: 'Your rating' });
    fireEvent.keyDown(slider, { key: '5', code: 'Digit5' });
    await waitFor(() =>
      expect(screen.getByTestId('W-FILM-01.average')).toHaveTextContent('4 ratings'),
    );
  });

  test('clearing my rating keeps the keyboard on Clear (WDI-020)', async () => {
    film({
      [STATE]: json({ logged: true, on_watchlist: false, rating: 4 }),
      'DELETE /api/ratings/27205': empty(204),
    });
    renderApp('/film/27205', { as: user() });
    fireEvent.click(await screen.findByText('Rated 4'));
    const clear = await screen.findByRole('button', { name: 'Clear' });
    clear.focus();
    fireEvent.click(clear);
    expect(await screen.findByText('Rate')).toBeInTheDocument();
    expect(clear).toHaveFocus();
  });

  test('my new review joins the list without a reload, from the fresh first page (WDI-003)', async () => {
    film({
      'POST /api/diary': json({ id: 'entry-1' }, 201),
      'PUT /api/diary/entry-1/review': empty(204),
      [REVIEWS]: [
        json(reviews([review({ id: 'r-1', text: 'First.' })], { has_more: true })),
        // One review per author, the newest: my old one is gone from the server's list.
        json(
          reviews(
            [
              review({ id: 'mine', username: 'ada', text: 'A loop.' }),
              review({ id: 'r-1', text: 'First.' }),
            ],
            { has_more: true },
          ),
        ),
      ],
      'GET /api/films/27205/reviews?page=2': json(
        reviews([review({ id: 'old', username: 'ada', text: 'My old words.' })], { page: 2 }),
      ),
    });
    renderApp('/film/27205', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'More reviews' }));
    await screen.findByText('My old words.');
    await logWithReview();

    expect(await screen.findByTestId('W-FILM-01.review.mine')).toHaveTextContent('A loop.');
    expect(screen.queryByText('My old words.')).not.toBeInTheDocument();
    expect(screen.getAllByText('First.')).toHaveLength(1);
    expect(screen.getByRole('button', { name: 'More reviews' })).toBeInTheDocument();
  });

  test('a page asked for before the fresh first page is not added to it', async () => {
    let answer: () => void = () => {};
    const held = new Promise<Response>((resolve) => {
      answer = () =>
        resolve(
          Response.json(
            reviews([review({ id: 'old', username: 'ada', text: 'My old words.' })], { page: 2 }),
          ),
        );
    });
    film({
      'POST /api/diary': json({ id: 'entry-1' }, 201),
      'PUT /api/diary/entry-1/review': empty(204),
      [REVIEWS]: [
        json(reviews([review({ id: 'r-1', text: 'First.' })], { has_more: true })),
        json(
          reviews([review({ id: 'mine', username: 'ada', text: 'A loop.' })], { has_more: true }),
        ),
      ],
      'GET /api/films/27205/reviews?page=2': () => held,
    });
    renderApp('/film/27205', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'More reviews' }));
    await logWithReview();
    await screen.findByTestId('W-FILM-01.review.mine');
    await act(async () => {
      answer();
      await held;
      await new Promise((resolve) => setTimeout(resolve, 0));
    });
    expect(screen.queryByText('My old words.')).not.toBeInTheDocument();
  });

  async function logWithReview() {
    fireEvent.click(screen.getByTestId('W-FILM-01.log-film'));
    fireEvent.click(await screen.findByTestId('W-DIARY-01.add-review'));
    const editor = await screen.findByTestId('W-DIARY-02');
    fireEvent.change(within(editor).getByTestId('W-DIARY-02.text'), {
      target: { value: 'A loop.' },
    });
    fireEvent.click(within(editor).getByTestId('W-DIARY-02.save'));
  }

  const ahead = (released: boolean) => ({
    ...inception({ upcoming: true, release_date: '2027-12-25', turkish_date: true }),
    upcoming: { release_date: '2027-12-25', turkish_date: true, released },
  });

  test('an unreleased film offers only Watchlist and Add to list (WDI-029)', async () => {
    film({ [FILM]: json(ahead(false)) });
    renderApp('/film/27205', { as: user() });
    expect(await screen.findByTestId('W-FILM-01.watchlist')).toBeInTheDocument();
    expect(screen.getByTestId('W-FILM-01.add-to-list')).toBeInTheDocument();
    expect(screen.queryByTestId('W-FILM-01.log-film')).not.toBeInTheDocument();
    expect(screen.queryByTestId('W-FILM-01.rate')).not.toBeInTheDocument();
  });

  // The server takes both as soon as the film is out in any country (`check_released`).
  test('a film out abroad but not yet in Turkey can be logged and rated', async () => {
    film({ [FILM]: json(ahead(true)) });
    renderApp('/film/27205', { as: user() });
    expect(await screen.findByTestId('W-FILM-01.log-film')).toBeInTheDocument();
    expect(screen.getByTestId('W-FILM-01.rate')).toBeInTheDocument();
    expect(screen.getByTestId('W-FILM-01.release')).toHaveTextContent('Releases in Turkey on');
  });

  test('my last entry is a row with its date and the rating of that time (WDI-030)', async () => {
    film({
      [STATE]: json({
        logged: true,
        on_watchlist: false,
        rating: 4,
        viewings: 2,
        last_watched: '2026-11-03',
        last_entry_id: 'e-9',
        lists: [],
      }),
      'GET /api/diary/e-9': json({
        owner_id: 'u-ada',
        username: 'ada',
        entry: {
          id: 'e-9',
          film: { id: 27205, title: 'Inception', release_year: 2010, poster_path: null },
          rating: 4.5,
          rewatch: true,
          watched_on: '2026-11-03',
          review: null,
        },
      }),
    });
    renderApp('/film/27205', { as: user() });

    const row = await screen.findByRole('link', { name: /^Tue 3 Nov 2026 ?4\.5 stars$/ });
    expect(row).toHaveAttribute('href', '/u/ada?tab=diary&entry=e-9');
    expect(screen.getByRole('link', { name: 'Open your diary' })).toHaveAttribute(
      'href',
      '/u/ada?tab=diary',
    );
  });

  test('the count stands beside "Newest first" once every review is here (WDI-031)', async () => {
    film({ [REVIEWS]: json(reviews([review({ id: 'r-1' })])) });
    renderApp('/film/27205');
    expect(await screen.findByText('Newest first · 1')).toBeInTheDocument();
  });

  test('the directors open the cast (WDI-031)', async () => {
    film({ [STATE]: logged });
    renderApp('/film/27205');
    const cast = await screen.findByTestId('W-FILM-01.cast');
    const people = within(cast).getAllByRole('link');
    expect(people[0]).toHaveTextContent('Christopher NolanDirector');
    expect(people[1]).toHaveTextContent('Leonardo DiCaprio');
    // The director's photo comes from the details, as the cast's do.
    expect(people[0].querySelector('img')?.getAttribute('src')).toContain('/nolan.jpg');
  });

  test('blocking an author from a review says so as a success (WID-013)', async () => {
    film({
      [REVIEWS]: json(reviews([review({ id: 'r-1' })])),
      'PUT /api/users/me/blocks/u-deniz': empty(204),
    });
    renderApp('/film/27205', { as: user() });
    fireEvent.click(await screen.findByTestId('W-FILM-01.review.r-1.more'));
    fireEvent.click(await screen.findByTestId('W-FILM-01.review.r-1.more.block'));
    fireEvent.click(await screen.findByTestId('W-SAFETY-02.block'));
    await waitFor(() => expect(screen.queryByTestId('W-FILM-01.review.r-1')).toBeNull());
    const toast = await screen.findByText(/@deniz/);
    expect(toast.closest('[role="status"]')!.querySelector('.text-success-text')).not.toBeNull();
  });
});
