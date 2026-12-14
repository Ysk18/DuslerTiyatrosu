import type { Schemas } from '@solaris/api-types';
import { useCallback, useEffect, useId, useState } from 'react';
import { api } from '../../api/client.ts';
import { useCountdown } from './hooks.ts';
import { copy, formatWait } from './rules.ts';
import { LEVELS, type PrivacyLevel, rateLimitWait, safetyCopy, stricter } from './safety.ts';
import Toast from './Toast.tsx';

type Settings = Schemas['PrivacySettings'];
type Change = Schemas['PrivacyChange'];
type SectionKey = 'diary' | 'reviews' | 'lists' | 'watchlist' | 'stats';

const PATH = '/api/users/me/privacy';

/** The five sections with their own level (FR-02.3), in the design's order. */
const SECTIONS: { key: SectionKey; label: string; detail?: string }[] = [
  { key: 'diary', label: 'Diary', detail: 'Entries, watched shelves and individual ratings' },
  { key: 'reviews', label: 'Reviews' },
  { key: 'lists', label: 'Lists' },
  { key: 'watchlist', label: 'Watchlist' },
  { key: 'stats', label: 'Statistics' },
];

const EXPLAINED: Record<PrivacyLevel, string> = {
  public: "Everyone, including people who aren't logged in.",
  matches_only: "Only people you've both approved as film twins.",
  private: 'Only you.',
};

const PROFILE_HELP: Partial<Record<PrivacyLevel, string>> = {
  matches_only: 'Only your film twins can see your cinema. Everyone else gets "not found".',
  private: 'Only you can see your cinema. Everyone else gets "not found".',
};

const TWINS_ON = 'Your ratings help find your film twins. Nobody else can see them.';
const TWINS_OFF =
  "You won't appear in other people's film twins, match suggestions or shared favorites. You still see your own film twins.";

const kebab = (level: PrivacyLevel) => level.replace('_', '-');

/**
 * W-PRIVACY-01 · Privacy (FR-02.3, FR-02.4, FR-02.12): who sees the cinema and each of its
 * sections, and "Use my ratings for film twins". A change is saved at once with only that field
 * (`PATCH /api/users/me/privacy`). One change is saved at a time: a change made while another
 * is saved, or while a `429` asks to wait, is not sent (the controls stay enabled, so a keyboard
 * user keeps the focus), so answers cannot arrive out of order. A failed save shows the previous
 * level again (`.limited-by-profile`: a section stricter-limited by the profile keeps its own
 * choice and stays open, so it can be set before the profile opens up).
 */
export default function PrivacyPage() {
  const [loaded, setLoaded] = useState<'loading' | 'failed' | Settings>('loading');
  const [attempt, setAttempt] = useState(0);
  const [pending, setPending] = useState<Change | null>(null);
  const [failed, setFailed] = useState<Change | null>(null);
  const [wait, startWait] = useCountdown();
  const [saved, setSaved] = useState(false);
  const clearSaved = useCallback(() => setSaved(false), []);

  useEffect(() => {
    let current = true;
    api<Settings>(PATH).then(
      (settings) => current && setLoaded(settings),
      () => current && setLoaded('failed'),
    );
    return () => {
      current = false;
    };
  }, [attempt]);

  async function save(change: Change) {
    // The radios are controlled: an ignored change leaves the level shown as it was.
    if (pending !== null || wait > 0) return;
    setFailed(null);
    setSaved(false);
    setPending(change);
    try {
      setLoaded(await api<Settings>(PATH, { method: 'PATCH', body: change }));
      setSaved(true);
    } catch (error) {
      setFailed(change);
      const seconds = rateLimitWait(error);
      if (seconds !== null) startWait(seconds);
    } finally {
      setPending(null);
    }
  }

  return (
    <section
      data-testid="W-PRIVACY-01"
      aria-busy={pending !== null}
      className="flex flex-col gap-8"
    >
      <h1 className="text-4xl font-extrabold uppercase">Privacy</h1>
      {loaded === 'loading' && <p className="text-neutral-400">Loading…</p>}
      {loaded === 'failed' && (
        <div role="alert" className="flex flex-wrap items-center gap-3 text-orange-300">
          {copy.failed}
          <button
            type="button"
            onClick={() => {
              setLoaded('loading');
              setAttempt((n) => n + 1);
            }}
            className="font-semibold underline underline-offset-4"
          >
            Try again
          </button>
        </div>
      )}
      {typeof loaded === 'object' && (
        <Levels
          shown={{ ...loaded, ...withoutNulls(pending) }}
          onChange={(change) => void save(change)}
        />
      )}
      {failed && (
        <div role="alert" className="flex flex-wrap items-center gap-3 text-sm text-orange-300">
          {safetyCopy.privacyFailed}
          <button
            type="button"
            data-testid="W-PRIVACY-01.try-again"
            disabled={wait > 0}
            onClick={() => void save(failed)}
            className="font-semibold underline underline-offset-4 disabled:text-neutral-400 disabled:no-underline"
          >
            {wait > 0 ? `Try again in ${formatWait(wait)}` : 'Try again'}
          </button>
        </div>
      )}
      {saved && (
        <Toast testId="W-PRIVACY-01.toast" message={safetyCopy.privacySaved} onDone={clearSaved} />
      )}
    </section>
  );
}

function withoutNulls(change: Change | null): Partial<Settings> {
  if (!change) return {};
  return Object.fromEntries(
    Object.entries(change).filter(([, value]) => value !== null && value !== undefined),
  ) as Partial<Settings>;
}

function Levels({ shown, onChange }: { shown: Settings; onChange: (change: Change) => void }) {
  const profileHelp = PROFILE_HELP[shown.profile];
  return (
    <>
      <div className="grid gap-6 lg:grid-cols-[1fr_16rem]">
        <div className="flex flex-col gap-8">
          <Group title="Whole profile">
            <LevelRow
              id="profile"
              label="My cinema"
              detail="Who can see your cinema"
              value={shown.profile}
              help={profileHelp}
              onChange={(profile) => onChange({ profile })}
            />
          </Group>
          <Group
            title="Sections"
            intro="The stricter level wins. Your ratings still help us find your film twins, but nobody else can see them."
          >
            {SECTIONS.map((section) => (
              <LevelRow
                key={section.key}
                id={section.key}
                label={section.label}
                detail={section.detail}
                value={shown[section.key]}
                limitedBy={stricter(shown.profile, shown[section.key]) ? shown.profile : undefined}
                onChange={(level) => onChange({ [section.key]: level })}
              />
            ))}
          </Group>
        </div>
        <dl className="flex flex-col gap-3 self-start rounded-xl bg-neutral-900 p-4 text-sm ring-1 ring-neutral-800">
          {LEVELS.map((level) => (
            <div key={level}>
              <dt className="font-semibold">{safetyCopy.levels[level]}</dt>
              <dd className="text-neutral-300">{EXPLAINED[level]}</dd>
            </div>
          ))}
        </dl>
      </div>
      <TwinsSwitch
        on={shown.use_ratings_for_twins}
        onChange={(use_ratings_for_twins) => onChange({ use_ratings_for_twins })}
      />
    </>
  );
}

function Group({
  title,
  intro,
  children,
}: {
  title: string;
  intro?: string;
  children: React.ReactNode;
}) {
  return (
    <div className="flex flex-col gap-3">
      <h2 className="font-mono text-xs tracking-widest text-neutral-400 uppercase">{title}</h2>
      {intro && <p className="text-sm text-neutral-300">{intro}</p>}
      <div className="flex flex-col divide-y divide-neutral-800 rounded-xl bg-neutral-900 ring-1 ring-neutral-800">
        {children}
      </div>
    </div>
  );
}

/** One 3-way control, a radio group; the chosen level also carries a check mark (not colour only). */
function LevelRow({
  id,
  label,
  detail,
  value,
  help,
  limitedBy,
  onChange,
}: {
  id: 'profile' | SectionKey;
  label: string;
  detail?: string;
  value: PrivacyLevel;
  help?: string;
  limitedBy?: PrivacyLevel;
  onChange: (level: PrivacyLevel) => void;
}) {
  const labelId = useId();
  const noteId = useId();
  // The profile keeps its subtitle and adds the help of its level; a section shows its subtitle,
  // or that the profile limits it (the design replaces the subtitle).
  const note =
    id === 'profile'
      ? help
      : limitedBy
        ? `Limited by profile: ${safetyCopy.levels[limitedBy]}`
        : detail;
  return (
    <div className="flex flex-col gap-3 p-4 md:flex-row md:items-center md:justify-between">
      <div className="min-w-0">
        <p id={labelId} className="font-semibold">
          {label}
        </p>
        {id === 'profile' && detail && <p className="text-sm text-neutral-400">{detail}</p>}
        {note && (
          <p
            id={noteId}
            data-testid={limitedBy ? `W-PRIVACY-01.${id}-limited` : undefined}
            className={`text-sm ${limitedBy ? 'text-amber-300' : 'text-neutral-400'}`}
          >
            {note}
          </p>
        )}
      </div>
      <div
        role="radiogroup"
        aria-labelledby={labelId}
        aria-describedby={note ? noteId : undefined}
        data-testid={`W-PRIVACY-01.${id}`}
        className="flex shrink-0 gap-1"
      >
        {LEVELS.map((level) => (
          // The input is screen-reader only, so acceptance tests tap the label: its id is the
          // app's (M-PRIVACY-01.<row>.<level>) with W-; the input keeps W-PRIVACY-01.<row>-<level>.
          <label
            key={level}
            data-testid={`W-PRIVACY-01.${id}.${kebab(level)}`}
            className="cursor-pointer rounded-lg border border-neutral-700 px-3 py-2 text-sm text-neutral-300 has-checked:border-rose-400 has-checked:bg-rose-950 has-checked:text-neutral-50 has-focus-visible:outline-2 has-focus-visible:outline-rose-400"
          >
            <input
              type="radio"
              name={`privacy-${id}`}
              value={level}
              checked={value === level}
              data-testid={`W-PRIVACY-01.${id}-${kebab(level)}`}
              onChange={() => onChange(level)}
              className="sr-only"
            />
            {value === level && (
              <span aria-hidden="true" className="mr-1">
                ✓
              </span>
            )}
            {safetyCopy.levels[level]}
          </label>
        ))}
      </div>
    </div>
  );
}

/** "Use my ratings for film twins" (FR-02.12). */
function TwinsSwitch({ on, onChange }: { on: boolean; onChange: (on: boolean) => void }) {
  const labelId = useId();
  const textId = useId();
  return (
    <div className="flex items-start justify-between gap-4 rounded-xl bg-neutral-900 p-4 ring-1 ring-neutral-800">
      <div>
        <p id={labelId} className="font-semibold">
          Use my ratings for film twins
        </p>
        <p id={textId} className="text-sm text-neutral-400">
          {on ? TWINS_ON : TWINS_OFF}
        </p>
      </div>
      <button
        type="button"
        role="switch"
        aria-checked={on}
        aria-labelledby={labelId}
        aria-describedby={textId}
        data-testid="W-PRIVACY-01.use-ratings-for-twins"
        onClick={() => onChange(!on)}
        className={`relative h-7 w-12 shrink-0 rounded-full transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-rose-400 ${
          on ? 'bg-rose-700' : 'bg-neutral-700'
        }`}
      >
        <span
          aria-hidden="true"
          className={`absolute top-1 left-1 h-5 w-5 rounded-full bg-white transition-transform motion-reduce:transition-none ${
            on ? 'translate-x-5' : ''
          }`}
        />
      </button>
    </div>
  );
}
