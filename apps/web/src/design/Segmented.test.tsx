import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { describe, expect, test } from 'vitest';
import { Segmented } from './index.ts';

const LEVELS = [
  { value: 'public', label: 'Public' },
  { value: 'matches_only', label: 'Matches only' },
  { value: 'private', label: 'Private' },
];

function Privacy({ limitReason }: { limitReason?: string }) {
  const [value, setValue] = useState('public');
  return (
    <Segmented
      label="Diary"
      options={LEVELS}
      value={value}
      onChange={setValue}
      limitReason={limitReason}
    />
  );
}

describe('C-SEGMENTED', () => {
  test('is a radiogroup with text labels; the chosen one is checked', () => {
    render(<Privacy />);

    const group = screen.getByRole('radiogroup', { name: 'Diary' });
    expect(group).toBeInTheDocument();
    expect(screen.getByRole('radio', { name: 'Public' })).toHaveAttribute('aria-checked', 'true');
    expect(screen.getByRole('radio', { name: 'Private' })).toHaveAttribute('aria-checked', 'false');
  });

  test('arrow keys move the choice and the focus; only the chosen one is in the tab order', async () => {
    render(<Privacy />);
    const publicOption = screen.getByRole('radio', { name: 'Public' });
    expect(publicOption).toHaveAttribute('tabindex', '0');
    expect(screen.getByRole('radio', { name: 'Private' })).toHaveAttribute('tabindex', '-1');

    publicOption.focus();
    await userEvent.keyboard('{ArrowRight}');
    const matches = screen.getByRole('radio', { name: 'Matches only' });
    expect(matches).toHaveFocus();
    expect(matches).toHaveAttribute('aria-checked', 'true');

    await userEvent.keyboard('{ArrowLeft}{ArrowLeft}');
    expect(screen.getByRole('radio', { name: 'Private' })).toHaveAttribute('aria-checked', 'true');
  });

  test('a click chooses', async () => {
    render(<Privacy />);
    await userEvent.click(screen.getByRole('radio', { name: 'Private' }));
    expect(screen.getByRole('radio', { name: 'Private' })).toHaveAttribute('aria-checked', 'true');
  });

  test('the pills look draws each option on its own, the chosen one with a check', async () => {
    function Pills() {
      const [value, setValue] = useState('public');
      return (
        <Segmented
          label="Diary"
          look="pills"
          options={LEVELS}
          value={value}
          onChange={setValue}
          testId="W-PRIVACY-01.diary"
        />
      );
    }
    render(<Pills />);

    const group = screen.getByRole('radiogroup', { name: 'Diary' });
    expect(group).toHaveAttribute('data-look', 'pills');
    const chosen = screen.getByRole('radio', { name: 'Public' });
    expect(chosen.querySelector('[data-icon="check"]')).not.toBeNull();
    expect(screen.getByRole('radio', { name: 'Private' }).querySelector('[data-icon]')).toBeNull();

    await userEvent.click(screen.getByTestId('W-PRIVACY-01.diary.private'));
    expect(screen.getByRole('radio', { name: 'Private' })).toHaveAttribute('aria-checked', 'true');
    chosen.focus();
    await userEvent.keyboard('{ArrowRight}');
    expect(screen.getByRole('radio', { name: 'Public' })).toHaveAttribute('aria-checked', 'true');
  });

  test('limited by the profile: the reason is shown and tied to the group', () => {
    render(<Privacy limitReason="Your profile is private, so this can't be more open." />);

    expect(screen.getByRole('radiogroup', { name: 'Diary' })).toHaveAccessibleDescription(
      "Your profile is private, so this can't be more open.",
    );
  });
});
