import { useEffect, useRef, useState } from 'react';
import {
  type GoogleButtonText,
  googleClientId,
  loadGoogle,
  prepareGoogle,
  releaseGoogle,
} from './google.ts';

/**
 * C-GOOGLE-BUTTON: Google's own "Sign in with Google" button (dark theme pill, as the design
 * asks), drawn by Google Identity Services in a Google frame, in English like the rest of the
 * UI. Its box asks for a light colour scheme: Google's frame is a light page, and a frame whose
 * scheme differs from its parent's gets an opaque canvas (the white box on the dark page).
 * `onCredential` gets the ID token.
 * Nothing is shown when no client id is configured or the script cannot load
 * (`onUnavailable`). Google does not tell the page when the user closes its window, so there is
 * no "cancelled" state on the web.
 */
export default function GoogleButton({
  testId,
  text = 'signin_with',
  onCredential,
  onUnavailable,
}: {
  testId: string;
  text?: GoogleButtonText;
  onCredential: (credential: string) => void;
  onUnavailable?: () => void;
}) {
  const clientId = googleClientId();
  const parent = useRef<HTMLDivElement>(null);
  const [failed, setFailed] = useState(false);
  // The latest props, for the callback GIS keeps.
  const latest = useRef({ onCredential, onUnavailable });
  useEffect(() => {
    latest.current = { onCredential, onUnavailable };
  });

  useEffect(() => {
    if (!clientId) return;
    let active = true;
    let drawn = 0;
    let settled: ReturnType<typeof setTimeout> | undefined;
    let redraw: (() => void) | undefined;
    const handler = (credential: string) => latest.current.onCredential(credential);
    loadGoogle().then(
      (id) => {
        if (!active || !parent.current) return;
        prepareGoogle(id, clientId, handler);
        const draw = () => {
          if (!parent.current) return;
          // Google draws 200–400 px; fill the column like the other buttons.
          const width = Math.max(200, Math.min(400, parent.current.offsetWidth || 400));
          if (width === drawn) return;
          drawn = width;
          id.renderButton(parent.current, {
            type: 'standard',
            theme: 'filled_black',
            size: 'large',
            shape: 'pill',
            text,
            logo_alignment: 'center',
            locale: 'en',
            width,
          });
        };
        draw();
        // Google's button does not follow its column: drawn again when the window's width changed
        // (a turned phone), once it has stopped changing (WID-004).
        redraw = () => {
          clearTimeout(settled);
          settled = setTimeout(draw, 150);
        };
        window.addEventListener('resize', redraw);
      },
      () => {
        if (!active) return;
        setFailed(true);
        latest.current.onUnavailable?.();
      },
    );
    return () => {
      active = false;
      clearTimeout(settled);
      if (redraw) window.removeEventListener('resize', redraw);
      releaseGoogle(handler);
    };
  }, [clientId, text]);

  if (!clientId || failed) return null;
  return (
    <div
      ref={parent}
      data-testid={testId}
      style={{ colorScheme: 'light' }}
      // `@container`: the button inside never makes the column wider than the page.
      className="@container flex min-h-11 w-full justify-center"
    />
  );
}
