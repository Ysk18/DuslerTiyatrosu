import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { expect, test, vi } from 'vitest';
import { type Relation, RelationButton } from './index.ts';

test('matched: Message runs onMessage when the conversation must be opened first', async () => {
  const onMessage = vi.fn();
  render(
    <MemoryRouter>
      <RelationButton relation="matched" username="deniz" onMessage={onMessage} />
    </MemoryRouter>,
  );

  await userEvent.click(screen.getByRole('button', { name: 'Message deniz' }));
  expect(onMessage).toHaveBeenCalled();
  expect(screen.getByTestId('C-RELATION-BUTTON.message')).toBeInTheDocument();
});

// RR-049 / RR-050: the member-list size (S, W-TWINS-01) draws Send request as a quiet outlined
// square and Request sent as a dashed square with the "sent" glyph, not an "unfriend" icon.
test('size S: Send request is an outlined square, not a filled one', () => {
  render(
    <MemoryRouter>
      <RelationButton relation="none" username="deniz" size="s" />
    </MemoryRouter>,
  );
  const send = screen.getByRole('button', { name: 'Send match request to deniz' });
  expect(send).toHaveClass('rounded-m');
  expect(send.className).not.toMatch(/bg-accent-fill/);
});

test('size S: a sent request is a dashed "sent" button that withdraws', async () => {
  const onWithdraw = vi.fn();
  render(
    <MemoryRouter>
      <RelationButton relation="sent" username="deniz" size="s" onWithdraw={onWithdraw} />
    </MemoryRouter>,
  );
  const sent = screen.getByTestId('C-RELATION-BUTTON.withdraw');
  expect(sent).toHaveClass('border-dashed');
  expect(sent.querySelector('[data-icon]')).toHaveAttribute('data-icon', 'schedule_send');
  expect(sent).toHaveAccessibleName('Request sent to deniz. Withdraw');
  await userEvent.click(sent);
  expect(onWithdraw).toHaveBeenCalled();
});

// WDI-019: the pressed button is gone after the answer, and the focus fell to the page's top.
test.each([
  ['none', 'send', 'sent'],
  ['received', 'accept', 'matched'],
  ['received', 'decline', 'none'],
] as const)('from %s, %s: the focus goes to the next state’s button', async (from, press, to) => {
  const at = (relation: Relation) => (
    <MemoryRouter>
      <RelationButton relation={relation} username="deniz" messageTo="/rooms/r-1" />
      <button type="button">Elsewhere</button>
    </MemoryRouter>
  );
  const { rerender, container } = render(at(from));
  await userEvent.click(screen.getByTestId(`C-RELATION-BUTTON.${press}`));
  rerender(at(to));
  expect(container.querySelector('button, a')).toHaveFocus();
});

test('the focus stays where the user moved it meanwhile', async () => {
  const at = (relation: Relation) => (
    <MemoryRouter>
      <RelationButton relation={relation} username="deniz" />
      <button type="button">Elsewhere</button>
    </MemoryRouter>
  );
  const { rerender } = render(at('none'));
  await userEvent.click(screen.getByTestId('C-RELATION-BUTTON.send'));
  await userEvent.click(screen.getByRole('button', { name: 'Elsewhere' }));
  rerender(at('sent'));
  expect(screen.getByRole('button', { name: 'Elsewhere' })).toHaveFocus();
});
