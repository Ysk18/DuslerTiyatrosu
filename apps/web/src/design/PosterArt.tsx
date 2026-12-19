import Icon from './Icon.tsx';

/**
 * A film poster (C-POSTER), 2:3, or its placeholder with the title. It is decoration: the film's
 * name stands next to it, or the caller names the image with `alt`. `className` gives the width
 * and the radius; `compact` leaves the title out of a small placeholder.
 */
export default function PosterArt({
  src,
  title,
  year,
  alt = '',
  compact = false,
  className = 'w-full rounded-[6px]',
}: {
  src: string | null;
  title: string;
  year?: number | null;
  alt?: string;
  compact?: boolean;
  className?: string;
}) {
  if (src) {
    return <img src={src} alt={alt} className={`aspect-[2/3] object-cover ${className}`} />;
  }
  return (
    <span
      {...(alt ? { role: 'img', 'aria-label': alt } : { 'aria-hidden': true })}
      className={`flex aspect-[2/3] flex-col items-center justify-center gap-1.5 overflow-hidden border border-outline-subtle stripes text-center ${className}`}
    >
      <Icon name="movie" className={`text-outline-strong ${compact ? 'size-5' : 'size-7'}`} />
      {!compact && (
        <>
          <span className="line-clamp-4 max-w-full px-2 font-display text-lg leading-[18px] font-extrabold [overflow-wrap:anywhere] text-primary uppercase">
            {title}
          </span>
          {year != null && (
            <span className="font-mono text-[10px] font-medium text-tertiary">{year}</span>
          )}
        </>
      )}
    </span>
  );
}
