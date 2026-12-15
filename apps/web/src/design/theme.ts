/**
 * Writes the Tailwind theme from the design tokens (`design/tokens/solaris.tokens.json`, dark). Only
 * `theme.test.ts` uses it: it keeps `theme.g.css` up to date (`yarn workspace @solaris/web
 * theme:generate`). The names are the tokens' names: `color.dark.surface.1` → `bg-surface-1`,
 * `color.dark.text.secondary` → `text-secondary`, `typography.style.display-l` → `text-display-l`.
 */
export interface Tokens {
  [name: string]: Tokens | unknown;
}

/** The fonts as `@fontsource` names them. */
const FONT_FILES: Record<string, string> = {
  'Big Shoulders Display': 'Big Shoulders Display Variable',
  'Instrument Sans': 'Instrument Sans Variable',
};
/** Tailwind's own names for the two text families. */
const FONT_NAMES: Record<string, string> = { body: 'sans' };

export function generateTheme(tokens: Tokens): string {
  const lines: string[] = [];
  for (const [path, value] of valuesIn(at(tokens, 'color', 'dark'))) {
    if (typeof value !== 'string') continue; // The poster scrim, a gradient, is in index.css.
    // `text-color` keeps the class short: `text-primary`, not `text-text-primary`.
    const [group, ...name] = path;
    lines.push(
      `--${group === 'text' ? 'text-color' : `color-${group}`}-${name.join('-')}: ${value};`,
    );
  }
  for (const [[name], value] of valuesIn(at(tokens, 'typography', 'family'))) {
    const fonts = (value as string[]).map((font) => FONT_FILES[font] ?? font);
    const list = fonts.map((font) => (font.includes(' ') ? `'${font}'` : font)).join(', ');
    lines.push(`--font-${FONT_NAMES[name] ?? name}: ${list};`);
  }
  for (const [[name], value] of valuesIn(at(tokens, 'typography', 'style'))) {
    const style = value as Record<string, string | number>;
    lines.push(
      `--text-${name}: ${style.fontSize};`,
      `--text-${name}--line-height: ${style.lineHeight};`,
      `--text-${name}--letter-spacing: ${style.letterSpacing};`,
      `--text-${name}--font-weight: ${style.fontWeight};`,
    );
  }
  for (const [[name], value] of valuesIn(at(tokens, 'radius'))) {
    lines.push(`--radius-${name}: ${String(value)};`);
  }
  const body = lines.map((line) => `  ${line}\n`).join('');
  return `/* Generated from design/tokens/solaris.tokens.json; do not edit (src/design/theme.ts). */\n@theme static {\n${body}}\n`;
}

function at(tokens: Tokens, ...path: string[]): Tokens {
  return path.reduce<Tokens>((group, name) => (group[name] ?? {}) as Tokens, tokens);
}

/** Every token in a group with its path, in the order of the file. */
function valuesIn(group: Tokens, path: string[] = []): [string[], unknown][] {
  return Object.entries(group).flatMap(([name, child]) => {
    if (name.startsWith('$') || typeof child !== 'object' || child === null) return [];
    if ('$value' in child) return [[[...path, name], child.$value] as [string[], unknown]];
    return valuesIn(child as Tokens, [...path, name]);
  });
}
