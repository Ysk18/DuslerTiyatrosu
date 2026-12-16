import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { Link, useNavigate } from 'react-router';
import { api } from '../../api/client.ts';
import { ListablePoster } from './AddToListPoster.tsx';
import { failureText, type Paged, paths, usePaged, watchDate } from './data.ts';
import { ListTextsDialog } from './ListDialogs.tsx';
import { DeleteEntryDialog, EntryDialog, ReviewDialog } from './OwnerDialogs.tsx';
import {
  EmptyState,
  FilmCaption,
  FilmLink,
  LoadMore,
  LoadState,
  Poster,
  PosterGrid,
  ReviewText,
  Stars,
} from './parts.tsx';
import { buttonStyles } from './styles.ts';

export interface TabProps {
  username: string;
  /** The signed-in user owns this cinema: show the owner's actions. */
  own: boolean;
  /** After a change: shows `message` and reads the section again. */
  changed: (message: string) => void;
}

type Entry = Schemas['DiaryEntryDto'];
type OpenDialog = { kind: 'edit' | 'delete' | 'review'; entry: Entry } | null;

const privateText = (username: string) => `${username} keeps this section private.`;

/** Test id of that text: on the cinema's own design ID (W-PROFILE-05 own, W-PROFILE-01 visited). */
const privateId = (own: boolean) => `${own ? 'W-PROFILE-05' : 'W-PROFILE-01'}.section-private`;

/** The years a shelf can be filtered by: this year and the fifteen before it. */
function recentYears(): string[] {
  const now = new Date().getFullYear();
  return Array.from({ length: 16 }, (_, n) => String(now - n));
}

/** W-PROFILE-04: each watched film once (FR-07.6), sorted and filtered. */
export function ShelvesTab({ username, own }: TabProps) {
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
      <LoadState
        loaded={list.state}
        hiddenText={privateText(username)}
        hiddenTestId={privateId(own)}
        retry={list.retry}
      >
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
                    <ListablePoster film={item.film}>
                      <FilmLink film={item.film}>
                        <Poster film={item.film} />
                        <FilmCaption film={item.film} />
                      </FilmLink>
                    </ListablePoster>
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

const MONTHS = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];

/** The Diary tab's filters (W-DIARY-03): a year select, then a month within that year. */
function DiaryFilter({
  year,
  month,
  onChange,
}: {
  year: string;
  month: number;
  onChange: (year: string, month: number) => void;
}) {
  const chip =
    'cursor-pointer rounded border border-neutral-700 px-2 py-1 has-checked:border-rose-400 has-checked:bg-neutral-800 has-focus-visible:outline-2 has-focus-visible:outline-rose-400';
  return (
    <div className="flex flex-wrap items-center gap-4 text-sm">
      <label className="flex items-center gap-2">
        Year
        <select
          value={year}
          data-testid="W-DIARY-03.year"
          onChange={(event) => onChange(event.target.value, 0)}
          className="rounded border border-neutral-700 bg-neutral-900 px-2 py-1"
        >
          <option value="">Every year</option>
          {recentYears().map((y) => (
            <option key={y} value={y}>
              {y}
            </option>
          ))}
        </select>
      </label>
      {year && (
        <div
          role="radiogroup"
          aria-label="Month"
          data-testid="W-DIARY-03.month"
          className="flex flex-wrap gap-1"
        >
          {['All', ...MONTHS.map((name) => name.slice(0, 3))].map((label, index) => (
            <label key={label} className={chip}>
              <input
                type="radio"
                name="diary-month"
                className="sr-only"
                checked={month === index}
                onChange={() => onChange(year, index)}
              />
              {label}
            </label>
          ))}
        </div>
      )}
    </div>
  );
}

/**
 * W-DIARY-03: entries newest first, filtered by year and month (FR-08.5), with their reviews
 * (FR-08.3).
 */
export function DiaryTab({ username, own, changed }: TabProps) {
  const [dialog, setDialog] = useState<OpenDialog>(null);
  const [filter, setFilter] = useState({ year: '', month: 0 });
  const list = usePaged(
    (page) => paths.diary(username, page, filter.year, filter.month),
    (answer: Schemas['DiaryPageDto']) => answer.entries,
  );
  const emptyTitle = !filter.year
    ? 'No diary entries yet'
    : filter.month
      ? `No entries in ${MONTHS[filter.month - 1]} ${filter.year}`
      : `No entries in ${filter.year}`;
  return (
    <div className="space-y-4">
      <DiaryFilter
        year={filter.year}
        month={filter.month}
        onChange={(year, month) => setFilter({ year, month })}
      />
      <DiaryEntries
        list={list}
        username={username}
        own={own}
        changed={changed}
        emptyTitle={emptyTitle}
        dialog={dialog}
        setDialog={setDialog}
      />
    </div>
  );
}

function DiaryEntries({
  list,
  username,
  own,
  changed,
  emptyTitle,
  dialog,
  setDialog,
}: TabProps & {
  list: Paged<Entry>;
  emptyTitle: string;
  dialog: OpenDialog;
  setDialog: (dialog: OpenDialog) => void;
}) {
  return (
    <LoadState
      loaded={list.state}
      hiddenText={privateText(username)}
      hiddenTestId={privateId(own)}
      retry={list.retry}
    >
      {({ items, hasMore }) =>
        items.length === 0 ? (
          <EmptyState title={emptyTitle} />
        ) : (
          <>
            <ol className="divide-y divide-neutral-800">
              {items.map((entry) => (
                <li key={entry.id} className="flex gap-4 py-4">
                  <div className="w-16 shrink-0">
                    <FilmLink film={entry.film} decorative>
                      <Poster film={entry.film} />
                    </FilmLink>
                  </div>
                  <div className="min-w-0 space-y-1">
                    <p className="font-semibold">
                      <FilmLink film={entry.film}>
                        {entry.film.title}
                        {entry.film.release_year != null && (
                          <span className="font-normal text-neutral-400">
                            {' '}
                            · {entry.film.release_year}
                          </span>
                        )}
                      </FilmLink>
                    </p>
                    <p className="flex flex-wrap items-center gap-3 text-sm text-neutral-400">
                      <time dateTime={entry.watched_on}>{watchDate(entry.watched_on)}</time>
                      {entry.rating != null && <Stars rating={entry.rating} />}
                      {entry.rewatch && (
                        <span
                          data-testid={`W-DIARY-03.entry-${entry.id}.rewatch`}
                          className="rounded bg-neutral-800 px-1.5 text-xs"
                        >
                          Rewatch
                        </span>
                      )}
                    </p>
                    {entry.review && (
                      <ReviewText
                        review={entry.review}
                        testId={`W-DIARY-03.entry-${entry.id}.text`}
                      />
                    )}
                    {own && (
                      <p className="flex flex-wrap gap-1 pt-1">
                        <button
                          type="button"
                          aria-label={`${entry.review ? 'Edit review' : 'Write review'}: ${entry.film.title}`}
                          onClick={() => setDialog({ kind: 'review', entry })}
                          className={buttonStyles.quiet}
                        >
                          {entry.review ? 'Edit review' : 'Write review'}
                        </button>
                        <button
                          type="button"
                          aria-label={`Edit entry: ${entry.film.title}`}
                          onClick={() => setDialog({ kind: 'edit', entry })}
                          className={buttonStyles.quiet}
                        >
                          Edit
                        </button>
                        <button
                          type="button"
                          aria-label={`Delete entry: ${entry.film.title}`}
                          onClick={() => setDialog({ kind: 'delete', entry })}
                          className={buttonStyles.quiet}
                        >
                          Delete
                        </button>
                      </p>
                    )}
                  </div>
                </li>
              ))}
            </ol>
            {hasMore && <LoadMore onClick={list.loadMore} busy={list.loadingMore} />}
            {dialog?.kind === 'edit' && (
              <EntryDialog
                entry={dialog.entry}
                onClose={() => setDialog(null)}
                onSaved={() => changed('Saved')}
              />
            )}
            {dialog?.kind === 'delete' && (
              <DeleteEntryDialog
                entry={dialog.entry}
                onClose={() => setDialog(null)}
                onDeleted={() => changed('Entry deleted')}
              />
            )}
            {dialog?.kind === 'review' && (
              <ReviewDialog
                entry={dialog.entry}
                onClose={() => setDialog(null)}
                onSaved={changed}
              />
            )}
          </>
        )
      }
    </LoadState>
  );
}

/** W-DIARY-04: films the owner wants to watch, most recently added first. */
export function WatchlistTab({ username, own, changed }: TabProps) {
  const [error, setError] = useState<string | null>(null);
  const list = usePaged(
    (page) => paths.watchlist(username, page),
    (answer: Schemas['WatchlistPageDto']) => answer.films,
  );
  return (
    <LoadState
      loaded={list.state}
      hiddenText={privateText(username)}
      hiddenTestId={privateId(own)}
      retry={list.retry}
    >
      {({ items, hasMore }) =>
        items.length === 0 ? (
          <EmptyState title="Add films you want to watch" />
        ) : (
          <>
            <PosterGrid>
              {items.map((film) => (
                <li key={film.id}>
                  <ListablePoster film={film}>
                    <FilmLink film={film}>
                      <Poster film={film} />
                      <FilmCaption film={film} />
                    </FilmLink>
                  </ListablePoster>
                  {own && (
                    <button
                      type="button"
                      aria-label={`Remove from watchlist: ${film.title}`}
                      onClick={() => {
                        setError(null);
                        api(paths.watchlistFilm(film.id), { method: 'DELETE' })
                          .then(() => changed('Removed from your watchlist'))
                          .catch((failure: unknown) =>
                            setError(failureText(failure, "Couldn't remove it. Try again.")),
                          );
                      }}
                      className={`${buttonStyles.quiet} mt-1 w-full`}
                    >
                      Remove
                    </button>
                  )}
                </li>
              ))}
            </PosterGrid>
            {error && (
              <p role="alert" className="text-sm text-red-300">
                {error}
              </p>
            )}
            {hasMore && <LoadMore onClick={list.loadMore} busy={list.loadingMore} />}
          </>
        )
      }
    </LoadState>
  );
}

/** W-LISTS-02: the owner's lists, newest first, each with its first posters. */
export function ListsTab({ username, own }: TabProps) {
  const navigate = useNavigate();
  const [creating, setCreating] = useState(false);
  const list = usePaged(
    (page) => paths.lists(username, page),
    (answer: Schemas['ListsPageDto']) => answer.lists,
  );
  return (
    <div className="space-y-4">
      {own && (
        <button
          type="button"
          data-testid="W-LISTS-02.new-list"
          onClick={() => setCreating(true)}
          className={buttonStyles.primary}
        >
          New list
        </button>
      )}
      {creating && (
        <ListTextsDialog
          heading="New list"
          onClose={() => setCreating(false)}
          save={async (texts) => {
            const created = await api<Schemas['CreatedList']>(paths.newList, {
              method: 'POST',
              body: texts,
            });
            navigate(`/lists/${created.id}`);
          }}
        />
      )}
      <LoadState
        loaded={list.state}
        hiddenText={privateText(username)}
        hiddenTestId={privateId(own)}
        retry={list.retry}
      >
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
                        <p className="line-clamp-2 text-sm text-neutral-400">
                          {summary.description}
                        </p>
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
    </div>
  );
}
