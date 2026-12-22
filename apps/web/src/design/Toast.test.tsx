import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { Toast, ToastProvider, useToast, useToastLift } from './index.ts';

afterEach(() => vi.useRealTimers());

describe('C-TOAST', () => {
  test('is a status message that leaves after 6 s', () => {
    vi.useFakeTimers();
    const onDismiss = vi.fn();
    render(<Toast message="Added to watchlist" tone="success" onDismiss={onDismiss} />);

    expect(screen.getByRole('status')).toHaveTextContent('Added to watchlist');
    act(() => vi.advanceTimersByTime(5999));
    expect(onDismiss).not.toHaveBeenCalled();
    act(() => vi.advanceTimersByTime(1));
    expect(onDismiss).toHaveBeenCalled();
  });

  test('pauses while hovered or focused', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const onDismiss = vi.fn();
    render(
      <Toast
        message="Removed"
        onDismiss={onDismiss}
        action={{ label: 'Undo', onClick: () => {} }}
      />,
    );

    await user.hover(screen.getByRole('status'));
    act(() => vi.advanceTimersByTime(10_000));
    expect(onDismiss).not.toHaveBeenCalled();
    await user.unhover(screen.getByRole('status'));
    act(() => vi.advanceTimersByTime(6000));
    expect(onDismiss).toHaveBeenCalled();
  });

  test('its action runs and dismisses it', async () => {
    const onUndo = vi.fn();
    const onDismiss = vi.fn();
    render(
      <Toast message="Removed" onDismiss={onDismiss} action={{ label: 'Undo', onClick: onUndo }} />,
    );

    await userEvent.click(screen.getByRole('button', { name: 'Undo' }));
    expect(onUndo).toHaveBeenCalled();
    expect(onDismiss).toHaveBeenCalled();
  });

  test('useToast shows a toast from anywhere under the provider', async () => {
    function Page() {
      const toast = useToast();
      return (
        <button type="button" onClick={() => toast.show({ message: 'Saved.', testId: 'T' })}>
          Save
        </button>
      );
    }
    render(
      <ToastProvider>
        <Page />
      </ToastProvider>,
    );

    await userEvent.click(screen.getByRole('button', { name: 'Save' }));
    expect(screen.getByTestId('T')).toHaveTextContent('Saved.');
  });

  // RR-059: a toast is drawn on the page itself, above every pane, not inside the part of the
  // page that showed it (the sidebar's bell sat under the room info pane).
  test('is drawn at the top of the page, outside the part that showed it', () => {
    render(
      <div data-testid="sidebar" className="sticky z-30">
        <Toast message="You were removed" placement="corner" onDismiss={() => {}} />
      </div>,
    );
    const toast = screen.getByRole('status');
    expect(screen.getByTestId('sidebar')).not.toContainElement(toast);
    expect(toast.parentElement).toBe(document.body);
  });

  // RR-059: a page with a composer at the bottom lifts the toasts above it.
  test('a page can lift the toasts above its composer', () => {
    function Rooms() {
      useToastLift(true);
      return <Toast message="You joined the room" onDismiss={() => {}} />;
    }
    const { unmount } = render(<Rooms />);
    expect(screen.getByRole('status').className).toContain('var(--toast-lift');
    expect(document.documentElement.style.getPropertyValue('--toast-lift')).not.toBe('');
    unmount();
    expect(document.documentElement.style.getPropertyValue('--toast-lift')).toBe('');
  });
});
