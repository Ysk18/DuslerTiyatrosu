// @vitest-environment node
/// <reference types="node" />
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, test } from 'vitest';

// Anti-goal of the rebuild: a hex value, a Tailwind default colour, a font size or a spacing
// literal in a screen instead of a token. The token file is the only colour source.

const src = fileURLToPath(new URL('..', import.meta.url));

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return files(path);
    return /\.(ts|tsx|css)$/.test(name) ? [path] : [];
  });
}

const PALETTE =
  /\b(?:bg|text|border|ring|outline|fill|stroke|from|via|to|divide|shadow|accent|caret|decoration|placeholder)-(?:neutral|zinc|gray|slate|stone|red|rose|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|black|white)(?:-\d{2,3})?\b/;
const ARBITRARY_COLOUR = /-\[(?:#|rgb|hsl|oklch)/;
const ARBITRARY_FONT_SIZE = /\btext-\[\d+(?:px|rem)\]/;
const HEX = /#[0-9a-fA-F]{3,8}\b/;

test('no default palette, arbitrary colours or font sizes under src/ (only tokens)', () => {
  const problems: string[] = [];
  for (const file of files(src)) {
    const name = relative(src, file);
    if (name === 'design/tokens.css' || name.endsWith('.test.ts') || name.endsWith('.test.tsx')) {
      continue;
    }
    readFileSync(file, 'utf8')
      .split('\n')
      .forEach((line, index) => {
        if (PALETTE.test(line) || ARBITRARY_COLOUR.test(line) || ARBITRARY_FONT_SIZE.test(line)) {
          problems.push(`${name}:${index + 1}: ${line.trim()}`);
        } else if (HEX.test(line) && !/^\s*(\/\/|\*|\/\*)/.test(line)) {
          problems.push(`${name}:${index + 1}: hex colour: ${line.trim()}`);
        }
      });
  }
  expect(problems).toEqual([]);
});
