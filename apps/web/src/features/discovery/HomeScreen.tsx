import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useState } from 'react';
import { Link } from 'react-router';
import { useCurrentUser } from '../../api/session.ts';
import { paths } from '../../app/paths.ts';
import { useShellOptions } from '../../app/shellOptions.ts';
import {
  ButtonLink,
  cx,
  ErrorState,
  Icon,
  MatchBadge,
  PosterCard,
  PosterSkeleton,
  Shelf,
  Skeleton,
  TicketCard,
  tmdbImage,
  useLayout,
  useMediaQuery,
  useRetryWhenOnline,
  UserAvatar,
  UserChip,
} from '../../design/index.ts';
import { type FilmStates, useFilmStates } from '../profile/filmStates.ts';
import { calendarDate, type Loaded, useApi } from './data.ts';
import { QuickActions } from './film/QuickActions.tsx';
import { NightRow } from './home/Nights.tsx';
import { Pick, PickSkeleton } from './home/Pick.tsx';
import { pickOfDay } from './home/pickOfDay.ts';
import { clock, dayLabel, sameDay } from './home/time.ts';
import { type HomeNights, useHomeNights } from './home/useHomeNights.ts';

type Room = Schemas['MyRoomView'];
type Ticket = Schemas['FilmEvent'];
type Requests = Schemas['MatchRequests'];
type Twins = Schemas['TwinList'];
type ForYou = Schemas['RecommendedFilms'];
type Upcoming = Schemas['UpcomingFilmsDto'];

const BLEED = { bleed: true } as const;
const PLAIN = {} as const;
const TICKETS_SHOWN = 3;
const TWINS_SHOWN = 3;
const SOON_SHOWN = 12;

/**
 * W-HOME-01 · Home, `/` for a signed-in user (FR-10.1, FR-10.4, FR-14.4): today's pick from For
 * you, my open Movie Nights, my tickets, match requests, film twins, For you (or Popular on
 * Solaris with how many ratings make it personal) and Coming soon. From 1280 px nights, tickets,
 * requests and twins sit in a rail on the right. A new account gets three first steps instead. A
 * block that could not load says so in its place, with Try again.
 */
export default function HomeScreen() {
  const me = useCurrentUser();
  const layout = useLayout();
  const hover = !useMediaQuery('(pointer: coarse)');
  const wide = layout === 'wide';
  useShellOptions(wide ? BLEED : PLAIN);
  const [now] = useState(() => new Date());

  const [rooms, retryRooms] = useApi<Room[]>('/api/rooms/mine');
  const [readNights, retryNights] = useHomeNights(
    rooms.status === 'ok' ? rooms.data : rooms.status === 'loading' ? null : [],
  );
  // My nights are named by my rooms: without those there is nothing to show either.
  const nights: HomeNights = rooms.status === 'error' ? { status: 'error' } : readNights;
  const [tickets, retryTickets] = useApi<Ticket[]>('/api/film-events/tickets');
  const [requests, retryRequests] = useApi<Requests>('/api/matches/requests');
  const [twins, retryTwins] = useApi<Twins>('/api/matches/twins');
  const [forYou, retryForYou] = useApi<ForYou>('/api/recommendations/for-you');
  const [soon, retrySoon] = useApi<Upcoming>('/api/releases/upcoming');

  const name = me?.username ?? '';
  // One call for the marks of both shelves: my rating, the bookmark and the watched check.
  const states = useFilmStates(name || null, [
    ...(forYou.status === 'ok' ? forYou.data.films.map((film) => film.id) : []),
    ...(soon.status === 'ok' ? soon.data.films.slice(0, SOON_SHOWN).map((film) => film.id) : []),
  ]);
  const firstTime =
    forYou.status === 'ok' &&
    forYou.data.ratings === 0 &&
    rooms.status === 'ok' &&
    rooms.data.length === 0 &&
    tickets.status === 'ok' &&
    tickets.data.length === 0;

  // Without ratings it may be a new account: its first steps come once rooms and tickets say so.
  const undecided =
    forYou.status === 'loading' ||
    (forYou.status === 'ok' &&
      forYou.data.ratings === 0 &&
      (rooms.status === 'loading' || tickets.status === 'loading'));
  const pick = forYou.status === 'ok' && !undecided ? pickOfDay(forYou.data.films, now) : undefined;
  const ticketList = tickets.status === 'ok' ? tickets.data : [];
  const received = requests.status === 'ok' ? requests.data.received : [];
  const nightsBlock =
    !firstTime &&
    (nights.status === 'error' ? (
      <FailedBlock
        id="nights"
        title="Movie Nights"
        onRetry={rooms.status === 'error' ? retryRooms : retryNights}
      />
    ) : (
      <NightsSection nights={nights} now={now} stacked={wide || layout === 'phone'} />
    ));
  const ticketsBlock =
    tickets.status === 'error' ? (
      <FailedBlock id="tickets" title="Your tickets" onRetry={retryTickets} />
    ) : (
      ticketList.length > 0 && <Tickets tickets={ticketList} now={now} titled={wide} />
    );
  const requestsBlock =
    requests.status === 'error' ? (
      <FailedBlock id="match-requests" title="Match requests" onRetry={retryRequests} />
    ) : (
      received.length > 0 && (
        <TitledRequests titled={wide}>
          <MatchRequestsCard received={received} />
        </TitledRequests>
      )
    );
  const twinsBlock =
    twins.status === 'error' ? (
      <FailedBlock id="twins" title="Film twins" onRetry={retryTwins} />
    ) : (
      twins.status === 'ok' && (
        <TwinsSection
          twins={twins.data}
          ratings={forYou.status === 'ok' ? forYou.data.ratings : 0}
        />
      )
    );

  return (
    <div
      data-testid="W-HOME-01"
      className={cx(
        'grid min-w-0',
        wide &&
          !firstTime &&
          'min-h-full grid-cols-[minmax(0,1fr)_22rem] wide:grid-cols-[minmax(0,1fr)_24rem]',
      )}
    >
      <title>Home · Solaris</title>
      <div
        className={cx(
          'flex min-w-0 flex-col gap-8',
          wide && 'w-full max-w-295 px-8 py-6 wide:px-10',
        )}
      >
        {firstTime ? (
          <Welcome
            name={name}
            needed={(forYou.status === 'ok' && forYou.data.ratings_needed) || 10}
          />
        ) : (
          <>
            <h1 className="sr-only">Home</h1>
            {undecided && <PickSkeleton />}
            {pick && forYou.status === 'ok' && (
              <Pick
                key={pick.id}
                film={pick}
                personal={forYou.data.source === 'personal'}
                member={name}
                states={states}
              />
            )}
          </>
        )}
        {!wide && nightsBlock}
        {!wide && ticketsBlock}
        {!wide && requestsBlock}
        {!wide && !firstTime && twinsBlock}
        <ForYouSection
          state={forYou}
          onRetry={retryForYou}
          member={hover ? name : null}
          phone={layout === 'phone'}
          states={states}
          // The first steps above already say it, with their own Rate films.
          hinted={!firstTime}
        />
        {soon.status === 'error' ? (
          <FailedBlock id="coming-soon" title="Coming soon" onRetry={retrySoon} />
        ) : (
          <ComingSoonShelf state={soon} phone={layout === 'phone'} states={states} />
        )}
      </div>
      {wide && !firstTime && (
        <aside
          aria-label="Movie Nights, tickets, requests and twins"
          className="flex min-w-0 flex-col gap-8 border-l border-surface-2 px-5 py-6"
        >
          {nightsBlock}
          {ticketsBlock}
          {requestsBlock}
          {twinsBlock}
        </aside>
      )}
    </div>
  );
}

function SectionTitle({ id, children }: { id: string; children: string }) {
  return (
    <h2 id={id} className="type-display-s text-text-primary">
      {children}
    </h2>
  );
}

/**
 * A block that could not load (WDI-009): its title, "Couldn't load this." and Try again. It also
 * loads by itself once the connection is back (WPR-051).
 */
function FailedBlock({ id, title, onRetry }: { id: string; title: string; onRetry: () => void }) {
  useRetryWhenOnline(true, onRetry);
  return (
    <section
      aria-labelledby={`home-${id}-failed`}
      data-testid={`W-HOME-01.${id}.error`}
      className="flex flex-col gap-3"
    >
      <SectionTitle id={`home-${id}-failed`}>{title}</SectionTitle>
      <ErrorState onRetry={onRetry} />
    </section>
  );
}

/** "Match requests" over its card in the rail; the phone frames draw the card alone. */
function TitledRequests({ titled, children }: { titled: boolean; children: ReactNode }) {
  if (!titled) return children;
  return (
    <div className="flex flex-col gap-3">
      <SectionTitle id="home-requests">Match requests</SectionTitle>
      {children}
    </div>
  );
}

/**
 * `needed`: how many ratings For you takes, as the server says (FR-10.4). It says 0 while the
 * recommender is unavailable: the page then shows 10.
 */
function Welcome({ name, needed }: { name: string; needed: number }) {
  const steps = [
    {
      title: `Rate ${needed} ${needed === 1 ? 'film' : 'films'}`,
      text: 'Your ratings find your film twins and pick films for you.',
      action: (
        <ButtonLink
          to={paths.search()}
          variant="primary"
          size="s"
          testId="W-HOME-01.welcome.rate-films"
        >
          Rate films
        </ButtonLink>
      ),
    },
    {
      title: 'Set up your cinema',
      text: 'Pick the four films that define you.',
      action: (
        <ButtonLink to={paths.cinema(name)} size="s">
          Set up
        </ButtonLink>
      ),
    },
    {
      title: 'Join a room',
      text: 'Join with an invite code, or find a public room.',
      action: (
        <ButtonLink to={paths.discoverRooms()} size="s">
          Find rooms
        </ButtonLink>
      ),
    },
  ];
  return (
    <section
      data-testid="W-HOME-01.welcome"
      className="flex flex-col gap-4 rounded-l bg-linear-to-br from-accent-container to-surface-1 p-5 tablet:p-7"
    >
      <p className="type-mono-s text-warning-text">Your cinema is open</p>
      <h1 className="type-display-l text-text-primary [overflow-wrap:anywhere] laptop-compact:type-display-xl">
        Welcome to Solaris, {name}
      </h1>
      <p className="type-body-l text-text-secondary">
        Three steps and this Home fills up with nights, twins and films picked for you.
      </p>
      <ol className="grid gap-3 tablet:grid-cols-3">
        {steps.map((step, index) => (
          <li
            key={step.title}
            className="flex flex-col items-start gap-2 rounded-m bg-surface-0 p-4"
          >
            <span className="grid size-11 place-items-center rounded-full border-2 border-warning-text type-display-s text-text-primary">
              {index + 1}
            </span>
            <span className="type-title-m text-text-primary">{step.title}</span>
            <span className="flex-1 type-body-m text-text-secondary">{step.text}</span>
            {step.action}
          </li>
        ))}
      </ol>
    </section>
  );
}

function Tickets({ tickets, now, titled }: { tickets: Ticket[]; now: Date; titled: boolean }) {
  const shown = tickets.slice(0, TICKETS_SHOWN);
  return (
    <section
      aria-labelledby="home-tickets"
      data-testid="W-HOME-01.tickets"
      className="flex flex-col gap-3"
    >
      <span className={cx(!titled && 'sr-only')}>
        <SectionTitle id="home-tickets">Your tickets</SectionTitle>
      </span>
      <ul className="flex flex-col gap-3">
        {shown.map((ticket, index) => {
          const start = new Date(ticket.starts_at);
          return (
            <li key={ticket.id}>
              <TicketCard
                film={ticket.film.title}
                day={dayLabel(start)}
                time={clock(start)}
                venue={ticket.venue_name}
                to={paths.event(ticket.id)}
                today={sameDay(start, now)}
                poster={tmdbImage(ticket.film.poster_path, 'w154')}
                ticketUrl={ticket.ticket_url}
                state={ticket.cancelled ? 'cancelled' : ticket.changed ? 'changed' : 'default'}
                stacked={index === shown.length - 1 ? tickets.length - shown.length : 0}
                testId={`W-HOME-01.ticket.${ticket.id}`}
              />
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function NightsSection({
  nights,
  now,
  stacked,
}: {
  nights: HomeNights;
  now: Date;
  stacked: boolean;
}) {
  if (nights.status === 'loading') {
    return (
      <div aria-hidden="true" className="flex flex-col gap-3">
        <Skeleton shape="line" className="h-8 w-48" />
        <Skeleton shape="row" />
      </div>
    );
  }
  if (nights.status === 'error' || nights.nights.length === 0) return null;
  return (
    <section
      aria-labelledby="home-nights"
      data-testid="W-HOME-01.nights"
      className="flex flex-col gap-3"
    >
      <SectionTitle id="home-nights">Movie Nights</SectionTitle>
      <ul className="flex flex-col gap-3">
        {nights.nights.map(({ night, room }) => (
          <NightRow key={night.id} night={night} room={room} now={now} stacked={stacked} />
        ))}
      </ul>
    </section>
  );
}

function MatchRequestsCard({ received }: { received: Requests['received'] }) {
  const names = received.slice(0, 2).map((entry) => entry.user.username);
  const more = received.length - names.length;
  const who =
    names.length === 1
      ? `${names[0]} wants`
      : `${names.join(' and ')}${more > 0 ? ` and ${more} more` : ''} want`;
  return (
    <section
      aria-label="Match requests"
      data-testid="W-HOME-01.match-requests"
      className="flex items-center gap-3 rounded-l bg-surface-1 p-4"
    >
      <span className="flex shrink-0 -space-x-3">
        {received.slice(0, 2).map((entry) => (
          <UserAvatar key={entry.user.id} user={entry.user} className="ring-2 ring-surface-1" />
        ))}
      </span>
      <span className="flex min-w-0 flex-1 flex-col">
        <span className="type-title-m text-text-primary">
          {received.length} {received.length === 1 ? 'match request' : 'match requests'}
        </span>
        <span className="type-body-m text-text-secondary [overflow-wrap:anywhere]">
          {who} to be film twins
        </span>
      </span>
      <ButtonLink to={paths.twins()} size="s" className="shrink-0">
        Review
      </ButtonLink>
    </section>
  );
}

function TwinsSection({ twins, ratings }: { twins: Twins; ratings: number }) {
  if (twins.status === 'too_few_ratings') {
    const total = Math.min(10, ratings + twins.ratings_needed) || 10;
    const have = Math.max(0, total - twins.ratings_needed);
    return (
      <section aria-labelledby="home-twins" className="flex flex-col gap-3">
        <SectionTitle id="home-twins">Film twins</SectionTitle>
        <div className="flex flex-col items-start gap-3 rounded-l bg-surface-1 p-4">
          <p className="type-mono-s text-warning-text">Find your film twin</p>
          <p className="type-title-m text-text-primary">
            Rate {twins.ratings_needed} more {twins.ratings_needed === 1 ? 'film' : 'films'} to find
            your film twins
          </p>
          <div
            role="progressbar"
            aria-label="Ratings so far"
            aria-valuemin={0}
            aria-valuemax={total}
            aria-valuenow={have}
            className="flex w-full gap-1"
          >
            {Array.from({ length: total }, (_, n) => (
              <span
                key={n}
                className={cx(
                  'h-1.5 flex-1 rounded-full',
                  n < have ? 'bg-warning-text' : 'bg-surface-3',
                )}
              />
            ))}
          </div>
          <ButtonLink to={paths.search()} size="s">
            Rate films
          </ButtonLink>
        </div>
      </section>
    );
  }
  if (twins.status !== 'ready' || twins.twins.length === 0) return null;
  return (
    <section
      aria-labelledby="home-twins"
      data-testid="W-HOME-01.twins"
      className="flex flex-col gap-3"
    >
      <div className="flex items-center justify-between gap-3">
        <SectionTitle id="home-twins">Film twins</SectionTitle>
        <Link
          to={paths.twins()}
          className="flex min-h-11 items-center type-label-l text-accent-text underline underline-offset-2"
        >
          See all
        </Link>
      </div>
      <ul className="flex flex-col rounded-l bg-surface-1 py-1">
        {twins.twins.slice(0, TWINS_SHOWN).map((twin) => (
          <li
            key={twin.user.id}
            className="flex min-h-14 items-center gap-3 border-b border-surface-2 px-4 py-2 last:border-b-0"
          >
            <span className="min-w-0 flex-1">
              <UserChip user={twin.user} />
            </span>
            <MatchBadge percent={twin.match_percent} />
          </li>
        ))}
      </ul>
    </section>
  );
}

function ForYouSection({
  state,
  onRetry,
  member,
  phone,
  states,
  hinted,
}: {
  phone: boolean;
  states: FilmStates;
  hinted: boolean;
  state: Loaded<ForYou>;
  onRetry: () => void;
  /** Who the poster actions act for; `null` hides them (touch screens). */
  member: string | null;
}) {
  useRetryWhenOnline(state.status === 'error', onRetry);
  if (state.status === 'loading') {
    return (
      <Shelf title="For you" loading>
        {[0, 1, 2, 3, 4].map((n) => (
          <PosterSkeleton key={n} size="l" />
        ))}
      </Shelf>
    );
  }
  if (state.status !== 'ok') {
    return (
      <div data-testid="W-HOME-01.for-you.error">
        <ErrorState title="Couldn't load your films" onRetry={onRetry} />
      </div>
    );
  }
  const { films, source, ratings_needed: needed, reason } = state.data;
  if (films.length === 0) return null;
  const personal = source === 'personal';
  const hint = hinted && !personal && reason === 'too_few_ratings' && needed > 0 && (
    <div
      data-testid="W-HOME-01.for-you.hint"
      className="flex flex-wrap items-center gap-3 rounded-l bg-surface-1 px-4 py-3"
    >
      <Icon name="auto_awesome" size={22} className="text-warning-text" />
      <p className="min-w-0 flex-1 type-body-m text-text-secondary">
        Rate {needed} more {needed === 1 ? 'film' : 'films'} and this becomes For you.
      </p>
      <ButtonLink to={paths.search()} size="s">
        Rate films
      </ButtonLink>
    </div>
  );
  return (
    <div data-testid="W-HOME-01.for-you" className="flex flex-col gap-3">
      <Shelf
        title={personal ? 'For you' : 'Popular on Solaris'}
        caption={
          personal
            ? phone
              ? 'Not watched yet'
              : 'Films you haven’t watched, ranked for you'
            : undefined
        }
        subtitle={hint || undefined}
      >
        {films.map((film) => (
          <PosterCard
            key={film.id}
            film={{ ...film, year: film.release_year }}
            size="l"
            showTitle
            predicted={personal ? film.predicted_rating : null}
            watched={Boolean(states.get(film.id)?.watched)}
            myRating={states.get(film.id)?.rating ?? undefined}
            testId={`W-HOME-01.for-you.${film.id}`}
            quickActions={
              member && (
                <QuickActions
                  film={{ ...film, year: film.release_year }}
                  member={member}
                  state={states.get(film.id)}
                  onChange={(change) => states.set(film.id, change)}
                />
              )
            }
          />
        ))}
      </Shelf>
    </div>
  );
}

function ComingSoonShelf({
  state,
  phone,
  states,
}: {
  state: Loaded<Upcoming>;
  phone: boolean;
  states: FilmStates;
}) {
  if (state.status === 'loading') {
    return (
      <Shelf title="Coming soon" loading>
        {[0, 1, 2, 3, 4].map((n) => (
          <PosterSkeleton key={n} size="l" />
        ))}
      </Shelf>
    );
  }
  if (state.status !== 'ok' || state.data.films.length === 0) return null;
  return (
    <Shelf
      title="Coming soon"
      caption={phone ? 'Turkish dates' : 'Turkish release dates'}
      seeAllTo={paths.soon()}
      testId="W-HOME-01.coming-soon"
    >
      {state.data.films.slice(0, SOON_SHOWN).map((film) => {
        const date = calendarDate(film.release_date);
        const mine = states.get(film.id)?.on_watchlist === true;
        return (
          <div key={film.id} className="flex shrink-0 flex-col gap-2">
            <span className="self-start rounded-xs border border-dotted border-warning-text px-1.5 py-0.5 type-mono-s text-warning-text">
              {date ? `${date.day} ${date.month}` : 'TBA'}
            </span>
            <span className="relative">
              <PosterCard
                film={{ id: film.id, title: film.title, poster_path: film.poster_path }}
                size="l"
                showTitle
                testId={`W-HOME-01.coming-soon.${film.id}`}
              />
              {mine && (
                <span className="pointer-events-none absolute top-1.5 right-1.5 grid size-6 place-items-center rounded-full bg-surface-0/85 text-accent-text">
                  <Icon name="bookmark" filled size={16} />
                </span>
              )}
            </span>
            {mine && (
              <span className="-mt-1 type-mono-s text-accent-text">From your watchlist</span>
            )}
          </div>
        );
      })}
    </Shelf>
  );
}
