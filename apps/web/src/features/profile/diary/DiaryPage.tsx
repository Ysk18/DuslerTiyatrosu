import type { Schemas } from '@solaris/api-types';
import { type MouseEvent, type ReactNode, useCallback, useState } from 'react';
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
  useMediaQuery,
  useToast,
} from '../../../design/index.ts';
import {
  cinemaOf,
  countOf,
  type DiaryEntry,
  endpoints,
  grouped,
  MONTHS,
  sameUser,
  useMe,
  usePaged,
  useResource,
  watchDate,
  weekday,
  type YearStats,
} from '../data.ts';
import { useCinemaName, useDiaryYears, useFocusAfter } from '../hooks.ts';
import { BackLink, Caption, FilmTitle, LoadMore, PillSelect, RowMenu, Thumb } from '../parts.tsx';
import { useShelfShell } from '../shelfShell.tsx';
import EditEntryDialog from './EditEntryDialog.tsx';
import { EntryPanel } from './EntryPanel.tsx';
import LogFilmDialog from './LogFilmDialog.tsx';
import ReviewEditor, { type ReviewTarget } from './ReviewEditor.tsx';

const ID = 'W-DIARY-03';
/** `?year=all`: every year, unlike no `year`, which means the newest entry's. */
const ALL_YEARS = 'all';
// W-DIARY-03.hover-row and .phone: day, poster, film, then (from 768 px) rating, rewatch, review,
// and the actions. The rating column is 124 px, not the frame's 110: the header's "Rating this
// log" in the 11 px mono token (the frame draws it at 10 px) ran into "Rewatch".
const COLUMNS =
  'grid grid-cols-[40px_40px_minmax(0,1fr)_44px] items-center gap-x-3 tablet:grid-cols-[56px_44px_minmax(0,1fr)_124px_80px_70px_96px]';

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

/** Newest watch first (FR-08.5); entries of one day keep their order. */
const newestFirst = (entries: DiaryEntry[]) =>
  [...entries].sort((a, b) => b.watched_on.localeCompare(a.watched_on));

/**
 * W-DIARY-03 · the diary: every log, newest first, grouped by month, with a year filter and the
 * months of that year with their counts (the diary's own month counts, BG-PROF-13; the year's
 * statistics while that route answers nothing). The owner logs, edits, deletes (with Undo,
 * BG-PROF-14) and writes reviews; a spoiler review stays veiled until the reader shows it
 * (FR-08.3); its author reads it open with a Spoiler label. The address keeps what is shown:
 * `?year=` (a year, or `all`), `&month=` and `&entry=`, the entry open in the side panel
 * (BG-PROF-15).
 */
export default function DiaryPage({ username }: { username: string }) {
  const me = useMe();
  const owner = me !== null && sameUser(me.username, username);
  const toast = useToast();
  const name = useCinemaName(username);
  const [search, setSearch] = useSearchParams();
  // Without a year in the address the diary opens on the year of its newest entry
  // (W-DIARY-03.hover-row, RR-043), or on All years when it is empty; `null` until known.
  const [openedOn, setOpenedOn] = useState<string | null>(null);
  const askedYear = search.get('year');
  const chosenYear =
    askedYear === ALL_YEARS
      ? ''
      : askedYear !== null && /^\d{4}$/.test(askedYear)
        ? askedYear
        : openedOn;
  const year = chosenYear ?? '';
  const askedMonth = Number(search.get('month'));
  const month = year && askedMonth >= 1 && askedMonth <= 12 ? Math.trunc(askedMonth) : 0;
  const diary = usePaged<Schemas['DiaryPageDto'], DiaryEntry>(
    (page) => endpoints.diary(username, page, year, month),
    (page) => page.entries,
  );
  const newest =
    chosenYear === null && diary.state.status === 'ready'
      ? (diary.state.data.items[0]?.watched_on.slice(0, 4) ?? '')
      : null;
  if (newest !== null) setOpenedOn(newest);
  // Month counts at the diary's level (BG-PROF-13). An answer with no viewing at all may be
  // the contract placeholder: the year's statistics (when visible) count the months then.
  const [diaryMonths, reloadMonths] = useResource<Schemas['DiaryMonthsDto']>(
    year ? endpoints.diaryMonths(username, Number(year)) : null,
  );
  const fromDiary =
    diaryMonths.status === 'ready' && diaryMonths.data.months.some((m) => m.viewings > 0)
      ? diaryMonths.data.months
      : null;
  const needStats = year !== '' && diaryMonths.status !== 'loading' && fromDiary === null;
  const [stats, reloadStats] = useResource<YearStats>(
    needStats ? endpoints.stats(username, Number(year)) : null,
  );
  const openEntry = search.get('entry');
  const [panelVersion, setPanelVersion] = useState(0);
  const [editing, setEditing] = useState<DiaryEntry | null>(null);
  const [deleting, setDeleting] = useState<DiaryEntry | null>(null);
  const [busy, setBusy] = useState(false);
  const [review, setReview] = useState<ReviewTarget | null>(null);
  const years = useDiaryYears(username);
  const logging = owner && search.get('log') === '1';
  const [loggingHere, setLoggingHere] = useState(false);
  const layout = useLayout();
  const focusAfter = useFocusAfter();
  const openLog = useCallback(() => setLoggingHere(true), []);
  const shownName = name.status === 'ready' ? name.data : username;
  const { titled } = useShelfShell({
    title: owner ? 'Diary' : diaryOf(shownName),
    username,
    onLog: owner ? openLog : undefined,
  });

  if (name.status === 'hidden' || diary.state.status === 'hidden') return <NotFound />;

  /** The filters of the address; a `null` leaves its key out. */
  function show(filters: Record<string, string | null>, replace = true) {
    const next = new URLSearchParams(search);
    for (const [key, value] of Object.entries(filters)) {
      if (value === null) next.delete(key);
      else next.set(key, value);
    }
    setSearch(next, { replace });
  }

  /** After any change of an entry: the counts and the loaded pages, as the server has them. */
  function changed() {
    diary.refresh();
    reloadMonths();
    reloadStats();
  }

  const shows = (entry: DiaryEntry) =>
    (!year || entry.watched_on.startsWith(year)) &&
    (!month || Number(entry.watched_on.slice(5, 7)) === month);

  function closeLog() {
    setLoggingHere(false);
    if (search.get('log')) show({ log: null });
  }

  /** The control of `id`'s row that opens the entry. */
  const rowButton = (id: string) =>
    document.querySelector<HTMLElement>(`[data-testid="${ID}.entry-${id}.open"]`);

  function closeEntry() {
    const id = openEntry;
    show({ entry: null });
    if (id) focusAfter(() => rowButton(id));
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
      if (openEntry === entry.id) show({ entry: null });
      // The row and its button are gone: the focus goes to the next entry (WPR-046).
      const items = diary.state.status === 'ready' ? diary.state.data.items : [];
      const neighbour = items[at + 1] ?? items[at - 1];
      focusAfter(() =>
        neighbour ? rowButton(neighbour.id) : document.getElementById('diary-year'),
      );
      diary.update((shown) => shown.filter((item) => item.id !== entry.id));
      changed();
      // Undo restores the same entry, with its id and review (BG-PROF-14, UI-071), within ten
      // minutes; logging it again would be a new entry, so it is never used for this.
      toast.show({
        message: 'Entry deleted',
        tone: 'info',
        action: {
          label: 'Undo',
          onClick: () =>
            void api(endpoints.restore(entry.id), { method: 'POST' })
              .then(() => {
                diary.update((items) => {
                  if (items.some((item) => item.id === entry.id)) return items;
                  const next = [...items];
                  next.splice(Math.min(at, next.length), 0, entry);
                  return next;
                });
                changed();
              })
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

  const wide = layout === 'compact' || layout === 'wide';
  const perMonth = fromDiary ?? (stats.status === 'ready' ? stats.data.per_month : []);
  const months = perMonth.filter((m) => m.viewings > 0).reverse();

  const yearOptions = [
    { value: '', label: 'All years' },
    ...[...new Set([...years.map(String), ...(year ? [year] : [])])]
      .sort()
      .reverse()
      .map((y) => ({ value: y, label: y })),
  ];

  /** A month's heading: its loaded entries, unless more of them are on the next page. */
  function monthCount(key: string, loaded: number, last: boolean): string {
    const partial = last && diary.state.status === 'ready' && diary.state.data.hasMore;
    const whole = partial
      ? perMonth.find((m) => m.month === Number(key.slice(5, 7)))?.viewings
      : loaded;
    return whole !== undefined && whole >= loaded
      ? countOf(whole, false, 'entry', 'entries')
      : countOf(loaded, true, 'entry', 'entries');
  }

  return (
    <div id="panel-diary" data-testid={ID} className="flex flex-col gap-4">
      {!owner && !titled && <BackLink to={paths.cinema(username)}>{cinemaOf(shownName)}</BackLink>}
      <div className="flex flex-col gap-4 laptop-compact:flex-row laptop-compact:items-start laptop-compact:gap-7">
        <aside className="flex min-w-0 items-center gap-1.5 laptop-compact:sticky laptop-compact:top-22 laptop-compact:w-45 laptop-compact:shrink-0 laptop-compact:flex-col laptop-compact:items-stretch laptop-compact:gap-3.5">
          <h1
            className={cx('mr-2 type-display-l text-text-primary uppercase', titled && 'sr-only')}
          >
            Diary
          </h1>
          <PillSelect
            id="diary-year"
            label="Year"
            value={year}
            onChange={(value) => show({ year: value || ALL_YEARS, month: null })}
            options={yearOptions}
            block
          />
          {year && months.length > 0 && (
            <div
              role="radiogroup"
              aria-label={`Months of ${year}`}
              // `relative` keeps the hidden counts inside the scrolling row.
              className="relative flex min-w-0 gap-1.5 overflow-x-auto p-0.5 laptop-compact:flex-col laptop-compact:gap-0.5 laptop-compact:p-0"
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
                  onClick={() => show({ month: m.month ? String(m.month) : null })}
                  className={cx(
                    // Chips on phones and tablets, a list with an accent bar from 1024 px.
                    'flex min-h-9 shrink-0 items-center justify-between gap-3 rounded-full border px-3 type-label-l laptop-compact:min-h-10 laptop-compact:rounded-m laptop-compact:border-0',
                    month === m.month
                      ? 'border-accent-text bg-accent-container text-text-primary laptop-compact:bg-surface-3 laptop-compact:shadow-[inset_3px_0_0_var(--color-accent-text)]'
                      : 'border-outline-strong text-text-primary hover:bg-surface-1 laptop-compact:text-text-secondary',
                  )}
                >
                  {m.month === 0
                    ? 'All'
                    : wide
                      ? MONTHS[m.month - 1]
                      : MONTHS[m.month - 1].slice(0, 3)}
                  <span className="sr-only type-mono-s text-text-tertiary laptop-compact:not-sr-only">
                    {grouped(m.viewings)}
                  </span>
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
              icon="movie"
              title={
                month
                  ? `Nothing logged in ${MONTHS[month - 1]} ${year}`
                  : year
                    ? `Nothing logged in ${year}`
                    : owner
                      ? 'Your first reel'
                      : 'No entries yet'
              }
              text={
                owner && !year
                  ? 'Log a film you saw recently. It only takes a date.'
                  : year
                    ? 'Pick another month or year.'
                    : `${shownName.split(' ')[0]} hasn’t logged any films.`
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
                className={cx(COLUMNS, 'h-9 border-b border-outline-subtle max-tablet:hidden')}
              >
                {['Day', '', 'Film', 'Rating this log', 'Rewatch', 'Review'].map((label) => (
                  <span
                    key={label || 'poster'}
                    className="type-mono-s whitespace-nowrap text-text-tertiary uppercase"
                  >
                    {label}
                  </span>
                ))}
              </div>
              {byMonth(diary.state.data.items).map(([key, entries], index, all) => (
                <section key={key} aria-labelledby={`month-${key}`} className="flex flex-col">
                  <div className="flex items-baseline justify-between pt-3.5 pb-1.5">
                    <h2 id={`month-${key}`} className="type-display-s text-text-primary uppercase">
                      {monthTitle(key)}
                    </h2>
                    <Caption>{monthCount(key, entries.length, index === all.length - 1)}</Caption>
                  </div>
                  <ul className="flex flex-col">
                    {entries.map((entry) => (
                      <Row
                        key={entry.id}
                        entry={entry}
                        owner={owner}
                        selected={openEntry === entry.id}
                        onOpen={() => show({ entry: entry.id }, openEntry !== null)}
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
                <LoadMore
                  loading={diary.loadingMore}
                  failed={diary.moreFailed}
                  onClick={diary.loadMore}
                />
              )}
            </>
          )}
        </div>
      </div>

      {(logging || loggingHere) && me && (
        <LogFilmDialog
          username={me.username}
          onClose={closeLog}
          onLogged={changed}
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
            // Its new date may move the entry, or take it out of the year or month shown.
            diary.update((items) =>
              newestFirst(items.map((item) => (item.id === saved.id ? saved : item))).filter(shows),
            );
            changed();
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
            setPanelVersion((n) => n + 1);
            changed();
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

/** "Ece's diary", from the first name (W-DIARY-03.visited-no-entries). */
const diaryOf = (name: string) => `${name.split(' ')[0]}’s diary`;

const ROW_ACTION =
  'grid size-10 place-items-center rounded-full group-focus-within/row:bg-surface-3 group-hover/row:bg-surface-3';
/** See-through until its row is hovered or holds the focus; still there for the keyboard. */
const HIDDEN_AT_REST = 'text-transparent';

function RowAction({
  icon,
  label,
  danger = false,
  onClick,
}: {
  icon: string;
  label: string;
  danger?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label.split(':')[0]}
      onClick={onClick}
      className={cx(
        ROW_ACTION,
        HIDDEN_AT_REST,
        danger
          ? 'group-focus-within/row:text-danger-text group-hover/row:text-danger-text'
          : 'group-focus-within/row:text-text-primary group-hover/row:text-text-primary',
      )}
    >
      <Icon name={icon} size={20} />
    </button>
  );
}

function Row({
  entry,
  owner,
  selected,
  onOpen,
  onEdit,
  onDelete,
  onReview,
}: {
  entry: DiaryEntry;
  owner: boolean;
  /** Its entry is open in the side panel. */
  selected: boolean;
  onOpen: () => void;
  onEdit: () => void;
  onDelete: () => void;
  onReview: () => void;
}) {
  const row = `${ID}.entry-${entry.id}`;
  const title = entry.film.title;
  const phone = useLayout() === 'phone';
  // By touch the actions that appear on hover are one ⋮ menu. Not `hover: none`: a computer
  // without a mouse keeps the buttons, for the keyboard.
  const touch = useMediaQuery('(pointer: coarse)');
  const menu = phone || touch;

  // The row itself is for the mouse; the keyboard opens the entry from its day.
  function onRowClick(event: MouseEvent<HTMLLIElement>) {
    if ((event.target as HTMLElement).closest('a, button, [role="menu"]')) return;
    if (window.getSelection()?.toString()) return;
    onOpen();
  }

  const rating =
    entry.rating != null ? (
      <RatingStars value={entry.rating} size={14} />
    ) : (
      <span className="type-mono-s text-text-tertiary">No rating</span>
    );
  const rewatch = entry.rewatch && (
    <span
      role="img"
      aria-label="Rewatch"
      data-testid={`${row}.rewatch`}
      className="inline-flex text-text-secondary"
    >
      <Icon name="replay" size={phone ? 16 : 20} />
    </span>
  );
  const hasReview = entry.review && (
    <span role="img" aria-label="Has a review" className="inline-flex text-text-secondary">
      <Icon name="notes" size={phone ? 16 : 20} />
    </span>
  );
  const reviewLabel = entry.review ? 'Edit review' : 'Write review';

  let review: ReactNode = hasReview;
  if (owner && !menu) {
    review = (
      <button
        type="button"
        aria-label={`${reviewLabel}: ${title}`}
        title={reviewLabel}
        onClick={onReview}
        className={cx(
          ROW_ACTION,
          '-ml-2.5',
          entry.review
            ? 'text-text-secondary'
            : cx(
                HIDDEN_AT_REST,
                'group-focus-within/row:text-text-primary group-hover/row:text-text-primary',
              ),
        )}
      >
        <Icon name={entry.review ? 'notes' : 'rate_review'} size={20} />
      </button>
    );
  }

  return (
    <li
      data-testid={row}
      data-selected={selected || undefined}
      onClick={onRowClick}
      className={cx(
        COLUMNS,
        'group/row min-h-21 cursor-pointer border-b border-surface-2 py-2 focus-within:bg-surface-1 hover:rounded-m hover:bg-surface-1',
        selected && 'rounded-m bg-surface-1 shadow-[inset_3px_0_0_var(--color-accent-text)]',
      )}
    >
      <button
        type="button"
        data-testid={`${row}.open`}
        aria-label={`Open entry: ${title}, ${watchDate(entry.watched_on)}`}
        onClick={onOpen}
        className="flex min-h-11 flex-col items-center justify-center rounded-s"
      >
        <span className="type-display-s text-text-primary">{entry.watched_on.slice(8, 10)}</span>
        <span className="type-mono-s text-text-tertiary uppercase">
          {weekday(entry.watched_on)}
        </span>
      </button>
      <Thumb film={entry.film} />
      <div className="flex min-w-0 flex-col gap-1">
        <FilmTitle film={entry.film} />
        {phone && (
          <span className="flex items-center gap-2">
            {rating}
            {rewatch}
            {hasReview}
          </span>
        )}
        {entry.review && <RowReview entry={entry} owner={owner} row={row} />}
      </div>
      {!phone && (
        <>
          <span className="inline-flex">{rating}</span>
          <span className="inline-flex">{rewatch}</span>
          <span className="inline-flex">{review}</span>
        </>
      )}
      <span className="relative flex items-center justify-end gap-0.5">
        {owner && menu && (
          <RowMenu
            title={title}
            testId={`${row}.more`}
            entries={[
              {
                kind: 'button',
                label: reviewLabel,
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
        )}
        {owner && !menu && (
          <>
            {/* The ⋮ at rest gives way to the buttons it stands for as the mouse arrives. */}
            <Icon
              name="more_vert"
              className="pointer-events-none absolute right-2.5 text-text-tertiary group-focus-within/row:invisible group-hover/row:invisible"
            />
            <RowAction icon="edit" label={`Edit entry: ${title}`} onClick={onEdit} />
            <RowAction icon="delete" label={`Delete entry: ${title}`} danger onClick={onDelete} />
          </>
        )}
      </span>
    </li>
  );
}

/** The start of an entry's review under its film; a spoiler is veiled for everyone but me. */
function RowReview({ entry, owner, row }: { entry: DiaryEntry; owner: boolean; row: string }) {
  if (!entry.review) return null;
  const text = (
    <p
      data-testid={`${row}.text`}
      className={cx(
        'type-body-m text-text-secondary [overflow-wrap:anywhere]',
        entry.review.spoiler ? 'line-clamp-3' : 'line-clamp-2',
      )}
    >
      {entry.review.text}
    </p>
  );
  if (!entry.review.spoiler) return text;
  if (owner) {
    // The author reads their own spoiler review open, labelled (W-DIARY-03 side panel).
    return (
      <div className="flex flex-col items-start gap-1">
        <span
          data-testid={`${row}.spoiler-label`}
          className="inline-flex items-center gap-1 rounded-xs bg-spoiler-veil px-1.5 py-0.5 type-mono-s text-spoiler-text uppercase"
        >
          <Icon name="visibility_off" size={14} />
          Spoiler
        </span>
        {text}
      </div>
    );
  }
  return (
    <div className="max-w-md">
      <SpoilerVeil film={entry.film.title} testId={`${row}.show-spoiler`}>
        {text}
      </SpoilerVeil>
    </div>
  );
}
