import { type ReactNode, useLayoutEffect, useRef, useState } from 'react';
import { Button } from './Button.tsx';
import { cx } from './cx.ts';
import { RatingStars } from './RatingInput.tsx';
import { SpoilerVeil } from './SpoilerVeil.tsx';
import { type ChipUser, UserChip } from './UserChip.tsx';

/**
 * C-REVIEW-CARD: a review in lists. Long text is clamped with Read more; a spoiler is veiled
 * (absent from the page until shown); my own review offers Edit and Delete, others' a ⋯ menu
 * (`menu`: the safety menu with Report and Block).
 */
export function ReviewCard({
  author,
  rating,
  text,
  spoilerFilm,
  time,
  mine = false,
  onEdit,
  onDelete,
  menu,
  film,
  testId,
}: {
  author: ChipUser;
  rating?: number | null;
  text: string;
  /** The film's title when the review is marked as a spoiler. */
  spoilerFilm?: string | null;
  /** When it was written, already worded ("2 days ago"), with its machine time. */
  time?: { label: string; iso: string };
  mine?: boolean;
  onEdit?: () => void;
  onDelete?: () => void;
  menu?: ReactNode;
  /** The film the review is about, when the list mixes films (a diary, a profile). */
  film?: ReactNode;
  testId?: string;
}) {
  const body = useRef<HTMLParagraphElement>(null);
  const [expanded, setExpanded] = useState(false);
  const [long, setLong] = useState(false);
  useLayoutEffect(() => {
    const element = body.current;
    if (element) setLong(element.scrollHeight > element.clientHeight + 1);
  }, [text]);

  const paragraph = (
    <div className="flex flex-col items-start gap-1">
      <p
        ref={body}
        className={cx(
          'type-body-l whitespace-pre-line text-text-primary [overflow-wrap:anywhere]',
          !expanded && 'line-clamp-5',
        )}
      >
        {text}
      </p>
      {(long || expanded) && (
        <button
          type="button"
          aria-expanded={expanded}
          onClick={() => setExpanded((now) => !now)}
          className="min-h-11 type-label-l text-accent-text hover:underline"
        >
          {expanded ? 'Show less' : 'Read more'}
        </button>
      )}
    </div>
  );

  return (
    <article
      data-testid={testId}
      className="flex flex-col gap-3 rounded-l border border-outline-subtle bg-surface-1 p-4"
    >
      <header className="flex items-start gap-3">
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <UserChip user={author} size="s" />
          <div className="flex flex-wrap items-center gap-2 pl-11">
            {rating ? <RatingStars value={rating} size={14} /> : null}
            {time && (
              <time dateTime={time.iso} className="type-body-m text-text-tertiary">
                {time.label}
              </time>
            )}
          </div>
        </div>
        {mine ? (
          <span className="flex gap-1">
            {onEdit && (
              <Button variant="ghost" size="s" icon="edit" label="Edit review" onClick={onEdit} />
            )}
            {onDelete && (
              <Button
                variant="ghost"
                size="s"
                icon="delete"
                label="Delete review"
                onClick={onDelete}
              />
            )}
          </span>
        ) : (
          menu
        )}
      </header>
      {film}
      {spoilerFilm ? <SpoilerVeil film={spoilerFilm}>{paragraph}</SpoilerVeil> : paragraph}
    </article>
  );
}
