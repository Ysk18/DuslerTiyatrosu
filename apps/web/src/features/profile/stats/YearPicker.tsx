import { type KeyboardEvent, useEffect, useId, useRef, useState } from 'react';
import { api } from '../../../api/client.ts';
import { cx, Icon } from '../../../design/index.ts';
import { countOf, endpoints, type YearStats } from '../data.ts';
import { useDiaryYears } from '../hooks.ts';

/** Years whose films are counted, one request each; an older year is listed without a count. */
const COUNTED = 12;

/**
 * W-STATS-01.year-selector · a combobox of the years since the first diary entry, each with its
 * films ("186 films", "–" for none). ↑ ↓ move, Enter picks, Escape closes. The years and counts
 * are read when the list opens.
 */
export function YearPicker({
  username,
  year,
  thisYear,
  onPick,
}: {
  username: string;
  year: number;
  thisYear: number;
  onPick: (year: number) => void;
}) {
  const id = useId();
  const box = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(year);
  const [films, setFilms] = useState<Record<number, number>>({});
  const known = useDiaryYears(open ? username : null);
  const years = [...new Set([...known, year])].sort((a, b) => b - a);
  const counted = known.slice(0, COUNTED).join();

  useEffect(() => {
    if (!open || !counted) return;
    const controller = new AbortController();
    for (const y of counted.split(',').map(Number)) {
      api<YearStats>(endpoints.stats(username, y), { signal: controller.signal })
        .then((stats) => setFilms((now) => ({ ...now, [y]: stats.films })))
        .catch(() => {
          // The year stays in the list without its count.
        });
    }
    return () => controller.abort();
  }, [open, counted, username]);

  useEffect(() => {
    if (!open) return;
    const away = (event: MouseEvent) => {
      if (!box.current?.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener('mousedown', away);
    return () => document.removeEventListener('mousedown', away);
  }, [open]);

  function show() {
    setActive(year);
    setOpen(true);
  }

  function pick(next: number) {
    setOpen(false);
    if (next !== year) onPick(next);
  }

  function onKeyDown(event: KeyboardEvent) {
    const at = years.indexOf(active);
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      if (!open) show();
      else setActive(years[at + (event.key === 'ArrowDown' ? 1 : -1)] ?? active);
    } else if (open && event.key === 'Home') setActive(years[0]);
    else if (open && event.key === 'End') setActive(years[years.length - 1]);
    else if (open && (event.key === 'Enter' || event.key === ' ')) pick(active);
    else if (open && event.key === 'Escape') setOpen(false);
    else {
      if (event.key === 'Tab') setOpen(false);
      return;
    }
    event.preventDefault();
  }

  useEffect(() => {
    if (open) document.getElementById(`${id}-${active}`)?.scrollIntoView?.({ block: 'nearest' });
  }, [open, active, id]);

  return (
    <div ref={box} className="relative">
      <button
        type="button"
        role="combobox"
        aria-label="Year"
        aria-expanded={open}
        aria-controls={`${id}-list`}
        aria-activedescendant={open ? `${id}-${active}` : undefined}
        onClick={() => (open ? setOpen(false) : show())}
        onKeyDown={onKeyDown}
        className={cx(
          'flex h-11 items-center gap-1.5 rounded-m border bg-surface-1 pr-2 pl-3.5 type-title-m font-bold text-text-primary',
          open ? 'border-accent-text ring-1 ring-accent-text' : 'border-outline-strong',
        )}
      >
        {year}
        {year === thisYear && (
          <span className="type-mono-s text-warning-text uppercase"> so far</span>
        )}
        <Icon name="expand_more" size={24} />
      </button>
      {open && (
        <ul
          id={`${id}-list`}
          role="listbox"
          aria-label="Year"
          className="absolute top-12.5 left-0 z-20 max-h-80 w-50 overflow-y-auto rounded-m bg-surface-3 py-1.5 shadow-3"
        >
          {years.map((y) => (
            <li
              key={y}
              id={`${id}-${y}`}
              role="option"
              aria-selected={y === year}
              // The button keeps the focus; the click still lands here.
              onMouseDown={(event) => event.preventDefault()}
              onMouseEnter={() => setActive(y)}
              onClick={() => pick(y)}
              className={cx(
                'flex h-11 cursor-pointer items-center justify-between px-3.5 type-title-m',
                y === active && 'bg-outline-subtle',
              )}
            >
              {y}
              <span className="type-mono-s text-text-tertiary normal-case">
                {films[y] === undefined
                  ? ''
                  : films[y] === 0
                    ? '–'
                    : countOf(films[y], false, 'film')}
              </span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
