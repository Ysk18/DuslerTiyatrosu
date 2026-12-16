import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, describe, expect, test } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { me, reply, requestedPaths, sentBody, stubApi } from './testing.ts';

// W-PROFILE-01.profile-menu (FR-02.6, FR-02.8, FR-02.11): the ⋯ of a visited cinema offers
// Share cinema, Report @name and Block @name, for a signed-in visitor only.

const DENIZ_ID = '0190e6c0-0000-7000-8000-0000000000d1';
const LOBBY = '/api/profiles/deniz';
const lobby = { id: DENIZ_ID, username: 'deniz', favorites: [], verified: false };

function openCinema() {
  const router = createMemoryRouter(appRoutes, { initialEntries: ['/u/deniz'] });
  render(<RouterProvider router={router} />);
  return screen.findByTestId('W-PROFILE-01');
}

/** Signs in as ece and opens deniz's cinema; returns the fake API's answers and its mock. */
async function visitAsEce(extra: Record<string, unknown> = {}) {
  signIn('token');
  const answers: Record<string, unknown> = { '/api/auth/me': me('ece'), [LOBBY]: lobby, ...extra };
  const fetchMock = stubApi(answers);
  const page = await openCinema();
  const more = await within(page).findByRole('button', { name: 'More options' });
  return { answers, fetchMock, page, more };
}

afterEach(() => signOutLocally());

describe('W-PROFILE-01.profile-menu', () => {
  test('a signed-in visitor gets Share cinema, Report and Block, in that order', async () => {
    const { more } = await visitAsEce();
    expect(more).toHaveAttribute('data-testid', 'W-PROFILE-01.more');
    expect(more).toHaveAttribute('aria-expanded', 'false');

    await userEvent.click(more);

    expect(more).toHaveAttribute('aria-expanded', 'true');
    const menu = screen.getByRole('menu', { name: 'More options' });
    const items = within(menu).getAllByRole('menuitem');
    expect(items.map((item) => item.textContent)).toEqual([
      'Share cinema',
      'Report @deniz',
      'Block @deniz',
    ]);
    expect(items.map((item) => item.dataset.testid)).toEqual([
      'W-PROFILE-01.more.share',
      'W-PROFILE-01.more.report',
      'W-PROFILE-01.more.block',
    ]);
    expect(items[0]).toHaveFocus();
  });

  test('the menu works with the keyboard and Escape gives the focus back', async () => {
    const { more } = await visitAsEce();
    more.focus();
    await userEvent.keyboard('{Enter}');
    const menu = screen.getByRole('menu', { name: 'More options' });
    const [share, report, block] = within(menu).getAllByRole('menuitem');
    expect(share).toHaveFocus();

    await userEvent.keyboard('{ArrowDown}');
    expect(report).toHaveFocus();
    await userEvent.keyboard('{ArrowDown}');
    expect(block).toHaveFocus();
    await userEvent.keyboard('{ArrowDown}');
    expect(share).toHaveFocus();
    await userEvent.keyboard('{ArrowUp}');
    expect(block).toHaveFocus();
    await userEvent.keyboard('{Home}');
    expect(share).toHaveFocus();
    await userEvent.keyboard('{End}');
    expect(block).toHaveFocus();

    await userEvent.keyboard('{Escape}');
    expect(screen.queryByRole('menu')).not.toBeInTheDocument();
    expect(more).toHaveFocus();
  });

  test('a click outside closes the menu', async () => {
    const { more, page } = await visitAsEce();
    await userEvent.click(more);
    expect(screen.getByRole('menu', { name: 'More options' })).toBeInTheDocument();

    await userEvent.click(within(page).getByTestId('W-PROFILE-01.name'));

    expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  });

  test('Report @deniz reports the user, and the thanks offer to block them too', async () => {
    const { fetchMock, more } = await visitAsEce({ 'POST /api/reports': reply(204) });
    await userEvent.click(more);
    await userEvent.click(screen.getByRole('menuitem', { name: 'Report @deniz' }));

    const dialog = screen.getByRole('dialog', { name: 'Report @deniz' });
    await userEvent.click(within(dialog).getByRole('radio', { name: 'Spam' }));
    await userEvent.type(within(dialog).getByRole('textbox'), 'Same link in every list.');
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    const thanks = await screen.findByRole('dialog', { name: 'Thanks for reporting' });
    expect(within(thanks).getByTestId('W-SAFETY-03.also-block')).toHaveTextContent(
      'Also block @deniz',
    );
    expect(sentBody(fetchMock, 'POST /api/reports')).toEqual({
      target: { kind: 'user', id: DENIZ_ID },
      reason: 'spam',
      comment: 'Same link in every list.',
    });
  });

  test('Block @deniz asks first, blocks by id, then the cinema is not found', async () => {
    const { answers, fetchMock, more } = await visitAsEce({
      [`PUT /api/users/me/blocks/${DENIZ_ID}`]: reply(204),
    });
    await userEvent.click(more);
    await userEvent.click(screen.getByRole('menuitem', { name: 'Block @deniz' }));

    const dialog = screen.getByRole('dialog', { name: 'Block @deniz?' });
    // From now on the server hides deniz's cinema from ece.
    delete answers[LOBBY];
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-02.block'));

    expect(await screen.findByRole('heading', { name: 'Cinema not found' })).toBeInTheDocument();
    expect(screen.getByRole('status')).toHaveTextContent('@deniz is blocked.');
    expect(requestedPaths(fetchMock)).toContain(`PUT /api/users/me/blocks/${DENIZ_ID}`);
    expect(requestedPaths(fetchMock).filter((path) => path === LOBBY)).toHaveLength(2);
  });

  test('"Also block" after a report blocks too, and the cinema is not found', async () => {
    const { answers, more } = await visitAsEce({
      'POST /api/reports': reply(204),
      [`PUT /api/users/me/blocks/${DENIZ_ID}`]: reply(204),
    });
    await userEvent.click(more);
    await userEvent.click(screen.getByRole('menuitem', { name: 'Report @deniz' }));
    const dialog = screen.getByRole('dialog', { name: 'Report @deniz' });
    await userEvent.click(within(dialog).getByRole('radio', { name: 'Harassment' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));
    await userEvent.click(await screen.findByTestId('W-SAFETY-03.also-block'));
    delete answers[LOBBY];
    await userEvent.click(screen.getByTestId('W-SAFETY-02.block'));

    expect(await screen.findByRole('heading', { name: 'Cinema not found' })).toBeInTheDocument();
    expect(screen.getByRole('status')).toHaveTextContent('@deniz is blocked.');
  });

  test('Share cinema copies the cinema link', async () => {
    const user = userEvent.setup();
    const { more } = await visitAsEce();
    await user.click(more);
    await user.click(screen.getByRole('menuitem', { name: 'Share cinema' }));

    expect(await navigator.clipboard.readText()).toBe(`${window.location.origin}/u/deniz`);
    expect(await screen.findByRole('status')).toHaveTextContent('Link copied');
    expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  });

  test('my own cinema has no ⋯ menu, whatever the case of the name', async () => {
    signIn('token');
    stubApi({ '/api/auth/me': me('Deniz'), [LOBBY]: lobby });
    await openCinema();
    const page = await screen.findByTestId('W-PROFILE-05');

    expect(within(page).queryByRole('button', { name: 'More options' })).not.toBeInTheDocument();
  });

  test('a guest gets no ⋯ menu', async () => {
    stubApi({ [LOBBY]: lobby });
    const page = await openCinema();
    await within(page).findByTestId('W-PROFILE-01.name');

    expect(within(page).queryByRole('button', { name: 'More options' })).not.toBeInTheDocument();
  });

  // UI-018: with a long name or bio the ⋯ must not wrap to the left edge, where its menu
  // (anchored to the button's right) opened off-screen. Frames G1, G2, G4 and G5 keep the
  // actions top right, so the header is two columns: the cinema's identity and the actions.
  test('the ⋯ stays in the top-right slot of the header, also with a long name and bio', async () => {
    const { page, more } = await visitAsEce({
      [LOBBY]: {
        ...lobby,
        display_name: 'Deniz Aydın-Karaosmanoğlu Film Society of Ankara',
        bio: 'We screen one forgotten film every Thursday in a basement in Kızılay, then argue about it until the last bus.',
      },
    });
    const header = within(page).getByTestId('W-PROFILE-01.header');
    const actions = within(header).getByTestId('W-PROFILE-01.actions');

    expect(actions).toContainElement(more);
    expect(header.lastElementChild).toBe(actions);
    expect(header).toHaveClass('grid', 'grid-cols-[minmax(0,1fr)_auto]');
    expect(header).not.toHaveClass('flex-wrap');
    expect(actions).toHaveClass('justify-self-end');
    // On a phone the photo sits above the name, so the name keeps the width beside the ⋯.
    expect(header.firstElementChild).toHaveClass('flex-col', 'sm:flex-row');
  });
});
