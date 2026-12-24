import type { Schemas } from '@solaris/api-types';
import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { fakeApi, failure, type Handler, json, moderator } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { decision, ITEM_ID, itemDetail, moderatedUser, queueItem, staffShell } from '../testing.ts';

afterEach(() => signOutLocally());

const DECIDE = `POST /api/moderation/queue/${ITEM_ID}/decision`;
const MESSAGE = queueItem({
  target: { kind: 'message', id: '01900000-0000-7000-8000-0000000000e3' },
  text: 'a rude word here',
  report_reasons: ['harassment'],
});
const NIGHT = queueItem({
  target: { kind: 'movie_night', id: '01900000-0000-7000-8000-0000000000e2' },
  author_name: 'promo_night',
  text: 'Sunday double feature?',
});
const IN_ROOM: Schemas['ItemContext'] = {
  room: { id: 'r-1', kind: 'private', name: 'Horror Thursdays' },
  around: [
    {
      id: 'm-1',
      author_id: null,
      author_name: 'mertkaya',
      sent_at: new Date(2026, 10, 12, 22, 16).toISOString(),
      text: 'a rude word here',
      deleted: false,
      removed: false,
      target: true,
    },
  ],
  review: null,
  screening: null,
};

async function openDialog(
  key: 'r' | 's',
  item = MESSAGE,
  detail: Partial<Schemas['QueueItemDetail']> = {},
  answer: Handler = json(decision()),
) {
  const api = fakeApi({
    ...staffShell(),
    'GET /api/moderation/queue': json({ items: [item], next: null, total: 1 }),
    [`GET /api/moderation/queue/${ITEM_ID}`]: json(itemDetail(item, detail)),
    [DECIDE]: answer,
  });
  renderApp('/moderation', { as: moderator(), width: 1440 });
  await userEvent.click(await screen.findByTestId(`W-MOD-01.open-${ITEM_ID}`));
  await within(await screen.findByTestId('W-MOD-01.panel')).findByText('zeynep');
  await userEvent.keyboard(key);
  return { api, dialog: await screen.findByRole('dialog') };
}

describe('W-MOD-02 Remove dialog', () => {
  // WST-010 and WST-011.
  test('names the message with its room and time, and says the reporters are told', async () => {
    const { dialog } = await openDialog('r', MESSAGE, { context: IN_ROOM });

    expect(dialog).toHaveTextContent('Message by @mertkaya');
    expect(dialog).toHaveTextContent('Horror Thursdays · Thu 12 Nov 22:16');
    expect(dialog).toHaveTextContent(
      'with your reason. Reporters are told their report was reviewed.',
    );
  });

  test('names a Movie Night by its title', async () => {
    const { dialog } = await openDialog('r', NIGHT);
    expect(dialog).toHaveTextContent('“Sunday double feature?” by @promo_night');
  });

  test('a veiled title stays covered', async () => {
    const list = queueItem({ text: 'an offensive title', report_reasons: ['hate_speech'] });
    const { dialog } = await openDialog('r', list);
    expect(dialog).toHaveTextContent('List by @mertkaya');
    expect(dialog).not.toHaveTextContent('an offensive title');
  });

  // WST-012.
  test('a missing reason moves the focus to the reasons and colours their label', async () => {
    const { api } = await openDialog('r');
    await userEvent.click(screen.getByTestId('W-MOD-02.confirm'));

    expect(screen.getByTestId('W-MOD-02.reason-spam')).toHaveFocus();
    expect(screen.getByText(/Reason/, { selector: 'legend' })).toHaveClass('text-danger-text');
    expect(api.count(DECIDE)).toBe(0);
  });

  // WST-064: the removal is on its way, so closing the dialog would only hide it.
  test('stays open while the removal is saved', async () => {
    let answer!: (response: Response) => void;
    const slow = () => new Promise<Response>((resolve) => (answer = resolve));
    await openDialog('r', MESSAGE, {}, slow);
    await userEvent.click(screen.getByTestId('W-MOD-02.reason-spam'));
    await userEvent.click(screen.getByTestId('W-MOD-02.confirm'));

    expect(screen.getByTestId('W-MOD-02.cancel')).toBeDisabled();
    await userEvent.keyboard('{Escape}');
    expect(screen.getByTestId('W-MOD-02')).toBeInTheDocument();

    answer(Response.json(decision()));
    await waitFor(() => expect(screen.queryByTestId('W-MOD-02')).not.toBeInTheDocument());
  });

  // WST-065.
  test('a role taken away meanwhile is said in words', async () => {
    await openDialog('r', MESSAGE, {}, failure(403, 'forbidden', 'forbidden'));
    await userEvent.click(screen.getByTestId('W-MOD-02.reason-spam'));
    await userEvent.click(screen.getByTestId('W-MOD-02.confirm'));

    expect(await screen.findByTestId('W-MOD-02.error')).toHaveTextContent(
      "You can't do this. Reload the page to see what changed.",
    );
  });
});

describe('W-MOD-03 Suspend author dialog', () => {
  // WST-013.
  test('shows the person, the role and the earlier suspensions', async () => {
    const author = moderatedUser({ display_name: 'Mert Kaya', suspensions: 1 });
    const { dialog } = await openDialog('s', MESSAGE, { author });

    expect(dialog).toHaveTextContent('Mert Kaya · @mertkaya');
    expect(dialog).toHaveTextContent('User · 1 earlier suspension');
    expect(dialog).not.toHaveTextContent('Message by');
  });

  test('a missing reason moves the focus to the reasons', async () => {
    await openDialog('s');
    await userEvent.click(screen.getByTestId('W-MOD-03.confirm'));
    expect(screen.getByTestId('W-MOD-03.reason-spam')).toHaveFocus();
  });
});
