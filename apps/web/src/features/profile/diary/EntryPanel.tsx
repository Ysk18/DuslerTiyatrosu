import type { Schemas } from '@solaris/api-types';
import { type ReactNode, useEffect, useRef } from 'react';
import {
  Button,
  cx,
  Dialog,
  FilmLink,
  Icon,
  PersonLink,
  RatingStars,
  SpoilerVeil,
  useMediaQuery,
} from '../../../design/index.ts';
import {
  type DiaryEntry,
  endpoints,
  ratingText,
  sameUser,
  useResource,
  watchDay,
} from '../data.ts';
import { Thumb } from '../parts.tsx';

const ID = 'W-DIARY-03.entry-panel';

/**
 * W-DIARY-03 · one diary entry opened from a link (`?entry=`, BG-PROF-15): the film, the watch
 * date, the rating of this log, Rewatch and the review; the owner also sees their current rating
 * and gets Edit and Delete. The entry is read on its own (`GET /api/diary/{id}`), so a link to an
 * old entry needs no scan of the diary. An entry the API does not answer (deleted or
 * hidden) opens nothing: the diary stays as it is. From 1024 px it is a panel at the side of the
 * diary (W-DIARY-03.entry-in-a-side-panel), which stays usable; under that a dialog or sheet.
 */
export function EntryPanel({
  entryId,
  username,
  owner,
  onClose,
  onEdit,
  onDelete,
}: {
  entryId: string;
  /** The diary's owner: an entry of another cinema is not shown here. */
  username: string;
  owner: boolean;
  onClose: () => void;
  onEdit: (entry: DiaryEntry) => void;
  onDelete: (entry: DiaryEntry) => void;
}) {
  const beside = useMediaQuery('(min-width: 1024px)');
  const [loaded] = useResource<Schemas['DiaryEntryViewDto']>(endpoints.entry(entryId));
  const view = loaded.status === 'ready' ? loaded.data : null;
  const film = view?.entry.film;
  const [state] = useResource<Schemas['FilmStateDto']>(
    owner && film ? endpoints.filmState(film.id) : null,
  );
  if (!view || !film || !sameUser(view.username, username)) return null;
  const { entry } = view;
  const current = state.status === 'ready' ? (state.data.rating ?? null) : null;

  const ordinal =
    entry.rewatch && state.status === 'ready' && state.data.last_entry_id === entry.id
      ? timesWatched(state.data.viewings)
      : null;
  const eyebrow = 'Diary entry';

  const content = (
    <>
      <div className="flex shrink-0 items-start gap-3.5">
        <Thumb film={film} className="w-24" />
        <div className="flex min-w-0 flex-col gap-1.5">
          <h2 className="type-display-m text-text-primary uppercase [overflow-wrap:anywhere]">
            {film.title}
          </h2>
          <p className="type-mono-s text-text-secondary uppercase">
            {film.release_year}
            {film.directors.map((director, index) => (
              <span key={director.id}>
                {index > 0 || film.release_year ? ' · ' : ''}
                <PersonLink id={director.id} className="hover:underline">
                  {director.name}
                </PersonLink>
              </span>
            ))}
          </p>
          <FilmLink
            id={film.id}
            className="inline-flex min-h-11 items-center gap-1 self-start type-label-l text-accent-text underline underline-offset-4"
          >
            Film page
            <Icon name="chevron_right" size={18} />
          </FilmLink>
        </div>
      </div>
      <dl className="flex shrink-0 flex-col rounded-m bg-surface-0">
        <Fact label="Watched">{watchDay(entry.watched_on)}</Fact>
        <Fact label="Rating in this log">
          {entry.rating != null ? (
            <Rated value={entry.rating} />
          ) : (
            <span className="type-mono-s text-text-tertiary">No rating</span>
          )}
        </Fact>
        {owner && current !== null && (
          <Fact label="Your current rating for this film" quiet>
            <Rated value={current} quiet />
          </Fact>
        )}
        <Fact label="Rewatch">
          {entry.rewatch ? ['Yes', ordinal].filter(Boolean).join(' · ') : 'No'}
        </Fact>
      </dl>
      {entry.review && (
        <section aria-labelledby="entry-review" className="flex flex-col gap-2">
          <h3 id="entry-review" className="flex items-center gap-2 type-display-s uppercase">
            {owner ? 'Your review' : 'Review'}
            {entry.review.spoiler && owner && (
              <span className="inline-flex items-center gap-1 rounded-xs bg-spoiler-veil px-1.5 py-0.5 type-mono-s text-spoiler-text">
                <Icon name="visibility_off" size={14} />
                Spoiler
              </span>
            )}
          </h3>
          {entry.review.spoiler && !owner ? (
            <SpoilerVeil film={film.title} testId={`${ID}.show-spoiler`}>
              <ReviewText text={entry.review.text} />
            </SpoilerVeil>
          ) : (
            <ReviewText text={entry.review.text} />
          )}
          {entry.review.spoiler && owner && (
            <p className="type-body-m text-text-tertiary">
              Others see this review blurred until they tap it.
            </p>
          )}
        </section>
      )}
    </>
  );

  if (beside) {
    return (
      <SidePanel
        eyebrow={eyebrow}
        onClose={onClose}
        tools={
          owner && (
            <>
              <Button
                variant="ghost"
                icon="edit"
                label="Edit entry"
                testId={`${ID}.edit`}
                onClick={() => onEdit(entry)}
              />
              <Button
                variant="ghost"
                icon="delete"
                label="Delete entry"
                testId={`${ID}.delete`}
                className="text-danger-text"
                onClick={() => onDelete(entry)}
              />
            </>
          )
        }
      >
        {content}
      </SidePanel>
    );
  }
  return (
    <Dialog
      title={film.title}
      eyebrow={eyebrow}
      hideTitle
      size="l"
      testId={ID}
      onClose={onClose}
      actions={
        owner ? (
          <>
            <Button
              variant="secondary"
              icon="delete"
              testId={`${ID}.delete`}
              onClick={() => onDelete(entry)}
            >
              Delete entry
            </Button>
            <Button
              variant="primary"
              icon="edit"
              testId={`${ID}.edit`}
              onClick={() => onEdit(entry)}
            >
              Edit entry
            </Button>
          </>
        ) : undefined
      }
    >
      {content}
    </Dialog>
  );
}

/** "2nd time" for two viewings; nothing for a first or an unknown count. */
function timesWatched(viewings: number): string | null {
  if (viewings < 2) return null;
  const tens = viewings % 100;
  const suffix = tens > 10 && tens < 14 ? 'th' : (['th', 'st', 'nd', 'rd'][viewings % 10] ?? 'th');
  return `${viewings}${suffix} time`;
}

/**
 * The panel at the right edge under the top bar. Not a modal: the diary beside it stays usable,
 * and another row's entry replaces this one. It takes the focus as it opens; Escape closes it
 * unless a dialog over it answers first.
 */
function SidePanel({
  eyebrow,
  tools,
  onClose,
  children,
}: {
  eyebrow: string;
  tools: ReactNode;
  onClose: () => void;
  children: ReactNode;
}) {
  const panel = useRef<HTMLElement>(null);
  const close = useRef(onClose);
  useEffect(() => {
    close.current = onClose;
  });
  useEffect(() => {
    // Not from a dialog that is still open over the panel (an entry just saved).
    if (!document.querySelector('[aria-modal="true"]')) panel.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.defaultPrevented) return;
      if (!document.querySelector('[aria-modal="true"]')) close.current();
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);
  return (
    <aside
      ref={panel}
      tabIndex={-1}
      aria-label={eyebrow}
      data-testid={ID}
      className="fixed top-16 right-0 bottom-0 z-20 flex w-100 flex-col gap-4 overflow-y-auto border-l border-surface-3 bg-surface-1 px-5 py-4 shadow-4 outline-none"
    >
      <div className="flex shrink-0 items-center gap-1">
        <span className="flex-1 type-mono-s text-text-tertiary uppercase">{eyebrow}</span>
        {tools}
        <Button
          variant="ghost"
          icon="close"
          label="Close panel"
          testId={`${ID}.close`}
          onClick={onClose}
        />
      </div>
      {children}
    </aside>
  );
}

function Fact({ label, quiet, children }: { label: string; quiet?: boolean; children: ReactNode }) {
  return (
    <div className="flex min-h-12 items-center justify-between gap-4 border-b border-surface-1 px-3.5 py-2 last:border-b-0">
      <dt className={cx('type-body-m', quiet ? 'text-text-tertiary' : 'text-text-secondary')}>
        {label}
      </dt>
      <dd className="type-label-l text-text-primary">{children}</dd>
    </div>
  );
}

/** "★★★★½ 4.5". */
function Rated({ value, quiet = false }: { value: number; quiet?: boolean }) {
  return (
    <span
      className={cx(
        'flex items-center gap-1.5 type-mono-s',
        quiet ? 'text-text-secondary' : 'text-accent-text',
      )}
    >
      <RatingStars value={value} size={14} />
      <span aria-hidden="true">{ratingText(value)}</span>
    </span>
  );
}

function ReviewText({ text }: { text: string }) {
  return (
    <p className="type-body-l whitespace-pre-line text-text-primary [overflow-wrap:anywhere]">
      {text}
    </p>
  );
}
