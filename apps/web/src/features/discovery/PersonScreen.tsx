import type { Schemas } from '@solaris/api-types';
import { useLayoutEffect, useRef, useState } from 'react';
import { useParams } from 'react-router';
import { useShellOptions } from '../../app/shellOptions.ts';
import {
  ErrorState,
  FilmLink,
  Icon,
  NotFound,
  Menu,
  buttonClasses,
  Skeleton,
  tmdbImage,
  useLayout,
  fadeInImage,
} from '../../design/index.ts';
import { type FilmStates, useFilmStates, watchedLabel } from '../profile/filmStates.ts';
import { calendarDate, parseId, personInitials, useApi, useMember } from './data.ts';
import { Attribution, BackButton, Eyebrow } from './parts.tsx';

type Person = Schemas['PersonPageDto'];
type Row = { film: Schemas['FilmCardDto']; role: string };
type Order = 'newest' | 'oldest';

const SHELL_WIDE = {} as const;
const SHELL_NARROW = { topBar: false } as const;

const ORDERS = [
  { value: 'newest' as const, label: 'Newest first' },
  { value: 'oldest' as const, label: 'Oldest first' },
];

/**
 * W-PERSON-01 · Person page (FR-05.4), open to guests: photo, name, what they are known for,
 * birth date and biography, then the filmography grouped by Directed and Acted in, newest first
 * (or oldest first); each row opens its film.
 */
export default function PersonScreen() {
  const layout = useLayout();
  // The phone frame draws no app bar (W-PERSON-01.person-phone).
  useShellOptions(layout === 'phone' || layout === 'tablet' ? SHELL_NARROW : SHELL_WIDE);
  const { id } = useParams();
  const personId = parseId(id);
  const [person, retry] = useApi<Person>(personId === null ? null : `/api/people/${personId}`);

  if (person.status === 'not-found') return <NotFound />;
  if (person.status === 'error') {
    return (
      <div data-testid="W-PERSON-01">
        <ErrorState variant="page" onRetry={retry} />
      </div>
    );
  }
  if (person.status === 'loading') {
    return (
      <div data-testid="W-PERSON-01" aria-busy="true" className="flex flex-col gap-4">
        <Skeleton shape="poster" className="w-28 tablet:w-56" />
        <Skeleton className="h-10 w-2/3" />
        <Skeleton shape="row" />
        <Skeleton shape="row" />
        <p role="status" className="sr-only">
          Loading
        </p>
      </div>
    );
  }
  return <PersonPage person={person.data} />;
}

function PersonPage({ person }: { person: Person }) {
  const layout = useLayout();
  const wide = layout === 'wide' || layout === 'compact';
  const [order, setOrder] = useState<Order>('newest');
  const directed: Row[] = person.directed.map((film) => ({ film, role: 'Director' }));
  const acted: Row[] = person.acted.map((credit) => ({
    film: credit.film,
    role: credit.character ?? 'Actor',
  }));
  // TMDB's department (BG-CAT-06, UI-112); guessed from the credit lists while it is unknown.
  const knownFor =
    person.known_for_department ??
    (directed.length >= acted.length && directed.length > 0 ? 'Directing' : 'Acting');
  const member = useMember();
  const ids = [...new Set([...directed, ...acted].map((row) => row.film.id))];
  // BG-PROF-09: my watched marks on the filmography, one call per 100 films.
  const states = useFilmStates(member, ids);
  const seen = ids.filter((id) => states.get(id)?.watched).length;
  const photo = tmdbImage(person.profile_path, 'w342');
  const born = calendarDate(person.birthday);
  const died = calendarDate(person.deathday);
  const life = [born && `Born ${born.short}`, died && `Died ${died.short}`].filter(Boolean);

  const header = (
    <div className="flex min-w-0 flex-col gap-1">
      <p className="type-mono-s text-accent-text">
        Known for · <span>{knownFor}</span>
      </p>
      <h1
        data-testid="W-PERSON-01.name"
        className="type-display-m text-text-primary [overflow-wrap:anywhere] hyphens-auto tablet:type-display-l laptop-compact:type-display-xl"
      >
        {person.name}
      </h1>
      {life.length > 0 && <p className="type-body-m text-text-secondary">{life.join(' · ')}</p>}
    </div>
  );

  return (
    <article
      data-testid="W-PERSON-01"
      className="grid grid-cols-1 gap-8 laptop-compact:grid-cols-[minmax(0,20rem)_minmax(0,1fr)] laptop-compact:gap-12"
    >
      <title>{`${person.name} · Solaris`}</title>
      <div className="flex min-w-0 flex-col gap-4">
        {!wide && <BackButton className="-ml-3" />}
        <div className="flex gap-4 laptop-compact:flex-col">
          <div
            data-testid="W-PERSON-01.photo"
            className="w-28 shrink-0 overflow-hidden rounded-m bg-surface-2 laptop-compact:w-full"
          >
            {photo ? (
              <img
                ref={fadeInImage}
                src={photo}
                alt=""
                className="aspect-poster w-full object-cover"
              />
            ) : (
              <span className="flex aspect-poster w-full flex-col items-center justify-center gap-1 border border-outline-subtle bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_8px,var(--color-surface-1)_8px_16px)] text-text-tertiary">
                <Icon name="person" size={32} />
                <span className="type-display-s text-text-secondary">
                  {personInitials(person.name)}
                </span>
              </span>
            )}
          </div>
          {header}
        </div>
        <Biography text={person.biography} />
      </div>

      <section aria-labelledby="filmography" className="flex min-w-0 flex-col gap-6">
        <div className="flex flex-wrap items-center gap-3">
          <h2 id="filmography" className="flex-1 type-display-m text-text-primary">
            Filmography
          </h2>
          <Menu
            label={`Order: ${order === 'newest' ? 'Newest first' : 'Oldest first'}`}
            testId="W-PERSON-01.order"
            buttonClassName={buttonClasses({ variant: 'secondary', size: 's' })}
            button={
              <>
                <Icon name="swap_vert" size={20} />
                {order === 'newest' ? 'Newest first' : 'Oldest first'}
                <Icon name="expand_more" size={20} />
              </>
            }
            entries={ORDERS.map((option) => ({
              kind: 'button' as const,
              label: option.label,
              icon: option.value === order ? 'check' : undefined,
              testId: `W-PERSON-01.order.${option.value}`,
              onSelect: () => setOrder(option.value),
            }))}
          />
        </div>
        {member && seen > 0 && (
          <p data-testid="W-PERSON-01.watched-count" className="type-body-m text-text-secondary">
            You've watched {seen} of their {ids.length} {ids.length === 1 ? 'film' : 'films'}
          </p>
        )}
        {directed.length === 0 && acted.length === 0 ? (
          <p className="type-body-l text-text-secondary">No films listed for {person.name} yet.</p>
        ) : (
          <>
            <Credits
              title="Directed"
              kind="directed"
              rows={directed}
              order={order}
              states={states}
            />
            <Credits title="Acted in" kind="acted" rows={acted} order={order} states={states} />
            <p className="type-body-m text-text-tertiary">
              Some of their films may not be listed yet.
            </p>
          </>
        )}
        <Attribution testId="W-PERSON-01.attribution" className="pt-4" />
      </section>
    </article>
  );
}

/** The biography, clamped to six lines with "Read more" when it is longer. */
function Biography({ text }: { text: string }) {
  const body = useRef<HTMLParagraphElement>(null);
  const [expanded, setExpanded] = useState(false);
  const [long, setLong] = useState(false);
  useLayoutEffect(() => {
    const element = body.current;
    if (element) setLong(element.scrollHeight > element.clientHeight + 1);
  }, [text]);

  if (!text.trim()) {
    return <p className="type-body-l text-text-secondary">No biography yet.</p>;
  }
  return (
    <div className="flex flex-col items-start gap-1">
      <p
        ref={body}
        className={`type-body-l whitespace-pre-line text-text-secondary [overflow-wrap:anywhere] ${expanded ? '' : 'line-clamp-6'}`}
      >
        {text}
      </p>
      {(long || expanded) && (
        <button
          type="button"
          aria-expanded={expanded}
          onClick={() => setExpanded((now) => !now)}
          className="flex min-h-11 items-center gap-1 type-label-l text-accent-text underline underline-offset-2"
        >
          {expanded ? 'Show less' : 'Read more'}
          <Icon name={expanded ? 'expand_less' : 'expand_more'} size={20} />
        </button>
      )}
    </div>
  );
}

/** One role's films: year, poster, title and role; the whole row opens the film. */
function Credits({
  title,
  kind,
  rows,
  order,
  states,
}: {
  title: string;
  kind: 'directed' | 'acted';
  rows: Row[];
  order: Order;
  states: FilmStates;
}) {
  if (rows.length === 0) return null;
  // The API lists newest first.
  const sorted = order === 'newest' ? rows : [...rows].reverse();
  return (
    <div className="flex flex-col">
      <Eyebrow className="border-b border-outline-subtle pb-2 text-text-primary">
        {title} <span className="text-text-tertiary">{rows.length}</span>
      </Eyebrow>
      <ul data-testid={`W-PERSON-01.${kind}`}>
        {sorted.map(({ film, role }) => {
          const poster = tmdbImage(film.poster_path, 'w92');
          const watched = watchedLabel(states.get(film.id));
          return (
            <li key={`${film.id}-${role}`} className="border-b border-outline-subtle">
              <FilmLink
                id={film.id}
                testId={`W-PERSON-01.${kind}.${film.id}`}
                className="group flex min-h-20 items-center gap-4 py-2"
              >
                <span className="w-14 shrink-0 type-display-s text-text-secondary tablet:w-16 tablet:type-display-m">
                  {film.release_year ?? '—'}
                </span>
                <span className="block w-11 shrink-0 overflow-hidden rounded-poster bg-surface-2">
                  {poster ? (
                    <img
                      src={poster}
                      alt=""
                      loading="lazy"
                      className="aspect-poster w-full object-cover"
                    />
                  ) : (
                    <span className="grid aspect-poster w-full place-items-center bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_6px,var(--color-surface-1)_6px_12px)] text-text-tertiary">
                      <Icon name="movie" size={16} />
                    </span>
                  )}
                </span>
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="type-title-m text-text-primary group-hover:underline [overflow-wrap:anywhere]">
                    {film.title}
                  </span>
                  <span className="truncate type-body-m text-text-tertiary">{role}</span>
                </span>
                {watched && (
                  <span
                    data-testid={`W-PERSON-01.${kind}.${film.id}.watched`}
                    className="flex shrink-0 items-center gap-1 type-label-m text-success-text"
                  >
                    <Icon name="check_circle" size={18} />
                    {watched}
                  </span>
                )}
              </FilmLink>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
