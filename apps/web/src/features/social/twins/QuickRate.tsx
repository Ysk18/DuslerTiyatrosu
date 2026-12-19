import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../../api/client.ts';
import { Button, cx, PosterCard, PosterSkeleton, RatingInput } from '../../../design/index.ts';
import { endpoints, rateLimitUntil } from '../data.ts';

type Film = Schemas['RecommendedFilm'];

/**
 * W-TWINS-02.not-enough-ratings-desktop: "Rate {n} more films to find your film twins" with the
 * progress of the minimum (FR-09.2) and a grid of popular films the viewer has not watched
 * (`for-you`'s popular fallback, FR-10.4). Each poster opens its film; Rate picks it for the
 * rating bar below. Every rating asks the twins again (`onRated`).
 */
export function QuickRate({ needed, onRated }: { needed: number; onRated: () => void }) {
  const [films, setFilms] = useState<Film[] | null>(null);
  const [rated, setRated] = useState<number | null>(null);
  const [mine, setMine] = useState<Record<number, number>>({});
  const [picked, setPicked] = useState<Film | null>(null);
  const [saving, setSaving] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    api<Schemas['RecommendedFilms']>(endpoints.forYou, { signal: controller.signal })
      .then((answer) => {
        setFilms(answer.films);
        setRated(answer.ratings);
      })
      .catch(() => {
        if (!controller.signal.aborted) setFilms([]);
      });
    return () => controller.abort();
  }, []);

  // The minimum is 10 ratings today (open question 20); the rated count comes from `for-you`.
  const total = rated === null ? null : rated + needed;

  async function rate(film: Film, stars: number | null) {
    if (stars === null || saving) return;
    setSaving(true);
    setFailed(null);
    try {
      await api(endpoints.rating(film.id), { method: 'PUT', body: { stars } });
      const first = mine[film.id] === undefined;
      setMine((current) => ({ ...current, [film.id]: stars }));
      if (first) setRated((current) => (current === null ? current : current + 1));
      onRated();
    } catch (error) {
      setFailed(
        rateLimitUntil(error) !== null
          ? 'Too many ratings at once. Wait a moment, then try again.'
          : 'Couldn’t save the rating. Try again.',
      );
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="flex flex-col gap-4">
      <section
        data-testid="W-TWINS-02.not-enough-ratings"
        className="flex flex-col gap-3 rounded-l bg-surface-1 p-5 tablet:p-6"
      >
        <p className="type-mono-s text-warning-text uppercase">Find your film twin</p>
        <h2 className="type-display-l text-text-primary uppercase">
          Rate {needed} more {needed === 1 ? 'film' : 'films'} to find your film twins
        </h2>
        {total !== null && rated !== null && (
          <>
            <div
              role="progressbar"
              aria-label="Ratings"
              aria-valuemin={0}
              aria-valuemax={total}
              aria-valuenow={rated}
              className="flex gap-1"
            >
              {Array.from({ length: total }, (_, index) => (
                <span
                  key={index}
                  className={cx(
                    'h-2 flex-1 rounded-xs',
                    index < rated ? 'bg-warning-text' : 'bg-surface-3',
                  )}
                />
              ))}
            </div>
            <p className="type-mono-s text-text-secondary uppercase">
              {rated} / {total} rated
            </p>
          </>
        )}
        <p className="type-body-m text-text-secondary">
          Twins are people whose ratings look like yours. Ratings also improve your recommendations.
        </p>
      </section>
      <ul
        aria-label="Films to rate"
        aria-busy={films === null || undefined}
        className="grid grid-cols-3 gap-3 tablet:grid-cols-4 laptop:grid-cols-6"
      >
        {films === null
          ? Array.from({ length: 6 }, (_, index) => (
              <li key={index}>
                <PosterSkeleton size="grid" />
              </li>
            ))
          : films.map((film) => (
              <li key={film.id} className="flex flex-col gap-2">
                <PosterCard
                  film={{
                    id: film.id,
                    title: film.title,
                    year: film.release_year,
                    poster_path: film.poster_path,
                  }}
                  size="grid"
                  watched={mine[film.id] !== undefined}
                  myRating={mine[film.id]}
                />
                <Button
                  size="s"
                  variant={picked?.id === film.id ? 'primary' : 'secondary'}
                  icon="star"
                  testId={`W-TWINS-02.rate.${film.id}`}
                  aria-label={`Rate ${film.title}`}
                  aria-pressed={picked?.id === film.id}
                  onClick={() => setPicked(film)}
                >
                  Rate
                </Button>
              </li>
            ))}
      </ul>
      {picked && (
        <section
          data-testid="W-TWINS-02.quick-rate"
          aria-label={`Rate ${picked.title}`}
          className="sticky bottom-4 flex flex-col items-center gap-2 rounded-l bg-surface-3 p-4 shadow-3"
        >
          <p className="type-title-m text-text-primary">Rate {picked.title}</p>
          <RatingInput
            size="quick"
            label={`Your rating of ${picked.title}`}
            value={mine[picked.id] ?? null}
            disabled={saving}
            onChange={(stars) => void rate(picked, stars)}
          />
          <p className="type-body-m text-text-tertiary">
            Tap a star twice for a half · haven’t seen it?{' '}
            <button
              type="button"
              className="min-h-11 text-accent-text underline underline-offset-2"
              onClick={() => setPicked(null)}
            >
              Skip
            </button>
          </p>
          {failed && (
            <p role="alert" className="type-body-m text-danger-text">
              {failed}
            </p>
          )}
        </section>
      )}
    </div>
  );
}
