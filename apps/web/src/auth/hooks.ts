import { useEffect, useState } from 'react';
import { useLocation, useNavigate } from 'react-router';

/** The countdown of rate limits and the resend cooldown lives with the design components. */
export { useCountdown } from '../design/hooks.ts';

/**
 * Reads `name` from the address fragment (`#token=…`, `#code=…`), then removes the whole
 * fragment from the address (`history.replaceState` through the router), so the secret is not
 * left in the address bar, the history or a bookmark. It never reached the server: browsers do
 * not send the fragment. A link pasted into the same tab changes only the fragment and loads
 * nothing anew: its value replaces the one before.
 */
export function useFragmentValue(name: string): string | null {
  const location = useLocation();
  const navigate = useNavigate();
  const found = new URLSearchParams(location.hash.slice(1)).get(name) || null;
  const [value, setValue] = useState(found);
  if (found && found !== value) setValue(found);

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
