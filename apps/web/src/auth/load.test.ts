import { expect, test } from 'vitest';
import { ApiError } from '../api/errors.ts';
import { failedLoad } from './load.ts';

test('a 403 or a 404 hides the page as not found; anything else failed', () => {
  expect(failedLoad(new ApiError(403, 'forbidden', ''))).toEqual({ kind: 'not-found' });
  expect(failedLoad(new ApiError(404, 'not_found', ''))).toEqual({ kind: 'not-found' });
  expect(failedLoad(new ApiError(500, 'internal', ''))).toEqual({ kind: 'failed' });
  expect(failedLoad(new ApiError(0, 'network', ''))).toEqual({ kind: 'failed' });
  expect(failedLoad(new Error('boom'))).toEqual({ kind: 'failed' });
});
