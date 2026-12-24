import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { waitInWords } from '../../auth/rules.ts';
import {
  Banner,
  formatWait,
  Dialog,
  ErrorState,
  Icon,
  Segmented,
  Skeleton,
  Switch,
  type SegmentedOption,
  useSecondsUntil,
  useToast,
  useRetryWhenOnline,
} from '../../design/index.ts';
import { safetyCopy } from '../../safety/safety.ts';
import { limitEnds } from './authState.ts';
import { SettingsGroup, SettingsPage } from './ui.tsx';

type Settings = Schemas['PrivacySettings'];
type Level = Schemas['PrivacyLevel'];
type Section = 'diary' | 'reviews' | 'lists' | 'watchlist' | 'stats';
type Change = Partial<Settings>;

const PATH = '/api/users/me/privacy';

/** The levels as the test ids spell them (`W-PRIVACY-01.profile.matches-only`). */
type Choice = 'public' | 'matches-only' | 'private';
const toChoice = (level: Level): Choice => (level === 'matches_only' ? 'matches-only' : level);
const toLevel = (choice: Choice): Level => (choice === 'matches-only' ? 'matches_only' : choice);
const LEVEL_NAMES: Record<Level, string> = {
  public: 'Public',
  matches_only: 'Matches only',
  private: 'Private',
};
const STRICTNESS: Record<Level, number> = { public: 0, matches_only: 1, private: 2 };

const SECTIONS: { key: Section; label: string; text?: string; icon: string }[] = [
  {
    key: 'diary',
    label: 'Diary',
    text: 'Entries, watched shelves and individual ratings',
    icon: 'menu_book',
  },
  { key: 'reviews', label: 'Reviews', icon: 'rate_review' },
  { key: 'lists', label: 'Lists', icon: 'list' },
  { key: 'watchlist', label: 'Watchlist', icon: 'bookmark' },
  { key: 'stats', label: 'Statistics', icon: 'bar_chart' },
];

/**
 * Who can see my individual ratings (UI-187): they are Diary data (entries, watched shelves, the
 * rating on a review), so they follow the Diary's level after the profile's limit.
 */
function ratingsExplain(profile: Level, diary: Level): string {
  const level = STRICTNESS[profile] > STRICTNESS[diary] ? profile : diary;
  const who: Record<Level, string> = {
    public: 'everyone can see them, even without logging in',
    matches_only: 'only your film twins can see them',
    private: 'only you can see them',
  };
  return `Your ratings follow your Diary: ${who[level]}.`;
}

/** The chosen level carries a check, as on the frame, so the choice is not shown by colour only. */
/** The three levels as separate pills (the chosen one gets the check from C-SEGMENTED). */
const OPTIONS: SegmentedOption<Choice>[] = (['public', 'matches_only', 'private'] as const).map(
  (level) => ({ value: toChoice(level), label: LEVEL_NAMES[level] }),
);

/**
 * W-PRIVACY-01 · Privacy (FR-02.3, FR-02.4, FR-02.12): who sees the cinema and each of its
 * sections, and "Use my ratings for film twins". A change is saved at once with only that field
 * (`PATCH /api/users/me/privacy`). One change is saved at a time (UI-132): a change made while
 * another is saved is not sent, so answers cannot arrive out of order. While a `429` asks to wait
 * the choices are disabled and a banner says how long (WID-016). A failed save shows the previous level again with Try again. A section limited by a
 * stricter profile keeps its own choice and says so (`.limited-by-profile`, UI-128).
 */
export default function PrivacyScreen() {
  const toast = useToast();
  const [loaded, setLoaded] = useState<'loading' | 'failed' | Settings>('loading');
  const [attempt, setAttempt] = useState(0);
  const [pending, setPending] = useState<Change | null>(null);
  const [limitedUntil, setLimitedUntil] = useState<number | null>(null);
  const [waitSeconds, setWaitSeconds] = useState(0);
  const wait = useSecondsUntil(limitedUntil);
  const waiting = wait > 0;
  const [preview, setPreview] = useState<'visitor' | 'match' | null>(null);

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
  useRetryWhenOnline(loaded === 'failed', () => {
    setLoaded('loading');
    setAttempt((n) => n + 1);
  });

  async function save(change: Change) {
    // The controls are controlled: an ignored change leaves the level shown as it was.
    if (pending !== null || waiting) return;
    setPending(change);
    try {
      setLoaded(await api<Settings>(PATH, { method: 'PATCH', body: change }));
      toast.show({
        message: safetyCopy.privacySaved,
        tone: 'success',
        testId: 'W-PRIVACY-01.toast',
      });
    } catch (error) {
      if (error instanceof ApiError && error.code === 'rate_limited') {
        const seconds = error.retryAfterSeconds ?? 60;
        setWaitSeconds(seconds);
        setLimitedUntil(limitEnds(seconds));
        toast.show({
          message: `${safetyCopy.privacyFailed} Try again in ${waitInWords(seconds)}.`,
          tone: 'error',
          testId: 'W-PRIVACY-01.toast',
        });
        return;
      }
      toast.show({
        message: safetyCopy.privacyFailed,
        tone: 'error',
        testId: 'W-PRIVACY-01.toast',
        action: { label: 'Try again', onClick: () => void save(change) },
      });
    } finally {
      setPending(null);
    }
  }

  if (loaded === 'loading' || loaded === 'failed') {
    return (
      <SettingsPage testId="W-PRIVACY-01" title="Privacy" busy={loaded === 'loading'}>
        {loaded === 'loading' ? (
          <Skeleton className="h-96 w-full rounded-l" />
        ) : (
          <ErrorState
            testId="W-PRIVACY-01.error"
            onRetry={() => {
              setLoaded('loading');
              setAttempt((n) => n + 1);
            }}
          />
        )}
      </SettingsPage>
    );
  }

  const shown: Settings = { ...loaded, ...pending };
  return (
    <SettingsPage
      testId="W-PRIVACY-01"
      title="Privacy"
      busy={pending !== null}
      aside={<LevelsExplained />}
    >
      {waiting && (
        <Banner
          variant="inline"
          testId="W-PRIVACY-01.limited"
          tone="danger"
          icon="lock_clock"
          title="Too many attempts"
        >
          {/* The alert is read once, with the whole wait; the eye sees it count down. */}
          <span className="sr-only">Try again in {waitInWords(waitSeconds)}.</span>
          <span aria-hidden="true">Try again in {formatWait(wait)}</span>
        </Banner>
      )}
      <SettingsGroup title="Whole profile">
        <LevelRow
          testId="W-PRIVACY-01.profile"
          icon="theaters"
          label="My cinema"
          text="Who can see your cinema"
          level={shown.profile}
          disabled={waiting}
          onChange={(profile) => void save({ profile })}
        />
      </SettingsGroup>
      {shown.profile !== 'public' && (
        <p
          data-testid="W-PRIVACY-01.profile-help"
          className="-mt-3 type-body-m text-text-secondary"
        >
          {shown.profile === 'matches_only'
            ? 'Only your film twins can see your cinema. Everyone else gets "not found".'
            : 'Only you can see your cinema. Everyone else gets "not found".'}
        </p>
      )}

      <div className="flex flex-col gap-2">
        <SettingsGroup title="Sections">
          {SECTIONS.map((section) => {
            const own = shown[section.key];
            const limited = STRICTNESS[shown.profile] > STRICTNESS[own];
            return (
              <LevelRow
                key={section.key}
                testId={`W-PRIVACY-01.${section.key}`}
                icon={section.icon}
                label={section.label}
                text={section.text}
                level={own}
                disabled={waiting}
                limitReason={
                  limited ? `Limited by profile: ${LEVEL_NAMES[shown.profile]}` : undefined
                }
                onChange={(level) => void save({ [section.key]: level })}
              />
            );
          })}
        </SettingsGroup>
        <p className="px-1 type-body-m text-text-secondary">
          The stricter level wins.{' '}
          <span data-testid="W-PRIVACY-01.ratings.explain">
            {ratingsExplain(shown.profile, shown.diary)}
          </span>
        </p>
      </div>

      <SettingsGroup title="Film twins">
        <li className="flex flex-col gap-2 px-4 py-4">
          <Switch
            testId="W-PRIVACY-01.use-ratings-for-twins"
            label="Use my ratings for film twins"
            description={
              shown.use_ratings_for_twins
                ? 'Your ratings help find your film twins. Who can see them follows your Diary.'
                : "You won't appear in other people's film twins, match suggestions or shared favorites. You still see your own film twins."
            }
            checked={shown.use_ratings_for_twins}
            disabled={waiting}
            onChange={(on) => void save({ use_ratings_for_twins: on })}
          />
        </li>
      </SettingsGroup>

      <SettingsGroup title="Preview my cinema as">
        <PreviewRow
          testId="W-PRIVACY-01.preview-visitor"
          icon="travel_explore"
          label="Visitor"
          text="Not logged in"
          onOpen={() => setPreview('visitor')}
        />
        <PreviewRow
          testId="W-PRIVACY-01.preview-match"
          icon="diversity_1"
          label="A film twin"
          text="Someone you both approved"
          onOpen={() => setPreview('match')}
        />
      </SettingsGroup>

      {preview && (
        <PreviewDialog viewer={preview} settings={shown} onClose={() => setPreview(null)} />
      )}
    </SettingsPage>
  );
}

function LevelRow({
  testId,
  icon,
  label,
  text,
  level,
  limitReason,
  disabled,
  onChange,
}: {
  testId: string;
  icon: string;
  label: string;
  text?: string;
  level: Level;
  /** "Limited by profile: …", in place of `text` (W-PRIVACY-01.limited-by-profile). */
  limitReason?: string;
  disabled: boolean;
  onChange: (level: Level) => void;
}) {
  const under = limitReason ?? text;
  return (
    <li className="@container py-4 pr-2.5 pl-4">
      <div className="flex flex-col gap-3 @lg:flex-row @lg:items-center">
        <div className="flex min-w-0 flex-1 items-center gap-3.5">
          <Icon name={icon} size={22} className="shrink-0 text-text-secondary" />
          <div className="flex min-w-0 flex-col">
            <span className="type-body-l font-medium text-text-primary">{label}</span>
            {under && <span className="type-body-m text-text-tertiary">{under}</span>}
          </div>
        </div>
        <div className="w-full @lg:w-auto @lg:shrink-0">
          <Segmented
            // The limit is read with the group too, not only seen beside it.
            label={limitReason ? `${label}. ${limitReason}` : label}
            hideLabel
            look="pills"
            testId={testId}
            options={OPTIONS}
            value={toChoice(level)}
            onChange={(choice) => onChange(toLevel(choice))}
            disabled={disabled}
          />
        </div>
      </div>
    </li>
  );
}

function PreviewRow({
  testId,
  icon,
  label,
  text,
  onOpen,
}: {
  testId: string;
  icon: string;
  label: string;
  text: string;
  onOpen: () => void;
}) {
  return (
    <li>
      <button
        type="button"
        data-testid={testId}
        onClick={onOpen}
        className="flex min-h-16 w-full items-center gap-4 px-4 py-3 text-left hover:bg-surface-2"
      >
        <Icon name={icon} size={22} className="text-text-secondary" />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="type-title-m text-text-primary">{label}</span>
          <span className="type-body-m text-text-secondary">{text}</span>
        </span>
        <Icon name="chevron_right" size={22} className="text-text-secondary" />
      </button>
    </li>
  );
}

/**
 * What a visitor or a film twin sees (UI-015): the cinema or "not found", and each section shown
 * or hidden. The server answers it from the same rule as every visit (BG-ID-06); until it has
 * answered, or when it cannot, the dialog works it out from the levels.
 */
function PreviewDialog({
  viewer,
  settings,
  onClose,
}: {
  viewer: 'visitor' | 'match';
  settings: Settings;
  onClose: () => void;
}) {
  const [answer, setAnswer] = useState<Schemas['PrivacyPreview'] | null>(null);
  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['PrivacyPreview']>(`${PATH}/preview?viewer=${viewer}`, {
      signal: controller.signal,
    })
      .then(setAnswer)
      .catch(() => {
        // The levels answer instead.
      });
    return () => controller.abort();
  }, [viewer]);
  const allowed = (level: Level) =>
    level === 'public' || (viewer === 'match' && level === 'matches_only');
  const seenBy = (key: Section | 'profile') => (answer ? answer[key] : allowed(settings[key]));
  const cinema = seenBy('profile');
  const who = viewer === 'visitor' ? 'A visitor' : 'A film twin';
  return (
    <Dialog
      testId="W-PRIVACY-01.preview"
      title={viewer === 'visitor' ? 'As a visitor' : 'As a film twin'}
      onClose={onClose}
    >
      {cinema ? (
        <>
          <p
            data-testid="W-PRIVACY-01.preview.sentence"
            className="type-body-l text-text-secondary"
          >
            {who} sees your cinema, with these sections:
          </p>
          <ul className="flex flex-col divide-y divide-surface-2 rounded-m bg-surface-2">
            {SECTIONS.map((section) => {
              const seen = seenBy(section.key);
              return (
                <li key={section.key} className="flex items-center gap-3 px-4 py-3">
                  <Icon
                    name={seen ? 'visibility' : 'visibility_off'}
                    size={20}
                    className={seen ? 'text-success-text' : 'text-text-tertiary'}
                  />
                  <span className="flex-1 type-label-l text-text-primary">{section.label}</span>
                  <span className="type-body-m text-text-secondary">
                    {seen ? 'Shown' : 'Hidden'}
                  </span>
                </li>
              );
            })}
          </ul>
        </>
      ) : (
        <p data-testid="W-PRIVACY-01.preview.sentence" className="type-body-l text-text-secondary">
          {who} gets "not found": your cinema is {LEVEL_NAMES[settings.profile].toLowerCase()}.
        </p>
      )}
    </Dialog>
  );
}

/** The right column of the frame: what each level means. */
function LevelsExplained() {
  const levels = [
    {
      icon: 'public',
      name: 'Public',
      text: "Everyone, including people who aren't logged in.",
    },
    {
      icon: 'join_inner',
      name: 'Matches only',
      text: "Only people you've both approved as film twins.",
    },
    { icon: 'lock', name: 'Private', text: 'Only you.' },
  ];
  return (
    <div className="flex flex-col gap-4">
      <h2 className="type-mono-s text-text-secondary uppercase">What each level means</h2>
      <dl className="flex flex-col gap-4">
        {levels.map((level) => (
          <div key={level.name} className="flex gap-3">
            <Icon name={level.icon} size={22} className="mt-0.5 text-text-secondary" />
            <div>
              <dt className="type-title-m text-text-primary">{level.name}</dt>
              <dd className="type-body-m text-text-secondary">{level.text}</dd>
            </div>
          </div>
        ))}
      </dl>
      <p className="type-body-m text-text-tertiary">
        The stricter level wins. Hidden sections simply don't appear; a hidden cinema shows "not
        found".
      </p>
    </div>
  );
}
