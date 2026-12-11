import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { fakeSockets } from '../../test/fakeSocket.ts';
import { when } from './format.ts';
import { screeningsRoutes } from './routes.tsx';
import {
  awaitingPickNight,
  cem,
  failure,
  fakeApi,
  fallenLeavesPage,
  filmSearch,
  inTurn,
  json,
  noContent,
  scheduledNight,
  sequence,
  ticket,
  TICKET,
  votingNight,
} from './testing.ts';

const NIGHT = 'GET /api/movie-nights/n-friday';

function renderNight() {
  const router = createMemoryRouter(screeningsRoutes, {
    initialEntries: ['/movie-nights/n-friday'],
  });
  render(<RouterProvider router={router} />);
  return router;
}

beforeEach(() => {
  signIn('token');
  // Only `Date` is faked, so the countdown is stable and Testing Library's timers still run.
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date('2026-12-03T18:00:00Z'));
});
afterEach(() => {
  signOutLocally();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test('asks a signed-out visitor to log in', () => {
  signOutLocally();
  fakeApi({});

  renderNight();

  expect(screen.getByText('Log in to see this Movie Night.')).toBeInTheDocument();
});

test('a night the viewer may not see is not available', async () => {
  fakeApi({ [NIGHT]: failure(404, 'not_found', 'Not found.') });

  renderNight();

  expect(await screen.findByText('This Movie Night is not available.')).toBeInTheDocument();
});

test('while voting it shows the night, its people and the candidates with my votes', async () => {
  fakeApi({ [NIGHT]: json(votingNight) });

  renderNight();

  const page = await screen.findByTestId('W-NIGHT-04');
  expect(within(page).getByRole('heading', { name: 'Friday sci-fi' })).toBeInTheDocument();
  expect(within(page).getByRole('link', { name: 'Back to the room' })).toHaveAttribute(
    'href',
    '/rooms/r-club',
  );
  expect(within(page).getByText('1 of 3 voted')).toBeInTheDocument();
  expect(within(page).getByText('Voting closes in 2 h')).toBeInTheDocument();
  const people = within(page).getByRole('list', { name: 'Participants' });
  expect(within(people).getByText('deniz')).toBeInTheDocument();
  expect(within(people).getByLabelText('Verified')).toBeInTheDocument();

  const winter = within(page).getByTestId('W-NIGHT-04.candidate-265177');
  expect(within(winter).getByText('Winter Sleep')).toBeInTheDocument();
  expect(within(winter).getByText('2014 · 196 min')).toBeInTheDocument();
  expect(within(winter).getByText('Added by deniz')).toBeInTheDocument();
  expect(within(winter).getByRole('button', { name: 'Yes to Winter Sleep' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  const leaves = within(page).getByTestId('W-NIGHT-04.candidate-986280');
  expect(within(leaves).getByText('Suggested for the group')).toBeInTheDocument();
  expect(within(leaves).getByRole('button', { name: 'No to Fallen Leaves' })).toHaveAttribute(
    'aria-pressed',
    'false',
  );
});

test('a vote is sent and the night is read again', async () => {
  const voted = {
    ...votingNight,
    candidates: votingNight.candidates.map((c) =>
      c.film.id === 986280 ? { ...c, my_vote: false } : c,
    ),
  };
  const calls = fakeApi({
    [NIGHT]: sequence(json(votingNight), json(voted)),
    'PUT /api/movie-nights/n-friday/votes/986280': noContent(),
  });
  const user = userEvent.setup();

  renderNight();
  await user.click(await screen.findByRole('button', { name: 'No to Fallen Leaves' }));

  expect(calls.bodyOf('PUT /api/movie-nights/n-friday/votes/986280')).toEqual({ yes: false });
  expect(await screen.findByRole('button', { name: 'No to Fallen Leaves' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
});

test('a participant adds a film from the search, and a refusal shows the reason', async () => {
  const calls = fakeApi({
    [NIGHT]: json(votingNight),
    'GET /api/films?q=Perfect': json(filmSearch),
    'POST /api/movie-nights/n-friday/candidates': sequence(
      noContent(),
      failure(422, 'validation', 'This film is already a candidate.'),
    ),
  });
  const user = userEvent.setup();

  renderNight();
  await user.type(await screen.findByLabelText('Add a film'), 'Perfect');
  await user.click(screen.getByRole('button', { name: 'Search' }));
  await user.click(await screen.findByRole('button', { name: 'Add Perfect Days (2023)' }));

  expect(calls.bodyOf('POST /api/movie-nights/n-friday/candidates')).toEqual({ film: 976893 });

  await user.click(screen.getByRole('button', { name: 'Search' }));
  await user.click(await screen.findByRole('button', { name: 'Add Perfect Days (2023)' }));
  expect(await screen.findByRole('alert')).toHaveTextContent('This film is already a candidate.');
});

test('a member who is not a participant joins; nobody else sees vote buttons', async () => {
  const outsider = {
    ...votingNight,
    me: { participant: false, can_manage: false, can_pick: false },
  };
  const calls = fakeApi({
    [NIGHT]: sequence(json(outsider), json(votingNight)),
    'PUT /api/movie-nights/n-friday/participation': noContent(),
  });
  const user = userEvent.setup();

  renderNight();
  await screen.findByTestId('W-NIGHT-04');
  expect(screen.queryByRole('button', { name: /^Yes to/ })).not.toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Cancel night' })).not.toBeInTheDocument();
  await user.click(screen.getByTestId('W-NIGHT-04.join'));

  expect(calls.keys()).toContain('PUT /api/movie-nights/n-friday/participation');
  expect(await screen.findByTestId('W-NIGHT-04.leave')).toBeInTheDocument();
});

test('the last participant is told that leaving cancels the night', async () => {
  const alone = {
    ...votingNight,
    participant_count: 1,
    participants: [votingNight.participants[0]],
  };
  const calls = fakeApi({
    [NIGHT]: json(alone),
    'DELETE /api/movie-nights/n-friday/participation': noContent(),
  });
  const user = userEvent.setup();

  renderNight();
  await user.click(await screen.findByTestId('W-NIGHT-04.leave'));

  const dialog = screen.getByRole('dialog', { name: 'Leave this Movie Night?' });
  expect(dialog).toHaveTextContent("You're the last one, so it will be cancelled.");
  await user.click(within(dialog).getByRole('button', { name: 'Leave' }));
  expect(calls.keys()).toContain('DELETE /api/movie-nights/n-friday/participation');
});

test('the creator cancels the night after confirming', async () => {
  const calls = fakeApi({
    [NIGHT]: json(votingNight),
    'POST /api/movie-nights/n-friday/cancel': json({
      ...votingNight,
      state: 'cancelled',
      cancelled: 'creator',
    }),
  });
  const user = userEvent.setup();

  renderNight();
  await user.click(await screen.findByRole('button', { name: 'Cancel night' }));
  const dialog = screen.getByRole('dialog', { name: 'Cancel this Movie Night?' });
  expect(dialog).toHaveTextContent('Participants will be told.');
  await user.click(within(dialog).getByRole('button', { name: 'Cancel night' }));

  expect(calls.keys()).toContain('POST /api/movie-nights/n-friday/cancel');
  expect(await screen.findByText('Cancelled by its creator.')).toBeInTheDocument();
});

test('the creator moves the start and the deadline while voting is open', async () => {
  const calls = fakeApi({
    [NIGHT]: json(votingNight),
    'PATCH /api/movie-nights/n-friday': json({ ...votingNight, time_changed: true }),
  });
  const user = userEvent.setup();

  renderNight();
  await user.click(await screen.findByRole('button', { name: 'Change time' }));
  const start = screen.getByLabelText('Starts');
  await user.clear(start);
  await user.type(start, '2026-12-05T21:00');
  await user.click(screen.getByRole('button', { name: 'Save time' }));

  const body = calls.bodyOf('PATCH /api/movie-nights/n-friday') as Record<string, string>;
  expect(new Date(body.starts_at).getTime()).toBe(new Date(2026, 11, 5, 21, 0).getTime());
  expect(new Date(body.voting_deadline).getTime()).toBe(
    new Date(votingNight.voting_deadline).getTime(),
  );
  expect(await screen.findByText('Time changed')).toBeInTheDocument();
});

test('a time in the past is refused before anything is sent', async () => {
  const calls = fakeApi({ [NIGHT]: json(votingNight) });
  const user = userEvent.setup();

  renderNight();
  await user.click(await screen.findByRole('button', { name: 'Change time' }));
  const start = screen.getByLabelText('Starts');
  await user.clear(start);
  await user.type(start, '2026-12-02T21:00');
  await user.click(screen.getByRole('button', { name: 'Save time' }));

  expect(await screen.findByText('Pick a time in the future.')).toBeInTheDocument();
  expect(calls.keys()).not.toContain('PATCH /api/movie-nights/n-friday');
});

test('nobody said yes: the creator picks, the others see who picks', async () => {
  const calls = fakeApi({
    [NIGHT]: sequence(json(awaitingPickNight), json(scheduledNight)),
    'POST /api/movie-nights/n-friday/pick': noContent(),
    'GET /api/films/986280': json(fallenLeavesPage),
  });
  const user = userEvent.setup();

  renderNight();
  expect(await screen.findByText('Nobody said yes. ada picks the film.')).toBeInTheDocument();
  await user.click(screen.getByRole('radio', { name: /Fallen Leaves/ }));
  await user.click(screen.getByRole('button', { name: 'Pick Fallen Leaves' }));

  expect(calls.bodyOf('POST /api/movie-nights/n-friday/pick')).toEqual({ film: 986280 });
  expect(await screen.findByTestId('W-NIGHT-05')).toBeInTheDocument();
});

test('a participant who may not pick only waits', async () => {
  fakeApi({
    [NIGHT]: json({
      ...awaitingPickNight,
      me: { participant: true, can_manage: false, can_pick: false },
    }),
  });

  renderNight();

  expect(await screen.findByText('Nobody said yes. ada picks the film.')).toBeInTheDocument();
  expect(screen.queryByRole('radio')).not.toBeInTheDocument();
});

test('a decided night shows the winner, the countdown and where to watch', async () => {
  fakeApi({ [NIGHT]: json(scheduledNight), 'GET /api/films/986280': json(fallenLeavesPage) });

  renderNight();

  const result = await screen.findByTestId('W-NIGHT-05');
  expect(within(result).getByRole('heading', { name: 'Fallen Leaves' })).toBeInTheDocument();
  expect(within(result).getByRole('timer')).toHaveTextContent('Starts in 1 d');
  const netflix = await within(result).findByRole('link', { name: 'Netflix (opens in a new tab)' });
  expect(netflix).toHaveAttribute('href', 'https://www.netflix.com/search?q=Fallen');
  expect(netflix).toHaveAttribute('rel', 'noopener noreferrer');
});

test('a live night says so', async () => {
  fakeApi({
    [NIGHT]: json({ ...scheduledNight, state: 'live' }),
    'GET /api/films/986280': json(fallenLeavesPage),
  });

  renderNight();

  expect(await screen.findByText('Now playing')).toBeInTheDocument();
});

test('names hidden from the viewer are left out, the counts stay', async () => {
  fakeApi({ [NIGHT]: json({ ...votingNight, participants: [cem] }) });

  renderNight();

  const people = await screen.findByRole('list', { name: 'Participants' });
  expect(within(people).getAllByRole('listitem')).toHaveLength(1);
  expect(screen.getByText('3 participants')).toBeInTheDocument();
});

test('a participant who does not manage the night reports it from the ⋯ menu', async () => {
  const calls = fakeApi({
    [NIGHT]: json({
      ...votingNight,
      me: { participant: true, can_manage: false, can_pick: false, can_report: true },
    }),
    'POST /api/reports': noContent(),
  });
  const user = userEvent.setup();

  renderNight();
  await user.click(await screen.findByTestId('W-NIGHT-04.more'));
  await user.click(screen.getByTestId('W-NIGHT-04.more.report'));
  const dialog = screen.getByRole('dialog', { name: 'Report Movie Night' });
  expect(within(dialog).getByText('Friday sci-fi')).toBeInTheDocument();
  await user.click(within(dialog).getByRole('radio', { name: 'Spam' }));
  await user.click(within(dialog).getByTestId('W-SAFETY-03.send'));

  expect(await screen.findByRole('dialog', { name: 'Thanks for reporting' })).toBeInTheDocument();
  expect(calls.bodyOf('POST /api/reports')).toEqual({
    target: { kind: 'movie_night', id: 'n-friday' },
    reason: 'spam',
    comment: null,
  });
});

test('the report of an untitled night says which night it is by its start', async () => {
  // #211 review: "Movie Night" alone does not tell the moderators which one.
  fakeApi({
    [NIGHT]: json({
      ...votingNight,
      title: null,
      me: { participant: true, can_manage: false, can_pick: false, can_report: true },
    }),
  });
  const user = userEvent.setup();

  renderNight();
  await user.click(await screen.findByTestId('W-NIGHT-04.more'));
  await user.click(screen.getByTestId('W-NIGHT-04.more.report'));

  const dialog = screen.getByRole('dialog', { name: 'Report Movie Night' });
  expect(
    within(dialog).getByText(`Movie Night, ${when(votingNight.starts_at)}`),
  ).toBeInTheDocument();
});

test('whoever manages the night gets no Report entry (FR-02.11)', async () => {
  fakeApi({ [NIGHT]: json(votingNight) });

  renderNight();

  await screen.findByTestId('W-NIGHT-04');
  expect(screen.queryByTestId('W-NIGHT-04.more')).not.toBeInTheDocument();
});

test('the creator gets no Report entry once the night is live and can no longer be changed (FR-02.11)', async () => {
  // #211 review: `can_manage` is false on a live night, but it is still the creator's own.
  fakeApi({
    [NIGHT]: json({
      ...scheduledNight,
      state: 'live',
      me: { participant: true, can_manage: false, can_pick: false, can_report: false },
    }),
  });

  renderNight();

  await screen.findByTestId('W-NIGHT-05');
  expect(screen.queryByTestId('W-NIGHT-05.more')).not.toBeInTheDocument();
});

test('another participant reports a decided night from W-NIGHT-05.more', async () => {
  fakeApi({
    [NIGHT]: json({
      ...scheduledNight,
      me: { participant: true, can_manage: false, can_pick: false, can_report: true },
    }),
  });

  renderNight();

  expect(await screen.findByTestId('W-NIGHT-05.more')).toBeInTheDocument();
});

test('reloads when the room says this night changed (J3), not for another night', async () => {
  const sockets = fakeSockets();
  const night = inTurn(votingNight, votingNight, scheduledNight);
  fakeApi({ [NIGHT]: night, [TICKET]: ticket() });

  renderNight();
  await screen.findByTestId('W-NIGHT-04');
  await waitFor(() => expect(sockets.all()).toHaveLength(1));
  // A connection that opens reloads what may have been missed while it was closed.
  act(() => sockets.last().open());
  await waitFor(() => expect(night.served()).toBe(2));

  act(() => {
    sockets.last().receive({ type: 'screenings.night_updated', data: { id: 'n-other' } });
    sockets.last().receive({ type: 'screenings.event_updated', data: { id: 'n-friday' } });
  });
  expect(night.served()).toBe(2);

  act(() => sockets.last().receive({ type: 'screenings.night_updated', data: { id: 'n-friday' } }));
  expect(await screen.findByTestId('W-NIGHT-05')).toBeInTheDocument();
});
