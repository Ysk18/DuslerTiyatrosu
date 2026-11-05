import type { Schemas } from '@solaris/api-types';
import { motion } from 'motion/react';
import { useEffect, useState } from 'react';

type HealthResponse = Schemas['HealthResponse'];

type State = { kind: 'loading' } | { kind: 'ok'; health: HealthResponse } | { kind: 'error' };

export default function App() {
  const [state, setState] = useState<State>({ kind: 'loading' });

  useEffect(() => {
    fetch('/api/health')
      .then((response) => response.json() as Promise<HealthResponse>)
      .then((health) => setState({ kind: 'ok', health }))
      .catch(() => setState({ kind: 'error' }));
  }, []);

  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-6 bg-neutral-950 text-neutral-100">
      <motion.h1
        className="text-5xl font-bold tracking-tight"
        initial={{ opacity: 0, y: -12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6 }}
      >
        Solaris
      </motion.h1>
      <p className="text-neutral-400">
        API: {state.kind === 'loading' && 'checking...'}
        {state.kind === 'error' && <span className="text-red-400">unreachable</span>}
        {state.kind === 'ok' && (
          <span className={state.health.status === 'ok' ? 'text-emerald-400' : 'text-amber-400'}>
            {state.health.status} (database: {state.health.database})
          </span>
        )}
      </p>
    </main>
  );
}
