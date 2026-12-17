import type { ReactNode } from 'react';
import { useSession } from '../api/session.ts';
import SuspendedScreen from '../features/identity/SuspendedScreen.tsx';

/**
 * Replaces the whole app, header included, with W-AUTH-09 (identity's `SuspendedScreen`) while
 * the account is suspended (any request or refresh answered `403 account_suspended`).
 */
export default function SuspendedGate({ children }: { children: ReactNode }) {
  const session = useSession();
  return session.status === 'suspended' ? <SuspendedScreen /> : children;
}
