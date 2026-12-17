#!/usr/bin/env node
// Writes apps/web/src/design/tokens.css, the Tailwind v4 `@theme` of the web app, from
// design/tokens/solaris.tokens.json (W3C DTCG), the only token source (ADR 0019, design/CLAUDE.md).
// Run with `yarn tokens:generate`; running it again on the same token file changes nothing.
//
// Names are semantic and drop the theme: `color.dark.surface.0` → `--color-surface-0`
// (`bg-surface-0`). Dark is the app theme; the light values override the same variables under
// `[data-theme='light']`. Tailwind's default palette, radii, shadows, type sizes and breakpoints
// are removed (`--color-*: initial`, …), so `bg-neutral-900` or `text-sm` generate nothing.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as prettier from 'prettier';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const source = join(root, 'design/tokens/solaris.tokens.json');
const target = join(root, 'apps/web/src/design/tokens.css');

const tokens = JSON.parse(readFileSync(source, 'utf8'));

/** Every `{ $value }` leaf under `node`, as `[path, token]`. */
function leaves(node, path = []) {
  const out = [];
  for (const [key, value] of Object.entries(node)) {
    if (key.startsWith('$') || value === null || typeof value !== 'object') continue;
    if ('$value' in value) out.push([[...path, key], value]);
    else out.push(...leaves(value, [...path, key]));
  }
  return out;
}

/** The entries of a token group without its `$type` / `$description` keys. */
const entries = (group) => Object.entries(group).filter(([key]) => !key.startsWith('$'));
const kebab = (text) => text.replace(/([a-z])([A-Z])/g, '$1-$2').toLowerCase();
const fontStack = (families) =>
  families.map((family) => (/\s/.test(family) ? `'${family}'` : family)).join(', ');
const gradient = (stops) =>
  `linear-gradient(180deg, ${stops.map((stop) => `${stop.color} ${stop.position * 100}%`).join(', ')})`;
const shadow = ({ offsetX, offsetY, blur, spread, color }) =>
  `${offsetX} ${offsetY} ${blur} ${spread} ${color}`;
const bezier = (points) => `cubic-bezier(${points.join(', ')})`;

/** `--color-*` lines of one theme; the poster scrim gradient becomes `--gradient-scrim-poster`. */
function colors(theme) {
  return leaves(tokens.color[theme]).map(([path, token]) =>
    token.$type === 'gradient'
      ? `--gradient-${path.join('-')}: ${gradient(token.$value)};`
      : `--color-${path.join('-')}: ${token.$value};`,
  );
}

const typography = tokens.typography;
const families = entries(typography.family).map(
  ([name, token]) => `--font-${name}: ${fontStack(token.$value)};`,
);
const weights = entries(typography.weight).map(
  ([name, token]) => `--font-weight-${name}: ${token.$value};`,
);
const familyOf = (reference) => reference.replace(/^\{typography\.family\.(\w+)\}$/, '$1');
const styles = entries(typography.style).map(([name, token]) => ({
  name,
  uppercase: /uppercase/.test(token.$description ?? ''),
  ...token.$value,
}));
const textScale = styles.flatMap((style) => [
  `--text-${style.name}: ${style.fontSize};`,
  `--text-${style.name}--line-height: ${style.lineHeight};`,
  `--text-${style.name}--letter-spacing: ${style.letterSpacing};`,
  `--text-${style.name}--font-weight: ${style.fontWeight};`,
]);

const spacing = entries(tokens.spacing).map(
  ([step, token]) => `--spacing-${step}: ${token.$value};`,
);
// Sizes join the spacing scale, so `h-app-bar`, `w-poster-m` and `size-avatar-s` work.
const sizes = entries(tokens.size)
  .filter(([, token]) => token.$type !== 'number')
  .map(([name, token]) => `--spacing-${kebab(name).replace(/-width$/, '')}: ${token.$value};`);
const radius = entries(tokens.radius).map(([name, token]) => `--radius-${name}: ${token.$value};`);
const elevation = entries(tokens.elevation).map(
  ([level, token]) => `--shadow-${level}: ${shadow(token.$value)};`,
);
const motion = tokens.motion;
const durations = entries(motion.duration).map(
  ([name, token]) => `--duration-${name}: ${token.$value};`,
);
const easings = entries(motion.easing).map(
  ([name, token]) => `--ease-${name}: ${bezier(token.$value)};`,
);
const reduced = entries(motion.reduced).map(
  ([name, token]) => `--duration-${name}: ${token.$value};`,
);
const breakpoints = entries(tokens.breakpoint).map(
  ([name, token]) => `--breakpoint-${kebab(name)}: ${token.$value};`,
);

const ratio = tokens.size['poster-ratio'].$value;
const indent = (lines, depth = 1) => lines.map((line) => `${'  '.repeat(depth)}${line}`).join('\n');

const typeUtilities = styles
  .map((style) =>
    [
      `@utility type-${style.name} {`,
      indent([
        `font-family: var(--font-${familyOf(style.fontFamily)});`,
        `font-size: var(--text-${style.name});`,
        `line-height: var(--text-${style.name}--line-height);`,
        `letter-spacing: var(--text-${style.name}--letter-spacing);`,
        `font-weight: var(--text-${style.name}--font-weight);`,
        ...(style.uppercase ? ['text-transform: uppercase;'] : []),
      ]),
      '}',
    ].join('\n'),
  )
  .join('\n\n');

const durationUtilities = entries(motion.duration)
  .map(([name]) => name)
  .map((name) => `@utility duration-${name} {\n  transition-duration: var(--duration-${name});\n}`)
  .join('\n\n');

const css = `/*
 * GENERATED by scripts/generate-web-tokens.mjs from design/tokens/solaris.tokens.json.
 * Do not edit: change the token file and run \`yarn tokens:generate\`.
 */

@theme static {
  --color-*: initial;
  --font-*: initial;
  --font-weight-*: initial;
  --text-*: initial;
  --radius-*: initial;
  --shadow-*: initial;
  --inset-shadow-*: initial;
  --drop-shadow-*: initial;
  --ease-*: initial;
  --breakpoint-*: initial;

  --color-transparent: transparent;
  --color-current: currentColor;

  /* Colour: dark, the app theme */
${indent(colors('dark'))}

  /* Typography */
${indent(families)}
${indent(weights)}
${indent(textScale)}

  /* Spacing: 4 px grid; sizes join the scale */
  --spacing: 4px;
${indent(spacing)}
${indent(sizes)}
  --aspect-poster: ${Math.round(ratio * 3) === 2 ? '2 / 3' : ratio};

  /* Radius */
${indent(radius)}

  /* Elevation */
${indent(elevation)}

  /* Motion */
${indent(durations)}
${indent(easings)}

  /* Breakpoints */
${indent(breakpoints)}
}

/* Colour: light, kept available as in the token file */
[data-theme='light'] {
${indent(colors('light'))}
}

/* Reduced motion: ${motion.reduced.$description ?? ''} */
@media (prefers-reduced-motion: reduce) {
  :root {
${indent(reduced, 2)}
    --duration-slow: var(--duration-base);
    --duration-reveal: var(--duration-base);
    --duration-leader: 0ms;
  }
}

/* Type styles: one class per token style (\`type-display-l\`, \`type-body-m\`) */
${typeUtilities}

/* Motion durations as utilities (\`duration-fast\`) */
${durationUtilities}

@utility bg-scrim-poster {
  background-image: var(--gradient-scrim-poster);
}
`;

// Formatted like every other file, so `yarn format` never touches the output.
const formatted = await prettier.format(css, {
  ...(await prettier.resolveConfig(target)),
  filepath: target,
});
mkdirSync(dirname(target), { recursive: true });
writeFileSync(target, formatted);
console.log(`wrote ${target.slice(root.length + 1)}`);
