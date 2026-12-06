import { readFileSync } from 'node:fs';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// Public, non-secret build values (the Google web client id), committed in env.public.json
// because `.env*` files are git-ignored. A variable already set in the environment wins, so a
// deployment can override one. Everything here ends up in the bundle: never put a secret in it.
const publicEnv = JSON.parse(
  readFileSync(new URL('./env.public.json', import.meta.url), 'utf8'),
) as Record<string, string>;
for (const [name, value] of Object.entries(publicEnv)) {
  if (name.startsWith('VITE_')) process.env[name] ??= value;
}

// https://vite.dev/config/ · https://vitest.dev/config/
export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: {
    // Reached through Caddy (http://localhost:8080), which forwards to this port.
    host: '0.0.0.0',
    port: 5173,
    strictPort: true,
    hmr: { clientPort: 8080 },
  },
  // Unit tests of web code (`yarn workspace @solaris/web test`). They run in Node with a
  // simulated browser (jsdom) and fake API answers: no server, no real browser. End-to-end tests
  // against the running app are Playwright's (docs/architecture.md, section 9).
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    include: ['src/**/*.test.{ts,tsx}'],
    restoreMocks: true,
    unstubGlobals: true,
    unstubEnvs: true,
    // Google is off unless a test turns it on (`fakeGoogle()` in features/identity/testing.ts).
    env: { VITE_GOOGLE_CLIENT_ID: '' },
  },
});
