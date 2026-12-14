import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../api/client.ts';
import { paths } from './data.ts';
import { fieldStyle } from './styles.ts';

export type FilmResult = Schemas['FilmCardDto'];

/**
 * A film search field with its results (catalog's `GET /api/films?q=`), searching once typing
 * pauses. Each result is a button named "Title · Year"; choosing one calls `onPick`. The field's
 * test id is `<id>.search`, each result's `<id>.result-<film id>`.
 */
export function FilmSearch({
  id,
  onPick,
  label = 'Film',
}: {
  id: string;
  onPick: (film: FilmResult) => void;
  label?: string;
}) {
  const [query, setQuery] = useState('');
  const [found, setFound] = useState<{ query: string; films: FilmResult[] } | null>(null);

  // An answer for an older query is dropped.
  useEffect(() => {
    const text = query.trim();
    if (!text) return;
    const controller = new AbortController();
    const timer = setTimeout(() => {
      api<Schemas['FilmCardsDto']>(paths.filmSearch(text), { signal: controller.signal })
        .then((answer) => setFound({ query: text, films: answer.films.slice(0, 8) }))
        .catch(() => {
          if (!controller.signal.aborted) setFound({ query: text, films: [] });
        });
    }, 250);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [query]);

  const results = found && found.query === query.trim() ? found.films : [];

  return (
    <div className="space-y-2">
      <label className="block space-y-1 text-sm">
        <span>{label}</span>
        <input
          type="search"
          data-testid={`${id}.search`}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search films"
          className={fieldStyle}
        />
      </label>
      {results.length > 0 && (
        <ul className="max-h-56 overflow-y-auto rounded border border-neutral-800">
          {results.map((result) => (
            <li key={result.id}>
              <button
                type="button"
                data-testid={`${id}.result-${result.id}`}
                onClick={() => onPick(result)}
                className="w-full px-3 py-2 text-left text-sm hover:bg-neutral-800"
              >
                {result.title}
                {result.release_year != null && ` · ${result.release_year}`}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
