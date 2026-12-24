import type { ReactNode } from 'react';
import { Link } from 'react-router';
import {
  cx,
  FilmLink,
  Icon,
  Menu,
  type MenuEntry,
  PersonLink,
  tmdbImage,
  fadeInImage,
} from '../../design/index.ts';
import type { FilmCard, ListSummary } from './data.ts';

/** "← Ece's cinema": the way back from a list, shelf or diary page. */
export function BackLink({
  to,
  children,
  testId,
}: {
  to: string;
  children: ReactNode;
  testId?: string;
}) {
  return (
    <Link
      to={to}
      data-testid={testId}
      className="inline-flex min-h-11 w-fit items-center gap-1.5 rounded-s type-label-l text-text-primary hover:text-accent-text"
    >
      <Icon name="arrow_back" size={18} />
      <span className="[overflow-wrap:anywhere]">{children}</span>
    </Link>
  );
}

/** The mono caption next to a section title ("24 FILMS · NEWEST FIRST"). */
export function Caption({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <span className={cx('type-mono-s text-text-tertiary uppercase', className)}>{children}</span>
  );
}

/** A section title in the display face with its caption and actions on the right. */
export function SectionTitle({
  id,
  title,
  caption,
  actions,
}: {
  id?: string;
  title: string;
  caption?: ReactNode;
  actions?: ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
      <h2 id={id} className="type-display-m text-text-primary uppercase">
        {title}
      </h2>
      {caption && <Caption>{caption}</Caption>}
      {actions && <div className="ml-auto flex items-center gap-2">{actions}</div>}
    </div>
  );
}

/**
 * The dashed box an empty shelf of my own cinema shows: an icon, one line and the one action
 * that fills it (W-PROFILE-05.first-time-empty-lobby). Visitors never see empty sections.
 */
export function ShelfHint({
  icon,
  text,
  action,
  testId,
}: {
  icon: string;
  text: string;
  action?: ReactNode;
  testId?: string;
}) {
  return (
    <div
      data-testid={testId}
      className="flex flex-wrap items-center gap-4 rounded-l border border-dashed border-outline-subtle px-5 py-4"
    >
      <Icon name={icon} size={24} className="text-text-secondary" />
      <p className="min-w-40 flex-1 type-body-m text-text-secondary">{text}</p>
      {action}
    </div>
  );
}

/** A small poster (thumbnail) that is decoration next to a linked title: the title is read. */
export function Thumb({
  film,
  className,
}: {
  film: Pick<FilmCard, 'poster_path' | 'title'>;
  className?: string;
}) {
  const src = tmdbImage(film.poster_path, 'w154');
  return (
    <span
      aria-hidden="true"
      className={cx(
        'block aspect-poster shrink-0 overflow-hidden rounded-xs bg-[repeating-linear-gradient(135deg,var(--color-surface-2)_0_6px,var(--color-surface-1)_6px_12px)]',
        className,
      )}
    >
      {src && (
        <img ref={fadeInImage} src={src} alt="" loading="lazy" className="size-full object-cover" />
      )}
    </span>
  );
}

/** "Past Lives 2023": a title (a link to the film) with its year quieter after it. */
export function FilmTitle({
  film,
  className,
  testId,
}: {
  film: Pick<FilmCard, 'id' | 'title' | 'release_year'>;
  className?: string;
  testId?: string;
}) {
  return (
    <FilmLink
      id={film.id}
      testId={testId}
      className={cx(
        // Padding gives the title a 34px tap target without moving the text.
        // Words break only when one is wider than the row; two lines at most (RR-004).
        '-my-1.5 line-clamp-2 min-w-0 rounded-xs py-1.5 type-title-m break-words text-text-primary hover:underline',
        className,
      )}
    >
      {film.title}
      {film.release_year ? (
        <span className="font-regular text-text-tertiary"> {film.release_year}</span>
      ) : null}
    </FilmLink>
  );
}

/** "Hirokazu Kore-eda": a film's directors as person links, in credit order (BG-PROF-04). */
export function Directors({ film }: { film: Pick<FilmCard, 'directors'> }) {
  if (film.directors.length === 0) return null;
  return (
    <span className="block type-body-m text-text-secondary [overflow-wrap:anywhere]">
      {film.directors.map((director, index) => (
        <span key={director.id}>
          {index > 0 && ', '}
          <PersonLink id={director.id} className="hover:underline">
            {director.name}
          </PersonLink>
        </span>
      ))}
    </span>
  );
}

/** C-LIST card: a four-poster collage, the title (two lines at most) and the film count. */
export function ListCard({ list, testId }: { list: ListSummary; testId?: string }) {
  const tiles = [...list.preview.slice(0, 4)];
  return (
    <Link
      to={`/lists/${encodeURIComponent(list.id)}`}
      data-testid={testId}
      className="group flex min-w-0 flex-col gap-3 rounded-l bg-surface-1 p-2.5 pb-4 transition-colors duration-fast hover:bg-surface-2"
    >
      <span className="grid grid-cols-4 gap-0.5 overflow-hidden rounded-s">
        {Array.from({ length: 4 }, (_, index) => {
          const film = tiles[index];
          return film ? (
            <Thumb key={film.id} film={film} className="rounded-none" />
          ) : (
            <span key={`empty-${index}`} className="aspect-poster bg-surface-2" />
          );
        })}
      </span>
      <span className="line-clamp-2 px-1 type-title-m text-text-primary [overflow-wrap:anywhere]">
        {list.title}
      </span>
      <Caption className="px-1">
        {list.film_count} {list.film_count === 1 ? 'film' : 'films'}
      </Caption>
    </Link>
  );
}

/** The head of a shelf page: the way back, then the title, its caption and the controls. */
export function PageHead({
  back,
  hideTitle = false,
  title,
  caption,
  actions,
  titleTestId,
}: {
  back?: { to: string; label: string };
  /** The app bar already shows the title (phones and tablets). */
  hideTitle?: boolean;
  title: string;
  caption?: ReactNode;
  actions?: ReactNode;
  titleTestId?: string;
}) {
  return (
    <div className="flex flex-col gap-3">
      {back && <BackLink to={back.to}>{back.label}</BackLink>}
      <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
        <h1
          data-testid={titleTestId}
          className={cx(
            'type-display-xl text-text-primary uppercase [overflow-wrap:anywhere]',
            hideTitle && 'sr-only',
          )}
        >
          {title}
        </h1>
        {caption && <Caption>{caption}</Caption>}
        {actions && <div className="ml-auto flex flex-wrap items-center gap-2">{actions}</div>}
      </div>
    </div>
  );
}

/** "Load more" under a paged list (30 items a page). */
export function LoadMore({
  loading,
  failed = false,
  onClick,
  testId,
}: {
  loading: boolean;
  /** The last try failed. */
  failed?: boolean;
  onClick: () => void;
  testId?: string;
}) {
  return (
    <div className="flex flex-col items-center gap-2 py-4">
      {failed && (
        <p role="alert" className="type-body-m text-danger-text">
          Couldn’t load more. Check your connection and try again.
        </p>
      )}
      <button
        type="button"
        data-testid={testId}
        aria-busy={loading || undefined}
        onClick={onClick}
        className="inline-flex h-10 items-center rounded-m border border-outline-subtle px-4 type-label-l text-text-primary hover:bg-surface-2"
      >
        {loading ? 'Loading…' : failed ? 'Try again' : 'Load more'}
      </button>
    </div>
  );
}

/** A pill-shaped native select with a leading icon (sort and filters). */
export function PillSelect({
  id,
  label,
  icon,
  value,
  onChange,
  options,
  block = false,
}: {
  id: string;
  label: string;
  icon?: string;
  value: string;
  onChange: (value: string) => void;
  options: { value: string; label: string }[];
  /** Fills its column from 1024 px, square-cornered (the diary's year). */
  block?: boolean;
}) {
  return (
    <span
      className={cx(
        'relative inline-flex shrink-0 items-center',
        block ? 'laptop-compact:w-full' : 'self-start',
      )}
    >
      <label htmlFor={id} className="sr-only">
        {label}
      </label>
      {icon && (
        <Icon
          name={icon}
          size={18}
          className="pointer-events-none absolute left-3 text-text-secondary"
        />
      )}
      <select
        id={id}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className={cx(
          'h-10 appearance-none rounded-full border border-outline-strong bg-surface-0 pr-8 type-label-l text-text-primary hover:bg-surface-2',
          icon ? 'pl-9' : 'pl-3',
          block && 'max-laptop-compact:h-9 laptop-compact:w-full laptop-compact:rounded-m',
        )}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
      <Icon
        name="expand_more"
        size={18}
        className="pointer-events-none absolute right-2.5 text-text-secondary"
      />
    </span>
  );
}

/**
 * A film row's actions on a phone, in one ⋯ menu (W-DIARY-03.phone, W-LISTS-04.edit-list-phone):
 * the buttons side by side left the title a few letters wide. Named "Actions: {title}".
 */
export function RowMenu({
  title,
  entries,
  icon = 'more_vert',
  testId,
}: {
  title: string;
  entries: MenuEntry[];
  icon?: string;
  testId?: string;
}) {
  return (
    <Menu
      label={`Actions: ${title}`}
      testId={testId}
      entries={entries}
      buttonClassName="grid size-11 shrink-0 place-items-center rounded-full text-text-secondary hover:bg-surface-2 aria-expanded:bg-surface-2"
      button={<Icon name={icon} size={22} />}
    />
  );
}
