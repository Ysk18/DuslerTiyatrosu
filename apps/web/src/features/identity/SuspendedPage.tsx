import { useNavigate } from 'react-router';
import { logOut } from '../../api/session.ts';
import { leaveForHome } from './leave.ts';
import { buttonStyles } from './styles.ts';

/**
 * W-AUTH-09 · Account suspended. A full page without the app shell; it replaces the app in
 * every tab while the account is suspended. The API does not say until when or why (the
 * `account_suspended` error has no details), so the page shows neither.
 */
export default function SuspendedPage() {
  const navigate = useNavigate();

  async function leave() {
    await leaveForHome(navigate);
    await logOut();
  }

  return (
    <main
      data-testid="W-AUTH-09"
      className="flex min-h-screen items-center justify-center bg-neutral-950 p-6 text-neutral-100"
    >
      <div className="flex max-w-md flex-col items-center gap-4 text-center">
        <span aria-hidden="true" className="text-5xl text-orange-300">
          ⊘
        </span>
        <p className="font-mono text-xs tracking-widest text-orange-300">ACCOUNT SUSPENDED</p>
        <h1 className="text-4xl font-extrabold uppercase">Your account is suspended</h1>
        <p className="text-neutral-300">While your account is suspended, you can't use Solaris.</p>
        <button
          type="button"
          data-testid="W-AUTH-09.log-out"
          onClick={() => void leave()}
          className={`${buttonStyles.secondary} w-full`}
        >
          Log out
        </button>
      </div>
    </main>
  );
}
