import { act, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, expect, test, vi } from 'vitest';
import { appRoutes } from '../../app/router.tsx';
import {
  blockedDomain,
  failure,
  reply,
  requestedPaths,
  sentBody,
  settings,
  signInAs,
  stubApi,
} from './testing.ts';

function open(path = '/moderation/domains') {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

const DOMAINS = '/api/moderation/domains';
const SETTINGS = '/api/moderation/settings';

const list = {
  entries: [
    blockedDomain('betking.example'),
    blockedDomain('tix-free.example', { added_by: null, added_by_name: 'burak' }),
  ],
};

test('W-MOD-07: blocked domains are listed with who added them; subdomains are included', async () => {
  signInAs('moderator');
  stubApi({ [DOMAINS]: list, [SETTINGS]: settings() });

  open();

  expect(await screen.findByTestId('W-MOD-07')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'Blocked domains' })).toBeInTheDocument();
  const row = await screen.findByTestId('W-MOD-07.entry-tix-free.example');
  expect(row).toHaveTextContent('tix-free.example');
  expect(row).toHaveTextContent('and subdomains');
  expect(row).toHaveTextContent('burak (deleted)');
  expect(
    screen.getByText('Domain only, without https:// or a path. Subdomains are included.'),
  ).toBeInTheDocument();
});

test('adding a domain puts it first and says new content is refused', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({
    [DOMAINS]: list,
    [`POST ${DOMAINS}`]: reply(201, blockedDomain('cheap-reels.example')),
    [SETTINGS]: settings(),
  });

  open();
  await screen.findByTestId('W-MOD-07.entry-betking.example');
  await user.type(screen.getByTestId('W-MOD-07.domain'), ' cheap-reels.example ');
  await user.click(screen.getByTestId('W-MOD-07.add'));

  expect(sentBody(fetchMock, `POST ${DOMAINS}`)).toEqual({ domain: 'cheap-reels.example' });
  expect(await screen.findByRole('status')).toHaveTextContent(
    'cheap-reels.example is blocked. New content with links to it is refused.',
  );
  const rows = screen.getAllByTestId(/^W-MOD-07\.entry-/);
  expect(rows[0]).toHaveAttribute('data-testid', 'W-MOD-07.entry-cheap-reels.example');
  expect(screen.getByTestId('W-MOD-07.domain')).toHaveValue('');
});

test('something that is not a domain shows the server’s reason on the field', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  stubApi({
    [DOMAINS]: list,
    [`POST ${DOMAINS}`]: failure(
      422,
      'validation',
      'Enter a domain like example.com, without https:// or a path.',
    ),
    [SETTINGS]: settings(),
  });

  open();
  await screen.findByTestId('W-MOD-07.entry-betking.example');
  await user.type(screen.getByTestId('W-MOD-07.domain'), 'https://betking.example/promo');
  await user.click(screen.getByTestId('W-MOD-07.add'));

  expect(await screen.findByTestId('W-MOD-07.error')).toHaveTextContent(
    'Enter a domain like example.com, without https:// or a path.',
  );
  expect(screen.getByTestId('W-MOD-07.domain')).toHaveAttribute('aria-invalid', 'true');
});

test('an empty domain is refused before asking the server', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({ [DOMAINS]: list, [SETTINGS]: settings() });

  open();
  await screen.findByTestId('W-MOD-07.entry-betking.example');
  await user.click(screen.getByTestId('W-MOD-07.add'));

  expect(screen.getByTestId('W-MOD-07.error')).toHaveTextContent(
    'Enter a domain like example.com, without https:// or a path.',
  );
  expect(requestedPaths(fetchMock)).not.toContain(`POST ${DOMAINS}`);
});

test('removing a domain asks first, then allows it again', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  const fetchMock = stubApi({
    [DOMAINS]: list,
    [`DELETE ${DOMAINS}/tix-free.example`]: reply(204),
    [SETTINGS]: settings(),
  });

  open();
  const row = await screen.findByTestId('W-MOD-07.entry-tix-free.example');
  await user.click(within(row).getByRole('button', { name: 'Remove tix-free.example' }));

  const dialog = screen.getByRole('dialog', { name: 'Remove tix-free.example?' });
  expect(dialog).toHaveTextContent(
    'Links to tix-free.example and its subdomains will be allowed again in new content. Removed content stays removed.',
  );
  await user.click(within(dialog).getByRole('button', { name: 'Remove domain' }));

  expect(requestedPaths(fetchMock)).toContain(`DELETE ${DOMAINS}/tix-free.example`);
  expect(await screen.findByRole('status')).toHaveTextContent(
    'tix-free.example is allowed again in new content.',
  );
  expect(screen.queryByTestId('W-MOD-07.entry-tix-free.example')).not.toBeInTheDocument();
});

test('an empty list says so', async () => {
  signInAs('moderator');
  stubApi({ [DOMAINS]: { entries: [] }, [SETTINGS]: settings() });

  open();

  expect(await screen.findByText('No domains are blocked.')).toBeInTheDocument();
});

test('a user who is not staff is told the page is for Moderators and Admins', async () => {
  stubApi({
    [DOMAINS]: failure(403, 'forbidden', 'Forbidden.'),
    [SETTINGS]: failure(403, 'forbidden', 'Forbidden.'),
  });

  open();

  expect(await screen.findByRole('heading', { name: 'Moderators only' })).toBeInTheDocument();
});

afterEach(() => {
  vi.useRealTimers();
});

test('W-MOD-07.scanning-existing-content: a new domain is searched for in stored content (FR-15.4)', async () => {
  signInAs('moderator');
  stubApi({
    [DOMAINS]: { entries: [blockedDomain('betking.example', { scanning: true })] },
    [SETTINGS]: settings(),
  });

  open();

  const banner = await screen.findByTestId('W-MOD-07.scanning');
  expect(banner).toHaveTextContent('Scanning existing content for betking.example…');
  expect(banner).toHaveTextContent(
    'New content is refused already. Stored reviews, messages, profiles and events that link to it are added to the queue as they are found. This can take a few minutes; you can leave this page.',
  );
});

test('the page looks again while a scan runs and says how many items it queued', async () => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] });
  signInAs('moderator');
  const answers: Record<string, unknown> = {
    [DOMAINS]: { entries: [blockedDomain('betking.example', { scanning: true })] },
    [SETTINGS]: settings(),
  };
  const fetchMock = stubApi(answers);

  open();
  await screen.findByTestId('W-MOD-07.scanning');
  answers[DOMAINS] = {
    entries: [blockedDomain('betking.example', { scanning: false, scan_queued: 4 })],
  };
  act(() => {
    vi.advanceTimersByTime(15_000);
  });

  const finished = await screen.findByTestId('W-MOD-07.scan-finished');
  expect(finished).toHaveTextContent('Scan finished: 4 items added to the queue');
  expect(within(finished).getByRole('link', { name: 'Open queue' })).toHaveAttribute(
    'href',
    '/moderation',
  );
  expect(screen.queryByTestId('W-MOD-07.scanning')).not.toBeInTheDocument();
  const looks = requestedPaths(fetchMock).filter((path) => path === DOMAINS).length;
  act(() => {
    vi.advanceTimersByTime(60_000);
  });
  expect(requestedPaths(fetchMock).filter((path) => path === DOMAINS)).toHaveLength(looks);
});

test('a domain blocked here starts its scan on the page', async () => {
  const user = userEvent.setup();
  signInAs('moderator');
  stubApi({
    [DOMAINS]: list,
    [`POST ${DOMAINS}`]: reply(201, blockedDomain('cheap-reels.example', { scanning: true })),
    [SETTINGS]: settings(),
  });

  open();
  await screen.findByTestId('W-MOD-07.entry-betking.example');
  expect(screen.queryByTestId('W-MOD-07.scanning')).not.toBeInTheDocument();
  await user.type(screen.getByTestId('W-MOD-07.domain'), 'cheap-reels.example');
  await user.click(screen.getByTestId('W-MOD-07.add'));

  expect(await screen.findByTestId('W-MOD-07.scanning')).toHaveTextContent(
    'Scanning existing content for cheap-reels.example…',
  );
});
