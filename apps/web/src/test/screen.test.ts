import { expect, test } from 'vitest';
import { screenIs } from './screen.ts';

test('a laptop has a mouse that hovers; a touch screen has none', () => {
  screenIs({});
  expect(matchMedia('(hover: hover)').matches).toBe(true);
  expect(matchMedia('(hover: none)').matches).toBe(false);

  screenIs({ touch: true, width: 390 });
  expect(matchMedia('(hover: hover)').matches).toBe(false);
  expect(matchMedia('(hover: none)').matches).toBe(true);
  expect(matchMedia('(pointer: coarse)').matches).toBe(true);
});
