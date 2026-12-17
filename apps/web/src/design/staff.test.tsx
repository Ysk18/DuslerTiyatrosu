import { render, screen, within } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { describe, expect, test } from 'vitest';
import { Button, DataTable, Dialog, ReasonChip } from './index.ts';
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
