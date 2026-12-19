// Runs before every web unit test file (vite.config.ts, `test.setupFiles`).
import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';

// jsdom has no layout, so its scrollTo only prints an error.
window.scrollTo = () => {};

// Unmount what a test rendered, so the next test starts with an empty page.
afterEach(() => {
  cleanup();
});
