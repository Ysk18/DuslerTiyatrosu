import type { Schemas } from '@solaris/api-types';
import { useState } from 'react';
import { useSearchParams } from 'react-router';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { paths } from '../../../app/paths.ts';
import {
  Button,
  Confirmation,
  cx,
  EmptyState,
  ErrorState,
  Icon,
  NotFound,
  RatingStars,
  Skeleton,
  SpoilerVeil,
  useLayout,
  useToast,
} from '../../../design/index.ts';
import {
  cinemaOf,
  type DiaryEntry,
  endpoints,
  MONTHS,
  sameUser,
  useMe,
  usePaged,
  useResource,
  watchDate,
  weekday,
  watchYears,
  type YearStats,
} from '../data.ts';
import { useCinemaName } from '../hooks.ts';
import { BackLink, Caption, FilmTitle, LoadMore, PillSelect, RowMenu, Thumb } from '../parts.tsx';
import EditEntryDialog from './EditEntryDialog.tsx';
import { EntryPanel } from './EntryPanel.tsx';
import LogFilmDialog from './LogFilmDialog.tsx';
import ReviewEditor, { type ReviewTarget } from './ReviewEditor.tsx';

const ID = 'W-DIARY-03';
const COLUMNS =
  'grid grid-cols-[3rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 tablet:grid-cols-[3.5rem_minmax(0,1fr)_8.5rem_4.5rem_9rem] tablet:gap-x-4';

const monthKey = (day: string) => day.slice(0, 7);
const monthTitle = (key: string) => `${MONTHS[Number(key.slice(5, 7)) - 1]} ${key.slice(0, 4)}`;

/** The entries of one loaded page run, grouped by the month they were watched in. */
function byMonth(entries: DiaryEntry[]): [string, DiaryEntry[]][] {
  const groups = new Map<string, DiaryEntry[]>();
  for (const entry of entries) {
    const key = monthKey(entry.watched_on);
    groups.set(key, [...(groups.get(key) ?? []), entry]);
  }
  return [...groups.entries()];
}

/**
 * W-DIARY-03 · the diary: every log, newest first, grouped by month, with a year filter and the
 * months of that year with their counts (the diary's own month counts, BG-PROF-13; the year's
 * statistics while that route answers nothing). The owner logs, edits, deletes (with Undo,
 * BG-PROF-14) and writes reviews; a spoiler review stays veiled until the reader shows it
 * (FR-08.3); its author reads it open with a Spoiler label. `?entry=` opens one entry
 * (BG-PROF-15).
 */
export default function DiaryPage({ username }: { username: string }) {
  const me = useMe();
  const owner = me !== null && sameUser(me.username, username);
  const toast = useToast();
  const name = useCinemaName(username);
  const [search, setSearch] = useSearchParams();
  const thisYear = new Date().getFullYear();
  // `null` until the newest entry is known: the diary opens on that year with its months
  // (W-DIARY-03.hover-row, RR-043), or on All years when it is empty.
  const [chosenYear, setYear] = useState<string | null>(null);
  const year = chosenYear ?? '';
  const [month, setMonth] = useState(0);
  const diary = usePaged<Schemas['DiaryPageDto'], DiaryEntry>(
    (page) => endpoints.diary(username, page, year, month),
    (page) => page.entries,
  );
  const newest =
    chosenYear === null && diary.state.status === 'ready'
      ? (diary.state.data.items[0]?.watched_on.slice(0, 4) ?? '')
      : null;
  if (newest !== null) setYear(newest);
  // Month counts at the diary's level (BG-PROF-13). An answer with no viewing at all may be
  // the contract placeholder: the year's statistics (when visible) count the months then.
  const [diaryMonths] = useResource<Schemas['DiaryMonthsDto']>(
    year ? endpoints.diaryMonths(username, Number(year)) : null,
  );
  const fromDiary =
    diaryMonths.status === 'ready' && diaryMonths.data.months.some((m) => m.viewings > 0)
      ? diaryMonths.data.months
      : null;
  const needStats = year !== '' && diaryMonths.status !== 'loading' && fromDiary === null;
  const [stats] = useResource<YearStats>(
    needStats ? endpoints.stats(username, Number(year)) : null,
  );
  const openEntry = search.get('entry');
  const [panelVersion, setPanelVersion] = useState(0);
  const [editing, setEditing] = useState<DiaryEntry | null>(null);
  const [deleting, setDeleting] = useState<DiaryEntry | null>(null);
  const [busy, setBusy] = useState(false);
  const [review, setReview] = useState<ReviewTarget | null>(null);
  const logging = owner && search.get('log') === '1';
  const [loggingHere, setLoggingHere] = useState(false);

  if (name.status === 'hidden' || diary.state.status === 'hidden') return <NotFound />;
  const shownName = name.status === 'ready' ? name.data : username;

  function closeLog() {
    setLoggingHere(false);
    if (search.get('log')) {
      const next = new URLSearchParams(search);
      next.delete('log');
      setSearch(next, { replace: true });
    }
  }

  function closeEntry() {
    const next = new URLSearchParams(search);
    next.delete('entry');
    setSearch(next, { replace: true });
  }

  async function remove(entry: DiaryEntry) {
    setBusy(true);
    const at =
      diary.state.status === 'ready'
        ? Math.max(
            0,
            diary.state.data.items.findIndex((item) => item.id === entry.id),
          )
        : 0;
    try {
      await api(endpoints.entry(entry.id), { method: 'DELETE' });
      setDeleting(null);
      if (openEntry === entry.id) closeEntry();
      diary.update((items) => items.filter((item) => item.id !== entry.id));
      // Undo restores the same entry, with its id and review (BG-PROF-14, UI-071), within ten
      // minutes; logging it again would be a new entry, so it is never used for this.
      toast.show({
        message: 'Entry deleted',
        tone: 'info',
        action: {
          label: 'Undo',
          onClick: () =>
            void api(endpoints.restore(entry.id), { method: 'POST' })
              .then(() =>
                diary.update((items) => {
                  if (items.some((item) => item.id === entry.id)) return items;
                  const next = [...items];
                  next.splice(Math.min(at, next.length), 0, entry);
                  return next;
                }),
              )
              .catch((error: unknown) =>
                toast.show({
                  message:
                    error instanceof ApiError && error.status === 404
                      ? 'This entry can’t be brought back now.'
                      : 'Couldn’t bring the entry back. Try again.',
                  tone: 'error',
                }),
              ),
        },
      });
    } catch {
      toast.show({ message: 'Couldn’t delete the entry. Try again.', tone: 'error' });
    } finally {
      setBusy(false);
    }
  }

  const perMonth = fromDiary ?? (stats.status === 'ready' ? stats.data.per_month : []);
  const months = perMonth.filter((m) => m.viewings > 0).reverse();

  const yearOptions = [
    { value: '', label: 'All years' },
    ...watchYears(thisYear).map((y) => ({ value: String(y), label: String(y) })),
  ];

  return (
    <div id="panel-diary" data-testid={ID} className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center gap-3">
        <BackLink to={paths.cinema(username)}>{cinemaOf(shownName)}</BackLink>
        {owner && (
          <Button
            variant="primary"
            icon="add_circle"
            testId="W-PROFILE-05.log-film"
            className="ml-auto"
            onClick={() => setLoggingHere(true)}
          >
            Log a film
          </Button>
        )}
      </div>
      <div className="flex flex-col gap-6 laptop-compact:flex-row laptop-compact:items-start">
        <aside className="flex flex-col gap-4 laptop-compact:sticky laptop-compact:top-6 laptop-compact:w-45 laptop-compact:shrink-0">
          <h1 className="type-display-xl text-text-primary uppercase">Diary</h1>
          <PillSelect
            id="diary-year"
            label="Year"
            value={year}
            onChange={(value) => {
              setYear(value);
              setMonth(0);
            }}
            options={yearOptions}
          />
          {year && months.length > 0 && (
            <div
              role="radiogroup"
              aria-label={`Months of ${year}`}
              className="flex gap-2 overflow-x-auto laptop-compact:flex-col laptop-compact:gap-0.5"
            >
              {[
                { month: 0, viewings: months.reduce((sum, m) => sum + m.viewings, 0) },
                ...months,
              ].map((m) => (
                <button
                  key={m.month}
                  type="button"
                  role="radio"
                  aria-checked={month === m.month}
                  onClick={() => setMonth(m.month)}
                  className={cx(
                    'flex min-h-10 shrink-0 items-center justify-between gap-3 rounded-m px-3 type-label-l',
                    month === m.month
                      ? 'bg-surface-2 text-text-primary laptop-compact:border-l-2 laptop-compact:border-accent-text'
                      : 'text-text-secondary hover:bg-surface-1',
                  )}
                >
                  {m.month === 0 ? 'All' : MONTHS[m.month - 1]}
                  <span className="type-mono-s text-text-tertiary">{m.viewings}</span>
                </button>
              ))}
            </div>
          )}
        </aside>

        <div className="flex min-w-0 flex-1 flex-col">
          {diary.state.status === 'loading' && (
            <div aria-busy="true" className="flex flex-col gap-3">
              {Array.from({ length: 5 }, (_, index) => (
                <Skeleton key={index} shape="row" />
              ))}
            </div>
          )}
          {diary.state.status === 'failed' && (
            <ErrorState
              title="Couldn’t load the diary"
              text="Check your connection and try again."
              onRetry={diary.reload}
            />
          )}
          {diary.state.status === 'ready' && diary.state.data.items.length === 0 && (
            <EmptyState
              icon="menu_book"
              title={
                month
                  ? `Nothing logged in ${MONTHS[month - 1]} ${year}`
                  : year
                    ? `Nothing logged in ${year}`
                    : owner
                      ? 'Your diary is empty'
                      : 'No diary entries yet'
              }
              text={
                owner && !year
                  ? 'Log the films you watch and they line up here by date.'
                  : year
                    ? 'Pick another month or year.'
                    : `${shownName} hasn’t logged a film yet.`
              }
              action={
                owner && !year ? (
                  <Button variant="primary" icon="add_circle" onClick={() => setLoggingHere(true)}>
                    Log a film
                  </Button>
                ) : undefined
              }
            />
          )}
          {diary.state.status === 'ready' && diary.state.data.items.length > 0 && (
            <>
              <div
                aria-hidden="true"
                className={cx(COLUMNS, 'hidden border-b border-outline-subtle pb-2 tablet:grid')}
              >
                {['Day', 'Film', 'Rating this log', 'Rewatch', 'Review'].map((label) => (
                  <span
                    key={label}
                    className="type-mono-s whitespace-nowrap text-text-tertiary uppercase"
                  >
                    {label}
                  </span>
                ))}
              </div>
              {byMonth(diary.state.data.items).map(([key, entries]) => (
                <section key={key} aria-labelledby={`month-${key}`} className="flex flex-col">
                  <div className="flex items-baseline justify-between pt-6 pb-2">
                    <h2 id={`month-${key}`} className="type-display-s text-text-primary uppercase">
                      {monthTitle(key)}
                    </h2>
                    <Caption>
                      {entries.length} {entries.length === 1 ? 'entry' : 'entries'}
                    </Caption>
                  </div>
                  <ul className="flex flex-col">
                    {entries.map((entry) => (
                      <Row
                        key={entry.id}
                        entry={entry}
                        owner={owner}
                        onEdit={() => setEditing(entry)}
                        onDelete={() => setDeleting(entry)}
                        onReview={() =>
                          setReview({
                            entryId: entry.id,
                            film: entry.film,
                            watched_on: entry.watched_on,
                            rating: entry.rating ?? null,
                            review: entry.review
                              ? { text: entry.review.text, spoiler: entry.review.spoiler }
                              : null,
                          })
                        }
                      />
                    ))}
                  </ul>
                </section>
              ))}
              {diary.state.data.hasMore && (
                <LoadMore loading={diary.loadingMore} onClick={diary.loadMore} />
              )}
            </>
          )}
        </div>
      </div>

      {(logging || loggingHere) && me && (
        <LogFilmDialog
          username={me.username}
          onClose={closeLog}
          onLogged={() => diary.reload()}
          onReview={(entry) =>
            setReview({
              entryId: entry.id,
              film: entry.film,
              watched_on: entry.watched_on,
              rating: entry.rating,
              review: null,
            })
          }
        />
      )}
      {openEntry && (
        <EntryPanel
          key={`${openEntry}#${panelVersion}`}
          entryId={openEntry}
          username={username}
          owner={owner}
          onClose={closeEntry}
          onEdit={setEditing}
          onDelete={setDeleting}
        />
      )}
      {editing && (
        <EditEntryDialog
          entry={editing}
          onClose={() => setEditing(null)}
          onSaved={(saved) => {
            setEditing(null);
            setPanelVersion((n) => n + 1);
            diary.update((items) => items.map((item) => (item.id === saved.id ? saved : item)));
            toast.show({ message: 'Entry saved', tone: 'success' });
          }}
        />
      )}
      {review && (
        <ReviewEditor
          target={review}
          onClose={() => setReview(null)}
          onSaved={(saved) => {
            const id = review.entryId;
            setReview(null);
            diary.update((items) =>
              items.map((item) =>
                item.id === id
                  ? { ...item, review: saved ? { id: item.review?.id ?? id, ...saved } : null }
                  : item,
              ),
            );
            diary.reload();
          }}
        />
      )}
      {deleting && (
        <Confirmation
          title="Delete this entry?"
          text={`${deleting.film.title}, watched ${watchDate(deleting.watched_on)}, and its review will be deleted. Your current rating for this film stays.`}
          confirmLabel="Delete entry"
          destructive
          busy={busy}
          testId={`${ID}.delete-dialog`}
          cancelTestId={`${ID}.delete-dialog.cancel`}
          confirm={{ testId: `${ID}.delete-dialog.confirm` }}
          onCancel={() => setDeleting(null)}
          onConfirm={() => void remove(deleting)}
        />
      )}
    </div>
  );
}

function Row({
  entry,
  owner,
  onEdit,
  onDelete,
  onReview,
}: {
  entry: DiaryEntry;
  owner: boolean;
  onEdit: () => void;
  onDelete: () => void;
  onReview: () => void;
}) {
  const row = `${ID}.entry-${entry.id}`;
  const title = entry.film.title;
  const phone = useLayout() === 'phone';
  const reset = 'tablet:col-start-auto tablet:row-start-auto';
  return (
    <li
      data-testid={row}
      className={cx(
        COLUMNS,
        'border-b border-outline-subtle py-3 focus-within:bg-surface-1 hover:bg-surface-1',
      )}
    >
      <span className="row-span-2 flex flex-col items-center tablet:row-span-1">
        <span className="type-display-s text-text-primary">{entry.watched_on.slice(8, 10)}</span>
        <span className="type-mono-s text-text-tertiary uppercase">
          {weekday(entry.watched_on)}
        </span>
      </span>
      <div className="flex min-w-0 items-center gap-3">
        <Thumb film={entry.film} className="w-11" />
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <FilmTitle film={entry.film} />
          {entry.review &&
            (entry.review.spoiler && owner ? (
              // The author reads their own spoiler review open, labelled (W-DIARY-03 side panel).
              <div className="flex flex-col items-start gap-1">
                <span
                  data-testid={`${row}.spoiler-label`}
                  className="inline-flex items-center gap-1 rounded-xs bg-spoiler-veil px-1.5 py-0.5 type-mono-s text-spoiler-text uppercase"
                >
                  <Icon name="visibility_off" size={14} />
                  Spoiler
                </span>
                <p
                  data-testid={`${row}.text`}
                  className="line-clamp-3 type-body-m text-text-secondary [overflow-wrap:anywhere]"
                >
                  {entry.review.text}
                </p>
              </div>
            ) : entry.review.spoiler ? (
              <div className="max-w-md">
                <SpoilerVeil film={title} testId={`${row}.show-spoiler`}>
                  <p
                    data-testid={`${row}.text`}
                    className="line-clamp-3 type-body-m text-text-secondary [overflow-wrap:anywhere]"
                  >
                    {entry.review.text}
                  </p>
                </SpoilerVeil>
              </div>
            ) : (
              <p
                data-testid={`${row}.text`}
                className="line-clamp-2 type-body-m text-text-secondary [overflow-wrap:anywhere]"
              >
                {entry.review.text}
              </p>
            ))}
        </div>
      </div>
      <span className={cx('col-start-2 row-start-2 pl-14 tablet:pl-0', reset)}>
        {entry.rating != null ? (
          <RatingStars value={entry.rating} size={14} />
        ) : (
          <span className="type-mono-s text-text-tertiary">No rating</span>
        )}
      </span>
      <span
        className={cx('col-start-3 row-start-2 justify-self-end tablet:justify-self-start', reset)}
      >
        {entry.rewatch && (
          <span
            role="img"
            aria-label="Rewatch"
            data-testid={`${row}.rewatch`}
            className="text-text-secondary"
          >
            <Icon name="replay" size={20} />
          </span>
        )}
      </span>
      <span className={cx('col-start-3 row-start-1 flex items-center justify-end gap-1', reset)}>
        {owner && phone ? (
          <RowMenu
            title={title}
            testId={`${row}.more`}
            entries={[
              {
                kind: 'button',
                label: entry.review ? 'Edit review' : 'Write review',
                icon: entry.review ? 'notes' : 'rate_review',
                onSelect: onReview,
              },
              { kind: 'button', label: 'Edit entry', icon: 'edit', onSelect: onEdit },
              {
                kind: 'button',
                label: 'Delete entry',
                icon: 'delete',
                danger: true,
                onSelect: onDelete,
              },
            ]}
          />
        ) : owner ? (
          <>
            <Button
              size="s"
              variant="ghost"
              icon={entry.review ? 'notes' : 'rate_review'}
              label={`${entry.review ? 'Edit review' : 'Write review'}: ${title}`}
              onClick={onReview}
            />
            <Button
              size="s"
              variant="ghost"
              icon="edit"
              label={`Edit entry: ${title}`}
              onClick={onEdit}
            />
            <Button
              size="s"
              variant="ghost"
              icon="delete"
              label={`Delete entry: ${title}`}
              onClick={onDelete}
            />
          </>
        ) : entry.review ? (
          <span role="img" aria-label="Has a review" className="text-text-secondary">
            <Icon name="notes" size={20} />
          </span>
        ) : null}
      </span>
    </li>
  );
}
