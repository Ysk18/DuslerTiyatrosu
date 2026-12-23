import {
  type KeyboardEvent,
  type RefObject,
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';
import { cx } from './cx.ts';
import {
  dayKey,
  dayName,
  dayText,
  type LocalValue,
  MONTHS,
  parseDateText,
  parseTimeText,
  realDate,
  split,
  startOfDay,
  toLocal,
  WEEKDAYS,
  weekdayIndex,
} from './dateText.ts';
import { Icon } from './Icon.tsx';

const box =
  'flex h-12 min-w-0 items-center gap-2 rounded-m border bg-surface-1 px-3.5 transition-colors duration-fast focus-within:border-accent-text';

/**
 * C-DATE-TIME-FIELD: a date and a 24-hour time side by side under one label (W-NIGHT-03,
 * W-EVENT-01). The date takes typing ("20 Nov", "fri", "20/11/2026", with a time after it too)
 * or the calendar button: a Monday-first month where the days outside [`min`, `max`] are struck
 * through, moved with the arrow keys, Page Up/Down a month, Escape closes. The time takes
 * "21:00", "2130", "8 PM". `value` and `onChange` speak `datetime-local` (`2026-11-20T21:00`);
 * a day outside the range still reaches the form, whose rules say why. While the text of either
 * field cannot be read, the value is `''`: a form must not save then (WPR-001). Under the fields: the
 * error (`<testId>-error`), else the hint, then "Your time zone: …".
 *
 * Narrower than 384 px (a phone), the time goes under the date, so the date is never cut.
 * `dateOnly`: a day without a time (the diary's watched day): `value` is `YYYY-MM-DD`, today
 * reads "Today · Wed 16 Dec 2026", and with only a `max` a day typed without its year is the
 * last one that has passed.
 *
 * Test ids: the date field `testId` (with `data-min`/`data-max`), the time `<testId>-time`, the
 * calendar button `<testId>.calendar`.
 */
export function DateTimeField({
  label,
  value,
  onChange,
  min,
  max,
  error,
  hint,
  timeZone = Intl.DateTimeFormat().resolvedOptions().timeZone,
  testId,
  dateOnly = false,
  inputRef,
}: {
  label: string;
  value: LocalValue;
  onChange: (value: LocalValue) => void;
  /** The earliest moment offered: earlier days are struck through in the calendar. */
  min?: Date;
  /** The latest moment offered. */
  max?: Date;
  error?: string | null;
  hint?: string;
  /** Shown as "Your time zone: …"; `null` hides the line. */
  timeZone?: string | null;
  testId: string;
  /** A day only: `value` is `YYYY-MM-DD` and there is no time field. */
  dateOnly?: boolean;
  /** The date's text input (to focus it from a shortcut). */
  inputRef?: RefObject<HTMLInputElement | null>;
}) {
  const id = useId();
  const messageId = `${id}-message`;
  // What both fields said before one of them became unreadable: the other one still shows it.
  const [kept, setKept] = useState<{ date: Date | null; time: string } | null>(null);
  const { date, time } =
    value === '' && kept ? kept : split(dateOnly ? `${value}T00:00` : value);
  // Only a latest day (the diary): a day typed without its year is one that has passed.
  const past = Boolean(max) && !min;
  const parse = (text: string) =>
    parseDateText(text.replace(/^today\s*·\s*/i, ''), new Date(), { past });
  const [dateDraft, setDateDraft] = useState<string | null>(null);
  const [timeDraft, setTimeDraft] = useState<string | null>(null);
  const [badDate, setBadDate] = useState(false);
  const [badTime, setBadTime] = useState(false);
  const [calendar, setCalendar] = useState(false);
  const toggle = useRef<HTMLButtonElement>(null);
  const field = useRef<HTMLDivElement>(null);

  /** Passes on a readable date and time; `''` while either field's text cannot be read. */
  function emit(nextDate: Date | null, nextTime: string, readable: boolean) {
    if (!readable) {
      setKept({ date: nextDate, time: nextTime });
      onChange('');
      return;
    }
    if (!nextDate) return;
    setKept(null);
    onChange(dateOnly ? dayKey(nextDate) : `${dayKey(nextDate)}T${nextTime || '20:00'}`);
  }
  const timeReadable = timeDraft === null || parseTimeText(timeDraft) !== null;

  function typeDate(text: string) {
    setDateDraft(text);
    const parsed = parse(text);
    if (!parsed) {
      emit(date, time, false);
      return;
    }
    setBadDate(false);
    const [y, m, d] = parsed.date.split('-').map(Number);
    if (parsed.time) {
      setTimeDraft(null);
      setBadTime(false);
    }
    emit(realDate(y, m, d), parsed.time ?? time, Boolean(parsed.time) || timeReadable);
  }

  function typeTime(text: string) {
    setTimeDraft(text);
    const parsed = parseTimeText(text);
    if (!parsed) {
      emit(date, time, false);
      return;
    }
    setBadTime(false);
    emit(date, parsed, dateDraft === null || parse(dateDraft) !== null);
  }

  const local = badDate
    ? 'Type a date like 20 Nov, or pick one.'
    : badTime
      ? 'Type a time like 21:00.'
      : null;
  const problem = local ?? error;
  const describedBy = [problem || hint ? `${messageId}-problem` : null, timeZone ? messageId : null]
    .filter(Boolean)
    .join(' ');

  return (
    <div className="@container flex min-w-0 flex-col gap-1.5">
      <label htmlFor={id} className="type-label-l text-text-secondary">
        {label}
      </label>
      <div
        ref={field}
        className={cx('grid grid-cols-1 gap-2', !dateOnly && '@sm:grid-cols-[3fr_2fr]')}
      >
        <div className={cx(box, error || badDate ? 'border-danger-text' : 'border-outline-subtle')}>
          <button
            ref={toggle}
            type="button"
            aria-label="Choose a date"
            aria-haspopup="dialog"
            aria-expanded={calendar}
            data-testid={`${testId}.calendar`}
            onClick={() => setCalendar((open) => !open)}
            onKeyDown={(event) => {
              if (event.key === 'Escape' && calendar) {
                event.preventDefault();
                event.stopPropagation();
                setCalendar(false);
              }
            }}
            className="-ml-1.5 grid size-9 shrink-0 place-items-center rounded-s text-text-secondary hover:bg-surface-2 hover:text-text-primary"
          >
            <Icon name="calendar_month" size={20} />
          </button>
          <input
            ref={inputRef}
            id={id}
            type="text"
            inputMode="text"
            autoComplete="off"
            value={dateDraft ?? (date ? shownDay(date, dateOnly) : '')}
            placeholder="20 Nov"
            onChange={(event) => typeDate(event.target.value)}
            onBlur={() => {
              if (dateDraft === null) return;
              if (parse(dateDraft)) {
                setDateDraft(null);
              } else {
                setBadDate(true);
              }
            }}
            data-testid={testId}
            data-min={min ? toLocal(min) : undefined}
            data-max={max ? toLocal(max) : undefined}
            aria-invalid={error || badDate ? true : undefined}
            aria-describedby={describedBy || undefined}
            className="h-full w-full min-w-0 bg-transparent type-body-l text-text-primary placeholder:text-text-tertiary focus:outline-none"
          />
        </div>
        {!dateOnly && (
          <div
            className={cx(box, error || badTime ? 'border-danger-text' : 'border-outline-subtle')}
          >
            <Icon name="schedule" size={20} className="shrink-0 text-text-secondary" />
            <input
              type="text"
              inputMode="numeric"
              autoComplete="off"
              aria-label={`${label}, time`}
              value={timeDraft ?? time}
              placeholder="21:00"
              onChange={(event) => typeTime(event.target.value)}
              onBlur={() => {
                if (timeDraft === null) return;
                if (parseTimeText(timeDraft)) setTimeDraft(null);
                else setBadTime(true);
              }}
              data-testid={`${testId}-time`}
              aria-invalid={error || badTime ? true : undefined}
              aria-describedby={describedBy || undefined}
              className="h-full w-full min-w-0 bg-transparent type-body-l text-text-primary tabular-nums placeholder:text-text-tertiary focus:outline-none"
            />
          </div>
        )}
      </div>
      {(problem || hint) && (
        <p
          id={`${messageId}-problem`}
          data-testid={problem ? `${testId}-error` : undefined}
          className={cx('type-body-m', problem ? 'text-danger-text' : 'text-text-tertiary')}
        >
          {problem ?? hint}
        </p>
      )}
      {timeZone && (
        <p id={messageId} className="type-body-m text-text-tertiary">
          Your time zone: {timeZone}
        </p>
      )}
      {calendar && (
        <Calendar
          anchor={field}
          selected={date}
          min={min}
          max={max}
          onPick={(day) => {
            setCalendar(false);
            setDateDraft(null);
            setBadDate(false);
            emit(day, time, timeReadable);
            toggle.current?.focus();
          }}
          onClose={() => {
            setCalendar(false);
            toggle.current?.focus();
          }}
        />
      )}
    </div>
  );
}

function Calendar({
  anchor,
  selected,
  min,
  max,
  onPick,
  onClose,
}: {
  anchor: RefObject<HTMLDivElement | null>;
  selected: Date | null;
  min?: Date;
  max?: Date;
  onPick: (day: Date) => void;
  onClose: () => void;
}) {
  const first = min ? startOfDay(min) : null;
  const last = max ? startOfDay(max) : null;
  const inRange = useCallback(
    (day: Date) => (!first || day >= first) && (!last || day <= last),
    [first, last],
  );
  const today = startOfDay(new Date());
  const [focused, setFocused] = useState<Date>(() => {
    const start = selected ?? today;
    if (first && start < first) return first;
    if (last && start > last) return last;
    return start;
  });
  const [place, setPlace] = useState<{ top: number; left: number } | null>(null);
  const panel = useRef<HTMLDivElement>(null);
  const grid = useRef<HTMLTableElement>(null);

  useLayoutEffect(() => {
    function measure() {
      const rect = anchor.current?.getBoundingClientRect();
      if (!rect) return;
      const width = 320;
      const height = panel.current?.offsetHeight ?? 360;
      const below = rect.bottom + 8;
      const top =
        below + height > window.innerHeight && rect.top - height - 8 > 0
          ? rect.top - height - 8
          : below;
      setPlace({ top, left: Math.max(8, Math.min(rect.left, window.innerWidth - width - 8)) });
    }
    measure();
    window.addEventListener('resize', measure);
    window.addEventListener('scroll', measure, true);
    return () => {
      window.removeEventListener('resize', measure);
      window.removeEventListener('scroll', measure, true);
    };
  }, [anchor]);

  // Only once the panel is placed: a hidden panel's day cannot take the focus (RR-015).
  useEffect(() => {
    if (!place) return;
    grid.current?.querySelector<HTMLButtonElement>(`[data-day="${dayKey(focused)}"]`)?.focus();
  }, [focused, place]);

  useEffect(() => {
    function outside(event: PointerEvent) {
      const target = event.target as Node;
      if (!panel.current?.contains(target) && !anchor.current?.contains(target)) onClose();
    }
    document.addEventListener('pointerdown', outside);
    return () => document.removeEventListener('pointerdown', outside);
  }, [anchor, onClose]);

  const year = focused.getFullYear();
  const month = focused.getMonth();
  const days = new Date(year, month + 1, 0).getDate();
  const lead = weekdayIndex(new Date(year, month, 1));
  const cells: (Date | null)[] = [
    ...Array.from({ length: lead }, () => null),
    ...Array.from({ length: days }, (_, i) => new Date(year, month, i + 1)),
  ];
  while (cells.length % 7) cells.push(null);
  const weeks = Array.from({ length: cells.length / 7 }, (_, i) => cells.slice(i * 7, i * 7 + 7));

  const canPrev = !first || new Date(year, month, 0) >= first;
  const canNext = !last || new Date(year, month + 1, 1) <= last;

  function move(to: Date) {
    if (inRange(to)) setFocused(to);
  }
  function shiftMonth(by: number) {
    const day = Math.min(focused.getDate(), new Date(year, month + by + 1, 0).getDate());
    let to = new Date(year, month + by, day);
    if (first && to < first) to = first;
    if (last && to > last) to = last;
    if (to.getMonth() === focused.getMonth() && to.getFullYear() === year) return;
    setFocused(to);
  }

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const d = focused;
    const at = (n: number) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);
    const keys: Record<string, () => void> = {
      Escape: onClose,
      ArrowLeft: () => move(at(-1)),
      ArrowRight: () => move(at(1)),
      ArrowUp: () => move(at(-7)),
      ArrowDown: () => move(at(7)),
      Home: () => move(at(-weekdayIndex(d))),
      End: () => move(at(6 - weekdayIndex(d))),
      PageUp: () => shiftMonth(-1),
      PageDown: () => shiftMonth(1),
    };
    const action = keys[event.key];
    if (!action) return;
    event.preventDefault();
    event.stopPropagation();
    action();
  }

  return createPortal(
    <div
      ref={panel}
      role="dialog"
      aria-label="Choose a date"
      onKeyDown={onKeyDown}
      style={place ? { top: place.top, left: place.left } : { visibility: 'hidden' }}
      className="fixed z-50 flex w-80 flex-col gap-2 rounded-l border border-outline-subtle bg-surface-3 p-3 shadow-2"
    >
      <div className="flex items-center justify-between">
        <button
          type="button"
          aria-label="Previous month"
          disabled={!canPrev}
          onClick={() => shiftMonth(-1)}
          className="grid size-9 place-items-center rounded-s text-text-primary hover:bg-surface-2 disabled:text-text-tertiary disabled:hover:bg-transparent"
        >
          <Icon name="chevron_left" size={20} />
        </button>
        <p aria-live="polite" className="type-label-l text-text-primary">
          {MONTHS[month]} {year}
        </p>
        <button
          type="button"
          aria-label="Next month"
          disabled={!canNext}
          onClick={() => shiftMonth(1)}
          className="grid size-9 place-items-center rounded-s text-text-primary hover:bg-surface-2 disabled:text-text-tertiary disabled:hover:bg-transparent"
        >
          <Icon name="chevron_right" size={20} />
        </button>
      </div>
      <table ref={grid} role="grid" className="w-full table-fixed border-collapse">
        <thead>
          <tr>
            {WEEKDAYS.map((day) => (
              <th
                key={day}
                scope="col"
                abbr={day}
                className="pb-1 type-mono-s font-normal text-text-tertiary"
              >
                {day.slice(0, 2)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {weeks.map((week, row) => (
            <tr key={row}>
              {week.map((day, column) => {
                if (!day) return <td key={column} />;
                const open = inRange(day);
                const isSelected = selected !== null && dayKey(day) === dayKey(selected);
                const isToday = dayKey(day) === dayKey(today);
                return (
                  <td key={column} className="p-0.5 text-center">
                    <button
                      type="button"
                      data-day={dayKey(day)}
                      aria-label={dayName(day)}
                      aria-pressed={isSelected}
                      aria-current={isToday ? 'date' : undefined}
                      disabled={!open}
                      tabIndex={dayKey(day) === dayKey(focused) ? 0 : -1}
                      onClick={() => onPick(day)}
                      className={cx(
                        'mx-auto grid size-9 place-items-center rounded-full type-label-l tabular-nums',
                        !open && 'text-text-tertiary line-through',
                        open && !isSelected && 'text-text-primary hover:bg-surface-2',
                        isSelected && 'bg-accent-fill text-accent-on-fill',
                        isToday && !isSelected && 'ring-1 ring-outline-strong',
                      )}
                    >
                      {day.getDate()}
                    </button>
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
      <p className="type-body-s text-text-tertiary">
        {first
          ? 'Past days can’t be picked · type the date or use the arrows'
          : last
            ? 'Later days can’t be picked · type the date or use the arrows'
            : 'Type the date or use the arrows'}
      </p>
    </div>,
    document.body,
  );
}

/** The date as the field shows it: "Fri 20 Nov 2026", or "Today · Fri 20 Nov 2026" for a day. */
function shownDay(date: Date, dateOnly: boolean): string {
  const text = dayText(date);
  return dateOnly && dayKey(date) === dayKey(new Date()) ? `Today · ${text}` : text;
}
