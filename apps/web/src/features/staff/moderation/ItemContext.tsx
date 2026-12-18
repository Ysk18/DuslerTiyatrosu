import type { Schemas } from '@solaris/api-types';
import type { ReactNode } from 'react';
import { cx, FilmLink, Icon, RatingStars, SensitiveVeil } from '../../../design/index.ts';
import type { QueueItem } from '../moderationData.ts';

type Context = Schemas['ItemContext'];
type ContextMessage = Schemas['ContextMessage'];

const ROOM_KINDS: Record<Schemas['ContextRoomKind'], string> = {
  public: 'Public room',
  private: 'Private room',
  direct: 'Private conversation',
};

const dayFormat = new Intl.DateTimeFormat('en-GB', {
  weekday: 'short',
  day: 'numeric',
  month: 'short',
});
const timeFormat = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit' });
const time = (iso: string) => timeFormat.format(new Date(iso));

/** "Thu 12 Nov · 22:14–22:19", or one time for one message. */
function span(around: ContextMessage[]): string | null {
  if (around.length === 0) return null;
  const first = around[0].sent_at;
  const last = around[around.length - 1].sent_at;
  const day = dayFormat.format(new Date(first)).replace(',', '');
  return first === last || time(first) === time(last)
    ? `${day} · ${time(first)}`
    : `${day} · ${time(first)}–${time(last)}`;
}

/** "Wed 11 Nov" from a `YYYY-MM-DD` date, read as that calendar day. */
function watchedDay(date: string): string {
  const [year, month, day] = date.split('-').map(Number);
  return dayFormat.format(new Date(year, month - 1, day)).replace(',', '');
}

/**
 * What surrounds the item in the W-MOD-01 panel (BG-STAFF-05, frames W-MOD-01.item-open and
 * W-MOD-01.1600-review): a message's room with the messages around it, the reported one marked
 * and veiled; a review's film, rating and spoiler flag. The server sends it only for open items
 * and keeps a private conversation to the reported message (decision 2).
 */
export function ItemContext({
  item,
  context,
  veil,
  footer,
}: {
  item: QueueItem;
  context: Context;
  /** Why the item's text is veiled, or `null`. */
  veil: string | null;
  footer: ReactNode;
}) {
  const header = context.review ? (
    <ReviewHeader review={context.review} />
  ) : context.room ? (
    <div className="flex flex-wrap items-start justify-between gap-2">
      <span className="inline-flex min-w-0 items-start gap-1.5 type-body-m [overflow-wrap:anywhere] text-text-secondary">
        <Icon name="forum" size={18} className="mt-0.5 shrink-0" />
        <span>
          {context.room.name ?? 'Private conversation'}
          {span(context.around) ? ` · ${span(context.around)}` : ''}
        </span>
      </span>
      <span className="type-mono-s text-text-tertiary">
        {ROOM_KINDS[context.room.kind]} · staff view
      </span>
    </div>
  ) : null;

  const reported = item.report_count > 0 ? 'Reported' : 'Flagged';
  const reviewVeil = context.review
    ? context.review.spoiler
      ? 'Spoiler, marked by the author'
      : item.report_reasons.includes('spoiler')
        ? 'Spoiler, not marked by the author'
        : veil
    : veil;

  return (
    <section
      data-testid="W-MOD-01.context"
      className="flex flex-col gap-3 rounded-m border border-outline-subtle bg-surface-0 p-4"
    >
      {header}
      {context.around.length > 0 ? (
        <ol className="flex flex-col gap-1">
          {context.around.map((message) =>
            message.target ? (
              <li
                key={message.id}
                data-testid="W-MOD-01.context-target"
                className="flex flex-col gap-1 rounded-s border-l-2 border-danger-text bg-surface-2 px-3 py-2"
              >
                <MessageHead message={message} tag={reported} tone="danger" />
                <Text veil={veil}>{message.text ?? item.text}</Text>
              </li>
            ) : (
              <li key={message.id} className="flex flex-col gap-1 px-3 py-2 opacity-80">
                <MessageHead
                  message={message}
                  tag={message.removed ? 'Removed' : null}
                  tone="neutral"
                />
                <p className="type-body-m [overflow-wrap:anywhere] text-text-primary">
                  {message.deleted ? (
                    <span className="text-text-tertiary italic">Message deleted</span>
                  ) : message.text === null || message.text === undefined ? (
                    <span className="text-text-tertiary italic">A card</span>
                  ) : (
                    message.text
                  )}
                </p>
              </li>
            ),
          )}
        </ol>
      ) : (
        <Text veil={context.review ? reviewVeil : veil}>{item.text}</Text>
      )}
      {footer}
    </section>
  );
}

function ReviewHeader({ review }: { review: Schemas['ReviewContext'] }) {
  return (
    <div className="flex flex-wrap items-start justify-between gap-2">
      <span className="inline-flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-1 type-body-m [overflow-wrap:anywhere] text-text-secondary">
        <Icon name="rate_review" size={18} className="shrink-0" />
        Review of{' '}
        <FilmLink
          id={review.film_id}
          className="text-text-primary underline-offset-4 hover:underline"
        >
          {review.film_title}
        </FilmLink>
        {review.release_year ? ` (${review.release_year})` : ''} ·{' '}
        {review.rating !== null && review.rating !== undefined ? (
          <RatingStars value={review.rating} size={14} />
        ) : (
          'Not rated'
        )}{' '}
        · {watchedDay(review.watched_on)}
      </span>
      <span className="type-mono-s text-text-tertiary">Staff view</span>
    </div>
  );
}

function MessageHead({
  message,
  tag,
  tone,
}: {
  message: ContextMessage;
  tag: string | null;
  tone: 'danger' | 'neutral';
}) {
  return (
    <p className="flex flex-wrap items-center gap-x-2 gap-y-0.5">
      <span className="type-label-l [overflow-wrap:anywhere] text-text-primary">
        {message.author_name ?? 'Deleted account'}
      </span>
      <span className="type-body-m text-text-tertiary">{time(message.sent_at)}</span>
      {tag && (
        <span
          className={cx(
            'type-mono-s',
            tone === 'danger' ? 'text-danger-text' : 'text-text-tertiary',
          )}
        >
          {tag}
        </span>
      )}
    </p>
  );
}

function Text({ veil, children }: { veil: string | null; children: ReactNode }) {
  const capital = veil?.replace(/^\w/, (c) => c.toUpperCase());
  return (
    <div className="type-body-l whitespace-pre-line [overflow-wrap:anywhere] text-text-primary">
      {capital ? <SensitiveVeil reason={capital}>{children}</SensitiveVeil> : children}
    </div>
  );
}
