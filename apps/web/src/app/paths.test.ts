import { expect, test } from 'vitest';
import { paths } from './paths.ts';

test('film twins: the tabs, one twin and the message hand-off', () => {
  expect(paths.twins()).toBe('/twins');
  expect(paths.twins('twins')).toBe('/twins');
  expect(paths.twins('requests')).toBe('/twins?tab=requests');
  expect(paths.twin('u 1')).toBe('/twins/u%201');
  expect(paths.twin('u-1', 'matches')).toBe('/twins/u-1?tab=matches');
  expect(paths.twin('u-1', 'twins')).toBe('/twins/u-1');
  expect(paths.message('u-1')).toBe('/twins/u-1/message');
});
