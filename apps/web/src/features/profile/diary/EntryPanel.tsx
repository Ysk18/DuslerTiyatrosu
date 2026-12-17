import type { Schemas } from '@solaris/api-types';
import type { ReactNode } from 'react';
import {
  Button,
  Dialog,
  FilmLink,
  Icon,
  PersonLink,
  RatingStars,
  SpoilerVeil,
} from '../../../design/index.ts';
import { type DiaryEntry, endpoints, sameUser, useResource, watchDay } from '../data.ts';
import { Thumb } from '../parts.tsx';

const ID = 'W-DIARY-03.entry-panel';

/**
 * W-DIARY-03 · one diary entry opened from a link (`?entry=`, BG-PROF-15): the film, the watch
 * date, the rating of this log, Rewatch and the review; the owner also sees their current rating
 * and gets Edit and Delete. The entry is read on its own (`GET /api/diary/{id}`), so a link to an
 * old entry needs no scan of the diary. An entry the API does not answer (deleted, hidden, or
 * the route not built yet) opens nothing: the diary stays as it is.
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
  const [loaded] = useResource<Schemas['DiaryEntryViewDto']>(endpoints.entry(entryId));
  const view = loaded.status === 'ready' ? loaded.data : null;
  const film = view?.entry.film;
  const [state] = useResource<Schemas['FilmStateDto']>(
    owner && film ? endpoints.filmState(film.id) : null,
  );
  if (!view || !film || !sameUser(view.username, username)) return null;
  const { entry } = view;
  const current = state.status === 'ready' ? (state.data.rating ?? null) : null;

  return (
    <Dialog
      title={film.title}
      eyebrow="Diary entry"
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
      <div className="flex items-start gap-4">
        <Thumb film={film} className="w-24" />
        <div className="flex min-w-0 flex-col gap-2">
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
      <dl className="flex flex-col rounded-l bg-surface-2">
        <Fact label="Watched">{watchDay(entry.watched_on)}</Fact>
        <Fact label="Rating in this log">
          {entry.rating != null ? (
            <RatingStars value={entry.rating} size={14} />
          ) : (
            <span className="type-mono-s text-text-tertiary">No rating</span>
          )}
        </Fact>
        {owner && current !== null && (
          <Fact label="Your current rating for this film" quiet>
            <RatingStars value={current} size={14} />
          </Fact>
        )}
        <Fact label="Rewatch">{entry.rewatch ? 'Yes' : 'No'}</Fact>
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
    </Dialog>
  );
}

function Fact({ label, quiet, children }: { label: string; quiet?: boolean; children: ReactNode }) {
  return (
    <div className="flex min-h-12 items-center justify-between gap-4 border-b border-outline-subtle px-4 py-2 last:border-b-0">
      <dt className={quiet ? 'type-body-m text-text-secondary' : 'type-body-l text-text-primary'}>
        {label}
      </dt>
      <dd className="type-title-m text-text-primary">{children}</dd>
    </div>
  );
}

function ReviewText({ text }: { text: string }) {
  return (
    <p className="type-body-l whitespace-pre-line text-text-primary [overflow-wrap:anywhere]">
      {text}
    </p>
  );
}
