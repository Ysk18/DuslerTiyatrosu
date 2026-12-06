import type { Schemas } from '@solaris/api-types';
import { vi } from 'vitest';

type Me = Schemas['Me'];

/** The signed-in user of the identity tests: Ada, a verified user with a password. */
export function user(overrides: Partial<Me> = {}): Me {
  return {
    id: '0190e6c0-0000-7000-8000-00000000000a',
    email: 'ada@solaris.test',
    username: 'ada',
    role: 'user',
    country: 'TR',
    created_at: '2026-11-01T00:00:00Z',
    google_linked: false,
    has_password: true,
    passkey_count: 0,
    ...overrides,
  };
}

/** What `POST /api/auth/login`, `refresh` and `web-handoff/redeem` answer on the web. */
export function tokenResponse(token: string, me: Me = user()): Schemas['TokenResponse'] {
  return { access_token: token, token_type: 'Bearer', expires_in: 900, user: me };
}

type Handler = (init: RequestInit) => Response | Promise<Response>;

export const json =
  (body: unknown, status = 200, headers?: HeadersInit): Handler =>
  () =>
    Response.json(body, { status, headers });
export const empty =
  (status: number): Handler =>
  () =>
    new Response(null, { status });
export const failure = (
  status: number,
  code: string,
  message = code,
  headers?: HeadersInit,
): Handler => json({ error: { code, message } }, status, headers);

/**
 * A fake API: `fetch` answers from `routes` (keys `"METHOD /path"`), anything else `404`. A
 * route given as an array answers its items in turn, then repeats the last one.
 */
export function fakeApi(routes: Record<string, Handler | Handler[]>) {
  const calls: { key: string; init: RequestInit }[] = [];
  const served = new Map<string, number>();
  const fetch = vi.fn(async (input: RequestInfo | URL, init: RequestInit = {}) => {
    const key = `${init.method ?? 'GET'} ${String(input)}`;
    calls.push({ key, init });
    const route = routes[key];
    if (!route) {
      return Response.json({ error: { code: 'not_found', message: key } }, { status: 404 });
    }
    const handlers = Array.isArray(route) ? route : [route];
    const index = served.get(key) ?? 0;
    served.set(key, index + 1);
    return handlers[Math.min(index, handlers.length - 1)](init);
  });
  vi.stubGlobal('fetch', fetch);
  return {
    count: (key: string) => calls.filter((call) => call.key === key).length,
    /** The JSON bodies sent to `key`, in order. */
    bodies: (key: string) =>
      calls.filter((call) => call.key === key).map((call) => JSON.parse(String(call.init.body))),
    calls: (key: string) => calls.filter((call) => call.key === key),
  };
}

/**
 * A fake `BroadcastChannel`: a message posted on one instance reaches every other instance with
 * the same name, as between browser tabs.
 */
export class FakeChannel {
  static all: FakeChannel[] = [];
  onmessage: ((event: MessageEvent) => void) | null = null;
  readonly name: string;
  constructor(name: string) {
    this.name = name;
    FakeChannel.all.push(this);
  }
  postMessage(data: unknown) {
    for (const other of FakeChannel.all) {
      if (other !== this && other.name === this.name) {
        other.onmessage?.(new MessageEvent('message', { data }));
      }
    }
  }
  close() {}
}

/** The Google client id of the web tests (`VITE_GOOGLE_CLIENT_ID`). */
export const TEST_GOOGLE_CLIENT_ID = 'test-web.apps.googleusercontent.com';

const GIS_TEXTS: Record<string, string> = {
  signin_with: 'Sign in with Google',
  signup_with: 'Sign up with Google',
  continue_with: 'Continue with Google',
};

/**
 * A fake Google Identity Services (`window.google.accounts.id`) with the client id configured:
 * the button it renders hands `credential` (an ID token) to the page when clicked. Change
 * `credential` to give the next click another token.
 */
export function fakeGoogle(credential = 'google-id-token') {
  let callback: ((response: { credential: string }) => void) | undefined;
  const id = {
    initialize: vi.fn((config: { callback: (response: { credential: string }) => void }) => {
      callback = config.callback;
    }),
    renderButton: vi.fn((parent: HTMLElement, options: { text?: string }) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = GIS_TEXTS[options.text ?? 'signin_with'];
      button.addEventListener('click', () => callback?.({ credential: fake.credential }));
      parent.replaceChildren(button);
    }),
    cancel: vi.fn(),
    disableAutoSelect: vi.fn(),
  };
  const fake = { id, credential };
  vi.stubGlobal('google', { accounts: { id } });
  vi.stubEnv('VITE_GOOGLE_CLIENT_ID', TEST_GOOGLE_CLIENT_ID);
  return fake;
}

/** The bytes `[1, 2, 3]` and their base64url form, as WebAuthn JSON carries binary values. */
export const BYTES = new Uint8Array([1, 2, 3]);
export const BYTES_B64 = 'AQID';

/** What `POST /api/auth/passkeys/{register,login}/start` answers: a challenge id and WebAuthn options. */
export function passkeyChallenge(id = 'c1') {
  return {
    challenge_id: id,
    options: {
      publicKey: {
        challenge: BYTES_B64,
        rpId: 'localhost',
        rp: { id: 'localhost', name: 'Solaris' },
        user: { id: 'BAUG', name: 'ada@solaris.test', displayName: '@ada' },
        excludeCredentials: [{ type: 'public-key', id: 'BwgJ' }],
        allowCredentials: [],
        userVerification: 'required',
      },
      mediation: 'conditional',
    },
  };
}

/** The JSON the page sends for the fake browser's new passkey. */
export const registrationJson = {
  id: 'cred-1',
  rawId: 'CgsM',
  type: 'public-key',
  response: { attestationObject: 'DQ4P', clientDataJSON: 'EBES' },
  extensions: {},
};

/** The JSON the page sends for the fake browser's passkey login. */
export const assertionJson = {
  id: 'cred-1',
  rawId: 'CgsM',
  type: 'public-key',
  response: {
    authenticatorData: 'ExQV',
    clientDataJSON: 'FhcY',
    signature: 'GRob',
    userHandle: 'HB0e',
  },
  extensions: {},
};

const buffer = (...bytes: number[]) => new Uint8Array(bytes).buffer;

function domError(name: string) {
  return new DOMException(name, name);
}

/**
 * A fake browser with WebAuthn (`window.PublicKeyCredential`, `navigator.credentials`).
 * `create` and `get` answer with fixed credentials (`registrationJson`, `assertionJson` once
 * encoded); `cancelNext()` makes the next one fail as when the user closes the browser's
 * dialog. With `conditional`, the browser offers passkeys in the e-mail field's autofill: the
 * page's conditional request waits until `chooseSuggestion()` (or until the page aborts it).
 * With `holdCreate`, `create` waits until `confirm()`, as while the user looks at the browser's
 * dialog.
 */
export function fakeWebAuthn({
  conditional = false,
  holdCreate = false,
  userAgent = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36',
}: { conditional?: boolean; holdCreate?: boolean; userAgent?: string } = {}) {
  let cancel = false;
  let choose: (() => void) | undefined;
  let confirm: (() => void) | undefined;
  const nextResult = <T>(value: T) => {
    if (cancel) {
      cancel = false;
      return Promise.reject(domError('NotAllowedError'));
    }
    return Promise.resolve(value);
  };
  const attestation = {
    id: 'cred-1',
    rawId: buffer(10, 11, 12),
    type: 'public-key',
    response: { attestationObject: buffer(13, 14, 15), clientDataJSON: buffer(16, 17, 18) },
    getClientExtensionResults: () => ({ credProps: { rk: true } }),
  };
  const assertion = {
    id: 'cred-1',
    rawId: buffer(10, 11, 12),
    type: 'public-key',
    response: {
      authenticatorData: buffer(19, 20, 21),
      clientDataJSON: buffer(22, 23, 24),
      signature: buffer(25, 26, 27),
      userHandle: buffer(28, 29, 30),
    },
    getClientExtensionResults: () => ({}),
  };
  const create = vi.fn((options: CredentialCreationOptions) => {
    if (cancel) return nextResult(attestation);
    return new Promise((resolve, reject) => {
      options.signal?.addEventListener('abort', () => reject(domError('AbortError')));
      if (holdCreate) confirm = () => resolve(attestation);
      else setTimeout(() => resolve(attestation), 0);
    });
  });
  const get = vi.fn((options: CredentialRequestOptions & { mediation?: string }) => {
    if (options.mediation === 'conditional') {
      return new Promise((resolve, reject) => {
        options.signal?.addEventListener('abort', () => reject(domError('AbortError')));
        choose = () => resolve(assertion);
      });
    }
    return nextResult(assertion);
  });
  const PublicKeyCredential = Object.assign(function PublicKeyCredential() {}, {
    isConditionalMediationAvailable: vi.fn(async () => conditional),
  });
  vi.stubGlobal('PublicKeyCredential', PublicKeyCredential);
  vi.stubGlobal('navigator', { ...navigator, userAgent, credentials: { create, get } });
  return {
    create,
    get,
    /** The next `create` or `get` fails as if the user closed the browser's dialog. */
    cancelNext: () => {
      cancel = true;
    },
    /** The user confirms in the browser's dialog (`holdCreate`). */
    confirm: () => confirm?.(),
    /** The user picks the passkey the browser offers under the e-mail field. */
    chooseSuggestion: () => choose?.(),
  };
}
