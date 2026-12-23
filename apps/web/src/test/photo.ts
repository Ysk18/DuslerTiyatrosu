import { vi } from 'vitest';
import type { Handler } from './api.ts';

/** The answer of `GET /api/profiles/{username}/photo`: a few image bytes. */
export const photo: Handler = () =>
  new Response('image', { headers: { 'Content-Type': 'image/png' } });

/** jsdom has no object URLs: every loaded photo gets the address `blob:photo`. */
export function photoUrls() {
  URL.createObjectURL = vi.fn(() => 'blob:photo');
  URL.revokeObjectURL = vi.fn();
}

/** The photo drawn in `element`. An avatar is decorative (no role), so it is found by its tag. */
export const photoIn = (element: HTMLElement) => element.querySelector('img');
