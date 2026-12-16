import { useState, type ReactNode } from 'react';
import Icon from '../../design/Icon.tsx';
import { AddToListDialog } from './AddToListDialog.tsx';
import { useMe, useToast, type FilmCard } from './data.ts';
import { Toast } from './parts.tsx';

/**
 * A poster of the profile area (C-POSTER-CARD) with its quick action Add to list
 * (W-LISTS-01.add-to-list-from-a-poster, frame F10): on hover or keyboard focus a scrim over the
 * poster shows a 44 px round button, as the poster hover of W-SEARCH-02. It opens W-LISTS-01 for
 * the film. Only for a signed-in user; the button stays outside the poster's link. `children` is
 * the poster link, its poster at the top.
 */
export function ListablePoster({ film, children }: { film: FilmCard; children: ReactNode }) {
  const me = useMe();
  const [open, setOpen] = useState(false);
  const [toast, showToast] = useToast();
  if (!me) return <>{children}</>;
  return (
    <div className="group relative">
      {children}
      <div className="pointer-events-none absolute inset-x-0 top-0 flex aspect-[2/3] items-end justify-center rounded-md bg-linear-to-b from-transparent from-35% to-surface-0/90 pb-1.5 opacity-0 transition-opacity duration-150 group-focus-within:opacity-100 group-hover:opacity-100 motion-reduce:transition-none">
        <button
          type="button"
          data-testid="W-LISTS-01.from-poster"
          aria-label={`Add ${film.title} to a list`}
          title="Add to list"
          onClick={() => setOpen(true)}
          className="pointer-events-none grid size-11 place-items-center rounded-full bg-surface-3/90 text-primary group-focus-within:pointer-events-auto group-hover:pointer-events-auto hover:bg-surface-3 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent-text"
        >
          <Icon name="playlist_add" className="size-[22px]" />
        </button>
      </div>
      {open && (
        <AddToListDialog
          film={film}
          username={me.username}
          onClose={() => setOpen(false)}
          showToast={showToast}
        />
      )}
      <Toast toast={toast} />
    </div>
  );
}
