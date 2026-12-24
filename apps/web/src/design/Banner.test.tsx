import { render, screen } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { Banner, Button } from './index.ts';

describe('C-BANNER', () => {
  test('the bar across the content is a polite status', () => {
    render(<Banner kind="offline">You're offline.</Banner>);
    expect(screen.getByRole('status')).toHaveTextContent("You're offline.");
  });

  test('the inline card has a title, a body and an action; a problem is an alert', () => {
    render(
      <Banner
        variant="inline"
        tone="danger"
        icon="error"
        title="Couldn't sign in with Google"
        action={<Button variant="secondary">Try again</Button>}
        testId="W-AUTH-02.google-failed"
      >
        Something went wrong on the way.
      </Banner>,
    );

    const card = screen.getByRole('alert');
    expect(card).toHaveAttribute('data-testid', 'W-AUTH-02.google-failed');
    expect(card).toHaveTextContent("Couldn't sign in with Google");
    expect(card).toHaveTextContent('Something went wrong on the way.');
    expect(card.querySelector('[data-icon="error"]')).not.toBeNull();
    expect(screen.getByRole('button', { name: 'Try again' })).toBeInTheDocument();
  });

  test('an inline note that is not a problem is a status', () => {
    render(
      <Banner variant="inline" tone="neutral" title="You're in your browser.">
        Log in here to continue.
      </Banner>,
    );
    expect(screen.getByRole('status')).toHaveTextContent("You're in your browser.");
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });
});
