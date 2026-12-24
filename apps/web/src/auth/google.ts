/**
 * Google Identity Services (GIS), the script Google provides for "Sign in with Google" on the web
 * (identity auth spec §27). It gives the page an ID token, which the API checks
 * (`POST /api/auth/google`, `/api/auth/google/link`, account deletion). No client secret is ever
 * used: the client id is public (`VITE_GOOGLE_CLIENT_ID`, from `apps/web/env.public.json`).
 */

const SCRIPT = 'https://accounts.google.com/gsi/client';

export type GoogleButtonText = 'signin_with' | 'signup_with' | 'continue_with';

/** The part of `google.accounts.id` the web uses. */
export interface GoogleId {
  initialize(config: {
    client_id: string;
    callback: (response: { credential: string }) => void;
    ux_mode?: 'popup' | 'redirect';
    auto_select?: boolean;
    context?: 'signin' | 'signup' | 'use';
    itp_support?: boolean;
  }): void;
  renderButton(
    parent: HTMLElement,
    options: {
      type?: 'standard' | 'icon';
      theme?: 'outline' | 'filled_blue' | 'filled_black';
      size?: 'large' | 'medium' | 'small';
      text?: GoogleButtonText;
      shape?: 'rectangular' | 'pill' | 'circle' | 'square';
      logo_alignment?: 'left' | 'center';
      width?: number;
      /** The button's language (BCP 47); without it Google uses the browser's. */
      locale?: string;
    },
  ): void;
}

declare global {
  interface ImportMetaEnv {
    /** The Google web client id (public). Empty or missing: Google sign-in is off. */
    readonly VITE_GOOGLE_CLIENT_ID?: string;
  }
  interface Window {
    google?: { accounts?: { id?: GoogleId } };
  }
}

/** The web client id, or `null` when Google sign-in is not configured (then nothing is shown). */
export function googleClientId(): string | null {
  const id = import.meta.env.VITE_GOOGLE_CLIENT_ID?.trim();
  return id ? id : null;
}

let loading: Promise<GoogleId> | null = null;

/** `google.accounts.id`, loading the GIS script once. Rejects when the script cannot load. */
export function loadGoogle(): Promise<GoogleId> {
  const ready = window.google?.accounts?.id;
  if (ready) return Promise.resolve(ready);
  loading ??= new Promise<GoogleId>((resolve, reject) => {
    const script = document.createElement('script');
    script.src = SCRIPT;
    script.async = true;
    script.addEventListener('load', () => {
      const id = window.google?.accounts?.id;
      if (id) resolve(id);
      else reject(new Error('Google Identity Services did not start'));
    });
    script.addEventListener('error', () => reject(new Error('Google Identity Services blocked')));
    document.head.append(script);
  }).then(
    (id) => {
      // From now on `window.google` is the cache.
      loading = null;
      return id;
    },
    (error: unknown) => {
      // A later page may try again (the network or a blocker may have changed).
      loading = null;
      document.head.querySelector(`script[src="${SCRIPT}"]`)?.remove();
      throw error;
    },
  );
  return loading;
}

/** The handler of the button mounted last: GIS has one callback per page. */
let current: ((credential: string) => void) | null = null;
const initialized = new WeakMap<GoogleId, string>();

/** Initialises GIS once per client id; the callback goes to the latest button. */
export function prepareGoogle(
  id: GoogleId,
  clientId: string,
  handler: (credential: string) => void,
) {
  current = handler;
  if (initialized.get(id) === clientId) return;
  id.initialize({
    client_id: clientId,
    callback: ({ credential }) => current?.(credential),
    ux_mode: 'popup',
    auto_select: false,
    itp_support: true,
  });
  initialized.set(id, clientId);
}

/** Forgets `handler` if it is still the latest (its button went away). */
export function releaseGoogle(handler: (credential: string) => void) {
  if (current === handler) current = null;
}
