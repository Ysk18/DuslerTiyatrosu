// Runs before every web unit test file (vite.config.ts, `test.setupFiles`).
import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach, beforeEach } from 'vitest';
import { screenIs } from './screen.ts';

// Unmount what a test rendered, so the next test starts with an empty page.
afterEach(() => {
  cleanup();
});

// jsdom has no `matchMedia`: every test starts on a 1440 px laptop screen with a mouse; a test
// that needs a phone or the collapsed sidebar calls `screenIs` again (src/test/screen.ts).
beforeEach(() => {
  screenIs({});
});
