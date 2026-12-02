import { expect, test } from 'vitest';
import {
  PHOTO_MAX_BYTES,
  initialCrop,
  moveCrop,
  photoProblem,
  VIEWPORT,
  zoomCrop,
  zoomOf,
} from './photo.ts';

const landscape = { width: 800, height: 600 };

function file(type: string, size: number) {
  const named = new File(['x'], 'photo', { type });
  Object.defineProperty(named, 'size', { value: size });
  return named;
}

test('only JPEG, PNG and WebP up to 5 MB are offered for cropping', () => {
  expect(photoProblem(file('image/png', 1000))).toBeNull();
  expect(photoProblem(file('image/webp', PHOTO_MAX_BYTES))).toBeNull();
  expect(photoProblem(file('image/gif', 1000))).toBe('Use a JPEG, PNG or WebP image.');
  expect(photoProblem(file('image/svg+xml', 1000))).toBe('Use a JPEG, PNG or WebP image.');
  expect(photoProblem(file('image/jpeg', PHOTO_MAX_BYTES + 1))).toBe(
    'This photo is over 5 MB. Choose a smaller one.',
  );
});

test('the first crop is the largest centred square', () => {
  expect(initialCrop(landscape)).toEqual({ size: 600, x: 100, y: 0 });
  expect(initialCrop({ width: 300, height: 500 })).toEqual({ size: 300, x: 0, y: 100 });
  expect(zoomOf(initialCrop(landscape), landscape)).toBe(1);
});

test('zooming keeps the centre and stays inside the image', () => {
  const zoomed = zoomCrop(initialCrop(landscape), landscape, 2);
  expect(zoomed).toEqual({ size: 300, x: 250, y: 150 });
  expect(zoomOf(zoomed, landscape)).toBe(2);
  // Zoom stops at 1–3.
  expect(zoomCrop(zoomed, landscape, 10).size).toBe(200);
  expect(zoomCrop(zoomed, landscape, 0.2)).toEqual({ size: 600, x: 100, y: 0 });
});

test('moving the image moves the kept square the other way, never past an edge', () => {
  const crop = zoomCrop(initialCrop(landscape), landscape, 2);
  // Dragging the image right by a whole viewport shows what is left of it.
  expect(moveCrop(crop, landscape, VIEWPORT / 3, 0)).toEqual({ size: 300, x: 150, y: 150 });
  expect(moveCrop(crop, landscape, 0, -VIEWPORT / 3)).toEqual({ size: 300, x: 250, y: 250 });
  expect(moveCrop(crop, landscape, 10_000, 10_000)).toEqual({ size: 300, x: 0, y: 0 });
  expect(moveCrop(crop, landscape, -10_000, -10_000)).toEqual({ size: 300, x: 500, y: 300 });
});
