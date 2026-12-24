import { useEffect } from 'react';
import { getSession, onSessionChange } from '../api/session.ts';

/**
 * The Solaris mark of `index.html`, shown while the app starts. It never holds a page back: on
 * `/`, which has nothing to show until the session is known, it stays that long; on every other
 * page it goes as soon as the page is drawn. Its style (`index.css`) shows the mark only after a
 * moment, so a quick start has no flash, and hides it by itself should this code never run.
 */
function hideWhenReady() {
  const splash = document.getElementById('splash');
  if (!splash || splash.dataset.leaving !== undefined) return;
  const ready = () => {
    const session = getSession();
    // While the start waits to try again, the page says so ("Reconnecting…").
    return (
      window.location.pathname !== '/' ||
      session.status !== 'unknown' ||
      session.retrying !== undefined
    );
  };
  const hide = () => {
    splash.dataset.leaving = '';
    // The style sheet fades it out; the timer also ends it where nothing is animated.
    setTimeout(() => splash.remove(), 400);
  };
  if (ready()) {
    hide();
    return;
  }
  const stop = onSessionChange(() => {
    if (!ready()) return;
    stop();
    hide();
  });
  return stop;
}

/** Beside the router in `main.tsx`: its effect runs once the first page is drawn. */
export function Splash() {
  useEffect(hideWhenReady, []);
  return null;
}
