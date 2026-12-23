import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import BlockDialog from './BlockDialog.tsx';
import { empty, failure, fakeApi } from '../test/api.ts';

const deniz = { id: '0190e6c0-0000-7000-8000-0000000000d1', username: 'denizfilm' };
const BLOCK = `PUT /api/users/me/blocks/${deniz.id}`;

function renderDialog() {
  const onClose = vi.fn();
  const onBlocked = vi.fn();
  render(<BlockDialog user={deniz} onClose={onClose} onBlocked={onBlocked} />);
  return { onClose, onBlocked, dialog: screen.getByTestId('W-SAFETY-02') };
}

test('W-SAFETY-02: asks with the consequences, Block is the destructive confirm', () => {
  fakeApi({});
  const { dialog } = renderDialog();

  expect(dialog).toBe(screen.getByRole('dialog', { name: 'Block @denizfilm?' }));
  expect(
    within(dialog).getByText(
      "They can't contact you or see your cinema while signed in, and you won't see theirs. In a group room, its owner and room moderators still see your messages there. They won't be told. You can unblock them later in Settings → Blocked users.",
    ),
  ).toBeInTheDocument();
  expect(within(dialog).getByTestId('W-SAFETY-02.cancel')).toHaveTextContent('Cancel');
  expect(within(dialog).getByTestId('W-SAFETY-02.block')).toHaveTextContent('Block');
});

test('W-SAFETY-02: Block sends the block and tells the page', async () => {
  const server = fakeApi({ [BLOCK]: empty(204) });
  const { dialog, onBlocked } = renderDialog();

  await userEvent.click(within(dialog).getByTestId('W-SAFETY-02.block'));

  await vi.waitFor(() => expect(onBlocked).toHaveBeenCalledWith('denizfilm'));
  expect(server.count(BLOCK)).toBe(1);
});

test('W-SAFETY-02: Cancel closes without sending', async () => {
  const server = fakeApi({ [BLOCK]: empty(204) });
  const { dialog, onClose } = renderDialog();

  await userEvent.click(within(dialog).getByTestId('W-SAFETY-02.cancel'));

  expect(onClose).toHaveBeenCalled();
  expect(server.count(BLOCK)).toBe(0);
});

test('W-SAFETY-02: an account that is gone is no longer available', async () => {
  fakeApi({ [BLOCK]: failure(404, 'not_found') });
  const { dialog, onBlocked } = renderDialog();

  await userEvent.click(within(dialog).getByTestId('W-SAFETY-02.block'));

  expect(await within(dialog).findByRole('alert')).toHaveTextContent(
    'This content is no longer available.',
  );
  expect(within(dialog).queryByTestId('W-SAFETY-02.block')).not.toBeInTheDocument();
  expect(onBlocked).not.toHaveBeenCalled();
});

test('W-SAFETY-02: too many blocks waits for Retry-After', async () => {
  fakeApi({ [BLOCK]: failure(429, 'rate_limited', 'too many', { 'Retry-After': '75' }) });
  const { dialog } = renderDialog();

  await userEvent.click(within(dialog).getByTestId('W-SAFETY-02.block'));

  const button = await within(dialog).findByText('Try again in 1:15');
  expect(button.closest('button')).toBeDisabled();
});

test('W-SAFETY-02: any other failure says so and keeps Block', async () => {
  fakeApi({ [BLOCK]: failure(500, 'internal') });
  const { dialog } = renderDialog();

  await userEvent.click(within(dialog).getByTestId('W-SAFETY-02.block'));

  expect(await within(dialog).findByRole('alert')).toHaveTextContent("Couldn't send. Try again.");
  expect(within(dialog).getByTestId('W-SAFETY-02.block')).toBeEnabled();
});

test('W-SAFETY-02: when the account is gone, the focus moves to Cancel', async () => {
  fakeApi({ [BLOCK]: failure(404, 'not_found') });
  const { dialog } = renderDialog();

  await userEvent.click(within(dialog).getByTestId('W-SAFETY-02.block'));
  await within(dialog).findByRole('alert');

  expect(within(dialog).getByTestId('W-SAFETY-02.cancel')).toHaveFocus();
});
