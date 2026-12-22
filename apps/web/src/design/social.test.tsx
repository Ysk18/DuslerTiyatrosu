import { render, screen, within } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { describe, expect, test } from 'vitest';
import { MatchBadge, NotifRow, RelationButton, Segmented, Tabs } from './index.ts';

describe('C-TABS', () => {
  test('underlined page tabs: links, the current one marked, a count with its words', () => {
    render(
      <MemoryRouter>
        <Tabs
          label="Film twins"
          value="requests"
          items={[
            { value: 'twins', label: 'Twins', to: '/twins', testId: 'T.tab.twins' },
            {
              value: 'requests',
              label: 'Requests',
              to: '/twins?tab=requests',
              badge: 2,
              badgeLabel: '2 waiting',
              testId: 'T.tab.requests',
            },
          ]}
        />
      </MemoryRouter>,
    );

    const nav = screen.getByRole('navigation', { name: 'Film twins' });
    const requests = within(nav).getByTestId('T.tab.requests');
    expect(requests).toHaveAttribute('href', '/twins?tab=requests');
    expect(requests).toHaveAttribute('aria-current', 'page');
    expect(within(nav).getByTestId('T.tab.twins')).not.toHaveAttribute('aria-current');
    expect(within(requests).getByLabelText('2 waiting')).toHaveTextContent('2');
  });
});

describe('C-MATCH-BADGE', () => {
  test('the pill is amber from 60 % with the number and MATCH; lower ones stay neutral', () => {
    render(
      <>
        <MatchBadge percent={87} />
        <MatchBadge percent={41} />
      </>,
    );
    const strong = screen.getByRole('img', { name: '87 percent match' });
    expect(strong).toHaveTextContent('87%MATCH');
    expect(strong.className).toContain('border-warning-text');
    expect(screen.getByRole('img', { name: '41 percent match' }).className).not.toContain(
      'border-warning-text',
    );
  });

  test('the ring says MATCH under the number', () => {
    render(<MatchBadge percent={87} variant="ring" />);
    expect(screen.getByRole('img', { name: '87 percent match' })).toHaveTextContent('87%MATCH');
  });
});

describe('C-RELATION-BUTTON', () => {
  test('look="outline" draws Send request and Message outlined; Accept stays filled', () => {
    render(
      <MemoryRouter>
        <RelationButton relation="none" username="deniz" look="outline" />
        <RelationButton relation="matched" username="ece" look="outline" messageTo="/rooms/c" />
        <RelationButton relation="received" username="can" look="outline" />
      </MemoryRouter>,
    );
    expect(screen.getByRole('button', { name: 'Send match request to deniz' }).className).toContain(
      'border-outline-strong',
    );
    expect(screen.getByRole('link', { name: 'Message ece' }).className).toContain(
      'border-outline-strong',
    );
    expect(
      screen.getByRole('button', { name: 'Accept match request from can' }).className,
    ).toContain('bg-accent-fill');
  });
});

describe('C-NOTIF-ROW', () => {
  test('the key part is bold, the rest is not', () => {
    render(
      <MemoryRouter>
        <ul>
          <NotifRow
            text="Mert Kaya sent you a match request"
            strong="Mert Kaya"
            time={{ label: '5 min', iso: '2026-11-14T22:00:00Z' }}
            read={false}
            href="/twins?tab=requests"
            testId="N.row"
          />
        </ul>
      </MemoryRouter>,
    );
    const row = screen.getByTestId('N.row');
    expect(row).toHaveTextContent('Mert Kaya sent you a match request');
    const bold = within(row).getByText('Mert Kaya');
    expect(bold.tagName).toBe('STRONG');
  });
});

describe('C-SEGMENTED', () => {
  test('labels are never cut: options keep their text width', () => {
    render(
      <Segmented
        label="Show"
        hideLabel
        options={[
          { value: 'all', label: 'All' },
          { value: 'unread', label: 'Unread' },
        ]}
        value="all"
        onChange={() => {}}
      />,
    );
    const unread = screen.getByRole('radio', { name: 'Unread' });
    expect(unread.className).toContain('shrink-0');
    expect(within(unread).getByText('Unread').className).not.toContain('truncate');
  });
});
