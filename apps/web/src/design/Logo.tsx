/** The solar disc of the brand: the logo of the web shell (W-SYSTEM-05) and the app icon. */
export function Disc({ className = 'size-8' }: { className?: string }) {
  return (
    <svg aria-hidden="true" viewBox="0 0 32 32" className={`shrink-0 ${className}`}>
      <circle cx="16" cy="16" r="16" className="fill-accent-fill" />
      <circle cx="12.5" cy="12.5" r="6.5" className="fill-[#FFE7D2]" />
      <path d="M1.5 23h29l-1.2 2H2.7z" className="fill-surface-0" />
    </svg>
  );
}

/** The wordmark in the display font; the caller names the link around it. */
export function Wordmark({ className = 'text-2xl tracking-widest' }: { className?: string }) {
  return <span className={`font-display font-black uppercase ${className}`}>Solaris</span>;
}
