import { useEffect, useState } from 'react';
import { useLocation, useNavigate } from 'react-router';

/**
 * A countdown in whole seconds (rate limits, the resend cooldown): `remaining` is 0 when there
 * is nothing to wait for; `start(seconds)` starts or restarts it.
 */
export function useCountdown(initialSeconds = 0): [remaining: number, start: (s: number) => void] {
  const [until, setUntil] = useState(() =>
    initialSeconds > 0 ? Date.now() + initialSeconds * 1000 : 0,
  );
  const [now, setNow] = useState(() => Date.now());

  // One interval per countdown, so it keeps ticking whatever renders in between.
  useEffect(() => {
    if (until <= Date.now()) return;
    const timer = setInterval(() => {
      const at = Date.now();
      setNow(at);
      if (at >= until) clearInterval(timer);
    }, 250);
    return () => clearInterval(timer);
  }, [until]);

  const start = (seconds: number) => {
    const at = Date.now();
    setNow(at);
    setUntil(at + seconds * 1000);
  };
  return [Math.max(0, Math.ceil((until - now) / 1000)), start];
}

/**
 * Reads `name` from the address fragment (`#token=…`, `#code=…`) once, then removes the whole
 * fragment from the address (`history.replaceState` through the router), so the secret is not
 * left in the address bar, the history or a bookmark. It never reached the server: browsers do
 * not send the fragment.
 */
export function useFragmentValue(name: string): string | null {
  const location = useLocation();
  const navigate = useNavigate();
  const [value] = useState(() => new URLSearchParams(location.hash.slice(1)).get(name) || null);

  useEffect(() => {
    if (location.hash) {
      navigate(
        { pathname: location.pathname, search: location.search },
        { replace: true, state: location.state },
      );
    }
  }, [location.hash, location.pathname, location.search, location.state, navigate]);

  return value;
}
