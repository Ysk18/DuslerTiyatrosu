import type { RouteObject } from 'react-router';
import CreateFilmEventPage from './CreateFilmEventPage.tsx';
import CreateMovieNightPage from './CreateMovieNightPage.tsx';
import FilmEventPage from './FilmEventPage.tsx';
import MovieNightPage from './MovieNightPage.tsx';
import RoomPlansPage from './RoomPlansPage.tsx';

/** The Movie Night and Film Event pages (T-13, T-14), owned by @itu-itis23-ciftcia22. */
export const screeningsRoutes: RouteObject[] = [
  { path: 'movie-nights/:nightId', element: <MovieNightPage /> },
  { path: 'film-events/:eventId', element: <FilmEventPage /> },
  { path: 'rooms/:roomId/plans', element: <RoomPlansPage /> },
  { path: 'rooms/:roomId/movie-nights/new', element: <CreateMovieNightPage /> },
  { path: 'rooms/:roomId/film-events/new', element: <CreateFilmEventPage /> },
];
