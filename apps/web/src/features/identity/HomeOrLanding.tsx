import type { ReactNode } from 'react';
import { useSession } from '../../api/session.ts';
import LandingPage from './LandingPage.tsx';

/**
 * The root address: Home (`home`, W-HOME-01) for a logged-in user, the landing page (W-AUTH-01)
 * for everyone else. "Nothing on Home is shown to guests" (design #56).
 */
export default function HomeOrLanding({ home }: { home: ReactNode }) {
  const session = useSession();
  if (session.status === 'unknown') return null;
  return session.status === 'authenticated' ? home : <LandingPage />;
}
