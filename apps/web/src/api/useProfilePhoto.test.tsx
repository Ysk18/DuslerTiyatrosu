import { renderHook, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { failure, fakeApi } from '../test/api.ts';
import { photo, photoUrls } from '../test/photo.ts';
import { useProfilePhoto } from './useProfilePhoto.ts';

const PHOTO = 'GET /api/profiles/selin/photo?v=v1';
const useSelinsPhoto = () => useProfilePhoto('selin', 'v1');

afterEach(() => {
  vi.unstubAllGlobals();
});

// #491 review: every avatar of one photo on the page shares one read, and the photo is dropped
// when the last of them goes.
describe('useProfilePhoto shares one read per photo', () => {
  test('two avatars of one photo read it once; the address goes with the last of them', async () => {
    photoUrls();
    const calls = fakeApi({ [PHOTO]: photo });
    const first = renderHook(useSelinsPhoto);
    const second = renderHook(useSelinsPhoto);

    await waitFor(() => expect(first.result.current).toBe('blob:photo'));
    expect(second.result.current).toBe('blob:photo');
    expect(calls.count(PHOTO)).toBe(1);

    first.unmount();
    expect(URL.revokeObjectURL).not.toHaveBeenCalled();
    second.unmount();
    expect(URL.revokeObjectURL).toHaveBeenCalledTimes(1);
    expect(URL.revokeObjectURL).toHaveBeenCalledWith('blob:photo');
  });

  test('a read that failed is tried again by the next avatar', async () => {
    photoUrls();
    const calls = fakeApi({ [PHOTO]: [failure(503, 'unavailable'), photo] });
    const first = renderHook(useSelinsPhoto);
    await waitFor(() => expect(calls.count(PHOTO)).toBe(1));
    await new Promise((done) => setTimeout(done, 0));
    expect(first.result.current).toBeNull();

    // The first avatar is still on the page, as a room list row would be.
    const second = renderHook(useSelinsPhoto);
    await waitFor(() => expect(second.result.current).toBe('blob:photo'));
    expect(first.result.current).toBe('blob:photo');
    expect(calls.count(PHOTO)).toBe(2);
  });

  test('without a version nothing is read', () => {
    const calls = fakeApi({});
    const { result } = renderHook(() => useProfilePhoto('selin', null));
    expect(result.current).toBeNull();
    expect(calls.keys()).toEqual([]);
  });
});
