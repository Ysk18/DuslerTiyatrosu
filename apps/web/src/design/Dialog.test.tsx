import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { describe, expect, test, vi } from 'vitest';
import { Button, Confirmation, Dialog } from './index.ts';

function Opener({ onClose }: { onClose?: () => void }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button type="button" onClick={() => setOpen(true)}>
        Open
      </button>
      {open && (
        <Dialog
          title="Log film"
          testId="W-DIARY-01"
          onClose={() => {
            onClose?.();
            setOpen(false);
          }}
          actions={<Button onClick={() => setOpen(false)}>Save</Button>}
        >
          <label>
            Review
            <textarea />
          </label>
        </Dialog>
      )}
    </>
  );
}

describe('C-DIALOG', () => {
  test('is a modal dialog named by its title, with the focus inside', async () => {
    render(<Opener />);
    await userEvent.click(screen.getByRole('button', { name: 'Open' }));

    const dialog = screen.getByRole('dialog', { name: 'Log film' });
    expect(dialog).toHaveAttribute('aria-modal', 'true');
    expect(dialog).toHaveAttribute('data-testid', 'W-DIARY-01');
    expect(screen.getByRole('textbox', { name: 'Review' })).toHaveFocus();
  });

  test('traps the focus: Tab from the last control goes back to the first', async () => {
    render(<Opener />);
    await userEvent.click(screen.getByRole('button', { name: 'Open' }));
    const dialog = screen.getByRole('dialog');
    const focusable = dialog.querySelectorAll<HTMLElement>('textarea, button');
    const first = focusable[0];
    const last = focusable[focusable.length - 1];

    last.focus();
    await userEvent.tab();
    expect(first).toHaveFocus();
    await userEvent.tab({ shift: true });
    expect(last).toHaveFocus();
  });

  test('Esc closes it and the focus returns to the opener', async () => {
    const onClose = vi.fn();
    render(<Opener onClose={onClose} />);
    const opener = screen.getByRole('button', { name: 'Open' });
    await userEvent.click(opener);

    await userEvent.keyboard('{Escape}');

    expect(onClose).toHaveBeenCalled();
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(opener).toHaveFocus();
  });

  test('has a labelled close button', async () => {
    const onClose = vi.fn();
    render(<Opener onClose={onClose} />);
    await userEvent.click(screen.getByRole('button', { name: 'Open' }));

    expect(screen.getByRole('button', { name: 'Close' })).toHaveAttribute(
      'data-testid',
      'W-DIARY-01.close',
    );
    await userEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(onClose).toHaveBeenCalled();
  });
});

describe('C-CONFIRMATION', () => {
  test('asks a question, focuses Cancel first, and the verb is the destructive confirm', async () => {
    const onConfirm = vi.fn();
    const onCancel = vi.fn();
    render(
      <Confirmation
        title="Block @deniz?"
        text="They won't be told."
        confirmLabel="Block"
        destructive
        onConfirm={onConfirm}
        onCancel={onCancel}
        testId="W-SAFETY-02"
      />,
    );

    expect(screen.getByRole('dialog', { name: 'Block @deniz?' })).toBeInTheDocument();
    const cancel = screen.getByRole('button', { name: 'Cancel' });
    expect(cancel).toHaveFocus();
    const confirm = screen.getByRole('button', { name: 'Block' });
    expect(confirm).toHaveAttribute('data-variant', 'destructive-confirm');

    await userEvent.click(confirm);
    expect(onConfirm).toHaveBeenCalled();
    await userEvent.click(cancel);
    expect(onCancel).toHaveBeenCalled();
  });

  // The page scrolled no more after a review: two dialogs closed in the order they opened, and
  // the second put back the `hidden` the first had set.
  test('the page scrolls again when the last dialog closes, in any order', () => {
    function Two({ a, b }: { a: boolean; b: boolean }) {
      return (
        <>
          {a && <Dialog title="First" onClose={() => {}} />}
          {b && <Dialog title="Second" onClose={() => {}} />}
        </>
      );
    }
    const { rerender } = render(<Two a={false} b={false} />);
    rerender(<Two a b={false} />);
    expect(document.body.style.overflow).toBe('hidden');
    rerender(<Two a b />);
    rerender(<Two a={false} b />);
    expect(document.body.style.overflow).toBe('hidden');
    rerender(<Two a={false} b={false} />);
    expect(document.body.style.overflow).toBe('');
    // A dialog and the confirmation over it closing together (Discard).
    rerender(<Two a b />);
    rerender(<Two a={false} b={false} />);
    expect(document.body.style.overflow).toBe('');
  });
});
