import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { describe, expect, test } from 'vitest';
import { RatingInput } from './index.ts';

function Rating({ initial = null, testId }: { initial?: number | null; testId?: string }) {
  const [value, setValue] = useState<number | null>(initial);
  return <RatingInput value={value} onChange={setValue} testId={testId} />;
}

describe('C-RATING-INPUT', () => {
  test('is a slider read as "4.5 stars, adjustable"', () => {
    render(<Rating initial={4.5} />);
    const slider = screen.getByRole('slider', { name: 'Rating' });
    expect(slider).toHaveAttribute('aria-valuenow', '4.5');
    expect(slider).toHaveAttribute('aria-valuetext', '4.5 stars');
    expect(slider).toHaveAttribute('aria-valuemin', '0.5');
    expect(slider).toHaveAttribute('aria-valuemax', '5');
  });

  test('1–5 keys set full stars, Shift makes a half, arrows step by half', async () => {
    render(<Rating />);
    const slider = screen.getByRole('slider', { name: 'Rating' });
    expect(slider).toHaveAttribute('aria-valuetext', 'Not rated');
    slider.focus();

    await userEvent.keyboard('4');
    expect(slider).toHaveAttribute('aria-valuenow', '4');
    await userEvent.keyboard('{Shift>}3{/Shift}');
    expect(slider).toHaveAttribute('aria-valuenow', '2.5');
    await userEvent.keyboard('{ArrowRight}');
    expect(slider).toHaveAttribute('aria-valuenow', '3');
    await userEvent.keyboard('{ArrowLeft}{ArrowLeft}');
    expect(slider).toHaveAttribute('aria-valuenow', '2');
  });

  test('a tap on a star gives the full star, a second tap the half', async () => {
    render(<Rating />);
    await userEvent.click(screen.getByRole('button', { name: '3 stars' }));
    expect(screen.getByRole('slider')).toHaveAttribute('aria-valuenow', '3');
    await userEvent.click(screen.getByRole('button', { name: '3 stars' }));
    expect(screen.getByRole('slider')).toHaveAttribute('aria-valuenow', '2.5');
  });

  test('every half star is its own target: `<testId>.stars-3-5`, `<testId>.stars-4`', async () => {
    render(<Rating testId="C-RATING-CONTROL" />);

    await userEvent.click(screen.getByTestId('C-RATING-CONTROL.stars-3-5'));
    expect(screen.getByRole('slider')).toHaveAttribute('aria-valuenow', '3.5');
    expect(screen.getByTestId('C-RATING-CONTROL.stars-3-5')).toHaveAccessibleName('3.5 stars');

    await userEvent.click(screen.getByTestId('C-RATING-CONTROL.stars-4'));
    expect(screen.getByRole('slider')).toHaveAttribute('aria-valuenow', '4');
    await userEvent.click(screen.getByTestId('C-RATING-CONTROL.stars-0-5'));
    expect(screen.getByRole('slider')).toHaveAttribute('aria-valuenow', '0.5');
    // Ten targets, one per half star, each inside the star it fills: nothing lies over the
    // slider.
    const targets = screen.getAllByRole('button');
    expect(targets).toHaveLength(10);
    const slider = screen.getByRole('slider');
    for (const target of targets) expect(slider.contains(target)).toBe(true);
  });

  test('clearable: Clear (`<testId>.clear`) removes the rating', async () => {
    function Clearable() {
      const [value, setValue] = useState<number | null>(3);
      return <RatingInput value={value} onChange={setValue} clearable testId="W-DIARY-01.rating" />;
    }
    render(<Clearable />);
    await userEvent.click(screen.getByTestId('W-DIARY-01.rating.clear'));
    expect(screen.getByRole('slider')).toHaveAttribute('aria-valuetext', 'Not rated');
    expect(screen.getByTestId('W-DIARY-01.rating.clear')).toHaveAttribute('aria-disabled', 'true');
  });
});
