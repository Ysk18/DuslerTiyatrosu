import type { Schemas } from '@solaris/api-types';
import { useEffect, useState } from 'react';
import { useParams } from 'react-router';
import { api } from '../../api/client.ts';
import { useSession } from '../../api/session.ts';
import TwinCard from './TwinCard.tsx';
import TwinDetailPanel from './TwinDetailPanel.tsx';

type TwinList = Schemas['TwinList'];
type State = { status: 'loading' } | { status: 'ready'; list: TwinList } | { status: 'failed' };

/** The twin list of the signed-in user, loaded once per visit. */
function useTwinList(enabled: boolean): State {
  const [state, setState] = useState<State>({ status: 'loading' });
  useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    api<TwinList>('/api/matches/twins', { signal: controller.signal })
      .then((list) => setState({ status: 'ready', list }))
      .catch(() => {
        if (!controller.signal.aborted) setState({ status: 'failed' });
      });
    return () => controller.abort();
  }, [enabled]);
  return state;
}

function TwinsTab({ list, selected }: { list: TwinList; selected: string | undefined }) {
  if (list.twins.length === 0) {
    return <p className="text-neutral-300">No film twins yet.</p>;
  }
  return (
    <div className="grid gap-6 lg:grid-cols-[1fr_380px]">
      <ul aria-label="Your film twins" className="grid gap-4 sm:grid-cols-2">
        {list.twins.map((twin) => (
          <TwinCard key={twin.user.id} twin={twin} selected={twin.user.id === selected} />
        ))}
      </ul>
      {selected && <TwinDetailPanel key={selected} userId={selected} />}
    </div>
  );
}

/**
 * "Find your film twin" (W-TWINS-02, FR-09.2): the people with the closest film taste, best
 * match first. `/twins/{id}` opens a twin's detail next to the list.
 */
export default function TwinsPage() {
  const session = useSession();
  const { userId } = useParams();
  const state = useTwinList(session.status === 'authenticated');

  return (
    <div className="flex flex-col gap-6 py-6">
      <header className="flex flex-col gap-1">
        <h1 className="text-3xl font-bold">Find your film twin</h1>
        <p className="text-neutral-400">Your closest matches by taste.</p>
      </header>
      {session.status === 'anonymous' && <p>Log in to find your film twins.</p>}
      {session.status === 'authenticated' && state.status === 'loading' && (
        <p className="text-neutral-400">Loading…</p>
      )}
      {session.status === 'authenticated' && state.status === 'failed' && (
        <p role="alert">Something went wrong. Please try again in a moment.</p>
      )}
      {session.status === 'authenticated' && state.status === 'ready' && (
        <TwinsTab list={state.list} selected={userId} />
      )}
    </div>
  );
}
