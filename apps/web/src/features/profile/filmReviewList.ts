import type { Schemas } from '@solaris/api-types';
import { paths, usePaged } from './data.ts';

type ReviewsPage = Schemas['FilmReviewsDto'];

export type FilmReviewList = ReturnType<typeof useFilmReviews>;

/**
 * Reads the film's average and its reviews, newest first, 30 at a time (FR-08.7). One answer feeds
 * `SolarisRating` and `FilmReviews`. A new `version` reads them again.
 */
export function useFilmReviews(filmId: number, version: number) {
  return usePaged(
    (page) => paths.filmReviews(filmId, page),
    (answer: ReviewsPage) => answer.reviews,
    version,
  );
}
