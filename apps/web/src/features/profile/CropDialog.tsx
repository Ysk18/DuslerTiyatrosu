import { useEffect, useRef, useState } from 'react';
import { Dialog } from './parts.tsx';
import {
  type Crop,
  type ImageSize,
  MAX_ZOOM,
  VIEWPORT,
  cropToBlob,
  drawCrop,
  initialCrop,
  loadImage,
  moveCrop,
  zoomCrop,
  zoomOf,
} from './photo.ts';
import { buttonStyles } from './styles.ts';

/** Sizes of the round previews (W-PROFILE-02.crop): lobby, rows, chips. */
const PREVIEWS = [96, 48, 28];

/** How far an arrow key moves the image, in viewport pixels. */
const KEY_STEP = 10;

const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-KEY_STEP, 0],
  ArrowRight: [KEY_STEP, 0],
  ArrowUp: [0, -KEY_STEP],
  ArrowDown: [0, KEY_STEP],
};

type Loaded =
  | { status: 'loading' }
  | { status: 'failed' }
  | { status: 'ready'; image: HTMLImageElement; size: ImageSize };

/**
 * "Crop your photo" (W-PROFILE-02.crop, .crop-phone): a square crop shown through a round mask,
 * a zoom slider, dragging or arrow keys to move the image, and round previews at the sizes the
 * photo appears in. "Use photo" hands over the compressed square (NFR-16).
 */
export function CropDialog({
  file,
  onCancel,
  onUse,
}: {
  file: File;
  onCancel: () => void;
  onUse: (photo: Blob) => void;
}) {
  const [loaded, setLoaded] = useState<Loaded>({ status: 'loading' });
  const [crop, setCrop] = useState<Crop | null>(null);
  const [busy, setBusy] = useState(false);
  const viewport = useRef<HTMLCanvasElement>(null);
  const previews = useRef<(HTMLCanvasElement | null)[]>([]);
  const drag = useRef<{ x: number; y: number } | null>(null);

  useEffect(() => {
    let current = true;
    loadImage(file)
      .then((image) => {
        if (!current) return;
        const size = { width: image.naturalWidth, height: image.naturalHeight };
        setLoaded({ status: 'ready', image, size });
        setCrop(initialCrop(size));
      })
      .catch(() => {
        if (current) setLoaded({ status: 'failed' });
      });
    return () => {
      current = false;
    };
  }, [file]);

  useEffect(() => {
    if (loaded.status !== 'ready' || !crop) return;
    for (const canvas of [viewport.current, ...previews.current]) {
      if (canvas) drawCrop(canvas, loaded.image, crop);
    }
  }, [loaded, crop]);

  if (loaded.status !== 'ready' || !crop) {
    return (
      <Dialog title="Crop your photo" onClose={onCancel}>
        {loaded.status === 'failed' ? (
          <p role="alert">Couldn't read this image. Use a JPEG, PNG or WebP image.</p>
        ) : (
          <p className="text-neutral-400">Opening the photo…</p>
        )}
        <div className="mt-5 flex justify-end">
          <button type="button" onClick={onCancel} className={buttonStyles.secondary}>
            Cancel
          </button>
        </div>
      </Dialog>
    );
  }

  const { image, size } = loaded;
  const move = (dx: number, dy: number) => setCrop((now) => now && moveCrop(now, size, dx, dy));

  async function use() {
    setBusy(true);
    try {
      onUse(await cropToBlob(image, crop as Crop));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog title="Crop your photo" onClose={onCancel}>
      <div className="flex flex-col items-center gap-4">
        <div className="relative w-full max-w-[300px] overflow-hidden rounded-md">
          <canvas
            ref={viewport}
            width={VIEWPORT}
            height={VIEWPORT}
            tabIndex={0}
            aria-label="Photo position. Drag it, or use the arrow keys to move it."
            className="block aspect-square w-full cursor-move touch-none bg-neutral-950 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-rose-400"
            onKeyDown={(event) => {
              const step = ARROWS[event.key];
              if (!step) return;
              event.preventDefault();
              move(step[0], step[1]);
            }}
            onPointerDown={(event) => {
              event.currentTarget.setPointerCapture?.(event.pointerId);
              drag.current = { x: event.clientX, y: event.clientY };
            }}
            onPointerMove={(event) => {
              if (!drag.current) return;
              // The canvas is drawn at VIEWPORT pixels and may be shown smaller.
              const scale = VIEWPORT / event.currentTarget.clientWidth || 1;
              move(
                (event.clientX - drag.current.x) * scale,
                (event.clientY - drag.current.y) * scale,
              );
              drag.current = { x: event.clientX, y: event.clientY };
            }}
            onPointerUp={() => {
              drag.current = null;
            }}
          />
          {/* The round mask: what stays outside the circle is dimmed. */}
          <div
            aria-hidden="true"
            className="pointer-events-none absolute inset-0 rounded-full shadow-[0_0_0_9999px_rgba(0,0,0,0.55)]"
          />
        </div>
        <label className="flex w-full max-w-[300px] items-center gap-3 text-sm">
          Zoom
          <input
            type="range"
            min={1}
            max={MAX_ZOOM}
            step={0.01}
            value={zoomOf(crop, size)}
            onChange={(event) => setCrop(zoomCrop(crop, size, Number(event.target.value)))}
            className="flex-1 accent-rose-500"
          />
        </label>
        <div className="flex items-end gap-4" aria-label="Previews" role="group">
          {PREVIEWS.map((side, n) => (
            <canvas
              key={side}
              ref={(canvas) => {
                previews.current[n] = canvas;
              }}
              width={side * 2}
              height={side * 2}
              style={{ width: side, height: side }}
              aria-hidden="true"
              className="rounded-full bg-neutral-800"
            />
          ))}
        </div>
      </div>
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" onClick={onCancel} className={buttonStyles.secondary}>
          Cancel
        </button>
        <button
          type="button"
          onClick={() => void use()}
          disabled={busy}
          className={buttonStyles.primary}
        >
          {busy ? 'Preparing…' : 'Use photo'}
        </button>
      </div>
    </Dialog>
  );
}
