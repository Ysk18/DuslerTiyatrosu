import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, test, vi } from 'vitest';
import { Chip } from './index.ts';

describe('C-CHIP', () => {
  test('a selected filter chip shows a check icon, never colour only', () => {
    render(<Chip label="Drama" selected onToggle={() => {}} />);

    const chip = screen.getByRole('button', { name: 'Drama' });
    expect(chip).toHaveAttribute('aria-pressed', 'true');
    expect(chip.querySelector('[data-icon="check"]')).not.toBeNull();
  });

  test('an unselected chip has no check, and toggles on click', async () => {
    const onToggle = vi.fn();
    render(<Chip label="Romance" onToggle={onToggle} />);

    const chip = screen.getByRole('button', { name: 'Romance' });
    expect(chip).toHaveAttribute('aria-pressed', 'false');
    expect(chip.querySelector('[data-icon="check"]')).toBeNull();
    await userEvent.click(chip);
    expect(onToggle).toHaveBeenCalledWith(true);
  });

  test('a removable chip is removed with a labelled button', async () => {
    const onRemove = vi.fn();
    render(<Chip label="2020s" variant="removable" onRemove={onRemove} />);

    await userEvent.click(screen.getByRole('button', { name: 'Remove 2020s' }));
    expect(onRemove).toHaveBeenCalled();
  });

  test('a disabled chip cannot be toggled', async () => {
    const onToggle = vi.fn();
    render(<Chip label="Turkey" disabled onToggle={onToggle} />);

    await userEvent.click(screen.getByRole('button', { name: 'Turkey' }));
    expect(onToggle).not.toHaveBeenCalled();
  });
});
