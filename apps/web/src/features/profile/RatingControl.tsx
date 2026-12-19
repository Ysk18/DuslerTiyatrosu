import { useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { failureText, paths } from './data.ts';
import { buttonStyles } from './styles.ts';

/** 0.5 to 5 in half-star steps (FR-08.2). */
const STEPS = Array.from({ length: 10 }, (_, n) => (n + 1) / 2);

const starsText = (stars: number) => (stars === 1 ? '1 star' : `${stars} stars`);

/**
 * The viewer's current rating on the film page (W-FILM-01, FR-08.2, FR-08.4): five stars in half
 * steps, saved at once. They are radio buttons, so the arrow keys change them; the changes are
 * sent one after the other and only the last one counts. A failed change goes back to the saved
 * rating and says so.
 */
export function RatingControl({
  filmId,
  rating,
  onSaved,
}: {
  filmId: number;
  rating: number | null;
  onSaved: (rating: number | null) => void;
}) {
  const [shown, setShown] = useState(rating);
  const [error, setError] = useState<string | null>(null);
  const saved = useRef(rating);
  const wanted = useRef(rating);
  const sending = useRef(false);

  // The page read the rating again (after a log).
  useEffect(() => {
    if (sending.current) return;
    saved.current = rating;
    wanted.current = rating;
    setShown(rating);
  }, [rating]);

  async function change(next: number | null) {
    wanted.current = next;
    setShown(next);
    setError(null);
    if (sending.current) return;
    sending.current = true;
    const before = saved.current;
    try {
      while (saved.current !== wanted.current) {
        const stars = wanted.current;
        await (stars === null
          ? api(paths.rating(filmId), { method: 'DELETE' })
          : api(paths.rating(filmId), { method: 'PUT', body: { stars } }));
        saved.current = stars;
      }
    } catch (failure) {
      wanted.current = saved.current;
      setShown(saved.current);
      setError(failureText(failure, "Couldn't save your rating. Try again."));
    } finally {
      sending.current = false;
    }
    if (saved.current !== before) onSaved(saved.current);
  }

  return (
    <fieldset
      aria-label="Your rating"
      data-testid="W-FILM-01.rating"
      className="flex flex-wrap items-center gap-2"
    >
      <span className="relative inline-flex rounded text-3xl pointer-coarse:text-5xl leading-none focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-rose-400">
        <span aria-hidden="true" className="text-outline-strong">
          ★★★★★
        </span>
        <span
          aria-hidden="true"
          className="absolute inset-y-0 left-0 overflow-hidden whitespace-nowrap text-accent-text"
          style={{ width: `${((shown ?? 0) / 5) * 100}%` }}
        >
          ★★★★★
        </span>
        <span className="absolute inset-0 flex">
          {STEPS.map((stars) => (
            <input
              key={stars}
              type="radio"
              name={`rating-${filmId}`}
              aria-label={starsText(stars)}
              title={starsText(stars)}
              data-testid={`W-FILM-01.rating.stars-${String(stars).replace('.', '-')}`}
              checked={shown === stars}
              onChange={() => void change(stars)}
              className="h-full w-[10%] cursor-pointer opacity-0"
            />
          ))}
        </span>
      </span>
      {shown !== null && (
        <button
          type="button"
          data-testid="W-FILM-01.rating.clear"
          onClick={() => void change(null)}
          className={buttonStyles.quiet}
        >
          Remove rating
        </button>
      )}
      {error && (
        <p role="alert" className="basis-full text-sm text-red-400">
          {error}
        </p>
      )}
    </fieldset>
  );
}
