import { useRef, useState } from 'react';
import { useCurrentUser } from '../../../api/session.ts';
import LogFilmDialog from '../../profile/diary/LogFilmDialog.tsx';
import ReviewEditor, { type ReviewTarget } from '../../profile/diary/ReviewEditor.tsx';
import AddToListDialog from '../../profile/lists/AddToListDialog.tsx';
import type { DiaryDialogProps, DiaryFilm } from './diaryPort.tsx';

const card = (film: DiaryFilm) => ({
  id: film.id,
  title: film.title,
  release_year: film.year ?? null,
  poster_path: film.poster_path ?? null,
  directors: [],
  turkish_date: false,
});

/**
 * W-DIARY-01, the profile area's log dialog, with the film already chosen. "Add a review" saves
 * the log, then the review editor (W-DIARY-02) opens for the new entry; when it closes, saved
 * or not, the log is saved, so the film page reads its state again (`onSaved`).
 */
export function Log({ film, onClose, onSaved }: DiaryDialogProps) {
  const me = useCurrentUser();
  const [review, setReview] = useState<ReviewTarget | null>(null);
  const logged = useRef(false);
  const reviewing = useRef(false);
  if (!me) return null;
  if (review) return <ReviewEditor target={review} onClose={onSaved} onSaved={onSaved} />;
  return (
    <LogFilmDialog
      username={me.username}
      initialFilm={card(film)}
      onClose={() => {
        if (reviewing.current) return;
        if (logged.current) onSaved();
        else onClose();
      }}
      onLogged={() => {
        logged.current = true;
      }}
      onReview={(entry) => {
        reviewing.current = true;
        setReview({
          entryId: entry.id,
          film: entry.film,
          watched_on: entry.watched_on,
          rating: entry.rating,
          review: null,
        });
      }}
    />
  );
}

/** W-LISTS-01, the profile area's add-to-list dialog. Each tick saves at once. */
export function AddToList({ film, onClose }: DiaryDialogProps) {
  const me = useCurrentUser();
  if (!me) return null;
  return <AddToListDialog film={card(film)} username={me.username} onClose={onClose} />;
}
