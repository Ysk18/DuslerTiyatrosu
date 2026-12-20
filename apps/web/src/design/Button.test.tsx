import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import Button from './Button.tsx';

test('a button does not submit a form unless it says so', () => {
  render(<Button>Save</Button>);
  expect(screen.getByRole('button', { name: 'Save' })).toHaveAttribute('type', 'button');
});

test('a loading button says what it is doing and cannot be pressed again', () => {
  render(<Button loading="Saving">Save</Button>);
  const button = screen.getByRole('button', { name: 'Saving' });
  expect(button).toBeDisabled();
  expect(button).toHaveAttribute('aria-busy', 'true');
});

test('the icon is not read aloud', () => {
  render(<Button icon="add">Log film</Button>);
  expect(screen.getByRole('button', { name: 'Log film' }).querySelector('svg')).toHaveAttribute(
    'aria-hidden',
    'true',
  );
});
