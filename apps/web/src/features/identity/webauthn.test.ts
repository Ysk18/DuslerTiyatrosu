import { describe, expect, test } from 'vitest';
import { assertionJson, fakeWebAuthn, passkeyChallenge, registrationJson } from './testing.ts';
import {
  credentialToJson,
  passkeysSupported,
  suggestedPasskeyName,
  toCreationOptions,
  toRequestOptions,
} from './webauthn.ts';

const bytes = (buffer: BufferSource | undefined) => [
  ...new Uint8Array(buffer instanceof ArrayBuffer ? buffer : (buffer as Uint8Array).buffer),
];

describe('webauthn', () => {
  test('passkeys need WebAuthn in the browser', () => {
    expect(passkeysSupported()).toBe(false);
    fakeWebAuthn();
    expect(passkeysSupported()).toBe(true);
  });

  test('creation options get their binary values decoded from base64url', () => {
    const { publicKey } = toCreationOptions(passkeyChallenge().options);

    expect(bytes(publicKey.challenge)).toEqual([1, 2, 3]);
    expect(bytes(publicKey.user.id)).toEqual([4, 5, 6]);
    expect(publicKey.user.name).toBe('ada@solaris.test');
    expect(publicKey.user.displayName).toBe('@ada');
    expect(publicKey.excludeCredentials?.map((c) => bytes(c.id))).toEqual([[7, 8, 9]]);
    expect(publicKey.rp).toEqual({ id: 'localhost', name: 'Solaris' });
  });

  test('request options get their binary values decoded, without the mediation', () => {
    const options = toRequestOptions(passkeyChallenge().options);

    expect(bytes(options.publicKey?.challenge)).toEqual([1, 2, 3]);
    expect(options.publicKey?.allowCredentials).toEqual([]);
    expect(options.publicKey?.userVerification).toBe('required');
    expect(options).not.toHaveProperty('mediation');
  });

  test('a new passkey and a login are sent as JSON in base64url, without padding', async () => {
    const browser = fakeWebAuthn();
    const created = await navigator.credentials.create({ publicKey: {} as never });
    const got = await navigator.credentials.get({ publicKey: {} as never });

    expect(credentialToJson(created as PublicKeyCredential)).toEqual({
      ...registrationJson,
      extensions: { credProps: { rk: true } },
    });
    expect(credentialToJson(got as PublicKeyCredential)).toEqual(assertionJson);
    expect(browser.create).toHaveBeenCalledOnce();
  });

  test('a passkey is named after the browser and the system', () => {
    const ua = {
      chromeWindows:
        'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36',
      edge: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0',
      safariMac:
        'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15',
      firefoxLinux: 'Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0',
      chromeAndroid:
        'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36',
      iphone:
        'Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1',
    };
    expect(suggestedPasskeyName(ua.chromeWindows)).toBe('Chrome on Windows');
    expect(suggestedPasskeyName(ua.edge)).toBe('Edge on Windows');
    expect(suggestedPasskeyName(ua.safariMac)).toBe('Safari on Mac');
    expect(suggestedPasskeyName(ua.firefoxLinux)).toBe('Firefox on Linux');
    expect(suggestedPasskeyName(ua.chromeAndroid)).toBe('Chrome on Android');
    expect(suggestedPasskeyName(ua.iphone)).toBe('Safari on iPhone');
    expect(suggestedPasskeyName('curl/8.0')).toBe('Passkey');
  });

  test('decoding refuses what is not base64url', () => {
    const options = passkeyChallenge().options;
    options.publicKey.challenge = 'not base64!';
    expect(() => toRequestOptions(options)).toThrow();
  });
});
