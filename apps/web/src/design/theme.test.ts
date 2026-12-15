import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';
import { generateTheme } from './theme.ts';

test('the theme is generated from the current design tokens', async () => {
  // Vitest runs in apps/web. Out of date? Run `yarn workspace @solaris/web theme:generate`.
  const tokens = readFileSync('../../design/tokens/solaris.tokens.json', 'utf8');
  await expect(generateTheme(JSON.parse(tokens))).toMatchFileSnapshot('./theme.g.css');
});

test('colours, fonts and type styles keep the names of the tokens', () => {
  const theme = generateTheme({
    color: {
      dark: {
        surface: { 0: { $value: '#000001' } },
        text: { primary: { $value: '#000002' } },
        accent: { 'on-fill': { $value: '#000003' } },
      },
    },
    typography: {
      family: { display: { $value: ['Big Shoulders Display', 'sans-serif'] } },
      style: {
        'display-l': {
          $value: {
            fontSize: '36px',
            fontWeight: 800,
            lineHeight: '36px',
            letterSpacing: '0.01em',
          },
        },
      },
    },
    radius: { m: { $value: '12px' } },
  });
  expect(theme).toContain('--color-surface-0: #000001;');
  expect(theme).toContain('--text-color-primary: #000002;');
  expect(theme).toContain('--color-accent-on-fill: #000003;');
  expect(theme).toContain("--font-display: 'Big Shoulders Display Variable', sans-serif;");
  expect(theme).toContain('--text-display-l: 36px;');
  expect(theme).toContain('--text-display-l--line-height: 36px;');
  expect(theme).toContain('--radius-m: 12px;');
});
