import { useEffect, useRef } from 'react';
import { useLocation, useNavigate } from 'react-router';
import { paths } from '../../app/paths.ts';
import { type ShellOptions, useShellOptions } from '../../app/shellOptions.ts';
import { ButtonLink, Icon, useToast } from '../../design/index.ts';
import { useDocumentTitle } from './authState.ts';
import { PosterWall, ProjectorLight } from './ui.tsx';

/** The hero and the poster wall run to the edges of the guest shell. */
const SHELL: ShellOptions = { bleed: true };

/** The three features, each with an icon instead of an app screenshot (UI-160). */
const FEATURES = [
  {
    icon: 'theaters',
    title: 'Your cinema',
    text: 'Four favorites in the lobby, your watchlist, shelves that fill themselves from your diary.',
  },
  {
    icon: 'diversity_1',
    title: 'Film twins',
    text: 'Get matched with people whose taste is close to yours, and see what they loved that you have not seen yet.',
  },
  {
    icon: 'confirmation_number',
    title: 'Rooms and Movie Nights',
    text: 'Chat in rooms, vote on a film, count down together, and plan real screenings with a ticket card.',
  },
];

/**
 * W-AUTH-01 · Landing: what logged-out visitors see at the root address, inside the guest shell
 * (logo, Coming soon, Log in, Create account). The app is not in the stores yet, so instead of
 * store badges that do nothing a line says so (UI-126); the feature sections have icons instead
 * of the frame's screenshot placeholders (UI-160). After an account deletion it says so once.
 */
export default function LandingScreen() {
  const location = useLocation();
  const navigate = useNavigate();
  const toast = useToast();
  const told = useRef(false);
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
    <div data-testid="W-AUTH-01" className="flex flex-col gap-6 tablet:gap-15">
      <section className="relative isolate overflow-hidden">
        <div aria-hidden="true" className="absolute inset-0 -z-10 overflow-hidden">
          <PosterWall className="-inset-x-7.5 -top-7.5 -rotate-5 grid-cols-4 gap-2 opacity-60 tablet:-top-15 tablet:-right-10 tablet:left-auto tablet:w-190 tablet:-rotate-6 tablet:grid-cols-6 tablet:gap-3 tablet:opacity-75" />
          <ProjectorLight className="hidden bg-[radial-gradient(50%_60%_at_75%_0,var(--light),transparent)] tablet:block" />
          <div className="absolute inset-0 bg-linear-to-b from-surface-0/25 to-surface-0 to-62% tablet:bg-linear-to-r tablet:from-surface-0 tablet:from-38% tablet:via-surface-0/35 tablet:via-70% tablet:to-surface-0/60 tablet:to-100%" />
        </div>
        <div className="flex min-h-130 flex-col justify-end gap-3.5 p-5 tablet:max-w-164 tablet:min-h-155 tablet:justify-center tablet:gap-5.5 tablet:px-12 tablet:py-10 laptop-compact:max-w-188 laptop-compact:px-24">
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
      </section>
      <section
        aria-label="What you can do"
        className="mx-auto grid w-full max-w-300 gap-7 px-5 pb-12 tablet:grid-cols-3 tablet:px-12 tablet:pb-15"
      >
        {FEATURES.map((feature) => (
          <article key={feature.title} className="flex flex-col gap-2.5 tablet:gap-3">
            <div
              aria-hidden="true"
              className="grid h-50 place-items-center tablet:h-60 laptop-compact:h-90 rounded-l border border-outline-subtle bg-surface-1 text-accent-text"
            >
              <Icon name={feature.icon} size={48} />
            </div>
            <h2 className="type-display-m text-text-primary uppercase">{feature.title}</h2>
            <p className="type-body-m text-text-secondary tablet:type-body-l">{feature.text}</p>
          </article>
        ))}
      </section>
    </div>
  );
}
