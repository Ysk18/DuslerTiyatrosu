import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import GoogleButton from './GoogleButton.tsx';
import { fakeGoogle, TEST_GOOGLE_CLIENT_ID } from '../test/google.ts';

const SCRIPT = 'https://accounts.google.com/gsi/client';

afterEach(() => {
  document.head.querySelectorAll(`script[src="${SCRIPT}"]`).forEach((script) => script.remove());
});

describe('C-GOOGLE-BUTTON · Google Identity Services', () => {
  test('without a client id nothing is shown and Google is not loaded', () => {
    vi.stubEnv('VITE_GOOGLE_CLIENT_ID', '');
    const { container } = render(<GoogleButton testId="x.google" onCredential={vi.fn()} />);

    expect(container).toBeEmptyDOMElement();
    expect(document.head.querySelector(`script[src="${SCRIPT}"]`)).toBeNull();
  });

  test("renders Google's own dark pill button and hands over the ID token", async () => {
    const gis = fakeGoogle('the-id-token');
    const onCredential = vi.fn();
    render(<GoogleButton testId="x.google" text="signup_with" onCredential={onCredential} />);

    await userEvent.click(await screen.findByRole('button', { name: 'Sign up with Google' }));

    expect(onCredential).toHaveBeenCalledWith('the-id-token');
    expect(gis.id.initialize).toHaveBeenCalledWith(
      expect.objectContaining({ client_id: TEST_GOOGLE_CLIENT_ID, ux_mode: 'popup' }),
    );
    expect(gis.id.renderButton).toHaveBeenCalledWith(
      screen.getByTestId('x.google'),
      expect.objectContaining({
        theme: 'filled_black',
        shape: 'pill',
        text: 'signup_with',
        locale: 'en',
      }),
    );
    // Google's frame draws on its own light canvas: no white box around it on the dark page.
    expect(screen.getByTestId('x.google')).toHaveStyle({ colorScheme: 'light' });
  });

  // WID-004: a button measured on a wide window made a narrower page scroll sideways.
  test('is drawn again at the new width after the window changed', async () => {
    let column = 380;
    vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockImplementation(() => column);
    const gis = fakeGoogle();
    const { unmount } = render(<GoogleButton testId="x.google" onCredential={vi.fn()} />);
    await screen.findByRole('button', { name: 'Sign in with Google' });

    column = 312;
    window.dispatchEvent(new Event('resize'));
    window.dispatchEvent(new Event('resize'));
    await vi.waitFor(() => expect(gis.id.renderButton).toHaveBeenCalledTimes(2));
    expect(gis.id.renderButton).toHaveBeenLastCalledWith(
      expect.anything(),
      expect.objectContaining({ width: 312 }),
    );

    column = 200;
    window.dispatchEvent(new Event('resize'));
    unmount();
    await new Promise((done) => setTimeout(done, 200));
    expect(gis.id.renderButton).toHaveBeenCalledTimes(2);
    vi.restoreAllMocks();
  });

  test('the button mounted last receives the token', async () => {
    fakeGoogle('t');
    const first = vi.fn();
    const second = vi.fn();
    const { rerender } = render(<GoogleButton testId="x.google" onCredential={first} />);
    rerender(<GoogleButton testId="x.google" onCredential={second} />);

    await userEvent.click(await screen.findByRole('button', { name: 'Sign in with Google' }));

    expect(first).not.toHaveBeenCalled();
    expect(second).toHaveBeenCalledWith('t');
  });

  test('loads the Google script once when it is not there yet', async () => {
    vi.stubEnv('VITE_GOOGLE_CLIENT_ID', TEST_GOOGLE_CLIENT_ID);
    render(<GoogleButton testId="x.google" onCredential={vi.fn()} />);

    const script = document.head.querySelector<HTMLScriptElement>(`script[src="${SCRIPT}"]`);
    expect(script).not.toBeNull();
    expect(script?.async).toBe(true);
    // The script arrives.
    const gis = fakeGoogle();
    await act(async () => {
      script?.dispatchEvent(new Event('load'));
    });

    expect(await screen.findByRole('button', { name: 'Sign in with Google' })).toBeInTheDocument();
    expect(gis.id.renderButton).toHaveBeenCalledTimes(1);
    expect(document.head.querySelectorAll(`script[src="${SCRIPT}"]`)).toHaveLength(1);
  });

  test('when the script cannot load, the page is told and nothing is shown', async () => {
    vi.stubEnv('VITE_GOOGLE_CLIENT_ID', TEST_GOOGLE_CLIENT_ID);
    const onUnavailable = vi.fn();
    render(<GoogleButton testId="x.google" onCredential={vi.fn()} onUnavailable={onUnavailable} />);

    await act(async () => {
      document.head.querySelector(`script[src="${SCRIPT}"]`)?.dispatchEvent(new Event('error'));
    });

    expect(onUnavailable).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId('x.google')).not.toBeInTheDocument();
  });
});
