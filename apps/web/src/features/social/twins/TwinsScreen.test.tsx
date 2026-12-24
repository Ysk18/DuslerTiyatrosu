import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { empty, failure, json, user } from '../../../test/api.ts';
import { photo, photoIn, photoUrls } from '../../../test/photo.ts';
import { renderApp } from '../../../test/render.tsx';
import {
  CLUB,
  DENIZ,
  MERT,
  SELIN,
  forYou,
  hoursAgo,
  matches,
  requests,
  socialApi,
  twinCard,
  twinDetail,
  twinList,
  userCard,
} from '../testing.ts';

afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

const TWINS = 'GET /api/matches/twins';

/** The twin cards: each twin's name link sits in its card. */
const cards = async () =>
  (await screen.findAllByTestId('W-TWINS-02.twin')).map((twin) => twin.closest('li')!);
const REQUESTS = 'GET /api/matches/requests';
const MATCHES = 'GET /api/matches';

const lists = {
  [TWINS]: json(twinList()),
  [REQUESTS]: json(requests()),
  [MATCHES]: json(matches()),
};

describe('W-TWINS-02 film twins', () => {
  test('a guest is sent to Log in and comes back to the twins', async () => {
    socialApi(lists);
    const router = renderApp('/twins');
    await waitFor(() => expect(router.state.location.pathname).toBe('/login'));
    expect(router.state.location.search).toBe('?next=%2Ftwins');
  });

  test('the twins tab: names open the cinema, posters open the film, the badge reads the match', async () => {
    socialApi(lists);
    renderApp('/twins', { as: user() });

    const twins = await cards();
    expect(twins).toHaveLength(3);
    // RR-053: the subtitle does not promise 20 when fewer are shown.
    expect(screen.getByText('Your closest matches by taste. Updated daily.')).toBeInTheDocument();
    const first = twins[0];
    expect(within(first).getByRole('link', { name: "deniz's cinema" })).toHaveAttribute(
      'href',
      '/u/deniz',
    );
    expect(within(first).getByTestId('W-TWINS-02.twin')).toHaveAttribute('href', `/twins/${DENIZ}`);
    expect(within(first).getByRole('img', { name: '87 percent match' })).toBeInTheDocument();
    expect(within(first).getByRole('link', { name: /Past Lives/ })).toHaveAttribute(
      'href',
      '/film/666277',
    );
    expect(within(first).getByText('4 shared favorites')).toBeInTheDocument();
    // The Requests tab counts the requests waiting for an answer.
    expect(screen.getByTestId('W-TWINS-02.tab.requests')).toHaveTextContent('Requests1');
    // The matched twin's Message opens the conversation route; the one who asked has Accept.
    expect(within(twins[1]).getByTestId('C-RELATION-BUTTON.message')).toHaveAttribute(
      'href',
      `/twins/${CLUB}/message`,
    );
    expect(within(twins[2]).getByTestId('C-RELATION-BUTTON.accept')).toBeInTheDocument();
  });

  test('sending a request, then withdrawing it after the confirmation', async () => {
    const api = socialApi({
      ...lists,
      'POST /api/matches/requests': json({ outcome: 'requested' }),
      [`DELETE /api/matches/requests/${DENIZ}`]: empty(204),
    });
    renderApp('/twins', { as: user() });

    const first = (await cards())[0];
    fireEvent.click(within(first).getByTestId('C-RELATION-BUTTON.send'));
    const withdraw = await within(first).findByTestId('C-RELATION-BUTTON.withdraw');
    expect(api.bodies('POST /api/matches/requests')).toEqual([{ user_id: DENIZ }]);
    expect(within(first).getByText('Request sent')).toBeInTheDocument();

    fireEvent.click(withdraw);
    const confirmation = await screen.findByTestId('W-TWINS-02.withdraw-confirmation');
    expect(within(confirmation).getByText('Withdraw your request?')).toBeInTheDocument();
    expect(
      within(confirmation).getByText("deniz won't be told. You can send a new request any time."),
    ).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('W-TWINS-02.withdraw-confirmation.confirm'));
    expect(await within(first).findByTestId('C-RELATION-BUTTON.send')).toBeInTheDocument();
    expect(api.count(`DELETE /api/matches/requests/${DENIZ}`)).toBe(1);
  });

  test('Keep request closes the confirmation and changes nothing', async () => {
    const api = socialApi({
      ...lists,
      [TWINS]: json(twinList([twinCard({ relation: 'request_sent' })])),
    });
    renderApp('/twins', { as: user() });

    fireEvent.click(await screen.findByTestId('C-RELATION-BUTTON.withdraw'));
    fireEvent.click(await screen.findByTestId('W-TWINS-02.withdraw-confirmation.keep'));
    await waitFor(() =>
      expect(screen.queryByTestId('W-TWINS-02.withdraw-confirmation')).not.toBeInTheDocument(),
    );
    expect(api.count(`DELETE /api/matches/requests/${DENIZ}`)).toBe(0);
  });

  // #431 (FR-07.4): a user without a version (no photo, or hidden from me) keeps the initial.
  test('twins, requests, matches and the matched moment show the photos, else the initial', async () => {
    const withPhoto = (username: string, id: string, version: string | null) =>
      userCard(id, username, false, { photo_version: version });
    const api = socialApi({
      [TWINS]: json(
        twinList([
          twinCard({ user: withPhoto('deniz', DENIZ, 'v1') }),
          twinCard({ user: withPhoto('selin', SELIN, null), match_percent: 70 }),
        ]),
      ),
      [REQUESTS]: json(
        requests({ received: [{ user: withPhoto('mert', MERT, 'v2'), sent_at: hoursAgo(2) }] }),
      ),
      [MATCHES]: json({
        matches: [{ user: withPhoto('kadikoyfilmclub', CLUB, 'v3'), matched_at: hoursAgo(30) }],
      }),
      'GET /api/profiles/deniz/photo?v=v1': photo,
      'GET /api/profiles/mert/photo?v=v2': photo,
      'GET /api/profiles/kadikoyfilmclub/photo?v=v3': photo,
      'POST /api/matches/requests': json({ outcome: 'matched' }),
    });
    photoUrls();
    renderApp('/twins', { as: user() });

    const twins = await cards();
    await waitFor(() => expect(photoIn(twins[0])).toHaveAttribute('src', 'blob:photo'));
    expect(photoIn(twins[1])).toBeNull();

    fireEvent.click(within(twins[0]).getByTestId('C-RELATION-BUTTON.send'));
    const moment = await screen.findByTestId('W-TWINS-02.matched');
    await waitFor(() => expect(photoIn(moment)).toHaveAttribute('src', 'blob:photo'));
    fireEvent.keyDown(moment, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByTestId('W-TWINS-02.matched')).not.toBeInTheDocument());

    fireEvent.click(screen.getByTestId('W-TWINS-02.tab.requests'));
    await waitFor(() => expect(api.count('GET /api/profiles/mert/photo?v=v2')).toBe(1));
    fireEvent.click(screen.getByTestId('W-TWINS-02.tab.matches'));
    await waitFor(() => expect(api.count('GET /api/profiles/kadikoyfilmclub/photo?v=v3')).toBe(1));
    expect(document.querySelector('img[src="blob:photo"]')).not.toBeNull();
  });

  test('a request that matches at once shows the matched moment', async () => {
    socialApi({ ...lists, 'POST /api/matches/requests': json({ outcome: 'matched' }) });
    renderApp('/twins', { as: user() });

    fireEvent.click((await screen.findAllByTestId('C-RELATION-BUTTON.send'))[0]);
    const moment = await screen.findByTestId('W-TWINS-02.matched');
    expect(within(moment).getByText("You're matched with deniz")).toBeInTheDocument();
    expect(within(moment).getByText('Double feature')).toBeInTheDocument();
    expect(within(moment).getByTestId('W-TWINS-02.matched.message')).toHaveAttribute(
      'href',
      `/twins/${DENIZ}/message`,
    );
    expect(within(moment).getByTestId('W-TWINS-02.matched.visit')).toHaveAttribute(
      'href',
      '/u/deniz',
    );
  });

  test('too few ratings: the quick rate grid rates a popular film', async () => {
    const api = socialApi({
      ...lists,
      [TWINS]: [
        json({ status: 'too_few_ratings', ratings_needed: 7, twins: [] }),
        json({ status: 'too_few_ratings', ratings_needed: 6, twins: [] }),
      ],
      'GET /api/recommendations/for-you': json(forYou(3)),
      'PUT /api/ratings/496243': empty(204),
    });
    renderApp('/twins', { as: user() });

    const gate = await screen.findByTestId('W-TWINS-02.not-enough-ratings');
    // RR-053: no "closest matches" subtitle above the gate.
    expect(screen.queryByText(/closest matches by taste/)).toBeNull();
    expect(within(gate).getByText('Rate 7 more films to find your film twins')).toBeInTheDocument();
    expect(within(gate).getByText('3 / 10 rated')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: /Parasite/ })).toHaveAttribute('href', '/film/496243');

    fireEvent.click(screen.getByTestId('W-TWINS-02.rate.496243'));
    const bar = await screen.findByTestId('W-TWINS-02.quick-rate');
    expect(within(bar).getByText('Rate Parasite')).toBeInTheDocument();
    fireEvent.keyDown(within(bar).getByRole('slider'), { key: '4' });
    await waitFor(() => expect(api.bodies('PUT /api/ratings/496243')).toEqual([{ stars: 4 }]));
    expect(
      await screen.findByText('Rate 6 more films to find your film twins'),
    ).toBeInTheDocument();
  });

  test('a failed load says so and Try again loads again', async () => {
    const api = socialApi({
      ...lists,
      [TWINS]: [failure(500, 'internal'), json(twinList())],
    });
    renderApp('/twins', { as: user() });

    fireEvent.click(await screen.findByRole('button', { name: 'Try again' }));
    expect(await screen.findAllByTestId('W-TWINS-02.twin')).toHaveLength(3);
    expect(api.count(TWINS)).toBe(2);
  });

  test('a long username stays inside its card', async () => {
    const long = 'a'.repeat(44);
    socialApi({
      ...lists,
      [TWINS]: json(twinList([twinCard({ user: userCard(DENIZ, long) })])),
    });
    renderApp('/twins', { as: user(), width: 360 });

    const name = await screen.findByText(long);
    expect(name.className).toMatch(/truncate|overflow-wrap|break/);
  });
});

describe('W-TWINS-02 requests and matches', () => {
  test('received requests: Decline asks first, then declines', async () => {
    const api = socialApi({
      ...lists,
      [`POST /api/matches/requests/${MERT}/decline`]: empty(204),
      'GET /api/notifications?page=1&unread=true': json({
        items: [],
        page: 1,
        has_more: false,
        unread: 0,
      }),
    });
    renderApp('/twins?tab=requests', { as: user() });

    const received = await screen.findByTestId('W-TWINS-02.received');
    expect(within(received).getByRole('link', { name: /mert/ })).toHaveAttribute('href', '/u/mert');
    expect(within(received).getByText('Sent you a request · 2 h ago')).toBeInTheDocument();
    // The twin list knows mert's match.
    expect(within(received).getByRole('img', { name: '79 percent match' })).toBeInTheDocument();

    fireEvent.click(within(received).getByTestId('C-RELATION-BUTTON.decline'));
    const confirmation = await screen.findByTestId('W-TWINS-02.decline-confirmation');
    expect(within(confirmation).getByText("Decline mert's request?")).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('W-TWINS-02.decline-confirmation.confirm'));
    await waitFor(() => expect(api.count(`POST /api/matches/requests/${MERT}/decline`)).toBe(1));
    await waitFor(() =>
      expect(within(received).queryByRole('link', { name: /mert/ })).not.toBeInTheDocument(),
    );
  });

  test('Accept matches and marks the request notice read (UI-157)', async () => {
    const api = socialApi({
      ...lists,
      [`POST /api/matches/requests/${MERT}/approve`]: empty(204),
      'GET /api/notifications?page=1&unread=true': json({
        items: [
          {
            id: 'n-1',
            kind: 'match_requested',
            text: 'Match request from mert',
            actor: { id: MERT, username: 'mert', verified: false },
            target_kind: 'user',
            target_id: MERT,
            room: null,
            count: 1,
            read: false,
            time: new Date().toISOString(),
          },
        ],
        page: 1,
        has_more: false,
        unread: 1,
      }),
      'POST /api/notifications/n-1/read': empty(204),
    });
    renderApp('/twins?tab=requests', { as: user() });

    const received = await screen.findByTestId('W-TWINS-02.received');
    fireEvent.click(within(received).getByTestId('C-RELATION-BUTTON.accept'));
    expect(await screen.findByTestId('W-TWINS-02.matched')).toHaveTextContent(
      "You're matched with mert",
    );
    await waitFor(() => expect(api.count('POST /api/notifications/n-1/read')).toBe(1));
  });

  test('after Decline the focus is on the next request, then on the tab (WDI-019)', async () => {
    const received = [MERT, DENIZ].map((id) => ({
      user: userCard(id, id === MERT ? 'mert' : 'deniz'),
      sent_at: new Date().toISOString(),
    }));
    socialApi({
      ...lists,
      [REQUESTS]: json(requests({ received, sent: [] })),
      [`POST /api/matches/requests/${MERT}/decline`]: empty(204),
      [`POST /api/matches/requests/${DENIZ}/decline`]: empty(204),
      'GET /api/notifications?page=1&unread=true': json({
        items: [],
        page: 1,
        has_more: false,
        unread: 0,
      }),
    });
    renderApp('/twins?tab=requests', { as: user() });

    const decline = async (name: string) => {
      const button = await screen.findByRole('button', {
        name: `Decline match request from ${name}`,
      });
      act(() => button.focus());
      fireEvent.click(button);
      fireEvent.click(await screen.findByTestId('W-TWINS-02.decline-confirmation.confirm'));
    };
    await decline('mert');
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Accept match request from deniz' })).toHaveFocus(),
    );
    await decline('deniz');
    await waitFor(() => expect(screen.getByTestId('W-TWINS-02.tab.requests')).toHaveFocus());
  });

  test('after Accept and closing the matched moment the focus is on the next request (WDI-019)', async () => {
    const received = [MERT, DENIZ].map((id) => ({
      user: userCard(id, id === MERT ? 'mert' : 'deniz'),
      sent_at: new Date().toISOString(),
    }));
    socialApi({
      ...lists,
      [REQUESTS]: json(requests({ received })),
      [`POST /api/matches/requests/${MERT}/approve`]: empty(204),
      'GET /api/notifications?page=1&unread=true': json({
        items: [],
        page: 1,
        has_more: false,
        unread: 0,
      }),
    });
    renderApp('/twins?tab=requests', { as: user() });

    const accept = await screen.findByRole('button', { name: 'Accept match request from mert' });
    act(() => accept.focus());
    fireEvent.click(accept);
    const matched = await screen.findByTestId('W-TWINS-02.matched');
    // The dialog listens for Escape from an effect that also moves the focus in: wait for the
    // focus, or under load the key comes before the listener and nothing closes.
    await waitFor(() => expect(matched).toContainElement(document.activeElement as HTMLElement));
    fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Accept match request from deniz' })).toHaveFocus(),
    );
  });

  test('on a phone a request shows the match, the word Accept and × (WDI-022)', async () => {
    socialApi(lists);
    renderApp('/twins?tab=requests', { as: user(), width: 390 });

    const received = await screen.findByTestId('W-TWINS-02.received');
    expect(within(received).getByRole('img', { name: '79 percent match' })).toBeInTheDocument();
    expect(within(received).getByTestId('C-RELATION-BUTTON.accept')).toHaveTextContent('Accept');
    expect(within(received).getByTestId('C-RELATION-BUTTON.decline')).toHaveAccessibleName(
      'Decline match request from mert',
    );
    fireEvent.click(screen.getByTestId('W-TWINS-02.tab.twins'));
    const card = await screen.findByTestId(`W-TWINS-02.card.${MERT}`);
    expect(within(card).getByTestId('C-RELATION-BUTTON.accept')).toHaveTextContent('Accept');
  });

  test('what failed offline loads again when the connection is back (WPR-051)', async () => {
    socialApi({ ...lists, [TWINS]: [failure(500, 'internal'), json(twinList())] });
    renderApp('/twins', { as: user() });

    await screen.findByRole('button', { name: 'Try again' });
    fireEvent(window, new Event('online'));
    expect((await cards()).length).toBe(3);
  });

  test('sent requests show Request sent with Withdraw', async () => {
    socialApi(lists);
    renderApp('/twins?tab=requests', { as: user() });

    const sent = await screen.findByTestId('W-TWINS-02.sent');
    expect(within(sent).getByRole('link', { name: /selin/ })).toHaveAttribute('href', '/u/selin');
    expect(within(sent).getByTestId('C-RELATION-BUTTON.withdraw')).toBeInTheDocument();
    expect(within(sent).getByText('Sent 3 days ago', { exact: false })).toBeTruthy();
  });

  test('no requests', async () => {
    socialApi({ ...lists, [REQUESTS]: json(requests({ received: [], sent: [] })) });
    renderApp('/twins?tab=requests', { as: user() });

    const empty = await screen.findByTestId('W-TWINS-02.no-requests');
    expect(
      within(empty).getByText('When someone sends you a match request, it shows up here.'),
    ).toBeInTheDocument();
  });

  test('matches: each match opens the cinema and Message opens the conversation', async () => {
    socialApi(lists);
    renderApp('/twins?tab=matches', { as: user() });

    const row = await screen.findByTestId(`W-TWINS-02.match.${CLUB}`);
    expect(within(row).getAllByRole('link', { name: /kadikoyfilmclub/ })[0]).toHaveAttribute(
      'href',
      '/u/kadikoyfilmclub',
    );
    expect(within(row).getByRole('img', { name: 'Verified' })).toBeInTheDocument();
    expect(within(row).getByTestId('C-RELATION-BUTTON.message')).toHaveAttribute(
      'href',
      `/twins/${CLUB}/message`,
    );
  });
});

describe('W-TWINS-01 twin detail', () => {
  test('the detail panel: ring, Visit cinema, shared favorites and films to save', async () => {
    const api = socialApi({
      ...lists,
      [`GET /api/matches/twins/${DENIZ}`]: json(twinDetail()),
      'GET /api/profiles/me/films/1001': json({ logged: false, on_watchlist: false, rating: null }),
      'GET /api/profiles/me/films/1002': json({ logged: false, on_watchlist: true, rating: null }),
      'PUT /api/watchlist/1001': empty(204),
    });
    renderApp(`/twins/${DENIZ}`, { as: user() });

    const panel = await screen.findByTestId('W-TWINS-01');
    expect(within(panel).getByRole('img', { name: '87 percent match' })).toBeInTheDocument();
    expect(within(panel).getByTestId('W-TWINS-01.visit')).toHaveAttribute('href', '/u/deniz');
    expect(within(panel).getByRole('link', { name: /Past Lives/ })).toHaveAttribute(
      'href',
      '/film/666277',
    );
    expect(within(panel).getByRole('link', { name: /Cure/ })).toHaveAttribute('href', '/film/1001');
    const save = await within(panel).findByRole('button', { name: 'Add Cure to your watchlist' });
    expect(
      await within(panel).findByRole('button', { name: 'Remove Close-Up from your watchlist' }),
    ).toHaveAttribute('aria-pressed', 'true');
    fireEvent.click(save);
    await waitFor(() => expect(api.count('PUT /api/watchlist/1001')).toBe(1));
    expect(
      await within(panel).findByRole('button', { name: 'Remove Cure from your watchlist' }),
    ).toHaveAttribute('aria-pressed', 'true');
  });

  test.each([1440, 390])('the tick is beside the name at %i px (WDI-023)', async (width) => {
    const verified = twinDetail({ user: userCard(DENIZ, 'deniz', true) });
    socialApi({ ...lists, [`GET /api/matches/twins/${DENIZ}`]: json(verified) });
    renderApp(`/twins/${DENIZ}`, { as: user(), width });

    const detail = await screen.findByTestId('W-TWINS-01');
    const name = await within(detail).findByRole('heading', { name: /deniz/ });
    expect(within(name).getByRole('img', { name: 'Verified' })).toBeInTheDocument();
    expect(within(detail).getAllByRole('img', { name: 'Verified' })).toHaveLength(1);
  });

  test('a twin whose diary is private shows no films', async () => {
    socialApi({
      ...lists,
      [`GET /api/matches/twins/${DENIZ}`]: json(
        twinDetail({ films_hidden: true, shared_favorites: [], loved_unseen: [] }),
      ),
    });
    renderApp(`/twins/${DENIZ}`, { as: user() });

    const panel = await screen.findByTestId('W-TWINS-01');
    expect(within(panel).getByText('deniz keeps their films private.')).toBeInTheDocument();
    expect(within(panel).queryByRole('link', { name: /Past Lives/ })).not.toBeInTheDocument();
  });

  test('someone who is not a twin (or hidden) is no longer available', async () => {
    socialApi({ ...lists, [`GET /api/matches/twins/${SELIN}`]: failure(404, 'not_found') });
    renderApp(`/twins/${SELIN}`, { as: user() });

    const panel = await screen.findByTestId('W-TWINS-01');
    expect(within(panel).getByText('Nothing here')).toBeInTheDocument();
  });

  // RR-051: with the panel open from 1280 px the list keeps its two columns.
  test('with a twin open at 1440 px the list keeps two columns', async () => {
    socialApi({ ...lists, [`GET /api/matches/twins/${DENIZ}`]: json(twinDetail()) });
    renderApp(`/twins/${DENIZ}`, { as: user(), width: 1440 });

    await screen.findByTestId('W-TWINS-01');
    const grid = (await cards())[0].closest('ul')!;
    expect(grid).toHaveClass('tablet:grid-cols-2');
    expect(grid.className).not.toMatch(/laptop:grid-cols-1/);
  });

  // RR-052: the tablet detail page has one way back (the back link) and two equal actions.
  test('on a tablet the detail page has one way back and two equal actions', async () => {
    socialApi({ ...lists, [`GET /api/matches/twins/${DENIZ}`]: json(twinDetail()) });
    renderApp(`/twins/${DENIZ}`, { as: user(), width: 820, touch: true });

    const detail = await screen.findByTestId('W-TWINS-01');
    expect(screen.getByRole('link', { name: 'Film twins' })).toBeInTheDocument();
    expect(within(detail).queryByRole('button', { name: 'Close' })).toBeNull();
    const actions = within(detail).getByTestId('W-TWINS-01.actions');
    expect(actions).toHaveClass('grid-cols-2');
    expect(within(actions).getByTestId('C-RELATION-BUTTON.send')).toHaveClass('w-full');
  });

  test('on a phone the detail is a sheet over the list that closes back to it', async () => {
    socialApi({ ...lists, [`GET /api/matches/twins/${DENIZ}`]: json(twinDetail()) });
    const router = renderApp(`/twins/${DENIZ}`, { as: user(), width: 360 });

    const sheet = await screen.findByRole('dialog', { name: 'deniz' });
    expect(within(sheet).getByTestId('W-TWINS-01')).toBeInTheDocument();
    fireEvent.click(within(sheet).getByRole('button', { name: 'Close' }));
    await waitFor(() => expect(router.state.location.pathname).toBe('/twins'));
  });
});

/** The tooltip of a blue tick: what the account was verified as (W-VERIFIED-04). */
const tickTip = (within_: HTMLElement) =>
  within(within_).getByRole('img', { name: 'Verified' }).getAttribute('title');

describe('names, account types and percents from the backend gaps contract', () => {
  test('twin cards: the display name over @username, the tick names the account type (BG-SOC-02)', async () => {
    socialApi({
      ...lists,
      [TWINS]: json(
        twinList([
          twinCard({ user: userCard(DENIZ, 'deniz', false, { display_name: 'Deniz Aydın' }) }),
          twinCard({
            user: userCard(CLUB, 'kadikoyfilmclub', true, {
              display_name: 'Kadıköy Film Club',
              account_type: 'film_club',
            }),
            match_percent: 81,
          }),
          twinCard({ user: userCard(MERT, 'mert', true), match_percent: 79 }),
        ]),
      ),
    });
    renderApp('/twins', { as: user() });

    const [deniz, club, mert] = await cards();
    expect(within(deniz).getByTestId('W-TWINS-02.twin')).toHaveTextContent('Deniz Aydın@deniz');
    expect(within(club).getByTestId('W-TWINS-02.twin')).toHaveTextContent(
      'Kadıköy Film Club@kadikoyfilmclub',
    );
    expect(tickTip(club)).toBe(
      'Verified film club. This account was verified by the Solaris team.',
    );
    // Without a display name the username is the name; a tick without a type says what it means.
    expect(within(mert).getByTestId('W-TWINS-02.twin')).toHaveTextContent('mert@mert');
    expect(tickTip(mert)).toBe('Verified account. This account was verified by the Solaris team.');
    // The acceptance tests find the tick of a twin by its id (FR-03.4).
    expect(within(club).getByTestId('W-TWINS-02.verified')).toContainElement(
      within(club).getByRole('img', { name: 'Verified' }),
    );
    expect(within(deniz).queryByTestId('W-TWINS-02.verified')).not.toBeInTheDocument();
  });

  test('requests and matches: the display name, @username and the pair percent (BG-SOC-02, BG-SOC-04)', async () => {
    socialApi({
      ...lists,
      [REQUESTS]: json(
        requests({
          received: [
            {
              user: userCard(MERT, 'mert', false, { display_name: 'Mert Kaya' }),
              sent_at: new Date(Date.now() - 2 * 3_600_000).toISOString(),
              match_percent: 64,
            },
          ],
          // Not on the twin list (beyond the top 20): the request carries the percent.
          sent: [
            {
              user: userCard(SELIN, 'selin'),
              sent_at: new Date(Date.now() - 72 * 3_600_000).toISOString(),
              match_percent: 84,
            },
          ],
        }),
      ),
      [MATCHES]: json({
        matches: [
          {
            user: userCard(CLUB, 'kadikoyfilmclub', true, {
              display_name: 'Kadıköy Film Club',
              account_type: 'critic',
            }),
            matched_at: new Date().toISOString(),
            match_percent: 72,
          },
        ],
      }),
    });
    renderApp('/twins?tab=requests', { as: user() });

    const received = await screen.findByTestId('W-TWINS-02.received');
    expect(within(received).getByText('Mert Kaya')).toBeInTheDocument();
    expect(within(received).getByText('@mert · Sent you a request · 2 h ago')).toBeInTheDocument();
    // The request's own percent, not the twin list's 79.
    expect(within(received).getByRole('img', { name: '64 percent match' })).toBeInTheDocument();
    const sent = screen.getByTestId('W-TWINS-02.sent');
    expect(within(sent).getByRole('img', { name: '84 percent match' })).toBeInTheDocument();

    fireEvent.click(screen.getByTestId('W-TWINS-02.tab.matches'));
    const row = await screen.findByTestId(`W-TWINS-02.match.${CLUB}`);
    expect(within(row).getByText('Kadıköy Film Club')).toBeInTheDocument();
    expect(within(row).getByRole('img', { name: '72 percent match' })).toBeInTheDocument();
    expect(tickTip(row)).toBe('Verified critic. This account was verified by the Solaris team.');
  });

  test('without a percent and off the twin list, a request row has no badge (BG-SOC-04)', async () => {
    socialApi({
      ...lists,
      [REQUESTS]: json(
        requests({
          received: [],
          sent: [
            {
              user: userCard(SELIN, 'selin'),
              sent_at: new Date().toISOString(),
              match_percent: null,
            },
          ],
        }),
      ),
    });
    renderApp('/twins?tab=requests', { as: user() });

    const sent = await screen.findByTestId('W-TWINS-02.sent');
    expect(within(sent).queryByRole('img', { name: /percent match/ })).not.toBeInTheDocument();
  });

  test('the detail: the display name and how many films both rated (BG-SOC-02, BG-SOC-03)', async () => {
    socialApi({
      ...lists,
      [`GET /api/matches/twins/${DENIZ}`]: json(
        twinDetail({
          user: userCard(DENIZ, 'deniz', false, { display_name: 'Deniz Aydın' }),
          both_rated: 23,
          agreed: 15,
        }),
      ),
    });
    renderApp(`/twins/${DENIZ}`, { as: user() });

    const panel = await screen.findByTestId('W-TWINS-01');
    expect(within(panel).getByRole('heading', { name: 'Deniz Aydın' })).toBeInTheDocument();
    expect(within(panel).getByText('@deniz')).toBeInTheDocument();
    expect(
      within(panel).getByText('You both rated 23 films; you agree on most of them.'),
    ).toBeInTheDocument();
  });

  test('the detail says "you agree on most of them" only when more than half agree (BG-SOC-03)', async () => {
    socialApi({
      ...lists,
      [`GET /api/matches/twins/${DENIZ}`]: json(twinDetail({ both_rated: 1, agreed: 0 })),
    });
    renderApp(`/twins/${DENIZ}`, { as: user() });

    const panel = await screen.findByTestId('W-TWINS-01');
    expect(within(panel).getByText('You both rated 1 film.')).toBeInTheDocument();
  });

  test('without the counts the detail keeps the shared favorites line (BG-SOC-03 absent)', async () => {
    socialApi({
      ...lists,
      [`GET /api/matches/twins/${DENIZ}`]: json(twinDetail({ both_rated: null, agreed: null })),
    });
    renderApp(`/twins/${DENIZ}`, { as: user() });

    const panel = await screen.findByTestId('W-TWINS-01');
    expect(within(panel).getByRole('heading', { name: 'deniz' })).toBeInTheDocument();
    expect(within(panel).getByText('2 shared favorites.')).toBeInTheDocument();
    expect(within(panel).queryByText(/You both rated/)).not.toBeInTheDocument();
  });

  test('on a phone the sheet is titled with the display name (BG-SOC-02)', async () => {
    socialApi({
      ...lists,
      [TWINS]: json(
        twinList([
          twinCard({ user: userCard(DENIZ, 'deniz', false, { display_name: 'Deniz Aydın' }) }),
        ]),
      ),
      [`GET /api/matches/twins/${DENIZ}`]: json(twinDetail()),
    });
    renderApp(`/twins/${DENIZ}`, { as: user(), width: 360 });

    expect(await screen.findByRole('dialog', { name: 'Deniz Aydın' })).toBeInTheDocument();
  });
});

describe('Message a match', () => {
  test('opens the private conversation', async () => {
    const api = socialApi({
      'POST /api/conversations': json({
        room: 'room-9',
        kind: 'direct',
        role: 'member',
        created: true,
      }),
    });
    const router = renderApp(`/twins/${CLUB}/message`, { as: user() });

    await waitFor(() => expect(router.state.location.pathname).toBe('/rooms/room-9'));
    expect(api.bodies('POST /api/conversations')).toEqual([{ user_id: CLUB }]);
  });

  test('a user who is no longer a match is not available', async () => {
    socialApi({ 'POST /api/conversations': failure(404, 'not_found') });
    renderApp(`/twins/${CLUB}/message`, { as: user() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });
});
