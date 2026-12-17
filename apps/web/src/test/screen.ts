import { vi } from 'vitest';

/**
 * Pretends to be a screen `width` px wide (1440 when not given), and a touch screen without
 * hover with `touch` (phones and tablets). Answers `(min-width: …)`, `(max-width: …)`,
 * `(pointer: coarse)`, `(hover: hover)` / `(hover: none)` and `(prefers-reduced-motion: reduce)`
 * (with `reducedMotion`).
 */
export function screenIs(kind: { touch?: boolean; width?: number; reducedMotion?: boolean }) {
  const width = kind.width ?? 1440;
  vi.stubGlobal('innerWidth', width);
  vi.stubGlobal('matchMedia', (query: string) => {
    const minWidth = /min-width:\s*(\d+)px/.exec(query);
    const maxWidth = /max-width:\s*(\d+(?:\.\d+)?)px/.exec(query);
    const matches = query.includes('pointer: coarse')
      ? Boolean(kind.touch)
      : query.includes('hover: hover')
        ? !kind.touch
        : query.includes('hover: none')
          ? Boolean(kind.touch)
          : query.includes('prefers-reduced-motion')
            ? Boolean(kind.reducedMotion)
            : minWidth
              ? width >= Number(minWidth[1])
              : maxWidth
                ? width <= Number(maxWidth[1])
                : false;
    return {
      matches,
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    };
  });
}
