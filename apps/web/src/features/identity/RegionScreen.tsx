import type { Schemas } from '@solaris/api-types';
import { type KeyboardEvent, useEffect, useId, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { setUser, useCurrentUser } from '../../api/session.ts';
import { cx, Icon, useToast } from '../../design/index.ts';
import { SettingsPage } from './ui.tsx';

/**
 * The countries "Where to watch" supports come from `GET /api/users/countries` (BG-ID-07: every
 * TMDB watch-provider region). Until it answers, or when it cannot, the eight countries of the
 * first release stand in. Turkey first, as the default; then by name.
 */
const FALLBACK_COUNTRIES: Country[] = [
  { code: 'TR', name: 'Turkey' },
  { code: 'FR', name: 'France' },
  { code: 'DE', name: 'Germany' },
  { code: 'IT', name: 'Italy' },
  { code: 'NL', name: 'Netherlands' },
  { code: 'ES', name: 'Spain' },
  { code: 'GB', name: 'United Kingdom' },
  { code: 'US', name: 'United States' },
];
const DEFAULT_COUNTRY = 'TR';

type Country = Schemas['Country'];

/** Turkey (the default) first, then by English name. */
function ordered(countries: Country[]): Country[] {
  return [...countries].sort((a, b) =>
    a.code === DEFAULT_COUNTRY
      ? -1
      : b.code === DEFAULT_COUNTRY
        ? 1
        : a.name.localeCompare(b.name, 'en'),
  );
}

function useCountries(): Country[] {
  const [countries, setCountries] = useState<Country[]>(FALLBACK_COUNTRIES);
  useEffect(() => {
    const controller = new AbortController();
    api<Country[]>('/api/users/countries', { signal: controller.signal })
      .then((answer) => {
        if (answer.length > 0) setCountries(ordered(answer));
      })
      .catch(() => {
        // The first release's countries stay.
      });
    return () => controller.abort();
  }, []);
  return countries;
}

/**
 * W-SETTINGS-01 · Region: the country that decides "Where to watch" on film pages. A searchable
 * list (`.searching`) that saves only when a country is chosen, never while typing (UI-062,
 * UI-124): `PATCH /api/users/me/country`, then "Saved.". A failed save keeps the previous country,
 * says so and offers Try again (WID-034).
 */
export default function RegionScreen() {
  const me = useCurrentUser();
  const toast = useToast();
  const [saving, setSaving] = useState(false);
  const country = me?.country ?? DEFAULT_COUNTRY;
  const countries = useCountries();

  async function choose(code: string) {
    if (saving || code === country) return;
    setSaving(true);
    try {
      setUser(
        await api<Schemas['Me']>('/api/users/me/country', {
          method: 'PATCH',
          body: { country: code },
        }),
      );
      toast.show({ message: 'Saved.', tone: 'success', testId: 'W-SETTINGS-01.toast' });
    } catch {
      toast.show({
        message: "Couldn't save. Your previous country is kept.",
        tone: 'error',
        testId: 'W-SETTINGS-01.toast',
        action: { label: 'Try again', onClick: () => void choose(code) },
      });
    } finally {
      setSaving(false);
    }
  }

  return (
    <SettingsPage
      testId="W-SETTINGS-01"
      title="Region"
      busy={saving}
      intro={'Your country decides what "Where to watch" shows on every film page.'}
    >
      <CountryPicker countries={countries} value={country} onChoose={(code) => void choose(code)} />
    </SettingsPage>
  );
}

function CodeChip({ code }: { code: string }) {
  return (
    <span
      aria-hidden="true"
      className="inline-grid h-5 min-w-7 place-items-center rounded-xs border border-outline-strong px-1 type-mono-s text-text-secondary"
    >
      {code}
    </span>
  );
}

function DefaultTag() {
  return <span className="type-mono-s text-text-tertiary uppercase">Default</span>;
}

/** A combobox: the chosen country, and on open a search field over the list (C-TEXT-FIELD). */
function CountryPicker({
  countries,
  value,
  onChoose,
}: {
  countries: Country[];
  value: string;
  onChoose: (code: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [active, setActive] = useState(0);
  const labelId = useId();
  const listId = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const chosen = countries.find((country) => country.code === value) ?? {
    code: value,
    name: value,
  };
  const words = query.trim().toLowerCase();
  const shown = countries.filter(
    (country) =>
      !words || country.name.toLowerCase().includes(words) || country.code.toLowerCase() === words,
  );

  useEffect(() => {
    if (open) search.current?.focus();
  }, [open]);

  // A click outside closes the list without a change.
  useEffect(() => {
    if (!open) return;
    function onDown(event: MouseEvent) {
      if (!box.current?.contains(event.target as Node)) setOpen(false);
    }
    document.addEventListener('mousedown', onDown);
    return () => document.removeEventListener('mousedown', onDown);
  }, [open]);

  function close() {
    setOpen(false);
    setQuery('');
    trigger.current?.focus();
  }

  function pick(code: string) {
    close();
    onChoose(code);
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      if (shown.length === 0) return;
      const step = event.key === 'ArrowDown' ? 1 : -1;
      const next = (active + step + shown.length) % shown.length;
      setActive(next);
      // Keeps the active row in view in a list longer than its box (WID-014).
      document
        .getElementById(`${listId}-${shown[next].code}`)
        ?.scrollIntoView?.({ block: 'nearest' });
    } else if (event.key === 'Enter') {
      event.preventDefault();
      const target = shown[Math.min(active, shown.length - 1)];
      if (target) pick(target.code);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      close();
    }
  }

  return (
    <div ref={box} className="relative flex max-w-140 flex-col gap-2">
      <span id={labelId} className="type-label-l text-text-secondary">
        Country
      </span>
      <button
        ref={trigger}
        type="button"
        data-testid="W-SETTINGS-01.country"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-labelledby={`${labelId} ${listId}-value`}
        onClick={() => (open ? close() : setOpen(true))}
        onKeyDown={(event) => {
          // A select-only combobox opens with the arrows too (RR-037).
          if (!open && (event.key === 'ArrowDown' || event.key === 'ArrowUp')) {
            event.preventDefault();
            setOpen(true);
          }
        }}
        className={cx(
          'flex min-h-12 w-full items-center gap-3 rounded-m border bg-surface-1 px-3 text-left',
          open
            ? 'border-accent-text ring-1 ring-accent-text'
            : 'border-outline-strong hover:border-text-secondary',
        )}
      >
        <CodeChip code={chosen.code} />
        <span id={`${listId}-value`} className="flex-1 type-body-l text-text-primary">
          {chosen.name}
        </span>
        {chosen.code === DEFAULT_COUNTRY && <DefaultTag />}
        <Icon
          name={open ? 'expand_less' : 'expand_more'}
          size={22}
          className="text-text-secondary"
        />
      </button>
      {open && (
        <div className="absolute top-full right-0 left-0 z-20 mt-2 flex flex-col gap-1 rounded-m bg-surface-3 p-2 shadow-3">
          <label className="flex min-h-11 items-center gap-2 rounded-s border border-accent-text bg-surface-1 px-3 ring-1 ring-accent-text">
            <Icon name="search" size={20} className="text-text-secondary" />
            <span className="sr-only">Search countries</span>
            <input
              ref={search}
              role="combobox"
              aria-expanded="true"
              aria-controls={listId}
              aria-autocomplete="list"
              aria-activedescendant={shown[active] ? `${listId}-${shown[active].code}` : undefined}
              data-testid="W-SETTINGS-01.search"
              value={query}
              onChange={(event) => {
                setQuery(event.target.value);
                setActive(0);
              }}
              onKeyDown={onKeyDown}
              className="h-11 min-w-0 flex-1 bg-transparent type-body-l text-text-primary outline-none placeholder:text-text-tertiary"
              placeholder="Search"
            />
          </label>
          <ul
            id={listId}
            role="listbox"
            aria-labelledby={labelId}
            className="flex max-h-[min(24rem,40dvh)] flex-col overflow-y-auto overscroll-contain"
          >
            {shown.map((country, index) => (
              <li
                key={country.code}
                id={`${listId}-${country.code}`}
                role="option"
                aria-selected={country.code === value}
                data-testid={`W-SETTINGS-01.option.${country.code.toLowerCase()}`}
                onMouseEnter={() => setActive(index)}
                onClick={() => pick(country.code)}
                className={cx(
                  'flex min-h-12 shrink-0 cursor-pointer items-center gap-3 rounded-s px-3',
                  index === active && 'bg-outline-subtle',
                )}
              >
                <CodeChip code={country.code} />
                <span className="flex-1 type-body-l text-text-primary">{country.name}</span>
                {country.code === DEFAULT_COUNTRY && <DefaultTag />}
                {country.code === value && (
                  <Icon name="check" size={20} className="text-accent-text" />
                )}
              </li>
            ))}
            {shown.length === 0 && (
              <li role="presentation" className="px-3 py-3 type-body-m text-text-secondary">
                No country matches "{query.trim()}". "Where to watch" covers {countries.length}{' '}
                countries for now.
              </li>
            )}
          </ul>
        </div>
      )}
    </div>
  );
}
