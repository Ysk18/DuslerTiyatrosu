import type { Schemas } from '@solaris/api-types';
import { paths } from '../../../app/paths.ts';
import { ButtonLink, EmptyState, ErrorState, NotFound, Skeleton } from '../../../design/index.ts';
import {
  cinemaOf,
  totalCount,
  endpoints,
  type ListSummary,
  sameUser,
  useMe,
  usePaged,
} from '../data.ts';
import { useCinemaName } from '../hooks.ts';
import { ListCard, LoadMore, PageHead } from '../parts.tsx';
import { useShelfShell } from '../shelfShell.tsx';

const GRID =
  'grid grid-cols-1 gap-4 phone:grid-cols-2 laptop-compact:grid-cols-3 laptop:grid-cols-4';

/** W-LISTS-02 · every list of a cinema, newest first; the owner starts a new one here. */
export default function ListsPage({ username }: { username: string }) {
  const me = useMe();
  const owner = me !== null && sameUser(me.username, username);
  const name = useCinemaName(username);
  const lists = usePaged<Schemas['ListsPageDto'], ListSummary>(
    (page) => endpoints.lists(username, page),
    (page) => page.lists,
  );

  const shownName = name.status === 'ready' ? name.data : username;
  const { titled } = useShelfShell({ title: 'Lists', username });

  if (name.status === 'hidden' || lists.state.status === 'hidden') return <NotFound />;

  return (
    <div id="panel-lists" data-testid="W-LISTS-02" className="flex flex-col gap-4">
      <PageHead
        back={
          owner || titled ? undefined : { to: paths.cinema(username), label: cinemaOf(shownName) }
        }
        hideTitle={titled}
        title="Lists"
        caption={
          lists.state.status === 'ready' && lists.state.data.items.length > 0
            ? totalCount(
                lists.state.data.first.total,
                lists.state.data.items.length,
                lists.state.data.hasMore,
                'list',
              )
            : null
        }
        actions={
          owner && (
            <ButtonLink
              to={paths.newList()}
              variant="primary"
              size="s"
              icon="add"
              testId="W-LISTS-02.new-list"
            >
              New list
            </ButtonLink>
          )
        }
      />
      {lists.state.status === 'loading' && (
        <div className={GRID} aria-busy="true">
          {Array.from({ length: 4 }, (_, index) => (
            <Skeleton key={index} shape="poster" />
          ))}
        </div>
      )}
      {lists.state.status === 'failed' && (
        <ErrorState
          title="Couldn’t load the lists"
          text="Check your connection and try again."
          onRetry={lists.reload}
        />
      )}
      {lists.state.status === 'ready' && lists.state.data.items.length === 0 && (
        <EmptyState
          icon="format_list_bulleted"
          title="No lists yet"
          text={
            owner
              ? 'Group films by mood, theme or friend. A film can be in as many lists as you like.'
              : `${shownName} hasn’t made a list yet.`
          }
        />
      )}
      {lists.state.status === 'ready' && lists.state.data.items.length > 0 && (
        <>
          <div className={GRID}>
            {lists.state.data.items.map((list) => (
              <ListCard key={list.id} list={list} />
            ))}
          </div>
          {lists.state.data.hasMore && (
            <LoadMore
              loading={lists.loadingMore}
              failed={lists.moreFailed}
              onClick={lists.loadMore}
            />
          )}
        </>
      )}
    </div>
  );
}
