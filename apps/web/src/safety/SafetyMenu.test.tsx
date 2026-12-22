import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, test, vi } from 'vitest';
import { empty, fakeApi } from '../test/api.ts';
import SafetyMenu from './SafetyMenu.tsx';

// C-SAFETY-MENU: the ⋯ menu where Report and Block live on the web (FR-02.11). Its behaviour
// was tested through the cinema page (profile/CinemaMenu.test.tsx on main); here alone.

const DENIZ = { id: '0190e6c0-0000-7000-8000-0000000000d1', username: 'deniz' };

function renderMenu() {
  const onBlocked = vi.fn();
  const onShare = vi.fn();
  render(
    <>
      <SafetyMenu
        id="W-PROFILE-01.more"
        report={{ target: { kind: 'user', id: DENIZ.id }, username: 'deniz' }}
        reportLabel="Report @deniz"
        blockable={DENIZ}
        items={[{ name: 'share', label: 'Share cinema', icon: 'share', onSelect: onShare }]}
        onBlocked={onBlocked}
      />
      <p>Outside</p>
    </>,
  );
  return { onBlocked, onShare, more: screen.getByRole('button', { name: 'More options' }) };
}

describe('C-SAFETY-MENU', () => {
  test('offers the page items, Report and Block, in that order, with test ids', async () => {
    fakeApi({});
    const { more } = renderMenu();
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
    // Icons are drawn with Material Symbols and never part of the names.
    expect(items[2].querySelector('[data-icon="block"]')).not.toBeNull();
  });

  test('works with the keyboard; Escape gives the focus back', async () => {
    fakeApi({});
    const { more } = renderMenu();
    more.focus();
    await userEvent.keyboard('{Enter}');
    const [share, report, block] = within(screen.getByRole('menu')).getAllByRole('menuitem');
    expect(share).toHaveFocus();

    await userEvent.keyboard('{ArrowDown}');
    expect(report).toHaveFocus();
    await userEvent.keyboard('{ArrowDown}{ArrowDown}');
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

  test('a click outside closes it', async () => {
    fakeApi({});
    const { more } = renderMenu();
    await userEvent.click(more);

    await userEvent.click(screen.getByText('Outside'));

    expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  });

  test('a page item runs and closes the menu', async () => {
    fakeApi({});
    const { more, onShare } = renderMenu();
    await userEvent.click(more);

    await userEvent.click(screen.getByRole('menuitem', { name: 'Share cinema' }));

    expect(onShare).toHaveBeenCalled();
    expect(screen.queryByRole('menu')).not.toBeInTheDocument();
  });

  test('Report opens the report dialog for the target', async () => {
    fakeApi({});
    const { more } = renderMenu();
    await userEvent.click(more);

    await userEvent.click(screen.getByRole('menuitem', { name: 'Report @deniz' }));

    expect(screen.getByRole('dialog', { name: 'Report @deniz' })).toBeInTheDocument();
  });

  test('Block asks first, then blocks by id and tells the page', async () => {
    const server = fakeApi({ [`PUT /api/users/me/blocks/${DENIZ.id}`]: empty(204) });
    const { more, onBlocked } = renderMenu();
    await userEvent.click(more);
    await userEvent.click(screen.getByRole('menuitem', { name: 'Block @deniz' }));

    const dialog = screen.getByRole('dialog', { name: 'Block @deniz?' });
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-02.block'));

    await vi.waitFor(() => expect(onBlocked).toHaveBeenCalledWith('deniz'));
    expect(server.count(`PUT /api/users/me/blocks/${DENIZ.id}`)).toBe(1);
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });
});
