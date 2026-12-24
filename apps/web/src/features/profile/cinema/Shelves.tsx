import type { Schemas } from '@solaris/api-types';
import { motion } from 'motion/react';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { paths } from '../../../app/paths.ts';
import {
  ButtonLink,
  cx,
  Icon,
  PosterCard,
  PosterSkeleton,
  ShelfArrows,
  type ShelfScroller,
  useReducedMotion,
  useShelfScroll,
} from '../../../design/index.ts';
import {
  comingSoon,
  countOf,
  endpoints,
  type ListSummary,
  type Loaded,
  type ShelfSort,
  toPoster,
  useResource,
  type YearStats,
  totalCount,
  todayInIstanbul,
} from '../data.ts';
import { useDiaryYears } from '../hooks.ts';
import { Caption, ListCard, ShelfHint } from '../parts.tsx';

type Page<K extends string, T> = { [P in K]: T[] } & { has_more: boolean; total?: number };
type Sections = Schemas['LobbySectionsDto'];

/** "See all" next to a section title; its `id` is the old tab's (acceptance tests use it). */
function SeeAll({ to, id, label }: { to: string; id: string; label: string }) {
  return (
    <Link
      id={id}
      to={to}
      aria-label={label}
      className="inline-flex min-h-11 items-center rounded-s type-label-l text-accent-text underline underline-offset-4"
    >
      See all
    </Link>
  );
}

function Title({
  id,
  title,
  caption,
  actions,
}: {
  id: string;
  title: string;
  caption?: string | null;
  actions?: ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
      <h2 id={id} className="type-display-m text-text-primary uppercase">
        {title}
      </h2>
      {caption && <Caption>{caption}</Caption>}
      <div className="ml-auto flex flex-wrap items-center gap-2">{actions}</div>
    </div>
  );
}

function Row({
  children,
  scroller,
}: {
  children: ReactNode;
  /** Pages with the shelf's ‹ › arrows (RR-041). */
  scroller?: ShelfScroller;
}) {
  return (
    <div
      ref={scroller?.setRow}
      className="relative -mx-1 flex scroll-smooth gap-4 overflow-x-auto overflow-y-hidden px-1 pt-1 pb-3 [scrollbar-width:thin]"
    >
      {children}
    </div>
  );
}

function SkeletonRow() {
  return (
    <Row>
      {Array.from({ length: 6 }, (_, index) => (
        <PosterSkeleton key={index} size="l" />
      ))}
    </Row>
  );
}

const more = (count: number, hasMore: boolean, total?: number) =>
  totalCount(total, count, hasMore, 'film');

/**
 * The cinema's shelves under the marquee: Watchlist, Watched, Lists, Diary and stats. A section
 * the owner keeps private is simply absent (no lock, no text: open question 32): the lobby says
 * which sections the viewer may open (BG-PROF-01), and those are not asked at all. A lobby with
 * every section `false` does not know them yet (the contract placeholder): then each section is
 * asked and a `404` leaves it out. An empty section is a hint with its action on my cinema and
 * absent on a visited one.
 */
export function Shelves({
  username,
  screen,
  owner,
  sections,
  watchedSort,
  watchedYear,
  onWatchedSort,
  onWatchedYear,
  onLog,
}: {
  username: string;
  screen: string;
  owner: boolean;
  sections: Sections;
  watchedSort: ShelfSort;
  watchedYear: string;
  onWatchedSort: (sort: ShelfSort) => void;
  onWatchedYear: (year: string) => void;
  onLog: () => void;
}) {
  const year = new Date().getFullYear();
  const known = Object.values(sections).some(Boolean);
  // `null` asks nothing and reads as hidden.
  const ask = (section: keyof Sections, path: string) =>
    !known || sections[section] ? path : null;
  const [watchlist] = useResource<Page<'films', Schemas['ProfileFilmCard']>>(
    ask('watchlist', endpoints.watchlist(username, 1)),
  );
  const [watched] = useResource<Page<'films', Schemas['ShelfFilmDto']>>(
    ask('diary', endpoints.shelves(username, 1, watchedSort, watchedYear)),
  );
  const [lists] = useResource<Page<'lists', ListSummary>>(
    ask('lists', endpoints.lists(username, 1)),
  );
  // Known sections need no probe of the diary: the lobby already says it is open.
  const [diary] = useResource<Page<'entries', Schemas['DiaryEntryDto']>>(
    known ? null : endpoints.diary(username, 1),
  );
  const diaryShown = known ? sections.diary : diary.status !== 'hidden';
  // From the diary itself, so private statistics leave no trace on its card (WPR-026).
  const [diaryYear] = useResource<Page<'entries', Schemas['DiaryEntryDto']>>(
    diaryShown ? endpoints.diary(username, 1, String(year)) : null,
  );
  const [stats] = useResource<YearStats>(ask('stats', endpoints.stats(username, year)));

  const watchedYears = useDiaryYears(owner ? username : null);

  const shown = (loaded: Loaded<unknown>) => loaded.status !== 'hidden';
  const watchedScroll = useShelfScroll(watched.status === 'ready' && watched.data.films.length > 0);

  return (
    <div className="flex flex-col gap-12">
      {shown(watchlist) && (
        <WatchlistShelf username={username} screen={screen} owner={owner} loaded={watchlist} />
      )}
      {shown(watched) && (
        <section
          aria-labelledby="watched-heading"
          data-testid={`${screen}.watched`}
          className="flex flex-col gap-4"
        >
          {watched.status === 'ready' && watched.data.films.length === 0 && !watchedYear ? (
            owner ? (
              <>
                <Title
                  id="watched-heading"
                  title="Watched"
                  actions={
                    <SeeAll
                      id="tab-watched"
                      to={paths.watched(username)}
                      label="See all watched films"
                    />
                  }
                />
                <ShelfHint
                  icon="movie"
                  text="Log a film and it lands on this shelf."
                  testId={`${screen}.watched-empty`}
                  action={
                    <button
                      type="button"
                      onClick={onLog}
                      className="inline-flex h-10 items-center rounded-m border border-outline-subtle px-4 type-label-l hover:bg-surface-2"
                    >
                      Log a film
                    </button>
                  }
                />
              </>
            ) : null
          ) : (
            <>
              <Title
                id="watched-heading"
                title="Watched"
                caption={
                  watched.status === 'ready'
                    ? more(watched.data.films.length, watched.data.has_more, watched.data.total)
                    : null
                }
                actions={
                  <>
                    {owner && (
                      <>
                        <label className="sr-only" htmlFor="watched-sort">
                          Sort watched films
                        </label>
                        <select
                          id="watched-sort"
                          value={watchedSort}
                          onChange={(event) => onWatchedSort(event.target.value as ShelfSort)}
                          className="h-10 rounded-full border border-outline-subtle bg-surface-1 px-3 type-label-m text-text-primary"
                        >
                          <option value="watched">Date watched</option>
                          <option value="rating">Rating</option>
                          <option value="release">Release year</option>
                        </select>
                        <label className="sr-only" htmlFor="watched-year">
                          Watched in
                        </label>
                        <select
                          id="watched-year"
                          value={watchedYear}
                          onChange={(event) => onWatchedYear(event.target.value)}
                          className="h-10 rounded-full border border-outline-subtle bg-surface-1 px-3 type-label-m text-text-primary"
                        >
                          <option value="">Any year</option>
                          {watchedYears.map((y) => (
                            <option key={y} value={String(y)}>
                              Watched in {y}
                            </option>
                          ))}
                        </select>
                      </>
                    )}
                    <SeeAll
                      id="tab-watched"
                      to={paths.watched(username)}
                      label="See all watched films"
                    />
                    <ShelfArrows title="Watched" scroller={watchedScroll} />
                  </>
                }
              />
              {watched.status === 'loading' && <SkeletonRow />}
              {watched.status === 'failed' && (
                <p className="type-body-m text-text-secondary">Couldn’t load this shelf.</p>
              )}
              {watched.status === 'ready' &&
                (watched.data.films.length === 0 ? (
                  <p className="type-body-m text-text-secondary">
                    No films watched in {watchedYear}.
                  </p>
                ) : (
                  <Row scroller={watchedScroll}>
                    {watched.data.films.map((item) => (
                      <PosterCard
                        key={item.film.id}
                        film={toPoster(item.film)}
                        size="l"
                        showTitle
                        myRating={item.rating ?? null}
                      />
                    ))}
                  </Row>
                ))}
            </>
          )}
        </section>
      )}
      {shown(lists) && (
        <ListsShelf username={username} screen={screen} owner={owner} loaded={lists} />
      )}
      {(diaryShown || shown(stats)) && (
        <DiaryAndStats
          username={username}
          screen={screen}
          year={year}
          diary={diaryShown}
          entries={diaryYear.status === 'ready' ? diaryYear.data : null}
          stats={stats}
        />
      )}
    </div>
  );
}

function WatchlistShelf({
  username,
  screen,
  owner,
  loaded,
}: {
  username: string;
  screen: string;
  owner: boolean;
  loaded: Loaded<Page<'films', Schemas['ProfileFilmCard']>>;
}) {
  const empty = loaded.status === 'ready' && loaded.data.films.length === 0;
  const scroller = useShelfScroll(loaded.status === 'ready' && !empty);
  const today = todayInIstanbul();
  const soonOrder =
    loaded.status === 'ready'
      ? loaded.data.films.filter((film) => comingSoon(film, today)).map((film) => film.id)
      : [];
  if (empty && !owner) return null;
  return (
    <section
      aria-labelledby="watchlist-heading"
      data-testid={`${screen}.watchlist`}
      className="flex flex-col gap-4"
    >
      <Title
        id="watchlist-heading"
        title="Watchlist"
        caption={
          loaded.status === 'ready' && !empty
            ? `${more(loaded.data.films.length, loaded.data.has_more, loaded.data.total)} · Newest first`
            : null
        }
        actions={
          <>
            <SeeAll
              id="tab-watchlist"
              to={paths.cinema(username, 'watchlist')}
              label="See all of the watchlist"
            />
            <ShelfArrows title="Watchlist" scroller={scroller} />
          </>
        }
      />
      {loaded.status === 'loading' && <SkeletonRow />}
      {loaded.status === 'failed' && (
        <p className="type-body-m text-text-secondary">Couldn’t load this shelf.</p>
      )}
      {empty && (
        <ShelfHint
          icon="bookmark"
          text="Add films you want to watch. Unreleased ones show their release date here."
          action={
            <ButtonLink to={paths.search()} variant="secondary" size="s">
              Browse films
            </ButtonLink>
          }
        />
      )}
      {loaded.status === 'ready' && !empty && (
        <Row scroller={scroller}>
          {loaded.data.films.map((film) => {
            const soon = comingSoon(film, today);
            return (
              <div key={film.id} className="flex shrink-0 flex-col gap-2">
                <PosterCard
                  film={toPoster(film)}
                  size="l"
                  showTitle
                  testId={`${screen}.watchlist-${film.id}`}
                />
                {soon && (
                  <SoonLabel
                    testId={`${screen}.watchlist-${film.id}.soon`}
                    soon={soon}
                    index={soonOrder.indexOf(film.id)}
                  />
                )}
              </div>
            );
          })}
        </Row>
      )}
    </section>
  );
}

/**
 * "Coming soon · 12 Dec" (+ "Worldwide date") under an unreleased watchlist film (BG-PROF-04,
 * UI-161). The labels fade in with a 4 px rise, 40 ms apart, six at most animated
 * (W-PROFILE-06.coming-soon-labels); with reduced motion they are simply there.
 */
function SoonLabel({
  soon,
  index,
  testId,
}: {
  soon: { day: string; worldwide: boolean };
  index: number;
  testId: string;
}) {
  const reduced = useReducedMotion();
  return (
    <motion.span
      data-testid={testId}
      initial={reduced ? false : { opacity: 0, y: 4 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.24, delay: Math.min(index, 5) * 0.04 }}
      className="flex w-poster-l flex-col rounded-xs border border-outline-strong bg-warning-container px-1.5 py-1 type-label-m text-warning-text"
    >
      <span>
        Coming soon<span className="sr-only">,</span>
      </span>
      <span>
        {soon.day}
        {soon.worldwide ? ' · Worldwide date' : ''}
      </span>
    </motion.span>
  );
}

function ListsShelf({
  username,
  screen,
  owner,
  loaded,
}: {
  username: string;
  screen: string;
  owner: boolean;
  loaded: Loaded<Page<'lists', ListSummary>>;
}) {
  const empty = loaded.status === 'ready' && loaded.data.lists.length === 0;
  if (empty && !owner) return null;
  return (
    <section
      aria-labelledby="lists-heading"
      data-testid={`${screen}.lists`}
      className="flex flex-col gap-4"
    >
      <Title
        id="lists-heading"
        title="Lists"
        caption={
          loaded.status === 'ready' && !empty
            ? totalCount(loaded.data.total, loaded.data.lists.length, loaded.data.has_more, 'list')
            : null
        }
        actions={
          <SeeAll id="tab-lists" to={paths.cinema(username, 'lists')} label="See all lists" />
        }
      />
      {loaded.status === 'loading' && <SkeletonRow />}
      {loaded.status === 'failed' && (
        <p className="type-body-m text-text-secondary">Couldn’t load the lists.</p>
      )}
      {empty && (
        <ShelfHint
          icon="format_list_bulleted"
          text="Make lists for any mood, theme or friend."
          action={
            <ButtonLink
              to={paths.newList()}
              variant="secondary"
              size="s"
              testId={`${screen}.new-list`}
            >
              New list
            </ButtonLink>
          }
        />
      )}
      {loaded.status === 'ready' && !empty && (
        <div className="grid grid-cols-1 gap-4 phone:grid-cols-2 laptop-compact:grid-cols-4">
          {loaded.data.lists.slice(0, owner ? 3 : 4).map((list) => (
            <ListCard key={list.id} list={list} />
          ))}
          {owner && (
            <Link
              to={paths.newList()}
              data-testid={`${screen}.new-list`}
              className="flex min-h-40 flex-col items-center justify-center gap-2 rounded-l border border-dashed border-outline-strong type-label-l text-text-secondary hover:bg-surface-1 hover:text-text-primary"
            >
              <Icon name="add" size={28} />
              New list
            </Link>
          )}
        </div>
      )}
    </section>
  );
}

function DiaryAndStats({
  username,
  screen,
  year,
  diary,
  entries,
  stats,
}: {
  username: string;
  screen: string;
  year: number;
  diary: boolean;
  entries: Page<'entries', Schemas['DiaryEntryDto']> | null;
  stats: Loaded<YearStats>;
}) {
  return (
    <section aria-labelledby="diary-heading" className="flex flex-col gap-4">
      <h2 id="diary-heading" className="type-display-m text-text-primary uppercase">
        {stats.status !== 'hidden' ? 'Diary and stats' : 'Diary'}
      </h2>
      <div className="grid gap-4 laptop-compact:grid-cols-2">
        {diary && (
          <Link
            id="tab-diary"
            to={paths.cinema(username, 'diary')}
            data-testid={`${screen}.diary`}
            className="flex min-h-18 items-center gap-4 rounded-l bg-surface-1 px-5 py-4 hover:bg-surface-2"
          >
            <Icon name="menu_book" size={24} className="text-text-secondary" />
            <span className="flex flex-1 flex-col">
              <span className="type-title-l text-text-primary">Diary</span>
              {entries !== null && (
                <span className="type-body-m text-text-secondary">
                  {entries.total
                    ? countOf(entries.total, false, 'entry', 'entries')
                    : countOf(entries.entries.length, entries.has_more, 'entry', 'entries')}{' '}
                  in {year}
                </span>
              )}
            </span>
            <Icon name="chevron_right" size={24} className="text-text-secondary" />
          </Link>
        )}
        {stats.status !== 'hidden' && (
          <Link
            id="tab-stats"
            to={paths.cinema(username, 'stats')}
            data-testid={`${screen}.year-in-film`}
            className={cx(
              'flex min-h-18 items-center gap-4 rounded-l bg-accent-container px-5 py-4 hover:brightness-110',
            )}
          >
            <span className="type-display-l text-accent-text">{year}</span>
            <span className="flex flex-1 flex-col">
              <span className="type-title-l text-text-primary">Year in film</span>
              <span className="type-body-m text-text-secondary">Statistics page</span>
            </span>
            <Icon name="chevron_right" size={24} className="text-text-secondary" />
          </Link>
        )}
      </div>
    </section>
  );
}
