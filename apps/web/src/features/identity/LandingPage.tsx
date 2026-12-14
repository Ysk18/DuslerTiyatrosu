import { useCallback, useEffect, useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router';
import Toast from './Toast.tsx';
import { PosterWall } from './parts.tsx';
import { buttonStyles, linkStyle } from './styles.ts';

/** The three features, with the screenshot placeholders the design names (shell C1, C2). */
const FEATURES = [
  {
    title: 'Your cinema',
    text: 'Four favorites in the lobby, your watchlist, shelves that fill themselves from your diary.',
    shot: 'APP SCREENSHOT · CINEMA PROFILE',
  },
  {
    title: 'Film twins',
    text: 'Get matched with people whose taste is close to yours, and see what they loved that you have not seen yet.',
    shot: 'APP SCREENSHOT · FILM TWINS',
  },
  {
    title: 'Rooms and Movie Nights',
    text: 'Chat in rooms, vote on a film, count down together, and plan real screenings with a ticket card.',
    shot: 'APP SCREENSHOT · MOVIE NIGHT RESULT',
  },
];

/**
 * W-AUTH-01 · Landing: what logged-out visitors see at the root address (Home is for logged-in
 * users). Desktop and phone share one responsive page. The store badges are pictures only: the
 * app is not in the stores.
 */
export default function LandingPage() {
  const location = useLocation();
  const [deleted, setDeleted] = useState(
    (location.state as { accountDeleted?: unknown } | null)?.accountDeleted === true,
  );
  const hideDeleted = useCallback(() => setDeleted(false), []);
  const navigate = useNavigate();

  // Said once: clear the state, so a reload or Back does not say it again.
  useEffect(() => {
    if (deleted) void navigate('.', { replace: true, state: null });
  }, [deleted, navigate]);

  return (
    <section data-testid="W-AUTH-01" className="flex flex-1 flex-col gap-12 py-8">
      {deleted && (
        <Toast testId="W-AUTH-01.toast" message="Your account was deleted." onDone={hideDeleted} />
      )}
      <div className="relative grid items-center gap-8 lg:grid-cols-2">
        <div className="flex flex-col gap-5">
          <p className="font-mono text-xs tracking-widest text-rose-300">A SOCIAL FILM PLATFORM</p>
          <h1 className="text-5xl leading-none font-extrabold uppercase sm:text-6xl">
            Every profile is a small cinema
          </h1>
          <p className="max-w-xl text-lg text-neutral-300">
            Log the films you see, find the people who love the same ones, and plan nights together,
            online or at a real screening.
          </p>
          <div className="flex flex-wrap items-center gap-4">
            <Link
              to="/register"
              data-testid="W-AUTH-01.create-account"
              className={buttonStyles.primary}
            >
              Create account
            </Link>
            <Link to="/login" data-testid="W-AUTH-01.log-in" className={linkStyle}>
              Log in
            </Link>
          </div>
          <div className="flex flex-wrap gap-3" aria-label="Coming to the app stores">
            {['App Store', 'Google Play'].map((store) => (
              <span
                key={store}
                className="rounded-lg border border-neutral-700 px-3 py-2 text-sm text-neutral-300"
              >
                {store}
              </span>
            ))}
          </div>
        </div>
        <PosterWall className="flex" />
      </div>

      <div className="grid gap-8 md:grid-cols-3">
        {FEATURES.map((feature) => (
          <article key={feature.title} className="flex flex-col gap-3">
            <div
              aria-hidden="true"
              className="grid aspect-[4/3] place-items-center rounded-2xl border border-dashed border-neutral-700 p-4 text-center font-mono text-xs tracking-widest text-neutral-500"
            >
              <span>{feature.shot}</span>
            </div>
            <h2 className="text-2xl font-extrabold uppercase">{feature.title}</h2>
            <p className="text-neutral-300">{feature.text}</p>
          </article>
        ))}
      </div>

      <footer className="border-t border-neutral-800 pt-6 text-sm text-neutral-400">
        © 2026 Solaris · This product uses the TMDB API but is not endorsed or certified by TMDB.
      </footer>
    </section>
  );
}
