import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { describe, expect, test } from 'vitest';
import { Switch } from './index.ts';

function Twins({ disabled = false }: { disabled?: boolean }) {
  const [on, setOn] = useState(true);
  return (
    <Switch
      label="Use my ratings for film twins"
      description="Nobody else can see them."
      checked={on}
      onChange={setOn}
      disabled={disabled}
      testId="W-PRIVACY-01.use-ratings"
    />
  );
}

describe('C-SWITCH', () => {
  test('is a switch named by its label and described by its line', () => {
    render(<Twins />);
    const toggle = screen.getByRole('switch', { name: 'Use my ratings for film twins' });
    expect(toggle).toHaveAttribute('aria-checked', 'true');
    expect(toggle).toHaveAccessibleDescription('Nobody else can see them.');
    expect(toggle).toHaveAttribute('data-testid', 'W-PRIVACY-01.use-ratings');
  });

  test('a click or Space turns it off and on', async () => {
    render(<Twins />);
    const toggle = screen.getByRole('switch');
    await userEvent.click(toggle);
    expect(toggle).toHaveAttribute('aria-checked', 'false');
    toggle.focus();
    await userEvent.keyboard(' ');
    expect(toggle).toHaveAttribute('aria-checked', 'true');
  });

  test('disabled, it does not change', async () => {
    render(<Twins disabled />);
    const toggle = screen.getByRole('switch');
    await userEvent.click(toggle);
    expect(toggle).toHaveAttribute('aria-checked', 'true');
    expect(toggle).toHaveAttribute('aria-disabled', 'true');
  });
});
