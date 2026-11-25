// Runs before every web unit test file (vite.config.ts, `test.setupFiles`).
import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';

// Unmount what a test rendered, so the next test starts with an empty page.
afterEach(() => {
  cleanup();
});
