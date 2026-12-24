import { render, screen } from '@testing-library/react';
import { describe, expect, test } from 'vitest';
import { GoogleProblemBanner } from './GoogleSignIn.tsx';

describe('GoogleProblemBanner', () => {
  test.each([
    [42, 'Try again in 42 seconds.'],
    [60, 'Try again in 1 minute.'],
    [900, 'Try again in 15 minutes.'],
  ])('a rate-limited Google sign-in names the Retry-After wait (UI-122): %i s', (seconds, text) => {
    render(
      <GoogleProblemBanner
        testId="W-AUTH-02.banner"
        problem={{ kind: 'limited', retryAfterSeconds: seconds }}
        limited
      />,
    );

    const banner = screen.getByTestId('W-AUTH-02.banner');
    expect(banner).toHaveTextContent('Too many attempts');
    expect(banner).toHaveTextContent(text);
    expect(banner).not.toHaveTextContent('paused');
  });
});
