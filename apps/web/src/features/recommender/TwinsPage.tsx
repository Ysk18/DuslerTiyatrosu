import type { Schemas } from '@solaris/api-types';
import { useSyncExternalStore } from 'react';
import { useNavigate, useParams, useSearchParams } from 'react-router';
import { useSession } from '../../api/session.ts';
import Dialog from './Dialog.tsx';
import MatchesTab from './MatchesTab.tsx';
import RelationButton from './RelationButton.tsx';
import RequestsTab from './RequestsTab.tsx';
import TwinCard from './TwinCard.tsx';
import TwinDetailPanel from './TwinDetailPanel.tsx';
import { useApiData } from './useApiData.ts';

type TwinList = Schemas['TwinList'];

/** Where the twin detail fits beside the list (design C1: below 1280 it is a sheet). */
const WIDE = '(min-width: 1280px)';

function wideQuery(): MediaQueryList | null {
  return typeof globalThis.matchMedia === 'function' ? globalThis.matchMedia(WIDE) : null;
}

/** Whether the window is at least 1280 px wide; without `matchMedia` it counts as wide. */
function useWide(): boolean {
  return useSyncExternalStore(
    (onChange) => {
      const query = wideQuery();
      query?.addEventListener('change', onChange);
      return () => query?.removeEventListener('change', onChange);
    },
    () => wideQuery()?.matches ?? true,
  );
}
type Tab = 'twins' | 'requests' | 'matches';

function TwinsTab({
  list,
  selected,
  onChange,
}: {
  list: TwinList;
  selected: string | undefined;
  onChange: () => void;
}) {
  const wide = useWide();
  const navigate = useNavigate();
  if (list.status === 'too_few_ratings') {
    // W-TWINS-02.not-enough-ratings-desktop. Rating from here needs profile's rating route.
    const films = list.ratings_needed === 1 ? 'film' : 'films';
    return (
      <p
        data-testid="W-TWINS-02.not-enough-ratings"
        className="rounded-lg bg-neutral-900 p-6 text-lg"
      >
        Rate {list.ratings_needed} more {films} to find your film twins
      </p>
    );
  }
  if (list.status === 'unavailable') {
    return (
      <p className="text-neutral-300">
        Film twins are being worked out. Check back in a little while.
      </p>
    );
  }
  if (list.twins.length === 0) {
    return (
      <div className="flex flex-col gap-1 rounded-lg bg-neutral-900 p-6">
        <p className="text-lg font-semibold">No film twins yet</p>
        <p className="text-neutral-400">
          Keep rating films; new twins show up as the community grows.
        </p>
      </div>
    );
  }
  // The detail is fetched once; the list is reloaded after every action, so its entry carries
  // the current relation.
  const detailAction = (detail: Schemas['TwinDetail']) => (
    <RelationButton
      user={detail.user}
      relation={
        list.twins.find((twin) => twin.user.id === detail.user.id)?.relation ?? detail.relation
      }
      onChange={onChange}
    />
  );
  return (
    <div className="grid gap-6 xl:grid-cols-[1fr_380px]">
      <ul aria-label="Your film twins" className="grid gap-4 sm:grid-cols-2">
        {list.twins.map((twin) => (
          <TwinCard
            key={twin.user.id}
            twin={twin}
            selected={twin.user.id === selected}
            action={
              <RelationButton user={twin.user} relation={twin.relation} onChange={onChange} />
            }
          />
        ))}
      </ul>
      {selected && !wide && (
        // W-TWINS-02.detail-phone-web: over the list, so selecting a twin shows at once.
        <Dialog title="Twin detail" sheet onClose={() => void navigate('/twins')}>
          <button
            type="button"
            onClick={() => void navigate('/twins')}
            className="self-end rounded px-3 py-1 text-sm font-semibold text-neutral-300 hover:text-neutral-100"
          >
            Close
          </button>
          <TwinDetailPanel key={selected} userId={selected} inSheet action={detailAction} />
        </Dialog>
      )}
      {selected && wide && (
        <TwinDetailPanel key={selected} userId={selected} action={detailAction} />
      )}
    </div>
  );
}

function Tabs({
  current,
  waiting,
  onSelect,
}: {
  current: Tab;
  waiting: number;
  onSelect: (tab: Tab) => void;
}) {
  const tabs: { tab: Tab; label: string; name: string }[] = [
    { tab: 'twins', label: 'Twins', name: 'Twins' },
    {
      tab: 'requests',
      label: 'Requests',
      name: waiting > 0 ? `Requests, ${waiting} waiting` : 'Requests',
    },
    { tab: 'matches', label: 'Matches', name: 'Matches' },
  ];
  return (
    <div role="tablist" aria-label="Film twins" className="flex gap-1 border-b border-neutral-800">
      {tabs.map(({ tab, label, name }) => (
        <button
          key={tab}
          type="button"
          role="tab"
          data-testid={`W-TWINS-02.tab.${tab}`}
          aria-selected={tab === current}
          aria-label={name}
          onClick={() => onSelect(tab)}
          className={`-mb-px flex items-center gap-2 border-b-2 px-4 py-2 font-semibold ${
            tab === current
              ? 'border-rose-600 text-neutral-100'
              : 'border-transparent text-neutral-400 hover:text-neutral-200'
          }`}
        >
          {label}
          {tab === 'requests' && waiting > 0 && (
            <span className="rounded-full bg-rose-700 px-2 text-xs text-white">{waiting}</span>
          )}
        </button>
      ))}
    </div>
  );
}

/**
 * "Find your film twin" (W-TWINS-02, FR-09.2–FR-09.4): the people with the closest film taste,
 * the match requests and the matches, as tabs (`?tab=requests`, `?tab=matches`). `/twins/{id}`
 * opens a twin's detail next to the list.
 */
export default function TwinsPage() {
  const session = useSession();
  const signedIn = session.status === 'authenticated';
  const { userId } = useParams();
  const [search, setSearch] = useSearchParams();
  const asked = search.get('tab');
  const tab: Tab = asked === 'requests' || asked === 'matches' ? asked : 'twins';

  const [twins, reloadTwins] = useApiData<TwinList>('/api/matches/twins', signedIn);
  const [requests, reloadRequests] = useApiData<Schemas['MatchRequests']>(
    '/api/matches/requests',
    signedIn,
  );
  const changed = () => {
    reloadTwins();
    reloadRequests();
  };
  const waiting = requests.status === 'ready' ? requests.data.received.length : 0;

  const select = (next: Tab) => setSearch(next === 'twins' ? {} : { tab: next });

  return (
    <div data-testid="W-TWINS-02" className="flex flex-col gap-6 py-6">
      <header className="flex flex-col gap-1">
        <h1 className="text-3xl font-bold">Find your film twin</h1>
        <p className="text-neutral-400">Your closest matches by taste.</p>
      </header>
      {session.status === 'anonymous' && <p>Log in to find your film twins.</p>}
      {signedIn && (
        <>
          <Tabs current={tab} waiting={waiting} onSelect={select} />
          <div role="tabpanel" aria-label={tab}>
            {tab === 'twins' && twins.status === 'loading' && (
              <p className="text-neutral-400">Loading…</p>
            )}
            {tab === 'twins' && twins.status === 'failed' && (
              <p role="alert">Something went wrong. Please try again in a moment.</p>
            )}
            {tab === 'twins' && twins.status === 'ready' && (
              <TwinsTab list={twins.data} selected={userId} onChange={changed} />
            )}
            {tab === 'requests' && requests.status === 'loading' && (
              <p className="text-neutral-400">Loading…</p>
            )}
            {tab === 'requests' && requests.status === 'failed' && (
              <p role="alert">Something went wrong. Please try again in a moment.</p>
            )}
            {tab === 'requests' && requests.status === 'ready' && (
              <RequestsTab requests={requests.data} onChange={changed} />
            )}
            {tab === 'matches' && <MatchesTab />}
          </div>
        </>
      )}
    </div>
  );
}
