import { useMemo } from 'react';
import { paths } from '../../app/paths.ts';
import { type ShellOptions, useShellOptions } from '../../app/shellOptions.ts';
import { Button, useLayout } from '../../design/index.ts';
import { useMe } from './data.ts';

/**
 * The shell around a cinema's own pages (diary, watchlist, lists, statistics): on a phone or
 * tablet the app bar carries the title with Back to the cinema (W-DIARY-03.phone); the owner's
 * "Log a film" is in the top bar, an icon in the app bar (W-DIARY-03.hover-row).
 *
 * `titled`: the app bar shows the title, so the page hides its own. Guests have no app bar.
 * `onLog` must be stable (a state setter); without it there is no Log a film.
 */
export function useShelfShell({
  title,
  username,
  onLog,
}: {
  title: string;
  username: string;
  onLog?: () => void;
}): { titled: boolean } {
  const member = useMe() !== null;
  const layout = useLayout();
  const options = useMemo<ShellOptions>(
    () => ({
      appBar: {
        title,
        backTo: paths.cinema(username),
        actions: onLog && (
          <Button
            variant="ghost"
            icon="add_circle"
            label="Log a film"
            testId="W-PROFILE-05.log-film"
            className="text-accent-text"
            onClick={onLog}
          />
        ),
      },
      topBarAction: onLog && (
        <Button variant="primary" icon="add_circle" testId="W-PROFILE-05.log-film" onClick={onLog}>
          Log a film
        </Button>
      ),
    }),
    [title, username, onLog],
  );
  useShellOptions(options);
  return { titled: member && (layout === 'phone' || layout === 'tablet') };
}
