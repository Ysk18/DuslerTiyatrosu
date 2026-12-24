import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { describe, expect, test, vi } from 'vitest';
import { Button, DataTable, Dialog, ReasonChip, StatusBadge, Switch } from './index.ts';
import { SidebarLink } from './WebShell.tsx';

describe('C-DATA-TABLE for the staff lists', () => {
  const rows = [
    { id: 'w-1', word: 'spoiler', added: '12 Nov' },
    { id: 'w-2', word: 'casino', added: '13 Nov' },
  ];

  test('currentKey marks the row just added; a sorted column without onSort shows its order', () => {
    render(
      <DataTable
        label="English word list"
        columns={[
          { key: 'word', header: 'Word', render: (row) => row.word },
          {
            key: 'date',
            header: 'Date',
            sortable: true,
            className: 'max-tablet:hidden',
            render: (row) => row.added,
          },
        ]}
        rows={rows}
        rowKey={(row) => row.id}
        rowTestId={(row) => `W-MOD-06.entry-${row.id}`}
        sort={{ key: 'date', direction: 'descending' }}
        currentKey="w-2"
      />,
    );
    expect(screen.getByTestId('W-MOD-06.entry-w-2')).toHaveAttribute('aria-current', 'true');
    expect(screen.getByTestId('W-MOD-06.entry-w-1')).not.toHaveAttribute('aria-current');
    const date = screen.getByRole('columnheader', { name: /Date/ });
    expect(date).toHaveAttribute('aria-sort', 'descending');
    expect(within(date).queryByRole('button')).not.toBeInTheDocument();
    // A column's classes reach its cells too (hidden on small screens with its header).
    expect(screen.getByText('13 Nov')).toHaveClass('max-tablet:hidden');
  });
});

describe('C-DATA-TABLE keys, empty state and footer', () => {
  const columns = [{ key: 'word', header: 'Word', render: (row: { id: string }) => row.id }];
  const rows = [{ id: 'one' }, { id: 'two' }];
  const table = (props: Partial<Parameters<typeof DataTable<{ id: string }>>[0]>) => (
    <DataTable
      label="Words"
      columns={columns}
      rows={rows}
      rowKey={(row) => row.id}
      rowTestId={(row) => row.id}
      onOpen={() => {}}
      {...props}
    />
  );

  test('the arrows tell the page the row they reached; a page can keep j and k', async () => {
    const onMove = vi.fn();
    render(table({ letterKeys: false, onMove }));
    screen.getByTestId('one').focus();
    await userEvent.keyboard('j');
    expect(screen.getByTestId('one')).toHaveFocus();
    await userEvent.keyboard('{ArrowDown}');
    expect(screen.getByTestId('two')).toHaveFocus();
    expect(onMove).toHaveBeenCalledExactlyOnceWith(rows[1]);
  });

  test('an empty table keeps its header, with the empty state and the footer inside', () => {
    render(table({ rows: [], empty: <p>No words</p>, footer: <p>1–0 of 0</p> }));
    expect(screen.getByRole('columnheader', { name: 'Word' })).toBeInTheDocument();
    const box = screen.getByRole('table').parentElement!;
    expect(box).toContainElement(screen.getByText('No words'));
    expect(box).toContainElement(screen.getByText('1–0 of 0'));
  });
});

describe('C-STATUS-BADGE', () => {
  test('Moderator is the amber gavel; Active has no box', () => {
    render(
      <>
        <StatusBadge kind="moderator" />
        <StatusBadge kind="active" />
      </>,
    );
    const moderator = screen.getByText('Moderator');
    expect(moderator).toHaveClass('text-warning-text', 'border', 'rounded-xs');
    expect(moderator.querySelector('[data-icon="gavel"]')).not.toBeNull();
    expect(screen.getByText('Active')).not.toHaveClass('border');
  });
});

describe('C-SWITCH read-only and warning', () => {
  test('a read-only switch is not faded and does not change; the warning tone is amber', async () => {
    const onChange = vi.fn();
    render(<Switch label="Flag-only mode" checked readOnly tone="warning" onChange={onChange} />);
    const control = screen.getByRole('switch', { name: 'Flag-only mode' });
    expect(control).toHaveAttribute('aria-disabled', 'true');
    expect(control).not.toHaveClass('opacity-55');
    expect(control.querySelector('.bg-warning-text')).not.toBeNull();
    await userEvent.click(control);
    expect(onChange).not.toHaveBeenCalled();
  });
});

describe('C-DIALOG staff look', () => {
  test('a plain sans title with a small mono label above it', () => {
    render(
      <Dialog
        title="Remove this message?"
        eyebrow="Remove"
        titleStyle="plain"
        onClose={() => {}}
        testId="W-MOD-02.remove-dialog"
      />,
    );
    const dialog = screen.getByRole('dialog', { name: 'Remove this message?' });
    const title = within(dialog).getByRole('heading', { name: 'Remove this message?' });
    expect(title).toHaveClass('type-title-l');
    expect(title).not.toHaveClass('type-display-m');
    const eyebrow = within(dialog).getByText('Remove');
    expect(eyebrow).toHaveClass('type-mono-s');
  });

  test('the filled destructive verb uses danger.fill', () => {
    render(<Button variant="destructive-confirm">Suspend user</Button>);
    expect(screen.getByRole('button', { name: 'Suspend user' })).toHaveClass(
      'bg-danger-fill',
      'text-danger-on-fill',
    );
  });
});

describe('C-CHIP reason', () => {
  test('its radio covers the whole chip, not a 1 px dot', () => {
    render(
      <div role="radiogroup" aria-label="Reason">
        <ReasonChip
          name="reason"
          value="spam"
          label="Spam"
          checked={false}
          onChange={() => {}}
          testId="W-MOD-02.reason-spam"
        />
      </div>,
    );
    const radio = screen.getByTestId('W-MOD-02.reason-spam');
    expect(radio).not.toHaveClass('sr-only');
    expect(radio).toHaveClass('absolute', 'inset-0', 'opacity-0');
    expect(screen.getByRole('radio', { name: 'Spam' })).toBe(radio);
  });
});

describe('C-WEB-SHELL sidebar badge', () => {
  test('the badge is read with the screen’s own word', () => {
    render(
      <MemoryRouter>
        <ul>
          <SidebarLink
            to="/admin/verification"
            icon="verified_user"
            label="Verification requests"
            badge={4}
            badgeLabel={(n) => `${n} pending`}
            collapsed={false}
          />
          <SidebarLink to="/rooms" icon="forum" label="Rooms" badge={2} collapsed={false} />
        </ul>
      </MemoryRouter>,
    );
    expect(
      screen.getByRole('link', { name: 'Verification requests, 4 pending' }),
    ).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Rooms, 2 unread' })).toBeInTheDocument();
  });
});
