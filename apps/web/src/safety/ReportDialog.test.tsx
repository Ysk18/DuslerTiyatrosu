import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { describe, expect, test, vi } from 'vitest';
import ReportDialog from './ReportDialog.tsx';
import { empty, failure, fakeApi } from '../test/api.ts';

const REPORT = 'POST /api/reports';
const reviewId = '0190e6c0-0000-7000-8000-0000000000e1';
const mert = { id: '0190e6c0-0000-7000-8000-0000000000b1', username: 'mertkareler' };

function renderReport(props: Partial<Parameters<typeof ReportDialog>[0]> = {}) {
  const onClose = vi.fn();
  const onBlocked = vi.fn();
  render(
    <ReportDialog
      target={{ kind: 'review', id: reviewId }}
      context="Review by @mertkareler on Past Lives"
      onClose={onClose}
      onBlocked={onBlocked}
      {...props}
    />,
  );
  return { onClose, onBlocked, dialog: screen.getByTestId('W-SAFETY-03') };
}

describe('W-SAFETY-03 · Report dialog', () => {
  test.each<[Schemas['ContentKind'], string]>([
    ['review', 'Report review'],
    ['list', 'Report list'],
    ['message', 'Report message'],
    ['room', 'Report room'],
    ['movie_night', 'Report Movie Night'],
    ['film_event', 'Report Film Event'],
  ])('the title names what is reported: %s', (kind, title) => {
    fakeApi({});
    renderReport({ target: { kind, id: reviewId } });

    expect(screen.getByRole('dialog', { name: title })).toBeInTheDocument();
  });

  test('a user is reported by name', () => {
    fakeApi({});
    renderReport({ target: { kind: 'user', id: mert.id }, username: 'mertkareler' });

    expect(screen.getByRole('dialog', { name: 'Report @mertkareler' })).toBeInTheDocument();
  });

  test('.report-review: the context, six reasons and an optional comment of up to 500', async () => {
    fakeApi({});
    const { dialog } = renderReport();

    expect(within(dialog).getByText('Review by @mertkareler on Past Lives')).toBeInTheDocument();
    const reasons = within(dialog).getByRole('radiogroup', { name: 'Reason' });
    expect(
      within(reasons)
        .getAllByRole('radio')
        .map((radio) => radio.closest('label')?.textContent),
    ).toEqual(['Spam', 'Harassment', 'Hate speech', 'Sexual content', 'Spoiler', 'Other']);
    const comment = within(dialog).getByTestId('W-SAFETY-03.comment');
    expect(comment).toHaveAttribute('placeholder', 'What happened? Moderators read this.');
    expect(comment).toHaveAttribute('maxlength', '500');
    expect(within(dialog).getByTestId('W-SAFETY-03.count')).toHaveTextContent('0 / 500');
    await userEvent.type(comment, 'Reveals the ending.');
    expect(within(dialog).getByTestId('W-SAFETY-03.count')).toHaveTextContent('19 / 500');
  });

  test('a reason test id is the visible row a user taps, not the hidden radio', async () => {
    fakeApi({});
    const { dialog } = renderReport();

    const spam = within(dialog).getByTestId('W-SAFETY-03.reason-spam');
    // The radio itself is visually hidden (sr-only): a browser driver cannot tap it.
    expect(spam).not.toHaveClass('sr-only');
    expect(spam).toHaveTextContent('Spam');
    await userEvent.click(spam);
    expect(within(dialog).getByRole('radio', { name: 'Spam' })).toBeChecked();
  });

  test('.report-message: the reported message is quoted with its author', () => {
    fakeApi({});
    const { dialog } = renderReport({
      target: { kind: 'message', id: reviewId },
      context: 'In Slow Cinema Club',
      quote: { text: 'You all have terrible taste.', author: 'Can Öztürk' },
    });

    expect(within(dialog).getByText('You all have terrible taste.')).toBeInTheDocument();
    expect(within(dialog).getByText('Can Öztürk')).toBeInTheDocument();
    expect(within(dialog).getByText('In Slow Cinema Club')).toBeInTheDocument();
  });

  test('Send without a reason asks for one and sends nothing', async () => {
    const server = fakeApi({ [REPORT]: empty(204) });
    const { dialog } = renderReport();

    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    expect(within(dialog).getByRole('alert')).toHaveTextContent('Choose a reason to send.');
    expect(server.count(REPORT)).toBe(0);
  });

  test('sends the target, the reason and the trimmed comment, then thanks', async () => {
    const server = fakeApi({ [REPORT]: empty(204) });
    const { dialog, onClose } = renderReport();

    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.reason-spoiler'));
    await userEvent.type(within(dialog).getByTestId('W-SAFETY-03.comment'), '  No spoiler tag.  ');
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    expect(await screen.findByRole('dialog', { name: 'Thanks for reporting' })).toBeInTheDocument();
    expect(
      screen.getByText("Moderators will review it. They won't know it was you."),
    ).toBeInTheDocument();
    expect(server.bodies(REPORT)).toEqual([
      { target: { kind: 'review', id: reviewId }, reason: 'spoiler', comment: 'No spoiler tag.' },
    ]);
    expect(screen.queryByTestId('W-SAFETY-03.also-block')).not.toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-SAFETY-03.done'));
    expect(onClose).toHaveBeenCalled();
  });

  test('an empty comment is sent as null', async () => {
    const server = fakeApi({ [REPORT]: empty(204) });
    const { dialog } = renderReport();

    await userEvent.click(within(dialog).getByRole('radio', { name: 'Hate speech' }));
    await userEvent.type(within(dialog).getByTestId('W-SAFETY-03.comment'), '   ');
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    await screen.findByRole('dialog', { name: 'Thanks for reporting' });
    expect(server.bodies(REPORT)).toEqual([
      { target: { kind: 'review', id: reviewId }, reason: 'hate_speech', comment: null },
    ]);
  });

  test('.thanks-also-block: Also block asks with the block dialog, then tells the page', async () => {
    fakeApi({ [REPORT]: empty(204), [`PUT /api/users/me/blocks/${mert.id}`]: empty(204) });
    const { dialog, onBlocked } = renderReport({ blockable: mert });

    await userEvent.click(within(dialog).getByRole('radio', { name: 'Harassment' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));
    const alsoBlock = await screen.findByTestId('W-SAFETY-03.also-block');
    expect(alsoBlock).toHaveTextContent('Also block @mertkareler');
    await userEvent.click(alsoBlock);

    const block = screen.getByRole('dialog', { name: 'Block @mertkareler?' });
    await userEvent.click(within(block).getByTestId('W-SAFETY-02.block'));
    await vi.waitFor(() => expect(onBlocked).toHaveBeenCalledWith('mertkareler'));
  });

  test('content that is gone or hidden cannot be reported', async () => {
    fakeApi({ [REPORT]: failure(404, 'not_found') });
    const { dialog } = renderReport();

    await userEvent.click(within(dialog).getByRole('radio', { name: 'Spam' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    expect(await within(dialog).findByRole('alert')).toHaveTextContent(
      'This content is no longer available.',
    );
    expect(
      within(dialog).getByText(
        "It may have been removed already, so there's nothing left to report.",
      ),
    ).toBeInTheDocument();
    expect(within(dialog).queryByTestId('W-SAFETY-03.send')).not.toBeInTheDocument();
  });

  test('too many reports waits for Retry-After', async () => {
    fakeApi({ [REPORT]: failure(429, 'rate_limited', 'too many', { 'Retry-After': '600' }) });
    const { dialog } = renderReport();

    await userEvent.click(within(dialog).getByRole('radio', { name: 'Spam' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    expect(await within(dialog).findByText('Try again in 10:00')).toBeDisabled();
  });

  test('a refused report shows the reason the server gives', async () => {
    fakeApi({ [REPORT]: failure(422, 'validation', 'you cannot report your own content') });
    const { dialog } = renderReport();

    await userEvent.click(within(dialog).getByRole('radio', { name: 'Other' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    expect(await within(dialog).findByRole('alert')).toHaveTextContent(
      'You cannot report your own content.',
    );
  });

  test('any other failure keeps the form to send again', async () => {
    const server = fakeApi({ [REPORT]: [failure(503, 'unknown'), empty(204)] });
    const { dialog } = renderReport();

    await userEvent.click(within(dialog).getByRole('radio', { name: 'Spam' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));
    expect(await within(dialog).findByRole('alert')).toHaveTextContent("Couldn't send. Try again.");
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    expect(await screen.findByRole('dialog', { name: 'Thanks for reporting' })).toBeInTheDocument();
    expect(server.count(REPORT)).toBe(2);
  });
});

describe('W-SAFETY-03 · focus and follow-ups (review fixes)', () => {
  /** A page with a Report button that opens the dialog, as the entry points do. */
  function Page(props: { blockable?: { id: string; username: string }; onBlocked?: () => void }) {
    const [open, setOpen] = useState(false);
    return (
      <>
        <button type="button" onClick={() => setOpen(true)}>
          Report
        </button>
        {open && (
          <ReportDialog
            target={{ kind: 'review', id: reviewId }}
            blockable={props.blockable}
            onBlocked={props.onBlocked}
            onClose={() => setOpen(false)}
          />
        )}
      </>
    );
  }

  async function sendReport() {
    await userEvent.click(screen.getByRole('button', { name: 'Report' }));
    await userEvent.click(screen.getByRole('radio', { name: 'Spam' }));
    await userEvent.click(screen.getByTestId('W-SAFETY-03.send'));
    await screen.findByRole('dialog', { name: 'Thanks for reporting' });
  }

  test('after Send and Done the focus returns to the Report button', async () => {
    fakeApi({ [REPORT]: empty(204) });
    render(<Page />);

    await sendReport();
    await userEvent.click(screen.getByTestId('W-SAFETY-03.done'));

    expect(screen.getByRole('button', { name: 'Report' })).toHaveFocus();
  });

  test('after Also block and Cancel the focus returns to the Report button', async () => {
    fakeApi({ [REPORT]: empty(204) });
    render(<Page blockable={mert} onBlocked={() => {}} />);

    await sendReport();
    await userEvent.click(screen.getByTestId('W-SAFETY-03.also-block'));
    await userEvent.click(screen.getByTestId('W-SAFETY-02.cancel'));

    expect(screen.getByRole('button', { name: 'Report' })).toHaveFocus();
  });

  test('a block without onBlocked still closes the dialog', async () => {
    fakeApi({ [REPORT]: empty(204), [`PUT /api/users/me/blocks/${mert.id}`]: empty(204) });
    render(<Page blockable={mert} />);

    await sendReport();
    await userEvent.click(screen.getByTestId('W-SAFETY-03.also-block'));
    await userEvent.click(screen.getByTestId('W-SAFETY-02.block'));

    await vi.waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  });

  test('when the content is gone, the focus moves to Cancel', async () => {
    fakeApi({ [REPORT]: failure(404, 'not_found') });
    const { dialog } = renderReport();

    await userEvent.click(within(dialog).getByRole('radio', { name: 'Spam' }));
    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));
    await within(dialog).findByRole('alert');

    expect(within(dialog).getByTestId('W-SAFETY-03.cancel')).toHaveFocus();
  });

  test('a missing reason is tied to the reason group', async () => {
    fakeApi({});
    const { dialog } = renderReport();

    await userEvent.click(within(dialog).getByTestId('W-SAFETY-03.send'));

    const reasons = within(dialog).getByRole('radiogroup', { name: 'Reason' });
    expect(reasons).toHaveAttribute('aria-invalid', 'true');
    expect(reasons).toHaveAccessibleDescription('Choose a reason to send.');
  });
});
