import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../api/client.ts';

export type FilmCard = Schemas['FilmCardDto'];

// One request per film for the whole session: a timeline may tag the same film many times.
const titles = new Map<number, Promise<string | null>>();

function titleOf(film: number): Promise<string | null> {
  let title = titles.get(film);
  if (!title) {
    title = api<Schemas['FilmPageDto']>(`/api/films/${film}`)
      .then((page) => page.film.title)
      .catch(() => {
        titles.delete(film);
        return null;
      });
    titles.set(film, title);
  }
  return title;
}

/** The title of a spoiler's film, once known; `null` while loading or without a film. */
export function useFilmTitle(film: number | null | undefined): string | null {
  const [title, setTitle] = useState<{ film: number; title: string } | null>(null);
  useEffect(() => {
    if (film == null) return;
    let current = true;
    titleOf(film).then((found) => {
      if (current && found) setTitle({ film, title: found });
    });
    return () => {
      current = false;
    };
  }, [film]);
  return title && title.film === film ? title.title : null;
}

/** Films whose title matches `query`, for the spoiler tag (FR-11.11). */
export async function searchFilms(query: string): Promise<FilmCard[]> {
  const answer = await api<Schemas['FilmCardsDto']>(
    `/api/films?q=${encodeURIComponent(query.trim())}`,
  );
  return answer.films;
}
