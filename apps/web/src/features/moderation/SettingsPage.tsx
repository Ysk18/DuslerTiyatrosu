import { useState } from 'react';
import { when } from './data.ts';
import { Confirm, LoadProblem } from './parts.tsx';
import { useFlagOnly, useModerationSettings, type ModerationSettings } from './settings.ts';

const id = 'W-MOD-08';

/** What the switch says under it (W-MOD-08 states). */
function stateLine(settings: ModerationSettings, admin: boolean): string {
  if (!admin) return 'Only Admins can change this. You can see its current state.';
  if (!settings.flag_only) {
    return 'Off · content that breaks the lists is refused, with the reason shown to the author';
  }
  if (settings.changed_at && settings.changed_by_name) {
    return `On since ${when(settings.changed_at)} · turned on by ${settings.changed_by_name}`;
  }
  return 'On';
}

/**
 * W-MOD-08: flag-only mode (FR-15.2, R-04 contingency). Moderators see it; only Admins change it.
 * Turning it on asks first, since nothing is refused while it is on; turning it off does not.
 * The server checks the role.
 */
export default function SettingsPage() {
  const { settings, reload } = useModerationSettings();
  const { admin, busy, error, set } = useFlagOnly();
  const [confirming, setConfirming] = useState(false);

  return (
    <section data-testid={id} className="flex flex-col gap-4 py-6">
      <header>
        <p className="text-xs tracking-wide text-neutral-400 uppercase">
          Staff area · changes are logged
        </p>
        <h1 className="text-3xl font-bold">Moderation settings</h1>
      </header>

      <LoadProblem state={settings} missing="The settings are not available." retry={reload} />

      {settings.kind === 'ready' && (
        <div className="flex max-w-3xl flex-col gap-3 rounded-lg border border-neutral-800 bg-neutral-950 p-4">
          <div className="flex items-start gap-4">
            <div className="flex flex-1 flex-col gap-1">
              <span id={`${id}-label`} className="font-bold">
                Flag-only mode
              </span>
              <span className="text-sm text-neutral-300">
                When on, nothing is refused. Content with blocked words, blocked domains or insecure
                links is published and flagged to the queue instead. Use it while the word lists are
                being reviewed.
              </span>
            </div>
            <button
              type="button"
              role="switch"
              aria-labelledby={`${id}-label`}
              aria-checked={settings.data.flag_only}
              aria-disabled={!admin || busy}
              aria-describedby={`${id}-state`}
              data-testid={`${id}.switch`}
              className="relative mt-1 h-8 w-14 flex-none rounded-full border-2 border-neutral-500 bg-neutral-900 aria-checked:border-amber-400 aria-checked:bg-amber-400 aria-disabled:opacity-60 focus-visible:outline-2 focus-visible:outline-rose-400"
              onClick={() => {
                if (!admin || busy) return;
                if (settings.data.flag_only) void set(false);
                else setConfirming(true);
              }}
            >
              <span
                aria-hidden="true"
                className={`absolute top-0.5 h-6 w-6 rounded-full ${
                  settings.data.flag_only ? 'left-6 bg-amber-950' : 'left-0.5 bg-neutral-300'
                }`}
              />
            </button>
          </div>
          <p
            id={`${id}-state`}
            data-testid={`${id}.state`}
            className={`text-sm ${settings.data.flag_only ? 'text-amber-300' : 'text-neutral-300'}`}
          >
            {stateLine(settings.data, admin)}
          </p>
          {error && !confirming && (
            <p role="alert" className="text-sm text-orange-300">
              {error}
            </p>
          )}
        </div>
      )}

      {confirming && (
        <Confirm
          testId={`${id}.turn-on-dialog`}
          eyebrow="Flag-only mode"
          title="Turn on flag-only mode?"
          action="Turn on"
          busy={busy}
          error={error}
          onConfirm={async () => {
            if (await set(true)) setConfirming(false);
          }}
          onCancel={() => setConfirming(false)}
        >
          <p className="mb-2 text-xs tracking-wide text-neutral-400 uppercase">What changes</p>
          <ul className="flex list-disc flex-col gap-1 pl-5">
            <li>
              Nothing is refused: blocked words, blocked domains and insecure links are published.
            </li>
            <li>Every match is flagged and sent to the queue instead.</li>
            <li>The queue will grow; moderators see a banner on every page.</li>
            <li>
              Turning it off refuses new matches again. Content published meanwhile stays until
              reviewed.
            </li>
          </ul>
        </Confirm>
      )}
    </section>
  );
}
