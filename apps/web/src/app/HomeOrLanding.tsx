import type { ReactNode } from 'react';
import { useSession } from '../api/session.ts';

/**
 * `/`: Home (W-HOME-01, discovery) for a signed-in user, the landing page (W-AUTH-01, identity)
 * for guests. Nothing while the session is still unknown (the refresh after a reload).
 */
export default function HomeOrLanding({ home, landing }: { home: ReactNode; landing: ReactNode }) {
  const session = useSession();
  if (session.status === 'unknown') {
    return (
      <p role="status" className="sr-only">
        Loading…
      </p>
    );
  }
  return session.status === 'authenticated' ? home : landing;
}
