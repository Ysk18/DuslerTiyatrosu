import { type InputHTMLAttributes, type ReactNode, useId, useState } from 'react';
import { fieldStyle } from './styles.ts';

/**
 * The auth pages' frame (W-AUTH-02 to W-AUTH-05): a poster wall beside the form on wide
 * screens, the form alone on phones. `testId` is the page's design ID.
 */
export function AuthFrame({
  testId,
  eyebrow,
  title,
  intro,
  children,
}: {
  testId: string;
  eyebrow: string;
  title: string;
  intro?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section data-testid={testId} className="grid flex-1 gap-8 py-8 lg:grid-cols-2 lg:py-12">
      <PosterWall />
      <div className="mx-auto flex w-full max-w-[400px] flex-col justify-center gap-4">
        <header className="flex flex-col gap-1.5">
          <p className="font-mono text-xs tracking-widest text-rose-300">{eyebrow}</p>
          <h1 className="text-4xl font-extrabold uppercase">{title}</h1>
          {intro && <p className="text-neutral-300">{intro}</p>}
        </header>
        {children}
      </div>
    </section>
  );
}

/** Decorative posters under projector light; hidden from screen readers and on phones. */
export function PosterWall({ className = 'hidden lg:flex' }: { className?: string }) {
  return (
    <div
      aria-hidden="true"
      className={`${className} relative min-h-[420px] flex-col justify-end overflow-hidden rounded-2xl bg-neutral-900 p-8`}
    >
      <div className="absolute inset-0 grid -rotate-6 scale-125 grid-cols-5 gap-3 opacity-60">
        {Array.from({ length: 25 }, (_, index) => (
          <div
            key={index}
            className={`aspect-[2/3] rounded-md bg-gradient-to-br ${POSTER_TONES[index % POSTER_TONES.length]}`}
          />
        ))}
      </div>
      <div className="absolute inset-0 bg-gradient-to-t from-neutral-950 via-neutral-950/60 to-transparent" />
      <div className="relative flex flex-col gap-2">
        <span className="text-3xl font-black tracking-[0.2em]">SOLARIS</span>
        <span className="max-w-xs text-neutral-300">
          Your own small cinema. Log films, find your film twin, watch together.
        </span>
      </div>
    </div>
  );
}

const POSTER_TONES = [
  'from-rose-800 to-neutral-900',
  'from-amber-700 to-neutral-900',
  'from-teal-800 to-neutral-900',
  'from-indigo-800 to-neutral-900',
  'from-orange-800 to-neutral-900',
  'from-emerald-800 to-neutral-900',
  'from-fuchsia-900 to-neutral-900',
];

type FieldProps = Omit<InputHTMLAttributes<HTMLInputElement>, 'id'> & {
  /** `data-testid` of the input; the error is `<testId>-error`. */
  testId: string;
  label: string;
  error?: string | null;
  help?: ReactNode;
  /** Shown before the value, outside it (`@` for usernames). */
  prefix?: string;
  trailing?: ReactNode;
};

/**
 * A labelled text field (C-TEXT-FIELD). The error is announced and tied to the field
 * (`aria-invalid`, `aria-describedby`), as is the help text.
 */
export function Field({ testId, label, error, help, prefix, trailing, ...input }: FieldProps) {
  const id = useId();
  const errorId = `${id}-error`;
  const helpId = `${id}-help`;
  const describedBy = [error ? errorId : null, help ? helpId : null].filter(Boolean).join(' ');
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={id} className="text-sm font-semibold text-neutral-200">
        {label}
      </label>
      <div className="relative flex items-center">
        {prefix && (
          <span aria-hidden="true" className="pointer-events-none absolute left-3 text-neutral-400">
            {prefix}
          </span>
        )}
        <input
          id={id}
          data-testid={testId}
          aria-invalid={error ? true : undefined}
          aria-describedby={describedBy || undefined}
          className={`${fieldStyle} ${prefix ? 'pl-8' : ''} ${trailing ? 'pr-12' : ''}`}
          {...input}
        />
        {trailing && <div className="absolute right-1">{trailing}</div>}
      </div>
      {error && (
        <p
          id={errorId}
          data-testid={`${testId}-error`}
          role="alert"
          className="text-sm text-orange-300"
        >
          {error}
        </p>
      )}
      {help && (
        <p id={helpId} className="text-xs text-neutral-400">
          {help}
        </p>
      )}
    </div>
  );
}

/** A password field with "Show password" / "Hide password". */
export function PasswordField(props: Omit<FieldProps, 'type' | 'trailing'>) {
  const [shown, setShown] = useState(false);
  return (
    <Field
      {...props}
      type={shown ? 'text' : 'password'}
      trailing={
        <button
          type="button"
          data-testid={`${props.testId}-toggle`}
          aria-label={shown ? 'Hide password' : 'Show password'}
          aria-pressed={shown}
          onClick={() => setShown((value) => !value)}
          className="h-10 rounded-lg px-2 text-xs font-semibold text-neutral-300 hover:bg-neutral-800 focus-visible:outline-2 focus-visible:outline-rose-400"
        >
          {shown ? 'Hide' : 'Show'}
        </button>
      }
    />
  );
}

const TONES = {
  info: 'border-neutral-700 bg-neutral-900 text-neutral-200',
  warn: 'border-amber-800 bg-amber-950/60 text-amber-200',
  danger: 'border-orange-900 bg-orange-950/60 text-orange-200',
  ok: 'border-emerald-900 bg-emerald-950/60 text-emerald-200',
};

/** A message above a form: a problem (`alert`) or news such as a logout elsewhere (`status`). */
export function Banner({
  testId,
  tone,
  title,
  children,
  action,
}: {
  testId: string;
  tone: keyof typeof TONES;
  title: string;
  children?: ReactNode;
  action?: ReactNode;
}) {
  return (
    <div
      data-testid={testId}
      role={tone === 'info' ? 'status' : 'alert'}
      className={`flex flex-col gap-1 rounded-xl border px-4 py-3 ${TONES[tone]}`}
    >
      <p className="font-semibold">{title}</p>
      {children && <p className="text-sm">{children}</p>}
      {action && <div className="mt-1">{action}</div>}
    </div>
  );
}

/**
 * A page opened from an e-mail link (W-AUTH-07, W-AUTH-08): one centred card, phone first.
 */
export function LinkCard({ testId, children }: { testId: string; children: ReactNode }) {
  return (
    <section
      data-testid={testId}
      className="flex flex-1 flex-col items-center justify-center px-2 py-12"
    >
      <div className="flex w-full max-w-[420px] flex-col gap-4">
        <span className="text-xl font-black tracking-[0.2em] text-neutral-300">SOLARIS</span>
        {children}
      </div>
    </section>
  );
}

/** The "ticket" that says how long a link works (W-AUTH-04). Decorative: the text says it too. */
export function Ticket({ kind, valid, amount, unit }: Record<string, string>) {
  return (
    <div aria-hidden="true" className="flex rounded-2xl bg-neutral-900">
      <div className="flex flex-1 flex-col gap-1 p-4">
        <span className="font-mono text-xs tracking-widest text-rose-300">{kind}</span>
        <span className="text-sm text-neutral-300">{valid}</span>
      </div>
      <div className="flex flex-col items-center justify-center border-l-2 border-dashed border-neutral-700 px-5">
        <span className="text-3xl font-black">{amount}</span>
        <span className="font-mono text-[10px] tracking-widest text-neutral-400">{unit}</span>
      </div>
    </div>
  );
}
