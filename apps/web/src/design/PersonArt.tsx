import Icon from './Icon.tsx';
import { initials } from './initials.ts';

/**
 * The photo of a film person, or its placeholder with their initials. It is decoration unless
 * `alt` names it. `className` gives the size and the radius.
 */
export default function PersonArt({
  src,
  name,
  alt = '',
  className,
  iconClass = 'size-6',
  textClass = 'text-lg',
}: {
  src: string | null;
  name: string;
  alt?: string;
  className: string;
  iconClass?: string;
  textClass?: string;
}) {
  if (src) return <img src={src} alt={alt} className={`object-cover ${className}`} />;
  return (
    <span
      aria-hidden="true"
      className={`flex flex-col items-center justify-center gap-1 overflow-hidden border border-outline-subtle stripes ${className}`}
    >
      <Icon name="person" className={`text-outline-strong ${iconClass}`} />
      <span className={`font-display leading-none font-extrabold text-secondary ${textClass}`}>
        {initials(name)}
      </span>
    </span>
  );
}
