import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { avatarColour } from './labels.ts';
import { BlueTick } from './index.ts';

// WDI-025: the tick explained itself only to a mouse (W-VERIFIED-04).
test('on its own the tick explains itself on keyboard focus and tap; Escape closes it', async () => {
  render(<BlueTick accountType="film_club" />);
  const tick = screen.getByRole('img', { name: 'Verified' });
  await userEvent.tab();
  expect(tick).toHaveFocus();
  expect(screen.getByRole('tooltip')).toHaveTextContent(
    'Verified film club. This account was verified by the Solaris team.',
  );
  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('tooltip')).toBeNull();
  fireEvent.click(tick);
  expect(screen.getByRole('tooltip')).toBeInTheDocument();
});

test('inside a link it is not a second stop; the browser tooltip stays', () => {
  render(
    <a href="/u/kfk">
      Kadıköy Film Club <BlueTick />
    </a>,
  );
  const tick = screen.getByRole('img', { name: 'Verified' });
  expect(tick).not.toHaveAttribute('tabindex');
  expect(tick).toHaveAttribute('title', expect.stringContaining('Verified account.'));
});

// WSO-014: every person had the same dark red circle.
test('people have their own avatar colour, the same every time', () => {
  expect(avatarColour('chat01')).toBe(avatarColour('chat01'));
  const hue = (name: string) => Number(/(\d+)\)$/.exec(avatarColour(name))![1]);
  const apart = Math.abs(hue('chat01') - hue('chat02'));
  expect(Math.min(apart, 360 - apart)).toBeGreaterThan(60);
});
