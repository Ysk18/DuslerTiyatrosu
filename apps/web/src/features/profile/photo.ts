/**
 * Profile photo helpers (FR-07.4, W-PROFILE-02): the checks before cropping, the square crop
 * and the compression in the browser before upload (NFR-16). The server checks everything
 * again; these only spare the user a useless upload.
 *
 * The browser-only parts (`loadImage`, `drawCrop`, `cropToBlob`) need a real canvas, so unit
 * tests replace them; the crop math is plain and tested as it is.
 */

/** Largest file accepted, as on the server (FR-07.4). */
export const PHOTO_MAX_BYTES = 5 * 1024 * 1024;

/** What the file picker offers and the checks accept. */
export const PHOTO_TYPES = ['image/jpeg', 'image/png', 'image/webp'];

/** Side of the uploaded square in pixels: sharp at the largest size shown (96 px, 3× screens). */
export const UPLOAD_SIZE = 512;

/** Side of the crop viewport's canvas in pixels (CSS scales it down on phones). */
export const VIEWPORT = 300;

/** Largest zoom of the crop. */
export const MAX_ZOOM = 3;

/** Why `file` cannot be used, in the design's words (`copy.md`), or `null` when it can. */
export function photoProblem(file: File): string | null {
  if (!PHOTO_TYPES.includes(file.type)) return 'Use a JPEG, PNG or WebP image.';
  if (file.size > PHOTO_MAX_BYTES) return 'This photo is over 5 MB. Choose a smaller one.';
  return null;
}

/** The square part of the image that is kept, in the image's own pixels. */
export interface Crop {
  x: number;
  y: number;
  size: number;
}

export interface ImageSize {
  width: number;
  height: number;
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}

/** Keeps `crop` inside the image. */
function inside(crop: Crop, image: ImageSize): Crop {
  return {
    size: crop.size,
    x: clamp(crop.x, 0, image.width - crop.size),
    y: clamp(crop.y, 0, image.height - crop.size),
  };
}

/** The largest centred square: zoom 1. */
export function initialCrop(image: ImageSize): Crop {
  const size = Math.min(image.width, image.height);
  return { size, x: (image.width - size) / 2, y: (image.height - size) / 2 };
}

/** How far `crop` is zoomed in: 1 shows the whole short side. */
export function zoomOf(crop: Crop, image: ImageSize): number {
  return Math.min(image.width, image.height) / crop.size;
}

/** `crop` at `zoom` (1–3), around the same centre. */
export function zoomCrop(crop: Crop, image: ImageSize, zoom: number): Crop {
  const size = Math.min(image.width, image.height) / clamp(zoom, 1, MAX_ZOOM);
  const centreX = crop.x + crop.size / 2;
  const centreY = crop.y + crop.size / 2;
  return inside({ size, x: centreX - size / 2, y: centreY - size / 2 }, image);
}

/**
 * `crop` after the image moved by `dx`, `dy` viewport pixels (a drag or an arrow key): the image
 * follows the pointer, so the kept square moves the other way.
 */
export function moveCrop(crop: Crop, image: ImageSize, dx: number, dy: number): Crop {
  const scale = crop.size / VIEWPORT;
  return inside({ size: crop.size, x: crop.x - dx * scale, y: crop.y - dy * scale }, image);
}

/** Opens `file` as an image; rejects when the browser cannot read it. */
export async function loadImage(file: File): Promise<HTMLImageElement> {
  const url = URL.createObjectURL(file);
  try {
    const image = new Image();
    image.src = url;
    await image.decode();
    return image;
  } finally {
    URL.revokeObjectURL(url);
  }
}

/** Draws the `crop` of `image` over the whole `canvas`. */
export function drawCrop(canvas: HTMLCanvasElement, image: HTMLImageElement, crop: Crop): void {
  const context = canvas.getContext('2d');
  if (!context) return;
  context.imageSmoothingQuality = 'high';
  context.drawImage(image, crop.x, crop.y, crop.size, crop.size, 0, 0, canvas.width, canvas.height);
}

function toBlob(canvas: HTMLCanvasElement, type: string): Promise<Blob | null> {
  return new Promise((resolve) => canvas.toBlob(resolve, type, 0.85));
}

/**
 * The `crop` as a compressed square of `UPLOAD_SIZE` pixels (NFR-16): WebP where the browser
 * can write it, otherwise JPEG. Re-drawing also leaves the original's metadata behind.
 */
export async function cropToBlob(image: HTMLImageElement, crop: Crop): Promise<Blob> {
  const canvas = document.createElement('canvas');
  canvas.width = UPLOAD_SIZE;
  canvas.height = UPLOAD_SIZE;
  drawCrop(canvas, image, crop);
  const webp = await toBlob(canvas, 'image/webp');
  if (webp?.type === 'image/webp') return webp;
  const jpeg = await toBlob(canvas, 'image/jpeg');
  if (!jpeg) throw new Error('The browser could not compress the photo.');
  return jpeg;
}
