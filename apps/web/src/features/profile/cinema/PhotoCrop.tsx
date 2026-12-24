import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from 'react';
import { Button, Dialog, Icon } from '../../../design/index.ts';
import {
  type Crop,
  cropToBlob,
  drawCrop,
  initialCrop,
  loadImage,
  MAX_ZOOM,
  moveCrop,
  VIEWPORT,
  zoomCrop,
  zoomOf,
} from '../photo.ts';

const megabytes = (bytes: number) => `${(bytes / 1024 / 1024).toFixed(1)} MB`;

/**
 * W-PROFILE-02.crop: a square crop with a circular mask, a zoom slider and previews at 96, 48
 * and 28 px. Drag or the arrow keys move the image. The crop is compressed in the browser
 * before the upload (NFR-16).
 */
export default function PhotoCrop({
  file,
  onClose,
  onCropped,
  onUnreadable,
}: {
  file: File;
  onClose: () => void;
  onCropped: (photo: Blob) => void;
  onUnreadable: () => void;
}) {
  const [image, setImage] = useState<HTMLImageElement | null>(null);
  const [crop, setCrop] = useState<Crop | null>(null);
  const [busy, setBusy] = useState(false);
  const canvas = useRef<HTMLCanvasElement>(null);
  const previews = useRef<(HTMLCanvasElement | null)[]>([]);
  const drag = useRef<{ x: number; y: number } | null>(null);

  useEffect(() => {
    let alive = true;
    loadImage(file)
      .then((loaded) => {
        if (!alive) return;
        setImage(loaded);
        setCrop(initialCrop({ width: loaded.naturalWidth, height: loaded.naturalHeight }));
      })
      .catch(() => alive && onUnreadable());
    return () => {
      alive = false;
    };
  }, [file, onUnreadable]);

  useEffect(() => {
    if (!image || !crop) return;
    for (const target of [canvas.current, ...previews.current]) {
      if (target) drawCrop(target, image, crop);
    }
  }, [image, crop]);

  const size = image ? { width: image.naturalWidth, height: image.naturalHeight } : null;

  function onKeyDown(event: KeyboardEvent) {
    if (!crop || !size) return;
    const steps: Record<string, [number, number]> = {
      ArrowLeft: [10, 0],
      ArrowRight: [-10, 0],
      ArrowUp: [0, 10],
      ArrowDown: [0, -10],
    };
    const step = steps[event.key];
    if (!step) return;
    event.preventDefault();
    setCrop(moveCrop(crop, size, step[0], step[1]));
  }

  function onPointerMove(event: PointerEvent) {
    if (!drag.current || !crop || !size) return;
    const dx = event.clientX - drag.current.x;
    const dy = event.clientY - drag.current.y;
    drag.current = { x: event.clientX, y: event.clientY };
    setCrop(moveCrop(crop, size, dx, dy));
  }

  async function use() {
    if (!image || !crop) return;
    setBusy(true);
    try {
      onCropped(await cropToBlob(image, crop));
    } catch {
      onUnreadable();
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      title="Crop your photo"
      size="l"
      onClose={onClose}
      testId="W-PROFILE-02.crop"
      actions={
        <>
          <Button variant="secondary" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            loading={busy}
            loadingLabel="Preparing"
            onClick={() => void use()}
            testId="W-PROFILE-02.use"
          >
            Use photo
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4 tablet:flex-row">
        <div className="flex flex-col gap-3">
          <div
            role="img"
            tabIndex={0}
            aria-label="Crop area. Drag or use the arrow keys to move the photo."
            onKeyDown={onKeyDown}
            onPointerDown={(event) => {
              drag.current = { x: event.clientX, y: event.clientY };
              event.currentTarget.setPointerCapture?.(event.pointerId);
            }}
            onPointerMove={onPointerMove}
            onPointerUp={() => (drag.current = null)}
            className="relative aspect-square w-full max-w-75 cursor-grab touch-none overflow-hidden rounded-m bg-surface-0"
          >
            <canvas ref={canvas} width={VIEWPORT} height={VIEWPORT} className="size-full" />
            <span className="pointer-events-none absolute inset-0 rounded-full shadow-[0_0_0_999px_var(--color-scrim-default)] ring-2 ring-text-primary" />
            <span className="pointer-events-none absolute bottom-2 left-3 type-mono-s text-text-primary">
              DRAG TO MOVE · ARROW KEYS
            </span>
          </div>
          <label className="flex items-center gap-2">
            <Icon name="zoom_out" size={20} className="text-text-secondary" />
            <input
              type="range"
              min={1}
              max={MAX_ZOOM}
              step={0.01}
              aria-label="Zoom"
              value={crop && size ? zoomOf(crop, size) : 1}
              onChange={(event) =>
                crop && size && setCrop(zoomCrop(crop, size, Number(event.target.value)))
              }
              className="flex-1 accent-accent-fill"
            />
            <Icon name="zoom_in" size={20} className="text-text-secondary" />
          </label>
        </div>
        <div className="flex flex-col gap-3">
          <span className="type-mono-s text-text-tertiary">PREVIEW</span>
          <div className="flex items-end gap-3" aria-hidden="true">
            {[96, 48, 28].map((side, index) => (
              <canvas
                key={side}
                ref={(element) => {
                  previews.current[index] = element;
                }}
                width={side * 2}
                height={side * 2}
                style={{ width: side, height: side }}
                className="rounded-full bg-surface-2"
              />
            ))}
          </div>
          <p className="type-body-m text-text-secondary [overflow-wrap:anywhere]">
            {file.name} · {megabytes(file.size)} · compressed before upload
          </p>
        </div>
      </div>
    </Dialog>
  );
}
