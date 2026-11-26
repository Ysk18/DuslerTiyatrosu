import type { Schemas } from '@solaris/api-types';
import { Link, useParams } from 'react-router';
import { paths, usePaged } from './data.ts';
import { EmptyState, FilmCaption, LoadMore, LoadState, Poster } from './parts.tsx';

/**
 * W-LISTS-03: a list with its films in the owner's order, numbered (FR-07.7, FR-07.8). Login is
 * optional; a removed or hidden list is "not found".
 */
export default function ListPage() {
  const { listId = '' } = useParams();
  // The list's own fields come with every page; the first page's are shown.
  const list = usePaged(
    (page) => paths.list(listId, page),
    (answer: Schemas['ListDto']) => [answer],
  );

  if (list.state.status === 'hidden') {
    return (
      <section className="flex flex-1 flex-col items-center justify-center gap-4 py-16 text-center">
        <h1 className="text-3xl font-bold">List not found</h1>
        <p className="text-neutral-400">This list does not exist, or its owner keeps it private.</p>
      </section>
    );
  }

  return (
    <LoadState loaded={list.state} hiddenText="" retry={list.retry}>
      {({ items: pages, hasMore }) => {
        const [first] = pages;
        if (!first) return null;
        const films = pages.flatMap((page) => page.films);
        return (
          <article className="space-y-6 py-8">
            <header className="space-y-1">
              <h1 className="text-3xl font-bold">{first.title}</h1>
              <p className="text-sm text-neutral-400">
                A list by{' '}
                <Link
                  to={`/u/${first.username}`}
                  className="text-neutral-200 underline underline-offset-4"
                >
                  {first.username}
                </Link>
              </p>
              {first.description && (
                <p className="max-w-2xl whitespace-pre-line text-neutral-300">
                  {first.description}
                </p>
              )}
            </header>
            {films.length === 0 ? (
              <EmptyState title="This list is empty" />
            ) : (
              <ol className="grid grid-cols-3 gap-3 sm:grid-cols-4 md:grid-cols-6">
                {films.map((film, n) => (
                  <li key={film.id}>
                    <span className="font-mono text-xs text-neutral-500">{n + 1}</span>
                    <Poster film={film} />
                    <FilmCaption film={film} />
                  </li>
                ))}
              </ol>
            )}
            {hasMore && <LoadMore onClick={list.loadMore} busy={list.loadingMore} />}
          </article>
        );
      }}
    </LoadState>
  );
}
