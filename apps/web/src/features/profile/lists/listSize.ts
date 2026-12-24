import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { api } from '../../../api/client.ts';
import { endpoints } from '../data.ts';

/** Lists are read 30 at a time; past this many pages the size stays unknown. */
const MAX_PAGES = 20;

/**
 * How many films the list `listId` of `username` holds, or `null` while not known. The list's
 * own answer has no total (`ListDto`), so it is read from its card among the owner's lists; only
 * asked with `wanted`, when the loaded films are not all of them (WPR-027).
 */
export function useListSize(
  username: string | null,
  listId: string,
  wanted: boolean,
): number | null {
  const [found, setFound] = useState<{ listId: string; size: number } | null>(null);

  useEffect(() => {
    if (!wanted || !username) return;
    const controller = new AbortController();
    async function look(owner: string) {
      for (let page = 1; page <= MAX_PAGES; page += 1) {
        const answer = await api<Schemas['ListsPageDto']>(endpoints.lists(owner, page), {
          signal: controller.signal,
        });
        const card = answer.lists.find((list) => list.id === listId);
        if (card) setFound({ listId, size: card.film_count });
        if (card || !answer.has_more) return;
      }
    }
    look(username).catch(() => {
      // Without it the caption counts the loaded films, "30+ films".
    });
    return () => controller.abort();
  }, [username, listId, wanted]);

  return found?.listId === listId ? found.size : null;
}
