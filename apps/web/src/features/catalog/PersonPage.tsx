import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router';
import Icon from '../../design/Icon.tsx';
import PersonArt from '../../design/PersonArt.tsx';
import PosterArt from '../../design/PosterArt.tsx';
import { linkClass } from '../../design/styles.ts';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { parseId, tmdbImage, useApi } from './data.ts';
import { LoadFailed, Loading, NothingHere, TmdbAttribution } from './parts.tsx';

type PersonPageDto = Schemas['PersonPageDto'];
type FilmCard = Schemas['FilmCardDto'];

/** Biographies longer than this are cut to a few lines until "Read more". */
const LONG_BIOGRAPHY = 600;

/** Month names as the design writes them (`26 Jan 1959`), the same in every browser. */
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** `1959-01-26` → `26 Jan 1959`; `null` for anything else. */
function formatDate(value: string | null | undefined): string | null {
  const match = value?.match(/^(\d{4})-(\d{2})-(\d{2})$/);
  const month = match ? MONTHS[Number(match[2]) - 1] : undefined;
  if (!match || !month) return null;
  return `${Number(match[3])} ${month} ${match[1]}`;
}

/**
 * The person page (W-PERSON-01; FR-05.4, UC-05.1 A1): photo, roles, dates, biography and the
 * filmography grouped as Directed and Acted in, newest first or oldest first. The filmography
 * lists only films whose details are stored (requirements, T-05 notes), and says so. A signed-in
 * viewer sees which of them they watched.
 */
export default function PersonPage() {
  const { id } = useParams();
  const personId = parseId(id);
  const [person, retry] = useApi<PersonPageDto>(
    personId === null ? null : `/api/people/${personId}`,
  );

  switch (person.status) {
    case 'loading':
      return <Loading />;
    case 'not-found':
      return <NothingHere />;
    case 'error':
      return <LoadFailed retry={retry} />;
    case 'ok':
      return <Person person={person.data} />;
  }
}

/** Which of `films` the signed-in viewer watched; none for a guest, or when it does not load. */
function useWatched(films: number[]): Set<number> {
  const signedIn = useSession().status === 'authenticated';
  const ids = films.join(',');
  const [watched, setWatched] = useState<{ ids: string; films: Set<number> } | null>(null);
  useEffect(() => {
    if (!signedIn || ids === '') return;
    const controller = new AbortController();
    api<Schemas['WatchedFilmsDto']>(`/api/profiles/me/watched?films=${ids}`, {
      signal: controller.signal,
    })
      .then((answer) => setWatched({ ids, films: new Set(answer.films) }))
      .catch(() => {});
    return () => controller.abort();
  }, [signedIn, ids]);
  return signedIn && watched?.ids === ids ? watched.films : new Set();
}

function Person({ person }: { person: PersonPageDto }) {
  const [oldestFirst, setOldestFirst] = useState(false);
  const photo = tmdbImage(person.profile_path, 'w342');
  const roles = [person.directed.length > 0 && 'Director', person.acted.length > 0 && 'Actor']
    .filter(Boolean)
    .join(' · ');
  const born = formatDate(person.birthday);
  const died = formatDate(person.deathday);
  const dates =
    born && died ? `${born} – ${died}` : born ? `Born ${born}` : died ? `Died ${died}` : null;
  const films = [
    ...new Set(
      [...person.directed, ...person.acted.map(({ film }) => film)].map((film) => film.id),
    ),
  ];
  const watched = useWatched(films);
  const order = <T,>(items: T[]) => (oldestFirst ? [...items].reverse() : items);

  return (
    <article
      data-testid="W-PERSON-01"
      className="grid max-w-[1200px] items-start gap-x-12 gap-y-6 pt-2 pb-6 lg:grid-cols-[280px_minmax(0,1fr)] lg:px-2 lg:py-8 xl:grid-cols-[320px_minmax(0,1fr)]"
    >
      <header className="flex min-w-0 flex-col gap-4">
        <div className="flex gap-4 lg:flex-col">
          <PersonArt
            src={photo}
            name={person.name}
            alt={person.name}
            className="aspect-[2/3] w-28 shrink-0 self-start rounded-s lg:w-full"
            iconClass="size-10"
            textClass="text-[28px]"
          />
          <div className="flex min-w-0 flex-col gap-2.5">
            {roles && (
              <p className="font-mono text-[11px] font-medium tracking-[.08em] text-accent-text uppercase">
                {roles}
              </p>
            )}
            <h1
              data-testid="W-PERSON-01.name"
              className="text-[32px] leading-[.95] break-words lg:text-[56px]"
            >
              {person.name}
            </h1>
            {dates && <p className="text-sm text-secondary">{dates}</p>}
            {watched.size > 0 && (
              <p
                data-testid="W-PERSON-01.watched"
                className="flex items-center gap-1 text-sm font-semibold text-success-text"
              >
                <Icon name="check_circle" className="size-[18px]" />
                You've watched {watched.size} of their {films.length}{' '}
                {films.length === 1 ? 'film' : 'films'}
              </p>
            )}
          </div>
        </div>
        {person.biography && <Biography text={person.biography} />}
      </header>

      <div className="flex min-w-0 flex-col gap-6">
        <div className="flex items-center justify-between gap-2">
          <h2 className="text-[28px]">Filmography</h2>
          <button
            type="button"
            onClick={() => setOldestFirst((value) => !value)}
            className="flex h-10 cursor-pointer items-center gap-1.5 rounded-full border border-outline-strong px-3 text-[13px] font-semibold hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
          >
            <Icon name="swap_vert" className="size-[18px]" />
            {oldestFirst ? 'Oldest first' : 'Newest first'}
          </button>
        </div>
        {person.directed.length > 0 && (
          <Credits
            id="directed"
            title="Directed"
            watched={watched}
            rows={order(person.directed).map((film) => ({ film, role: 'Director' }))}
          />
        )}
        {person.acted.length > 0 && (
          <Credits
            id="acted"
            title="Acted in"
            watched={watched}
            rows={order(person.acted).map(({ film, character }) => ({
              film,
              role: character ?? null,
            }))}
          />
        )}
        <p className="text-sm text-tertiary">
          {films.length === 0
            ? `No films listed for ${person.name} yet.`
            : 'Some of their films may not be listed yet.'}
        </p>
        <TmdbAttribution screenId="W-PERSON-01" />
      </div>
    </article>
  );
}

function Biography({ text }: { text: string }) {
  const long = text.length > LONG_BIOGRAPHY;
  const [open, setOpen] = useState(false);
  return (
    <div className="flex flex-col">
      <p
        className={`text-[15px] leading-[23px] whitespace-pre-line text-secondary ${
          long && !open ? 'line-clamp-4 lg:line-clamp-6' : ''
        }`}
      >
        {text}
      </p>
      {long && (
        <button
          type="button"
          aria-expanded={open}
          onClick={() => setOpen((value) => !value)}
          className={`${linkClass} flex h-10 cursor-pointer items-center gap-1 self-start text-sm`}
        >
          {open ? 'Show less' : 'Read more'}
          <Icon name="expand_more" className={`size-[18px] ${open ? 'rotate-180' : ''}`} />
        </button>
      )}
    </div>
  );
}

function Credits({
  id,
  title,
  watched,
  rows,
}: {
  id: string;
  title: string;
  watched: Set<number>;
  rows: { film: FilmCard; role: string | null }[];
}) {
  return (
    <section aria-labelledby={`${id}-heading`}>
      <h3
        id={`${id}-heading`}
        className="border-b border-surface-3 pb-1.5 font-mono text-xs font-semibold tracking-[.08em] uppercase"
      >
        {title} <span className="font-medium text-tertiary">{rows.length}</span>
      </h3>
      <ul>
        {rows.map(({ film, role }) => (
          <li
            key={film.id}
            className="relative flex min-h-20 items-center gap-3.5 border-b border-surface-2 hover:bg-surface-1"
          >
            <span className="w-14 shrink-0 font-display text-2xl font-extrabold text-secondary">
              {film.release_year ?? '—'}
            </span>
            <PosterArt
              src={tmdbImage(film.poster_path, 'w185')}
              title={film.title}
              compact
              className="w-11 shrink-0 rounded-[3px]"
            />
            <div className="flex min-w-0 flex-1 flex-col gap-0.5">
              <Link
                to={`/film/${film.id}`}
                data-testid={`W-PERSON-01.${id}.${film.id}`}
                // The link covers the whole row; its name stays the title.
                className="text-[15px] font-semibold after:absolute after:inset-0 hover:underline focus-visible:outline-none focus-visible:after:outline-2 focus-visible:after:outline-accent-text"
              >
                {film.title}
              </Link>
              {role && <p className="text-[13px] text-tertiary">{role}</p>}
            </div>
            {watched.has(film.id) && (
              <span className="flex shrink-0 items-center gap-1 pr-2 text-xs font-semibold text-success-text">
                <Icon name="check_circle" className="size-[18px]" />
                <span className="max-sm:sr-only">Watched</span>
              </span>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
