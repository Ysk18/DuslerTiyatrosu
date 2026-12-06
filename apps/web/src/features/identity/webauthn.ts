/**
 * The browser side of passkeys (identity auth spec §31): the server's WebAuthn options arrive as
 * JSON with binary values in base64url; the browser wants them as bytes, and its answer goes
 * back as JSON again. Written by hand: `PublicKeyCredential.parseCreationOptionsFromJSON` is not
 * in every browser yet.
 */

/** Whether this browser can use passkeys at all. Without it, no passkey UI shows. */
export function passkeysSupported(): boolean {
  return (
    typeof globalThis.PublicKeyCredential === 'function' &&
    typeof navigator !== 'undefined' &&
    navigator.credentials !== undefined
  );
}

/** Whether the browser can offer passkeys in the e-mail field's autofill. */
export async function autofillSupported(): Promise<boolean> {
  if (!passkeysSupported()) return false;
  try {
    return (await PublicKeyCredential.isConditionalMediationAvailable?.()) === true;
  } catch {
    return false;
  }
}

function decode(value: string): ArrayBuffer {
  if (!/^[A-Za-z0-9_-]*={0,2}$/.test(value)) throw new Error('not base64url');
  const base64 = value.replace(/-/g, '+').replace(/_/g, '/').replace(/=+$/, '');
  const binary = atob(base64 + '='.repeat((4 - (base64.length % 4)) % 4));
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes.buffer;
}

function encode(buffer: ArrayBuffer | null): string | null {
  if (buffer === null) return null;
  let binary = '';
  for (const byte of new Uint8Array(buffer)) binary += String.fromCharCode(byte);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

type Json = Record<string, unknown>;
type JsonDescriptor = { type: PublicKeyCredentialType; id: string; transports?: string[] };

function descriptors(list: unknown): PublicKeyCredentialDescriptor[] | undefined {
  if (!Array.isArray(list)) return undefined;
  return (list as JsonDescriptor[]).map((item) => ({
    ...item,
    id: decode(item.id),
    transports: item.transports as AuthenticatorTransport[] | undefined,
  }));
}

function publicKeyOf(options: unknown): Json {
  const publicKey = (options as { publicKey?: Json } | null)?.publicKey;
  if (!publicKey || typeof publicKey.challenge !== 'string') throw new Error('no publicKey');
  return publicKey;
}

/** `options` of `POST /api/auth/passkeys/register/start`, for `navigator.credentials.create()`. */
export function toCreationOptions(options: unknown): {
  publicKey: PublicKeyCredentialCreationOptions;
} {
  const publicKey = publicKeyOf(options);
  const user = publicKey.user as { id: string; name: string; displayName: string };
  return {
    publicKey: {
      ...(publicKey as unknown as PublicKeyCredentialCreationOptions),
      challenge: decode(publicKey.challenge as string),
      user: { ...user, id: decode(user.id) },
      excludeCredentials: descriptors(publicKey.excludeCredentials),
    },
  };
}

/**
 * `options` of `POST /api/auth/passkeys/login/start`, for `navigator.credentials.get()`. The
 * caller adds `mediation: 'conditional'` for the autofill request.
 */
export function toRequestOptions(options: unknown): CredentialRequestOptions {
  const publicKey = publicKeyOf(options);
  return {
    publicKey: {
      ...(publicKey as unknown as PublicKeyCredentialRequestOptions),
      challenge: decode(publicKey.challenge as string),
      allowCredentials: descriptors(publicKey.allowCredentials),
    },
  };
}

type AnyResponse = AuthenticatorResponse &
  Partial<{
    attestationObject: ArrayBuffer;
    authenticatorData: ArrayBuffer;
    signature: ArrayBuffer;
    userHandle: ArrayBuffer | null;
    getTransports: () => string[];
  }>;

/**
 * The browser's answer (a new passkey or a login) as the JSON the finish routes take. Only
 * `credProps` of the extension results is sent: the server reads nothing else.
 */
export function credentialToJson(credential: PublicKeyCredential): Json {
  const response = credential.response as AnyResponse;
  const json: Json = { clientDataJSON: encode(response.clientDataJSON) };
  if (response.attestationObject) {
    json.attestationObject = encode(response.attestationObject);
    const transports = response.getTransports?.();
    if (transports?.length) json.transports = transports;
  } else {
    json.authenticatorData = encode(response.authenticatorData ?? null);
    json.signature = encode(response.signature ?? null);
    json.userHandle = encode(response.userHandle ?? null);
  }
  const results = credential.getClientExtensionResults() as { credProps?: unknown };
  return {
    id: credential.id,
    rawId: encode(credential.rawId),
    type: credential.type,
    response: json,
    extensions: results.credProps ? { credProps: results.credProps } : {},
  };
}

/** The name a new passkey is offered under (W-ACCOUNT-03.name-the-passkey): "Chrome on Windows". */
export function suggestedPasskeyName(userAgent: string): string {
  const browser = /Edg\//.test(userAgent)
    ? 'Edge'
    : /OPR\//.test(userAgent)
      ? 'Opera'
      : /Firefox\//.test(userAgent)
        ? 'Firefox'
        : /Chrome\//.test(userAgent)
          ? 'Chrome'
          : /Safari\//.test(userAgent)
            ? 'Safari'
            : null;
  const system = /iPhone/.test(userAgent)
    ? 'iPhone'
    : /iPad/.test(userAgent)
      ? 'iPad'
      : /Android/.test(userAgent)
        ? 'Android'
        : /Windows/.test(userAgent)
          ? 'Windows'
          : /Mac OS X|Macintosh/.test(userAgent)
            ? 'Mac'
            : /CrOS/.test(userAgent)
              ? 'ChromeOS'
              : /Linux/.test(userAgent)
                ? 'Linux'
                : null;
  if (browser && system) return `${browser} on ${system}`;
  return browser ?? system ?? 'Passkey';
}

/** Whether a WebAuthn call failed because the user closed the browser's dialog (or it was stopped). */
export function wasCancelled(error: unknown): boolean {
  return (
    error instanceof DOMException &&
    (error.name === 'NotAllowedError' || error.name === 'AbortError')
  );
}
