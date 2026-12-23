import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test } from 'vitest';
import { signOutLocally } from '../../../api/session.ts';
import { admin, empty, fakeApi, failure, json, moderator } from '../../../test/api.ts';
import { renderApp } from '../../../test/render.tsx';
import { blockedDomain, LONG, staffShell, wordEntry } from '../testing.ts';

afterEach(() => signOutLocally());

const KUMAR = wordEntry();
const BAHIS = wordEntry({
  id: '01900000-0000-7000-8000-000000000a02',
  word: 'bahis',
  action: 'block',
});
const CASINO = wordEntry({
  id: '01900000-0000-7000-8000-000000000a03',
  list: 'en',
  word: 'casino',
});
const TR_LIST = 'GET /api/moderation/words?list=tr';
const EN_LIST = 'GET /api/moderation/words?list=en';

describe('W-MOD-06 Word lists', () => {
  test('shows the Turkish list with its entries; the tabs switch lists', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR, BAHIS] }),
      [EN_LIST]: json({ list: 'en', entries: [CASINO] }),
    });
    const router = renderApp('/moderation/words', { as: moderator() });

    const entry = await screen.findByTestId(`W-MOD-06.entry-${KUMAR.id}`);
    expect(entry).toHaveTextContent('kumar');
    expect(entry).toHaveTextContent('Flag');
    expect(entry).toHaveTextContent('bkoc');
    expect(screen.getByTestId(`W-MOD-06.entry-${BAHIS.id}`)).toHaveTextContent('Block');
    expect(screen.getByTestId('W-MOD-06.count')).toHaveTextContent('2 entries');
    expect(screen.getByTestId('W-MOD-06.tab-tr')).toHaveAttribute('aria-current', 'page');

    await userEvent.click(screen.getByTestId('W-MOD-06.tab-en'));

    expect(router.state.location.pathname).toBe('/moderation/words/en');
    expect(await screen.findByTestId(`W-MOD-06.entry-${CASINO.id}`)).toBeInTheDocument();
  });

  test('adds a word as Block, says so and highlights it', async () => {
    const added = wordEntry({ id: 'new-1', list: 'en', word: 'free tickets', action: 'block' });
    const api = fakeApi({
      ...staffShell(),
      [EN_LIST]: json({ list: 'en', entries: [CASINO] }),
      'POST /api/moderation/words': json(added, 201),
    });
    renderApp('/moderation/words/en', { as: moderator() });

    await userEvent.type(await screen.findByTestId('W-MOD-06.word'), 'free tickets');
    await userEvent.click(screen.getByTestId('W-MOD-06.action-block'));
    await userEvent.click(screen.getByTestId('W-MOD-06.add'));

    expect(await screen.findByTestId('W-MOD-06.status')).toHaveTextContent(
      '“free tickets” added to the English list as Block. It applies to new content now.',
    );
    expect(screen.getByTestId('W-MOD-06.entry-new-1')).toHaveAttribute('aria-current', 'true');
    expect(api.bodies('POST /api/moderation/words')).toEqual([
      { list: 'en', word: 'free tickets', action: 'block' },
    ]);
    expect(screen.getByTestId('W-MOD-06.word')).toHaveValue('');
  });

  test('a duplicate word is refused and the existing entry is highlighted', async () => {
    fakeApi({
      ...staffShell(),
      [EN_LIST]: json({ list: 'en', entries: [CASINO] }),
      'POST /api/moderation/words': failure(
        409,
        'conflict',
        '"Casino" is already on the English list (Flag).',
      ),
    });
    renderApp('/moderation/words/en', { as: moderator() });

    await userEvent.type(await screen.findByTestId('W-MOD-06.word'), 'Casino');
    await userEvent.click(screen.getByTestId('W-MOD-06.add'));

    expect(await screen.findByTestId('W-MOD-06.error')).toHaveTextContent(
      '"Casino" is already on the English list (Flag).',
    );
    expect(screen.getByTestId(`W-MOD-06.entry-${CASINO.id}`)).toHaveAttribute(
      'aria-current',
      'true',
    );
  });

  test('an empty word asks for one', async () => {
    const api = fakeApi({ ...staffShell(), [TR_LIST]: json({ list: 'tr', entries: [] }) });
    renderApp('/moderation/words', { as: moderator() });

    await userEvent.click(await screen.findByTestId('W-MOD-06.add'));

    expect(screen.getByTestId('W-MOD-06.error')).toHaveTextContent('Type a word or phrase.');
    expect(api.count('POST /api/moderation/words')).toBe(0);
    expect(screen.getByTestId('W-MOD-06.empty')).toHaveTextContent('The Turkish list is empty.');
  });

  test('search narrows the list; Remove asks first and removes the word', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR, BAHIS] }),
      [`DELETE /api/moderation/words/${KUMAR.id}`]: empty(204),
    });
    renderApp('/moderation/words', { as: moderator() });

    await userEvent.type(await screen.findByTestId('W-MOD-06.search'), 'kum');
    expect(screen.queryByTestId(`W-MOD-06.entry-${BAHIS.id}`)).not.toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-06.count')).toHaveTextContent('1 of 2');
    await userEvent.click(screen.getByTestId('W-MOD-06.remove'));
    const dialog = screen.getByTestId('W-MOD-06.remove-dialog');
    expect(dialog).toHaveTextContent('Remove “kumar” from the Turkish list?');
    expect(dialog).toHaveTextContent('New content with this word will no longer be flagged.');
    await userEvent.click(within(dialog).getByTestId('W-MOD-06.remove-dialog.confirm'));

    expect(await screen.findByTestId('W-MOD-06.status')).toHaveTextContent(
      '“kumar” removed from the Turkish list.',
    );
    expect(screen.queryByTestId('W-MOD-06.remove')).not.toBeInTheDocument();
  });

  test('Cancel keeps the word', async () => {
    const api = fakeApi({ ...staffShell(), [TR_LIST]: json({ list: 'tr', entries: [KUMAR] }) });
    renderApp('/moderation/words', { as: moderator() });

    await userEvent.click(await screen.findByTestId('W-MOD-06.remove'));
    await userEvent.click(screen.getByTestId('W-MOD-06.remove-dialog.cancel'));

    expect(screen.queryByTestId('W-MOD-06.remove-dialog')).not.toBeInTheDocument();
    expect(screen.getByTestId(`W-MOD-06.entry-${KUMAR.id}`)).toBeInTheDocument();
    expect(api.count(`DELETE /api/moderation/words/${KUMAR.id}`)).toBe(0);
  });

  test('the Action of an entry can be changed', async () => {
    const api = fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR] }),
      [`PATCH /api/moderation/words/${KUMAR.id}`]: json({ ...KUMAR, action: 'block' }),
    });
    renderApp('/moderation/words', { as: moderator() });

    await userEvent.click(
      await screen.findByRole('button', { name: 'Change the action of “kumar”' }),
    );
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Block' }));

    expect(await screen.findByTestId('W-MOD-06.status')).toHaveTextContent(
      '“kumar” is now Block on the Turkish list.',
    );
    expect(api.bodies(`PATCH /api/moderation/words/${KUMAR.id}`)).toEqual([{ action: 'block' }]);
  });

  // #377 review: a failure was shown in the green success banner.
  test('a failed change or removal is shown as an error, not as a success', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR] }),
      [`PATCH /api/moderation/words/${KUMAR.id}`]: failure(
        500,
        'internal',
        'Something went wrong.',
      ),
      [`DELETE /api/moderation/words/${KUMAR.id}`]: failure(500, 'internal', 'Still wrong.'),
    });
    renderApp('/moderation/words', { as: moderator() });

    await userEvent.click(
      await screen.findByRole('button', { name: 'Change the action of “kumar”' }),
    );
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Block' }));
    const changed = await screen.findByTestId('W-MOD-06.status');
    expect(changed).toHaveTextContent('Something went wrong.');
    expect(changed).toHaveAttribute('role', 'alert');

    await userEvent.click(screen.getByTestId('W-MOD-06.remove'));
    await userEvent.click(
      within(screen.getByTestId('W-MOD-06.remove-dialog')).getByTestId(
        'W-MOD-06.remove-dialog.confirm',
      ),
    );
    await waitFor(() =>
      expect(screen.getByTestId('W-MOD-06.status')).toHaveTextContent('Still wrong.'),
    );
    expect(screen.getByTestId('W-MOD-06.status')).toHaveAttribute('role', 'alert');
  });

  test('a saved change is shown as a success', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR] }),
      [`PATCH /api/moderation/words/${KUMAR.id}`]: json({ ...KUMAR, action: 'block' }),
    });
    renderApp('/moderation/words', { as: moderator() });

    await userEvent.click(
      await screen.findByRole('button', { name: 'Change the action of “kumar”' }),
    );
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Block' }));

    expect(await screen.findByTestId('W-MOD-06.status')).toHaveAttribute('role', 'status');
  });

  test('a failed load says so; a 403 shows not found; a long word renders', async () => {
    fakeApi({ ...staffShell(), [TR_LIST]: failure(500, 'internal') });
    renderApp('/moderation/words', { as: moderator() });
    expect(await screen.findByTestId('W-MOD-06.error-load')).toBeInTheDocument();
    signOutLocally();

    fakeApi({ ...staffShell(), [TR_LIST]: failure(403, 'forbidden') });
    renderApp('/moderation/words', { as: moderator() });
    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });

  test('a long word renders', async () => {
    const long = wordEntry({ word: LONG });
    fakeApi({ ...staffShell(), [TR_LIST]: json({ list: 'tr', entries: [long] }) });
    renderApp('/moderation/words', { as: moderator() });

    expect(await screen.findByTestId(`W-MOD-06.entry-${long.id}`)).toHaveTextContent(LONG);
  });
});

describe('W-MOD-07 Blocked domains', () => {
  const SEEDED = blockedDomain();

  test('lists the blocked domains', async () => {
    fakeApi({ ...staffShell(), 'GET /api/moderation/domains': json({ entries: [SEEDED] }) });
    renderApp('/moderation/domains', { as: moderator() });

    const entry = await screen.findByTestId('W-MOD-07.entry-tix-free.example');
    expect(entry).toHaveTextContent('tix-free.example');
    expect(entry).toHaveTextContent('and subdomains');
    expect(entry).toHaveTextContent('bkoc');
  });

  test('something that is not a domain is refused before it is sent', async () => {
    const api = fakeApi({
      ...staffShell(),
      'GET /api/moderation/domains': json({ entries: [SEEDED] }),
    });
    renderApp('/moderation/domains', { as: moderator() });

    await userEvent.type(
      await screen.findByTestId('W-MOD-07.domain'),
      'https://betking.example/promo',
    );
    await userEvent.click(screen.getByTestId('W-MOD-07.add'));

    expect(screen.getByTestId('W-MOD-07.error')).toHaveTextContent(
      'Enter a domain like example.com, without https:// or a path.',
    );
    expect(api.count('POST /api/moderation/domains')).toBe(0);
  });

  test('blocks a domain, shows the scan, and allows it again after a confirmation', async () => {
    const added = blockedDomain({ domain: 'betking.example', scanning: true });
    const api = fakeApi({
      ...staffShell(),
      'GET /api/moderation/domains': json({ entries: [SEEDED] }),
      'POST /api/moderation/domains': json(added, 201),
      'DELETE /api/moderation/domains/betking.example': empty(204),
    });
    renderApp('/moderation/domains', { as: moderator() });

    await userEvent.type(await screen.findByTestId('W-MOD-07.domain'), 'betking.example');
    await userEvent.click(screen.getByTestId('W-MOD-07.add'));

    expect(await screen.findByTestId('W-MOD-07.status')).toHaveTextContent(
      'betking.example is blocked. New content with links to it is refused.',
    );
    expect(screen.getByTestId('W-MOD-07.scanning')).toHaveTextContent(
      'Scanning existing content for betking.example…',
    );
    expect(api.bodies('POST /api/moderation/domains')).toEqual([{ domain: 'betking.example' }]);

    await userEvent.click(screen.getAllByTestId('W-MOD-07.remove')[0]);
    const dialog = screen.getByTestId('W-MOD-07.remove-dialog');
    expect(dialog).toHaveTextContent('Remove betking.example?');
    expect(dialog).toHaveTextContent(
      'Links to betking.example and its subdomains will be allowed again in new content.',
    );
    await userEvent.click(within(dialog).getByTestId('W-MOD-07.remove-dialog.confirm'));

    expect(await screen.findByTestId('W-MOD-07.status')).toHaveTextContent(
      'betking.example is allowed again in new content.',
    );
    expect(screen.getByTestId('W-MOD-07.entry-tix-free.example')).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.queryByTestId('W-MOD-07.entry-betking.example')).not.toBeInTheDocument(),
    );
    // RR-068: the focus goes to the next row, not to the page.
    await waitFor(() =>
      expect(
        within(screen.getByTestId('W-MOD-07.entry-tix-free.example')).getByTestId(
          'W-MOD-07.remove',
        ),
      ).toHaveFocus(),
    );
  });

  // #377 review: a failed removal was shown in the green success banner.
  test('a failed removal is shown as an error and keeps the domain', async () => {
    fakeApi({
      ...staffShell(),
      'GET /api/moderation/domains': json({ entries: [SEEDED] }),
      [`DELETE /api/moderation/domains/${SEEDED.domain}`]: failure(
        500,
        'internal',
        'Something went wrong.',
      ),
    });
    renderApp('/moderation/domains', { as: moderator() });

    await userEvent.click(await screen.findByTestId('W-MOD-07.remove'));
    await userEvent.click(
      within(screen.getByTestId('W-MOD-07.remove-dialog')).getByTestId(
        'W-MOD-07.remove-dialog.confirm',
      ),
    );

    const status = await screen.findByTestId('W-MOD-07.status');
    expect(status).toHaveTextContent('Something went wrong.');
    expect(status).toHaveAttribute('role', 'alert');
    expect(screen.getByTestId(`W-MOD-07.entry-${SEEDED.domain}`)).toBeInTheDocument();
  });

  test('no blocked domains says so', async () => {
    fakeApi({ ...staffShell(), 'GET /api/moderation/domains': json({ entries: [] }) });
    renderApp('/moderation/domains', { as: moderator() });

    expect(await screen.findByTestId('W-MOD-07.empty')).toHaveTextContent(
      'No domains are blocked.',
    );
  });

  test('a 403 shows the not-found page', async () => {
    fakeApi({ ...staffShell(), 'GET /api/moderation/domains': failure(403, 'forbidden') });
    renderApp('/moderation/domains', { as: moderator() });

    expect(await screen.findByTestId('W-SYSTEM-01')).toBeInTheDocument();
  });
});

describe('W-MOD-08 Moderation settings', () => {
  test('an Admin turns flag-only mode on after a confirmation', async () => {
    const api = fakeApi({
      ...staffShell(),
      'PUT /api/moderation/settings': json({
        flag_only: true,
        changed_at: '2026-11-14T10:20:00Z',
        changed_by_name: 'bkoc',
      }),
    });
    renderApp('/moderation/settings', { as: admin() });

    expect(await screen.findByTestId('W-MOD-08.state')).toHaveTextContent(
      'Off · content that breaks the lists is refused, with the reason shown to the author',
    );
    await userEvent.click(screen.getByTestId('W-MOD-08.switch'));
    const dialog = screen.getByTestId('W-MOD-08.turn-on-dialog');
    expect(dialog).toHaveTextContent('Turn on flag-only mode?');
    expect(dialog).toHaveTextContent('Every match is flagged and sent to the queue instead.');
    await userEvent.click(within(dialog).getByTestId('W-MOD-08.turn-on-dialog.confirm'));

    expect(await screen.findByTestId('C-BANNER.flag-only')).toBeInTheDocument();
    expect(screen.getByTestId('W-MOD-08.switch')).toHaveAttribute('aria-checked', 'true');
    expect(screen.getByTestId('W-MOD-08.state')).toHaveTextContent('turned on by bkoc');
    expect(api.bodies('PUT /api/moderation/settings')).toEqual([{ flag_only: true }]);
  });

  test('Cancel leaves the mode off', async () => {
    const api = fakeApi(staffShell());
    renderApp('/moderation/settings', { as: admin() });

    await userEvent.click(await screen.findByTestId('W-MOD-08.switch'));
    await userEvent.click(screen.getByTestId('W-MOD-08.turn-on-dialog.cancel'));

    expect(screen.getByTestId('W-MOD-08.switch')).toHaveAttribute('aria-checked', 'false');
    expect(api.count('PUT /api/moderation/settings')).toBe(0);
  });

  test('a Moderator sees the mode but cannot change it', async () => {
    fakeApi(staffShell());
    renderApp('/moderation/settings', { as: moderator() });

    const toggle = await screen.findByTestId('W-MOD-08.switch');
    expect(toggle).toHaveAttribute('aria-disabled', 'true');
    expect(screen.getByTestId('W-MOD-08.state')).toHaveTextContent(
      'Only Admins can change this. You can see its current state.',
    );
    await userEvent.click(toggle);
    expect(screen.queryByTestId('W-MOD-08.turn-on-dialog')).not.toBeInTheDocument();
  });

  test('a failed settings load says so', async () => {
    fakeApi({ ...staffShell(), 'GET /api/moderation/settings': failure(500, 'internal') });
    renderApp('/moderation/settings', { as: admin() });

    expect(await screen.findByTestId('W-MOD-08.error')).toBeInTheDocument();
  });
});

describe('W-MOD-06 after an action', () => {
  const POST = 'POST /api/moderation/words';
  const ISIK = wordEntry({ id: 'w-isik', word: 'ışık' });
  const ICKILI = wordEntry({ id: 'w-ickili', word: 'içkili' });

  // WST-033: the Action filter would hide the word just added.
  test('a new word is shown although the Action filter was on', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR, BAHIS] }),
      [POST]: json(ISIK, 201),
    });
    renderApp('/moderation/words/tr', { as: moderator() });
    await userEvent.click(await screen.findByTestId('W-MOD-06.action-filter'));
    await userEvent.click(await screen.findByRole('menuitem', { name: 'Block' }));
    await userEvent.type(screen.getByTestId('W-MOD-06.word'), 'ışık');
    await userEvent.click(screen.getByTestId('W-MOD-06.add'));

    expect(await screen.findByTestId('W-MOD-06.entry-w-isik')).toHaveAttribute(
      'aria-current',
      'true',
    );
  });

  // WST-034.
  test('after a removal the focus is on the row that took its place', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR, BAHIS] }),
      [`DELETE /api/moderation/words/${KUMAR.id}`]: empty(204),
    });
    renderApp('/moderation/words/tr', { as: moderator() });
    const row = await screen.findByTestId(`W-MOD-06.entry-${KUMAR.id}`);
    await userEvent.click(within(row).getByTestId('W-MOD-06.remove'));
    expect(screen.getByTestId('W-MOD-06.remove-dialog')).toHaveTextContent('Word lists');
    await userEvent.click(screen.getByTestId('W-MOD-06.remove-dialog.confirm'));

    const next = screen.getByTestId(`W-MOD-06.entry-${BAHIS.id}`);
    await waitFor(() => expect(within(next).getByTestId('W-MOD-06.remove')).toHaveFocus());
  });

  // WST-035: the server folds I and İ the Turkish way, so the page does too.
  test('search and the duplicate highlight know the Turkish I and İ', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR, ISIK, ICKILI] }),
      [POST]: failure(409, 'conflict', '“içkili” is already on the Turkish list (Flag).'),
    });
    renderApp('/moderation/words/tr', { as: moderator() });
    await userEvent.type(await screen.findByTestId('W-MOD-06.search'), 'IŞIK');
    expect(screen.getByTestId('W-MOD-06.entry-w-isik')).toBeInTheDocument();
    expect(screen.queryByTestId(`W-MOD-06.entry-${KUMAR.id}`)).not.toBeInTheDocument();

    await userEvent.type(screen.getByTestId('W-MOD-06.word'), 'İÇKİLİ');
    await userEvent.click(screen.getByTestId('W-MOD-06.add'));
    // The search is cleared, so the entry it points at can be seen.
    expect(await screen.findByTestId('W-MOD-06.entry-w-ickili')).toHaveAttribute(
      'aria-current',
      'true',
    );
  });

  // WST-036: only the result of the last action.
  test('removing a word clears the error of the add before it', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR, ISIK] }),
      [POST]: failure(409, 'conflict', '“ışık” is already on the Turkish list (Flag).'),
      'DELETE /api/moderation/words/w-isik': empty(204),
    });
    renderApp('/moderation/words/tr', { as: moderator() });
    await userEvent.type(await screen.findByTestId('W-MOD-06.word'), 'ışık');
    await userEvent.click(screen.getByTestId('W-MOD-06.add'));
    expect(await screen.findByTestId('W-MOD-06.error')).toBeInTheDocument();
    await userEvent.click(
      within(screen.getByTestId('W-MOD-06.entry-w-isik')).getByTestId('W-MOD-06.remove'),
    );
    await userEvent.click(screen.getByTestId('W-MOD-06.remove-dialog.confirm'));

    expect(await screen.findByTestId('W-MOD-06.status')).toHaveTextContent('removed');
    expect(screen.queryByTestId('W-MOD-06.error')).not.toBeInTheDocument();
  });

  // WST-038.
  test('both tabs count their entries', async () => {
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR, BAHIS] }),
      [EN_LIST]: json({ list: 'en', entries: [CASINO] }),
    });
    renderApp('/moderation/words/tr', { as: moderator() });

    await waitFor(() => expect(screen.getByTestId('W-MOD-06.tab-en')).toHaveTextContent('1'));
    expect(screen.getByTestId('W-MOD-06.tab-tr')).toHaveTextContent('2');
  });

  // WST-064, the same cause in the other staff dialogs.
  test('the Remove dialog stays while the word is being removed', async () => {
    let answer!: (response: Response) => void;
    fakeApi({
      ...staffShell(),
      [TR_LIST]: json({ list: 'tr', entries: [KUMAR] }),
      [`DELETE /api/moderation/words/${KUMAR.id}`]: () =>
        new Promise<Response>((resolve) => (answer = resolve)),
    });
    renderApp('/moderation/words/tr', { as: moderator() });
    await userEvent.click(await screen.findByTestId('W-MOD-06.remove'));
    await userEvent.click(screen.getByTestId('W-MOD-06.remove-dialog.confirm'));
    await userEvent.keyboard('{Escape}');
    expect(screen.getByTestId('W-MOD-06.remove-dialog')).toBeInTheDocument();

    answer(new Response(null, { status: 204 }));
    await waitFor(() =>
      expect(screen.queryByTestId('W-MOD-06.remove-dialog')).not.toBeInTheDocument(),
    );
  });
});

describe('W-MOD-07 after an action', () => {
  // WST-036.
  test('removing a domain clears the error of the add before it', async () => {
    const tix = blockedDomain({ domain: 'tix-free.example' });
    fakeApi({
      ...staffShell(),
      'GET /api/moderation/domains': json({ entries: [tix] }),
      'DELETE /api/moderation/domains/tix-free.example': empty(204),
    });
    renderApp('/moderation/domains', { as: moderator() });
    await userEvent.type(await screen.findByTestId('W-MOD-07.domain'), 'not a domain');
    await userEvent.click(screen.getByTestId('W-MOD-07.add'));
    expect(screen.getByTestId('W-MOD-07.error')).toBeInTheDocument();
    await userEvent.click(screen.getByTestId('W-MOD-07.remove'));
    await userEvent.click(screen.getByTestId('W-MOD-07.remove-dialog.confirm'));

    expect(await screen.findByTestId('W-MOD-07.status')).toHaveTextContent('allowed again');
    expect(screen.queryByTestId('W-MOD-07.error')).not.toBeInTheDocument();
  });
});
