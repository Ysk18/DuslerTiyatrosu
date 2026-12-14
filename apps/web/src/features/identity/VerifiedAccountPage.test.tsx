import type { Schemas } from '@solaris/api-types';
import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { identityRoutes } from './routes.tsx';

type Handler = (init: RequestInit) => Response | Promise<Response>;

/** A fake API: `fetch` answers from `routes` by "METHOD /path" and records the calls. */
function fakeApi(routes: Record<string, Handler>) {
  const calls: { key: string; body: unknown }[] = [];
  vi.stubGlobal(
    'fetch',
    vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
      const key = `${init.method ?? 'GET'} ${String(input)}`;
      calls.push({ key, body: init.body ? JSON.parse(String(init.body)) : undefined });
      const route = routes[key];
      return route ? route(init) : new Response('no such route in the test', { status: 404 });
    }),
  );
  return { calls, posts: () => calls.filter((call) => call.key.startsWith('POST')) };
}

const json =
  (body: unknown, status = 200) =>
  () =>
    Response.json(body, { status });
const error = (status: number, code: string, message = code) =>
  json({ error: { code, message } }, status);

type MyApplication = Schemas['MyApplication'];

const application = (over: Partial<MyApplication> = {}): MyApplication => ({
  id: '0b9f7a1e-0000-4000-8000-000000000001',
  account_type: 'film_club',
  description: 'We run weekly screenings and discussions in Kadıköy since 2017.',
  link: 'https://kadikoyfilmclub.org',
  status: 'pending',
  created_at: '2026-11-13T10:00:00Z',
  decided_at: null,
  rejection_reason: null,
  revoked_at: null,
  revocation_reason: null,
  ...over,
});

const me = (app: MyApplication | null) => json({ application: app });

function renderPage() {
  const router = createMemoryRouter(identityRoutes, { initialEntries: ['/settings/verified'] });
  render(<RouterProvider router={router} />);
  return router;
}

const description = () => screen.getByRole('textbox', { name: 'Description' });
const link = () => screen.getByRole('textbox', { name: 'Supporting link' });
const send = () => screen.getByRole('button', { name: 'Send application' });

async function fillForm() {
  await userEvent.click(screen.getByRole('radio', { name: /Independent cinema/ }));
  await userEvent.type(description(), '  A cinema with its own programme since 1998.  ');
  await userEvent.type(link(), 'https://example-cinema.org');
}

beforeEach(() => signIn('token'));
afterEach(() => signOutLocally());

test('signed out, Settings sends to Log in and the page calls nothing', async () => {
  signOutLocally();
  const api = fakeApi({});

  const router = renderPage();

  await vi.waitFor(() => expect(router.state.location.pathname).toBe('/login'));
  expect(router.state.location.search).toBe('?next=%2Fsettings%2Fverified');
  expect(api.calls.filter((call) => call.key.includes('/api/verification'))).toHaveLength(0);
});

test('without an application it explains the blue tick and opens the form (W-VERIFIED-01)', async () => {
  fakeApi({ 'GET /api/verification/me': me(null) });

  renderPage();

  expect(await screen.findByRole('heading', { name: 'The blue tick' })).toBeInTheDocument();
  expect(
    screen.getByText(
      'It shows people that a film club, cinema, festival or critic on Solaris is the real one.',
    ),
  ).toBeInTheDocument();
  const kinds = screen.getByRole('list', { name: "Who it's for" });
  expect(within(kinds).getAllByRole('listitem')).toHaveLength(4);
  expect(within(kinds).getByText('Festival')).toBeInTheDocument();
  const unlocks = screen.getByRole('list', { name: 'What it unlocks' });
  expect(
    within(unlocks).getByText('Create public rooms that anyone can find and join'),
  ).toBeInTheDocument();
  const doesNot = screen.getByRole('list', { name: "What it doesn't do" });
  expect(within(doesNot).getByText("It isn't for personal or fan accounts")).toBeInTheDocument();

  await userEvent.click(screen.getByRole('button', { name: 'Apply' }));

  expect(screen.getByRole('heading', { name: 'Apply for the blue tick' })).toBeInTheDocument();
  expect(screen.getAllByRole('radio')).toHaveLength(4);
  expect(
    screen.getByText('The Solaris team reviews each application by hand and may open your link.'),
  ).toBeInTheDocument();

  await userEvent.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(screen.getByRole('heading', { name: 'The blue tick' })).toBeInTheDocument();
});

test('the form says what is missing and sends nothing (W-VERIFIED-02 form errors)', async () => {
  const api = fakeApi({ 'GET /api/verification/me': me(null) });
  renderPage();
  await userEvent.click(await screen.findByRole('button', { name: 'Apply' }));

  await userEvent.type(link(), 'kadikoyfilmclub');
  await userEvent.click(send());

  expect(screen.getByText('Choose the kind of account.')).toBeInTheDocument();
  expect(
    screen.getByText('Tell us a little about the account. This field is required.'),
  ).toBeInTheDocument();
  expect(description()).toHaveAttribute('aria-invalid', 'true');
  expect(
    screen.getByText('Enter a full web address, like https://example.com'),
  ).toBeInTheDocument();
  expect(link()).toHaveAttribute('aria-invalid', 'true');
  expect(api.posts()).toHaveLength(0);
});

test('a description under 20 characters is too short, and the counter follows it', async () => {
  const api = fakeApi({ 'GET /api/verification/me': me(null) });
  renderPage();
  await userEvent.click(await screen.findByRole('button', { name: 'Apply' }));

  await userEvent.click(screen.getByRole('radio', { name: /Critic/ }));
  await userEvent.type(description(), 'I write reviews.');
  await userEvent.type(link(), 'https://reviews.example.org');
  expect(screen.getByText('16 / 1000')).toBeInTheDocument();
  await userEvent.click(send());

  expect(screen.getByText('Write at least 20 characters.')).toBeInTheDocument();
  expect(api.posts()).toHaveLength(0);
});

test('sending shows the application as sent (W-VERIFIED-03 pending)', async () => {
  const api = fakeApi({
    'GET /api/verification/me': me(null),
    'POST /api/verification/applications': (init) => {
      const body = JSON.parse(String(init.body)) as Schemas['ApplicationForm'];
      return Response.json(application({ ...body, created_at: '2026-12-02T09:00:00Z' }), {
        status: 201,
      });
    },
  });
  renderPage();
  await userEvent.click(await screen.findByRole('button', { name: 'Apply' }));

  await fillForm();
  await userEvent.click(send());

  expect(api.posts()).toEqual([
    {
      key: 'POST /api/verification/applications',
      body: {
        account_type: 'independent_cinema',
        description: 'A cinema with its own programme since 1998.',
        link: 'https://example-cinema.org',
      },
    },
  ]);
  expect(await screen.findByRole('heading', { name: 'Application sent' })).toBeInTheDocument();
  expect(screen.getByText('Independent cinema')).toBeInTheDocument();
  expect(screen.getByText('2 Dec 2026')).toBeInTheDocument();
});

test('a pending application shows its answers and the date it was sent', async () => {
  fakeApi({ 'GET /api/verification/me': me(application()) });

  renderPage();

  expect(await screen.findByRole('heading', { name: 'Application sent' })).toBeInTheDocument();
  expect(screen.getByText('PENDING')).toBeInTheDocument();
  expect(screen.getByText('Film club')).toBeInTheDocument();
  expect(
    screen.getByText('We run weekly screenings and discussions in Kadıköy since 2017.'),
  ).toBeInTheDocument();
  expect(screen.getByText('https://kadikoyfilmclub.org')).toBeInTheDocument();
  expect(screen.getByText('13 Nov 2026')).toBeInTheDocument();
  expect(
    screen.getByText(
      "We'll let you know when it's reviewed. Solaris works as usual in the meantime.",
    ),
  ).toBeInTheDocument();
  // The link is shown as text: it is the applicant's own, and admins open it, not this page.
  expect(
    screen.queryByRole('link', { name: 'https://kadikoyfilmclub.org' }),
  ).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Apply again' })).not.toBeInTheDocument();
});

test('an approved application says the account is verified', async () => {
  fakeApi({ 'GET /api/verification/me': me(application({ status: 'approved' })) });

  renderPage();

  expect(await screen.findByRole('heading', { name: "You're verified" })).toBeInTheDocument();
  expect(screen.getByText('VERIFIED')).toBeInTheDocument();
  expect(
    screen.getByText(
      'Your blue tick now shows next to your name everywhere on Solaris, and you can create public rooms.',
    ),
  ).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Apply again' })).not.toBeInTheDocument();
});

test('a rejected application shows the reason and applies again with the last answers', async () => {
  fakeApi({
    'GET /api/verification/me': me(
      application({
        status: 'rejected',
        decided_at: '2026-11-20T10:00:00Z',
        rejection_reason: "The link doesn't show that this account runs the club.",
      }),
    ),
  });

  renderPage();

  expect(
    await screen.findByRole('heading', { name: 'Not approved this time' }),
  ).toBeInTheDocument();
  expect(screen.getByText('NOT APPROVED')).toBeInTheDocument();
  expect(
    screen.getByText("The link doesn't show that this account runs the club."),
  ).toBeInTheDocument();
  expect(
    screen.getByText(
      "Thanks for applying. The team couldn't confirm the account from what was sent.",
    ),
  ).toBeInTheDocument();

  await userEvent.click(screen.getByRole('button', { name: 'Apply again' }));

  // W-VERIFIED-02 re-apply: the rejected card stays above the form, the answers are filled in.
  expect(screen.getByRole('heading', { name: 'Apply for the blue tick' })).toBeInTheDocument();
  expect(screen.getByText('NOT APPROVED · 20 Nov 2026')).toBeInTheDocument();
  expect(screen.getByRole('radio', { name: /Film club/ })).toBeChecked();
  expect(description()).toHaveValue(
    'We run weekly screenings and discussions in Kadıköy since 2017.',
  );
  expect(link()).toHaveValue('https://kadikoyfilmclub.org');
});

test('a rejection without a reason shows no reason line', async () => {
  fakeApi({ 'GET /api/verification/me': me(application({ status: 'rejected' })) });

  renderPage();

  expect(
    await screen.findByRole('heading', { name: 'Not approved this time' }),
  ).toBeInTheDocument();
  expect(screen.queryByText('REASON')).not.toBeInTheDocument();
});

test('a removed blue tick says what changes and offers to apply again', async () => {
  fakeApi({ 'GET /api/verification/me': me(application({ status: 'revoked' })) });

  renderPage();

  expect(
    await screen.findByRole('heading', { name: 'Your blue tick was removed' }),
  ).toBeInTheDocument();
  expect(screen.getByText('TICK REMOVED')).toBeInTheDocument();
  expect(
    screen.getByText(
      "Your account isn't verified any more, so you can't create new public rooms. Private rooms work as before.",
    ),
  ).toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Apply again' })).toBeInTheDocument();
});

test("a removed blue tick shows the admin's reason", async () => {
  fakeApi({
    'GET /api/verification/me': me(
      application({
        status: 'revoked',
        decided_at: '2026-11-14T10:00:00Z',
        revoked_at: '2026-12-01T10:00:00Z',
        revocation_reason: 'The club website no longer links to this account.',
      }),
    ),
  });

  renderPage();

  expect(await screen.findByText('REASON')).toBeInTheDocument();
  expect(screen.getByText('The club website no longer links to this account.')).toBeInTheDocument();
});

test('a conflict reads the status again instead of failing (409)', async () => {
  let current: MyApplication | null = null;
  fakeApi({
    'GET /api/verification/me': () => Response.json({ application: current }),
    'POST /api/verification/applications': () => {
      // Sent from another tab a moment ago.
      current = application();
      return Response.json({ error: { code: 'conflict', message: 'conflict' } }, { status: 409 });
    },
  });
  renderPage();
  await userEvent.click(await screen.findByRole('button', { name: 'Apply' }));
  await fillForm();

  await userEvent.click(send());

  expect(await screen.findByRole('heading', { name: 'Application sent' })).toBeInTheDocument();
});

test('a failed send keeps the answers and says so', async () => {
  fakeApi({
    'GET /api/verification/me': me(null),
    'POST /api/verification/applications': () => {
      throw new TypeError('Failed to fetch');
    },
  });
  renderPage();
  await userEvent.click(await screen.findByRole('button', { name: 'Apply' }));
  await fillForm();

  await userEvent.click(send());

  const alert = await screen.findByRole('alert');
  expect(within(alert).getByText("Couldn't send your application")).toBeInTheDocument();
  expect(
    within(alert).getByText('Your answers are kept. Check your connection and try again.'),
  ).toBeInTheDocument();
  expect(link()).toHaveValue('https://example-cinema.org');
});

test('a refusal from the server shows its message (422, 429)', async () => {
  fakeApi({
    'GET /api/verification/me': me(null),
    'POST /api/verification/applications': error(
      429,
      'rate_limited',
      'Too many applications today. Try again tomorrow.',
    ),
  });
  renderPage();
  await userEvent.click(await screen.findByRole('button', { name: 'Apply' }));
  await fillForm();

  await userEvent.click(send());

  expect(await screen.findByRole('alert')).toHaveTextContent(
    'Too many applications today. Try again tomorrow.',
  );
});

test('a failed status read says so', async () => {
  fakeApi({ 'GET /api/verification/me': error(500, 'internal') });

  renderPage();

  expect(
    await screen.findByText('Something went wrong. Please try again in a moment.'),
  ).toBeInTheDocument();
});
