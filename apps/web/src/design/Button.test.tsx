import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { Button, ButtonLink } from './index.ts';

afterEach(() => vi.useRealTimers());

describe('C-BUTTON', () => {
  test('a primary button with an icon calls onClick', async () => {
    const onClick = vi.fn();
    render(
      <Button variant="primary" icon="add" onClick={onClick}>
        Log film
      </Button>,
    );

    const button = screen.getByRole('button', { name: 'Log film' });
    expect(button).toHaveAttribute('data-variant', 'primary');
    await userEvent.click(button);
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  test('loading shows the spinner and the verb, keeps the name and does not click', async () => {
    const onClick = vi.fn();
    render(
      <Button loading loadingLabel="Saving" onClick={onClick}>
        Save
      </Button>,
    );

    const button = screen.getByRole('button', { name: 'Saving' });
    expect(button).toHaveAttribute('aria-busy', 'true');
    expect(button).toHaveAttribute('aria-disabled', 'true');
    await userEvent.click(button);
    expect(onClick).not.toHaveBeenCalled();
  });

  test('disabled with a reason stays focusable, says why and does not click', async () => {
    const onClick = vi.fn();
    render(
      <Button disabledReason="Choose a reason to send." onClick={onClick}>
        Send report
      </Button>,
    );

    const button = screen.getByRole('button', { name: 'Send report' });
    expect(button).toHaveAttribute('aria-disabled', 'true');
    expect(button).not.toBeDisabled();
    expect(button).toHaveAccessibleDescription('Choose a reason to send.');
    expect(screen.getByText('Choose a reason to send.')).toBeVisible();
    // RR-046: the button keeps its own width; the reason does not stretch it.
    expect(button.parentElement).toHaveClass('items-start');
    await userEvent.click(button);
    expect(onClick).not.toHaveBeenCalled();
  });

  test('rate limited: "Try again in 0:42" counts down, then the button is back', () => {
    vi.useFakeTimers();
    const onClick = vi.fn();
    render(
      <Button rateLimitedUntil={Date.now() + 42_000} onClick={onClick}>
        Log in
      </Button>,
    );

    const button = screen.getByRole('button');
    expect(button).toHaveTextContent('Try again in 0:42');
    expect(button).toHaveAttribute('aria-disabled', 'true');
    act(() => vi.advanceTimersByTime(2000));
    expect(button).toHaveTextContent('Try again in 0:40');
    act(() => vi.advanceTimersByTime(40_000));
    expect(button).toHaveTextContent('Log in');
    expect(button).not.toHaveAttribute('aria-disabled', 'true');
  });

  test('an icon-only button needs its label and shows it as a tooltip', () => {
    render(<Button variant="ghost" icon="close" label="Close" />);

    const button = screen.getByRole('button', { name: 'Close' });
    expect(button).toHaveAttribute('title', 'Close');
  });

  test('ButtonLink is a link with the button look', () => {
    render(
      <MemoryRouter>
        <ButtonLink to="/register" variant="primary">
          Create account
        </ButtonLink>
      </MemoryRouter>,
    );

    expect(screen.getByRole('link', { name: 'Create account' })).toHaveAttribute(
      'href',
      '/register',
    );
  });
});

// WSO-011: both colours were in the class list and the variant's won.
test("a text colour given to a button replaces the variant's own", () => {
  render(
    <Button variant="ghost" size="s" className="h-9 px-2 text-accent-text">
      Retry
    </Button>,
  );
  const retry = screen.getByRole('button', { name: 'Retry' });
  expect(retry).toHaveClass('text-accent-text', 'hover:bg-surface-2', 'type-label-l');
  expect(retry).not.toHaveClass('text-text-primary');
});

// WID-021: a limited and a loading button were the same dimmed red.
test('a limited button is grey with a timer; a loading one keeps its colour', () => {
  const { rerender } = render(
    <Button variant="primary" rateLimitedUntil={Date.now() + 42_000}>
      Log in
    </Button>,
  );
  const button = screen.getByRole('button');
  expect(button).toHaveTextContent(/^Try again in 0:4\d$/);
  expect(button).toHaveClass('bg-surface-2');
  expect(button).not.toHaveClass('bg-accent-fill');
  expect(button.querySelector('[data-icon="timer"]')).not.toBeNull();

  rerender(
    <Button variant="primary" loading loadingLabel="Logging in">
      Log in
    </Button>,
  );
  expect(button).toHaveClass('bg-accent-fill', 'aria-disabled:not-aria-busy:opacity-55');
  expect(button).toHaveAttribute('aria-busy', 'true');
});
