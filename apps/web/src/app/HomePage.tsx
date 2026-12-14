import type { Schemas } from '@solaris/api-types';
import { motion } from 'motion/react';
import { useEffect, useState } from 'react';
import BecauseYouLikedShelf from '../features/recommender/BecauseYouLikedShelf.tsx';
import ForYouShelf from '../features/recommender/ForYouShelf.tsx';
import TicketCards from '../features/screenings/TicketCards.tsx';

type HealthResponse = Schemas['HealthResponse'];

type State = { kind: 'loading' } | { kind: 'ok'; health: HealthResponse } | { kind: 'error' };

/**
 * The lobby of Solaris. For now it shows whether the API and its database are reachable, the
 * signed-in user's tickets for upcoming Film Events, and their For you and "People who liked X
 * also liked" shelves (W-HOME-01).
 */
export default function HomePage() {
  const [state, setState] = useState<State>({ kind: 'loading' });

  useEffect(() => {
    fetch('/api/health')
      .then((response) => response.json() as Promise<HealthResponse>)
      .then((health) => setState({ kind: 'ok', health }))
      .catch(() => setState({ kind: 'error' }));
  }, []);

  return (
    <section
      data-testid="W-HOME-01"
      className="flex flex-1 flex-col items-center justify-center gap-6 py-16"
    >
      <motion.h1
        className="text-5xl font-bold tracking-tight"
        initial={{ opacity: 0, y: -12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6 }}
      >
        Solaris
      </motion.h1>
      <p data-testid="W-HOME-01.api-status" className="text-neutral-400">
        API: {state.kind === 'loading' && 'checking...'}
        {state.kind === 'error' && <span className="text-red-400">unreachable</span>}
        {state.kind === 'ok' && (
          <span className={state.health.status === 'ok' ? 'text-emerald-400' : 'text-amber-400'}>
            {state.health.status} (database: {state.health.database})
          </span>
        )}
      </p>
      <TicketCards />
      <ForYouShelf />
      <BecauseYouLikedShelf />
    </section>
  );
}
