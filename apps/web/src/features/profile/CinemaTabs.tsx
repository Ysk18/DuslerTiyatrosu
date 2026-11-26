import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link } from 'react-router';
import { paths, usePaged } from './data.ts';
import {
  EmptyState,
  FilmCaption,
  LoadMore,
  LoadState,
  Poster,
  PosterGrid,
  ReviewText,
  Stars,
} from './parts.tsx';

interface TabProps {
  username: string;
}

const privateText = (username: string) => `${username} keeps this section private.`;

/** The years a shelf can be filtered by: this year and the fifteen before it. */
function recentYears(): string[] {
  const now = new Date().getFullYear();
  return Array.from({ length: 16 }, (_, n) => String(now - n));
}

/** W-PROFILE-04: each watched film once (FR-07.6), sorted and filtered. */
export function ShelvesTab({ username }: TabProps) {
  const [sort, setSort] = useState('watched');
  const [year, setYear] = useState('');
  const list = usePaged(
    (page) => paths.shelves(username, page, sort, year),
    (answer: Schemas['ShelvesPageDto']) => answer.films,
  );
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap gap-4 text-sm">
        <label className="flex items-center gap-2">
          Sort by
          <select
            value={sort}
            onChange={(event) => setSort(event.target.value)}
            className="rounded border border-neutral-700 bg-neutral-900 px-2 py-1"
          >
            <option value="watched">Last watched</option>
            <option value="rating">Rating</option>
            <option value="release">Release year</option>
          </select>
        </label>
        <label className="flex items-center gap-2">
          Year watched
          <select
            value={year}
            onChange={(event) => setYear(event.target.value)}
            className="rounded border border-neutral-700 bg-neutral-900 px-2 py-1"
          >
            <option value="">Any year</option>
            {recentYears().map((y) => (
              <option key={y} value={y}>
                {y}
              </option>
            ))}
          </select>
        </label>
      </div>
      <LoadState loaded={list.state} hiddenText={privateText(username)} retry={list.retry}>
        {({ items, hasMore }) =>
          items.length === 0 ? (
            <EmptyState
              title="Nothing on this shelf yet"
              text="Log a film and it lands on this shelf."
            />
          ) : (
            <>
              <PosterGrid>
                {items.map((item) => (
                  <li key={item.film.id}>
                    <Poster film={item.film} />
                    <FilmCaption film={item.film} />
                    {item.rating != null && <Stars rating={item.rating} />}
                  </li>
                ))}
              </PosterGrid>
              {hasMore && <LoadMore onClick={list.loadMore} busy={list.loadingMore} />}
            </>
          )
        }
      </LoadState>
    </div>
  );
}

const dateFormat = new Intl.DateTimeFormat('en-GB', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
  timeZone: 'UTC',
});

/** `YYYY-MM-DD` as "2 Nov 2026"; the date has no time zone, so it is read as UTC. */
function watchDate(day: string): string {
  return dateFormat.format(new Date(`${day}T00:00:00Z`));
}

/** W-DIARY-03: entries newest first (FR-08.5), with their reviews (FR-08.3). */
export function DiaryTab({ username }: TabProps) {
  const list = usePaged(
    (page) => paths.diary(username, page),
    (answer: Schemas['DiaryPageDto']) => answer.entries,
  );
  return (
    <LoadState loaded={list.state} hiddenText={privateText(username)} retry={list.retry}>
      {({ items, hasMore }) =>
        items.length === 0 ? (
          <EmptyState title="No diary entries yet" />
        ) : (
          <>
            <ol className="divide-y divide-neutral-800">
              {items.map((entry) => (
                <li key={entry.id} className="flex gap-4 py-4">
                  <div className="w-16 shrink-0">
                    <Poster film={entry.film} />
                  </div>
                  <div className="min-w-0 space-y-1">
                    <p className="font-semibold">
                      {entry.film.title}
                      {entry.film.release_year != null && (
                        <span className="font-normal text-neutral-400">
                          {' '}
                          · {entry.film.release_year}
                        </span>
                      )}
                    </p>
                    <p className="flex flex-wrap items-center gap-3 text-sm text-neutral-400">
                      <time dateTime={entry.watched_on}>{watchDate(entry.watched_on)}</time>
                      {entry.rating != null && <Stars rating={entry.rating} />}
                      {entry.rewatch && (
                        <span className="rounded bg-neutral-800 px-1.5 text-xs">Rewatch</span>
                      )}
                    </p>
                    {entry.review && <ReviewText review={entry.review} />}
                  </div>
                </li>
              ))}
            </ol>
            {hasMore && <LoadMore onClick={list.loadMore} busy={list.loadingMore} />}
          </>
        )
      }
    </LoadState>
  );
}

/** W-DIARY-04: films the owner wants to watch, most recently added first. */
export function WatchlistTab({ username }: TabProps) {
  const list = usePaged(
    (page) => paths.watchlist(username, page),
    (answer: Schemas['WatchlistPageDto']) => answer.films,
  );
  return (
    <LoadState loaded={list.state} hiddenText={privateText(username)} retry={list.retry}>
      {({ items, hasMore }) =>
        items.length === 0 ? (
          <EmptyState title="Add films you want to watch" />
        ) : (
          <>
            <PosterGrid>
              {items.map((film) => (
                <li key={film.id}>
                  <Poster film={film} />
                  <FilmCaption film={film} />
                </li>
              ))}
            </PosterGrid>
            {hasMore && <LoadMore onClick={list.loadMore} busy={list.loadingMore} />}
          </>
        )
      }
    </LoadState>
  );
}

/** W-LISTS-02: the owner's lists, newest first, each with its first posters. */
export function ListsTab({ username }: TabProps) {
  const list = usePaged(
    (page) => paths.lists(username, page),
    (answer: Schemas['ListsPageDto']) => answer.lists,
  );
  return (
    <LoadState loaded={list.state} hiddenText={privateText(username)} retry={list.retry}>
      {({ items, hasMore }) =>
        items.length === 0 ? (
          <EmptyState title="No lists yet" text="Make lists for any mood, theme or friend." />
        ) : (
          <>
            <ul className="grid gap-4 sm:grid-cols-2">
              {items.map((summary) => (
                <li key={summary.id}>
                  <Link
                    to={`/lists/${summary.id}`}
                    className="block rounded-lg border border-neutral-800 p-4 hover:bg-neutral-900"
                  >
                    <div className="mb-3 grid grid-cols-4 gap-2" aria-hidden="true">
                      {summary.preview.map((film) => (
                        <Poster key={film.id} film={film} />
                      ))}
                    </div>
                    <p className="font-semibold">{summary.title}</p>
                    {summary.description && (
                      <p className="line-clamp-2 text-sm text-neutral-400">{summary.description}</p>
                    )}
                    <p className="mt-1 text-sm text-neutral-400">
                      {summary.film_count === 1 ? '1 film' : `${summary.film_count} films`}
                    </p>
                  </Link>
                </li>
              ))}
            </ul>
            {hasMore && <LoadMore onClick={list.loadMore} busy={list.loadingMore} />}
          </>
        )
      }
    </LoadState>
  );
}
