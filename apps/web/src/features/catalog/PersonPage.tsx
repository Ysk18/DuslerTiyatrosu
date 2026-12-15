import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import { parseId, tmdbImage, useApi } from './data.ts';
import { LoadFailed, Loading, NothingHere, TmdbAttribution } from './parts.tsx';

type PersonPageDto = Schemas['PersonPageDto'];
type FilmCard = Schemas['FilmCardDto'];

/** Biographies longer than this are cut to six lines until "Read more". */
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

/** The first letters of the first two names, for a person without a photo. */
function initials(name: string): string {
  return name
    .split(/\s+/)
    .filter((word) => /^\p{Lu}/u.test(word))
    .slice(0, 2)
    .map((word) => [...word][0])
    .join('');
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
      className="grid gap-10 py-8 lg:grid-cols-[20rem_minmax(0,1fr)]"
    >
      <header className="min-w-0 space-y-4">
        <div className="flex items-center gap-4 lg:block lg:space-y-4">
          {photo ? (
            <img
              src={photo}
              alt={person.name}
              className="aspect-[2/3] w-24 shrink-0 rounded-lg object-cover lg:w-full"
            />
          ) : (
            <span
              aria-hidden="true"
              className="flex aspect-[2/3] w-24 shrink-0 items-center justify-center rounded-lg border border-neutral-700 bg-neutral-900 text-3xl font-black text-neutral-300 lg:w-full lg:text-7xl"
            >
              {initials(person.name)}
            </span>
          )}
          <div className="min-w-0 space-y-2">
            {roles && (
              <p className="font-mono text-xs tracking-widest text-rose-400 uppercase">{roles}</p>
            )}
            <h1
              data-testid="W-PERSON-01.name"
              className="text-2xl font-black break-words uppercase sm:text-4xl"
            >
              {person.name}
            </h1>
            {dates && <p className="text-neutral-300">{dates}</p>}
            {watched.size > 0 && (
              <p data-testid="W-PERSON-01.watched" className="text-sm text-emerald-400">
                You've watched {watched.size} of their {films.length}{' '}
                {films.length === 1 ? 'film' : 'films'}
              </p>
            )}
          </div>
        </div>
        {person.biography && <Biography text={person.biography} />}
      </header>

      <div className="min-w-0 space-y-8">
        <div className="flex items-center justify-between gap-4">
          <h2 className="text-2xl font-black uppercase">Filmography</h2>
          <button
            type="button"
            onClick={() => setOldestFirst((value) => !value)}
            className="rounded-full border border-neutral-700 px-4 py-1 text-sm hover:bg-neutral-800"
          >
            {oldestFirst ? 'Oldest first' : 'Newest first'}
          </button>
        </div>
        {person.directed.length > 0 && (
          <Credits
            id="directed"
            title="Directed"
            watched={watched}
            rows={order(person.directed).map((film) => ({ film, role: null }))}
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
        <p className="text-neutral-400">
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
    <div className="space-y-2">
      <p
        className={`leading-relaxed whitespace-pre-line text-neutral-300 ${
          long && !open ? 'line-clamp-6' : ''
        }`}
      >
        {text}
      </p>
      {long && (
        <button
          type="button"
          aria-expanded={open}
          onClick={() => setOpen((value) => !value)}
          className="font-semibold text-rose-400 underline underline-offset-4"
        >
          {open ? 'Show less' : 'Read more'}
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
        className="mb-2 border-b border-neutral-800 pb-2 font-mono text-xs tracking-widest text-neutral-300 uppercase"
      >
        {title} <span className="text-neutral-500">{rows.length}</span>
      </h3>
      <ul>
        {rows.map(({ film, role }) => {
          const poster = tmdbImage(film.poster_path, 'w185');
          return (
            <li
              key={film.id}
              className="relative flex items-center gap-4 border-b border-neutral-800 py-3 hover:bg-neutral-900"
            >
              <span className="w-14 shrink-0 text-xl font-black text-neutral-300">
                {film.release_year ?? '—'}
              </span>
              {poster ? (
                <img src={poster} alt="" className="h-16 w-11 shrink-0 rounded object-cover" />
              ) : (
                <span className="h-16 w-11 shrink-0 rounded bg-neutral-800" />
              )}
              <div className="min-w-0">
                <Link
                  to={`/film/${film.id}`}
                  data-testid={`W-PERSON-01.${id}.${film.id}`}
                  // The link covers the whole row; its name stays the title.
                  className="font-semibold after:absolute after:inset-0 hover:underline"
                >
                  {film.title}
                </Link>
                {role && <p className="text-sm text-neutral-400">{role}</p>}
              </div>
              {watched.has(film.id) && (
                <span className="ml-auto flex shrink-0 items-center gap-1 text-sm text-emerald-400">
                  <svg
                    aria-hidden="true"
                    viewBox="0 0 24 24"
                    className="size-5"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2.5"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <path d="M5 13l4 4 10-11" />
                  </svg>
                  <span className="max-sm:sr-only">Watched</span>
                </span>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
