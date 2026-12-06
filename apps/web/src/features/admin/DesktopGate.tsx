import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { useScreenClass } from './gate.ts';

/**
 * W-SYSTEM-04: the admin panel is desktop only. Phones and tablets get "Use a computer", a
 * window under 1024 px gets "Make the window wider"; both are calm pages with no admin data,
 * and nothing is requested from the admin API.
 */
export default function DesktopGate({ children }: { children: ReactNode }) {
  const screen = useScreenClass();
  if (screen === 'desktop') return children;
  const phone = screen === 'phone-or-tablet';
  return (
    <section
      data-testid={
        phone ? 'W-SYSTEM-04.admin-on-phone-or-tablet' : 'W-SYSTEM-04.admin-window-too-narrow'
      }
      className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center"
    >
      <span aria-hidden="true" className="text-4xl text-neutral-400">
        {phone ? '🖥' : '↔'}
      </span>
      <h1 className="text-3xl font-bold">{phone ? 'Use a computer' : 'Make the window wider'}</h1>
      <p className="max-w-md text-neutral-300">
        {phone
          ? 'The admin panel opens on a computer. Open solaris.app/admin on a laptop or desktop browser.'
          : 'Make the window wider to use the admin panel. It needs at least 1024 px.'}
      </p>
      {phone && (
        <Link
          to="/"
          className="rounded-xl border border-neutral-700 px-4 py-2 font-semibold hover:bg-neutral-800"
        >
          Back to Solaris
        </Link>
      )}
    </section>
  );
}
