import { render } from '@testing-library/react';
import { expect, test } from 'vitest';
import { Icon } from './index.ts';

test('Icon draws a Material Symbol by name, hidden from screen readers and from the text', () => {
  const { container } = render(
    <p>
      <Icon name="notifications" filled size={24} /> Bell
    </p>,
  );

  const icon = container.querySelector('[data-icon="notifications"]');
  expect(icon).toHaveAttribute('aria-hidden', 'true');
  expect(icon).toHaveAttribute('data-filled', 'true');
  // The ligature comes from CSS (`content: attr(data-icon)`), so the name never reaches
  // innerText, copy and paste or an accessible name.
  expect(container.textContent).toBe(' Bell');
});
