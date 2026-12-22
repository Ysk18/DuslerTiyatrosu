import type { ReactNode } from 'react';
import { useShellOptions } from '../app/shellOptions.ts';
import { ButtonLink, SystemPage } from '../design/index.ts';
import { useScreenClass } from './gate.ts';

/**
 * W-SYSTEM-04: the admin panel is desktop only. Phones and tablets get "Use a computer", a
 * window under 1024 px gets "Make the window wider"; both are calm pages with no admin data,
 * and nothing is requested from the admin API.
 */
export default function DesktopGate({ children }: { children: ReactNode }) {
  const screen = useScreenClass();
  if (screen === 'desktop') return children;
  return <Gate phone={screen === 'phone-or-tablet'} />;
}

/** Drawn without the shell: nothing around it to use instead. */
const BARE = { bare: true };

function Gate({ phone }: { phone: boolean }) {
  useShellOptions(BARE);
  return (
    <SystemPage
      fullScreen
      logo={phone}
      testId={
        phone ? 'W-SYSTEM-04.admin-on-phone-or-tablet' : 'W-SYSTEM-04.admin-window-too-narrow'
      }
      icon={phone ? 'desktop_windows' : 'width'}
      title={phone ? 'Use a computer' : 'Make the window wider'}
      actions={
        phone && (
          <ButtonLink to="/" variant="secondary" fullWidth>
            Back to Solaris
          </ButtonLink>
        )
      }
    >
      {phone
        ? `The admin panel opens on a computer. Open ${window.location.host}/admin on a laptop or desktop browser.`
        : 'Make the window wider to use the admin panel. It needs at least 1024 px.'}
    </SystemPage>
  );
}
