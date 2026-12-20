import { type IconName, iconPaths } from './iconPaths.ts';

/** An icon of the design (Material Symbols Rounded), hidden from screen readers: name the control. */
export default function Icon({
  name,
  className = 'size-6',
}: {
  name: IconName;
  /** Size and colour: `size-5 text-accent-text`. The icon takes the text colour. */
  className?: string;
}) {
  return (
    <svg
      aria-hidden="true"
      viewBox="0 -960 960 960"
      fill="currentColor"
      className={`shrink-0 ${className}`}
    >
      <path d={iconPaths[name]} />
    </svg>
  );
}
