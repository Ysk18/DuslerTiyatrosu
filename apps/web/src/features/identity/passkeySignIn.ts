import type { Schemas } from '@solaris/api-types';
import { useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { getSession, refreshSession, startSessionWith } from '../../api/session.ts';
import {
  autofillSupported,
  credentialToJson,
  passkeysSupported,
  toRequestOptions,
  wasCancelled,
} from './webauthn.ts';

/** Why a passkey login did not go through (W-AUTH-02.passkey-not-recognised and its kin). */
export type PasskeyProblem =
  | { kind: 'not-recognised' }
  | { kind: 'limited'; retryAfterSeconds: number }
  | { kind: 'offline' }
  | { kind: 'failed' };

type Challenge = { id: string; options: unknown; at: number };

/**
 * A challenge lives 5 minutes on the server; the page uses it for 4, then asks for a new one, so
 * a passkey chosen at the last moment still arrives in time.
 */
const REUSE_MS = 4 * 60 * 1000;

/**
 * Logging in with a passkey on W-AUTH-02 (spec §31). One challenge serves the page view: it is
 * fetched when the page opens (a `404` there means passkeys are off: `available` turns false),
 * the e-mail field's autofill request waits with it when the browser offers passkeys there
 * (`autofill`), and the button's request uses it after stopping the autofill one. A challenge
 * that was sent, or that is too old, is replaced. `signIn` answers `'cancelled'` when the user
 * closed the browser's dialog: nothing is shown then.
 */
export function usePasskeySignIn({ onLimited }: { onLimited?: (seconds: number) => void } = {}) {
  const [available, setAvailable] = useState(passkeysSupported);
  const [autofill, setAutofill] = useState(false);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<PasskeyProblem | null>(null);
  const limited = useRef(onLimited);
  const state = useRef({
    live: false,
    autofill: false,
    busy: false,
    /** Bumped to make a waiting `arm()` give up. */
    generation: 0,
    challenge: null as Challenge | null,
    request: null as AbortController | null,
    timer: undefined as ReturnType<typeof setTimeout> | undefined,
  });
  const s = state.current;

  useEffect(() => {
    limited.current = onLimited;
  }, [onLimited]);

  async function challenge(): Promise<Challenge> {
    if (s.challenge && Date.now() - s.challenge.at < REUSE_MS) return s.challenge;
    s.challenge = null;
    const answer = await api<Schemas['PasskeyChallenge']>('/api/auth/passkeys/login/start', {
      method: 'POST',
    });
    s.challenge = { id: answer.challenge_id, options: answer.options, at: Date.now() };
    return s.challenge;
  }

  function stopAutofill() {
    s.generation += 1;
    s.request?.abort();
    s.request = null;
    clearTimeout(s.timer);
  }

  async function finish(used: Challenge, credential: PublicKeyCredential) {
    if (s.challenge === used) s.challenge = null;
    // As for Log in: a startup refresh still in flight answers first.
    if (getSession().status === 'unknown') await refreshSession();
    if (getSession().status === 'authenticated') return;
    const answer = await api<Schemas['TokenResponse']>('/api/auth/passkeys/login/finish', {
      method: 'POST',
      body: { challenge_id: used.id, credential: credentialToJson(credential) },
    });
    // The page re-renders as logged in and goes on to `next`.
    startSessionWith(answer);
  }

  async function run(work: () => Promise<void>): Promise<'cancelled' | 'done'> {
    s.busy = true;
    setBusy(true);
    setProblem(null);
    try {
      await work();
      return 'done';
    } catch (error) {
      if (wasCancelled(error)) return 'cancelled';
      if (error instanceof ApiError && error.status === 404) {
        setAvailable(false);
        return 'done';
      }
      const found = passkeyProblem(error);
      setProblem(found);
      if (found?.kind === 'limited') limited.current?.(found.retryAfterSeconds);
      return 'done';
    } finally {
      s.busy = false;
      setBusy(false);
      if (s.live && getSession().status !== 'authenticated') void arm();
    }
  }

  /** Gets a challenge ready for the next login and, where offered, starts the autofill request. */
  async function arm() {
    stopAutofill();
    const generation = s.generation;
    let ready: Challenge;
    try {
      ready = await challenge();
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) setAvailable(false);
      return; // the button asks again
    }
    if (!s.live || s.busy || !s.autofill || generation !== s.generation) return;
    const request = new AbortController();
    s.request = request;
    s.timer = setTimeout(() => {
      s.challenge = null;
      void arm();
    }, REUSE_MS);
    let credential: Credential | null;
    try {
      credential = await navigator.credentials.get({
        ...toRequestOptions(ready.options),
        mediation: 'conditional',
        signal: request.signal,
      });
    } catch {
      return; // stopped, or the browser gave up on its autofill: the button still works
    }
    if (request.signal.aborted || !credential || generation !== s.generation) return;
    stopAutofill();
    await run(() => finish(ready, credential as PublicKeyCredential));
  }

  useEffect(() => {
    if (!passkeysSupported()) return;
    s.live = true;
    void autofillSupported().then((offered) => {
      if (!s.live) return;
      s.autofill = offered;
      setAutofill(offered);
      void arm();
    });
    return () => {
      s.live = false;
      stopAutofill();
    };
    // Runs once per page view; `arm` only reads the refs.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  /** The button: the browser's own passkey dialog. */
  async function signIn(): Promise<'cancelled' | 'done'> {
    if (s.busy) return 'done';
    stopAutofill();
    return run(async () => {
      const ready = await challenge();
      const credential = await navigator.credentials.get(toRequestOptions(ready.options));
      if (!credential) throw new DOMException('no passkey', 'NotAllowedError');
      await finish(ready, credential as PublicKeyCredential);
    });
  }

  return {
    available,
    autofill: available && autofill,
    busy,
    problem,
    signIn,
    clearProblem: () => setProblem(null),
  };
}

function passkeyProblem(error: unknown): PasskeyProblem | null {
  if (!(error instanceof ApiError)) return { kind: 'failed' };
  if (error.code === 'account_suspended') return null; // the suspended screen takes over
  if (error.code === 'rate_limited') {
    return { kind: 'limited', retryAfterSeconds: error.retryAfterSeconds ?? 60 };
  }
  if (error.status === 401) return { kind: 'not-recognised' };
  if (error.status === 0) return { kind: 'offline' };
  return { kind: 'failed' };
}
