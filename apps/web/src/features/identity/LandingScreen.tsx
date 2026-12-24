import { useEffect, useRef } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { paths } from '../../app/paths.ts';
import { type ShellOptions, useShellOptions } from '../../app/shellOptions.ts';
import { ButtonLink, Icon, useToast } from '../../design/index.ts';
import { useDocumentTitle } from './authState.ts';
import { usePopularPosters } from './popularPosters.ts';
import { PosterCredit, PosterWall } from './PosterWall.tsx';
import { ProjectorLight } from './ui.tsx';

/** The poster wall runs to the edges of the window; the text keeps to the page's width. */
const SHELL: ShellOptions = { bleed: 'full' };

/**
 * W-AUTH-01 · Landing: what logged-out visitors see at the root address, inside the guest shell
 * (logo, Coming soon, Log in, Create account). The app is not in the stores yet, so instead of
 * store badges that do nothing a line says so (UI-126). Popular films drift by on the poster wall
 * behind the title, which fills the screen. After an account deletion it says so
 * once.
 */
export default function LandingScreen() {
  const location = useLocation();
  const navigate = useNavigate();
  const toast = useToast();
  const told = useRef(false);
  const posters = usePopularPosters();
  useDocumentTitle('A social film platform');
  useShellOptions(SHELL);

  // Said once: the state is cleared, so a reload or Back does not say it again.
  useEffect(() => {
    const deleted =
      (location.state as { accountDeleted?: unknown } | null)?.accountDeleted === true;
    if (!deleted || told.current) return;
    told.current = true;
    toast.show({ message: 'Your account was deleted.', tone: 'info', testId: 'W-AUTH-01.toast' });
    void navigate({ pathname: location.pathname, search: '' }, { replace: true, state: null });
  }, [location.state, location.pathname, navigate, toast]);

  return (
    <div data-testid="W-AUTH-01" className="flex min-h-full flex-1 flex-col">
      <section className="relative isolate flex flex-1 flex-col overflow-hidden">
        <div aria-hidden="true" className="absolute inset-0 -z-10 overflow-hidden">
          <PosterWall
            posters={posters}
            columns={6}
            copies={3}
            size="w342"
            className="-inset-x-7.5 -top-7.5 -rotate-5 grid-cols-4 opacity-60 [--wall-gap:--spacing(2)] max-tablet:[&>:nth-child(n+5)]:hidden tablet:-top-15 tablet:-right-10 tablet:left-auto tablet:w-190 laptop:w-3/5 tablet:-rotate-6 tablet:grid-cols-6 tablet:opacity-75 tablet:[--wall-gap:--spacing(3)]"
          />
          <ProjectorLight className="hidden bg-[radial-gradient(50%_60%_at_75%_0,var(--light),transparent)] tablet:block" />
          <div className="absolute inset-0 bg-linear-to-b from-surface-0/25 to-surface-0 to-62% tablet:bg-linear-to-r tablet:from-surface-0 tablet:from-38% tablet:via-surface-0/35 tablet:via-70% tablet:to-surface-0/60 tablet:to-100%" />
        </div>
        <div className="mx-auto flex w-full max-w-360 flex-1 flex-col">
          <div className="flex min-h-130 flex-1 flex-col justify-end gap-3.5 p-5 tablet:max-w-164 tablet:min-h-155 tablet:justify-center tablet:gap-5.5 tablet:px-12 tablet:py-10 laptop-compact:max-w-188 laptop-compact:px-24">
            <p className="hidden type-mono-s text-accent-text uppercase tablet:block">
              A social film platform
            </p>
            <h1 className="max-w-75 font-display text-[length:calc(var(--text-display-xl)*1.125)] leading-[0.9] font-extrabold text-text-primary uppercase tablet:max-w-none tablet:text-balance tablet:text-[length:calc(var(--text-display-xl)*1.75)] laptop-compact:text-[length:calc(var(--text-display-xl)*2)]">
              Every profile is a small cinema
            </h1>
            <p className="max-w-140 type-body-l text-text-secondary">
              <span className="tablet:hidden">
                Log films, find your film twin, plan nights together.
              </span>
              <span className="hidden tablet:inline">
                Log the films you see, find the people who love the same ones, and plan nights
                together, online or at a real screening.
              </span>
            </p>
            <div className="flex flex-col gap-3 tablet:flex-row tablet:items-center">
              <ButtonLink
                to={paths.register()}
                variant="primary"
                testId="W-AUTH-01.create-account"
                className="w-full tablet:w-auto"
              >
                Create account
              </ButtonLink>
              <ButtonLink
                to={paths.login()}
                variant="secondary"
                testId="W-AUTH-01.log-in"
                className="w-full tablet:w-auto"
              >
                Log in
              </ButtonLink>
            </div>
            <p className="flex items-center gap-2 type-body-m text-text-tertiary">
              <Icon name="smartphone" size={18} />
              The Solaris app for iPhone and Android is coming to the stores.
            </p>
          </div>
        </div>
      </section>
      <PosterCredit testId="W-AUTH-01.attribution" className="px-5 py-4 text-center" />
    </div>
  );
}
