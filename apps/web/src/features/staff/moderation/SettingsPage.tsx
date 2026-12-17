import { useState } from 'react';
import { Banner, Confirmation, cx, Icon, NotFound, Switch } from '../../../design/index.ts';
import { useCrumbs } from '../crumbs.ts';
import { when } from '../moderationData.ts';
import { useFlagOnly, useModerationSettings } from '../moderationSettings.ts';
import { Effects, LoadingRows, StaffError, StaffPage } from '../parts.tsx';

/**
 * W-MOD-08: flag-only mode (FR-15.2). An Admin turns it on after a confirmation and off at
 * once (here or from the banner); a Moderator sees its state only.
 */
export default function SettingsPage() {
  useCrumbs('Settings');
  const { settings, shown, reload } = useModerationSettings();
  const { admin, busy, error, set } = useFlagOnly();
  const [confirming, setConfirming] = useState(false);

  if (settings.kind === 'not-found') return <NotFound />;

  const on = shown?.flag_only ?? false;
  const since =
    shown?.changed_at && shown.changed_by_name
      ? `On since ${when(shown.changed_at)} · turned on by ${shown.changed_by_name}`
      : 'On';

  return (
    <StaffPage id="W-MOD-08" title="Moderation settings" busy={settings.kind === 'loading'}>
      {settings.kind === 'failed' ? (
        <StaffError
          testId="W-MOD-08.error"
          title="The settings couldn't be loaded"
          onReload={() => reload()}
        />
      ) : !shown ? (
        <LoadingRows rows={2} />
      ) : (
        <section className="flex max-w-180 flex-col gap-4 rounded-l border border-outline-subtle bg-surface-1 p-5">
          <Switch
            label="Flag-only mode"
            description="When on, nothing is refused. Content with blocked words, blocked domains or insecure links is published and flagged to the queue instead. Use it while the word lists are being reviewed."
            checked={on}
            disabled={!admin || busy}
            testId="W-MOD-08.switch"
            onChange={(next) => {
              if (next) setConfirming(true);
              else void set(false);
            }}
          />
          <p
            data-testid="W-MOD-08.state"
            className={cx(
              'flex items-start gap-2 type-body-m',
              !admin ? 'text-text-secondary' : on ? 'text-warning-text' : 'text-success-text',
            )}
          >
            <Icon
              name={!admin ? 'lock' : on ? 'flag' : 'check_circle'}
              size={18}
              className="mt-px shrink-0"
            />
            <span>
              {!admin && (
                <>
                  Only Admins can change this. You can see its current state.
                  <br />
                </>
              )}
              <span className={cx(!admin && (on ? 'text-warning-text' : 'text-success-text'))}>
                {on
                  ? since
                  : 'Off · content that breaks the lists is refused, with the reason shown to the author'}
              </span>
            </span>
          </p>
          {error && (
            <Banner variant="inline" tone="danger" testId="W-MOD-08.action-error">
              {error}
            </Banner>
          )}
        </section>
      )}
      {confirming && (
        <Confirmation
          titleStyle="plain"
          testId="W-MOD-08.turn-on-dialog"
          cancelTestId="W-MOD-08.turn-on-dialog.cancel"
          title="Turn on flag-only mode?"
          confirmLabel="Turn on"
          busy={busy}
          confirm={{ testId: 'W-MOD-08.turn-on-dialog.confirm' }}
          onCancel={() => setConfirming(false)}
          onConfirm={() =>
            void set(true).then((done) => {
              if (done) setConfirming(false);
            })
          }
        >
          <Effects
            title="What changes"
            effects={[
              [
                'done_all',
                'Nothing is refused: blocked words, blocked domains and insecure links are published.',
              ],
              ['filter_alt', 'Every match is flagged and sent to the queue instead.'],
              ['trending_up', 'The queue will grow; moderators see a banner on every staff page.'],
              [
                'undo',
                'Turning it off refuses new matches again. Content published meanwhile stays until reviewed.',
              ],
            ]}
          />
          {error && (
            <Banner variant="inline" tone="danger">
              {error}
            </Banner>
          )}
        </Confirmation>
      )}
    </StaffPage>
  );
}
