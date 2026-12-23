import { type DragEvent, useEffect, useRef, useState } from 'react';
import { api } from '../../../api/client.ts';
import { ApiError } from '../../../api/errors.ts';
import { Button, cx, useToast } from '../../../design/index.ts';
import { endpoints, failureText } from '../data.ts';
import { PHOTO_TYPES, photoProblem } from '../photo.ts';
import PhotoCrop from './PhotoCrop.tsx';

const SIZES = {
  l: 'size-26 tablet:size-34',
  m: 'size-20',
  s: 'size-10',
} as const;

/**
 * The default photo of a cinema without one: a film reel on the cinema's red, never a grey
 * silhouette (W-PROFILE-05.first-time-empty-lobby).
 */
function Reel() {
  return (
    <svg viewBox="0 0 100 100" aria-hidden="true" className="size-full">
      <circle cx="50" cy="50" r="50" className="fill-accent-fill" />
      <g className="fill-surface-0">
        <circle cx="50" cy="25" r="11" />
        <circle cx="26" cy="43" r="11" />
        <circle cx="74" cy="43" r="11" />
        <circle cx="35" cy="71" r="11" />
        <circle cx="65" cy="71" r="11" />
        <circle cx="50" cy="50" r="5" />
      </g>
    </svg>
  );
}

/**
 * A user's profile photo in a ring, or the default reel. The photo follows the profile's
 * privacy level, so it is read through the API with the session (not a plain `<img src>`).
 */
export function ProfilePhoto({
  username,
  version,
  size = 'l',
  local,
}: {
  username: string;
  version: string | null | undefined;
  size?: keyof typeof SIZES;
  /** A photo picked here and not saved yet (edit mode). */
  local?: string | null;
}) {
  const [loaded, setLoaded] = useState<{ key: string; url: string } | null>(null);
  const key = `${username}#${version}`;

  useEffect(() => {
    if (!version) return;
    const controller = new AbortController();
    let url: string | null = null;
    api<Blob>(endpoints.photo(username, version), { answer: 'blob', signal: controller.signal })
      .then((blob) => {
        url = URL.createObjectURL(blob);
        setLoaded({ key, url });
      })
      .catch(() => {
        // The default image stays.
      });
    return () => {
      controller.abort();
      if (url) URL.revokeObjectURL(url);
    };
  }, [username, version, key]);

  const src = local ?? (version && loaded?.key === key ? loaded.url : null);
  return (
    <span
      className={cx(
        'block shrink-0 overflow-hidden rounded-full p-1 ring-2 ring-accent-fill',
        SIZES[size],
      )}
    >
      {src ? (
        <img
          src={src}
          alt={`${username}’s profile photo`}
          className="size-full rounded-full object-cover"
        />
      ) : (
        <span
          role="img"
          aria-label={`${username} has no profile photo`}
          className="block size-full overflow-hidden rounded-full"
        >
          <Reel />
        </span>
      )}
    </span>
  );
}

type Upload = { status: 'idle' } | { status: 'uploading' } | { status: 'failed'; photo: Blob };

/**
 * The owner's photo (W-PROFILE-02): the photo is a button that opens the file picker, and in
 * edit mode a drop target too. A picked image is cropped and compressed (NFR-16) before the
 * upload; the page stays usable meanwhile. A failed upload keeps the cropped photo for Try again.
 */
export function OwnerPhoto({
  username,
  version,
  editing,
  onChanged,
}: {
  username: string;
  version: string | null | undefined;
  editing: boolean;
  onChanged: (version: string | null) => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  const toast = useToast();
  const [file, setFile] = useState<File | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [dragging, setDragging] = useState(false);
  const [upload, setUpload] = useState<Upload>({ status: 'idle' });
  const [preview, setPreview] = useState<string | null>(null);

  function pick(picked: File | undefined | null) {
    if (!picked) return;
    const reason = photoProblem(picked);
    setProblem(reason);
    if (!reason) setFile(picked);
  }

  async function send(photo: Blob) {
    setUpload({ status: 'uploading' });
    const url = URL.createObjectURL(photo);
    setPreview(url);
    try {
      const saved = await api<{ photo_version: string }>(endpoints.myPhoto, {
        method: 'PUT',
        file: photo,
      });
      setUpload({ status: 'idle' });
      onChanged(saved.photo_version);
    } catch (error) {
      setPreview(null);
      if (error instanceof ApiError && error.status < 500 && error.code !== 'network') {
        setUpload({ status: 'idle' });
        setProblem(failureText(error, 'Couldn’t upload your photo. Try again.'));
      } else {
        setUpload({ status: 'failed', photo });
      }
    }
  }

  async function remove() {
    try {
      await api(endpoints.myPhoto, { method: 'DELETE' });
      setPreview(null);
      onChanged(null);
      toast.show({ message: 'Photo removed', tone: 'success' });
    } catch {
      toast.show({ message: 'Couldn’t remove your photo. Try again.', tone: 'error' });
    }
  }

  function onDrop(event: DragEvent) {
    event.preventDefault();
    setDragging(false);
    pick(event.dataTransfer.files[0]);
  }

  return (
    <div className="relative flex flex-col items-center gap-2">
      {editing ? (
        // In edit mode the photo is a drop target; the Change photo pill below is its button.
        <div
          onDragOver={(event) => {
            event.preventDefault();
            setDragging(true);
          }}
          onDragLeave={() => setDragging(false)}
          onDrop={onDrop}
          className={cx(
            'relative rounded-full outline-2 outline-offset-2 outline-accent-text outline-dashed',
            upload.status === 'uploading' && 'opacity-70',
          )}
        >
          <ProfilePhoto username={username} version={version} local={preview} />
          {upload.status === 'uploading' && (
            <span className="absolute inset-0 grid place-items-center rounded-full bg-scrim-default type-label-m text-text-primary">
              Uploading…
            </span>
          )}
        </div>
      ) : (
        <button
          type="button"
          aria-label="Change your profile photo"
          aria-describedby="photo-hint"
          onClick={() => input.current?.click()}
          className={cx('relative rounded-full', upload.status === 'uploading' && 'opacity-70')}
        >
          <ProfilePhoto username={username} version={version} local={preview} />
          {upload.status === 'uploading' && (
            <span className="absolute inset-0 grid place-items-center rounded-full bg-scrim-default type-label-m text-text-primary">
              Uploading…
            </span>
          )}
        </button>
      )}
      <span id="photo-hint" className="sr-only">
        JPEG, PNG or WebP, up to 5 MB.{editing ? ' You can also drop an image on the photo.' : ''}
      </span>
      <input
        ref={input}
        type="file"
        accept={PHOTO_TYPES.join(',')}
        aria-label="Choose a profile photo"
        className="hidden"
        onChange={(event) => {
          pick(event.target.files?.[0]);
          event.target.value = '';
        }}
      />
      {editing && (
        // Above the photo and its dashed ring, which are positioned too (WPR-024).
        <div className="relative z-10 -mt-6 flex max-w-40 flex-wrap justify-center gap-1">
          <Button
            size="s"
            variant="secondary"
            icon={dragging ? 'download' : 'photo_camera'}
            aria-describedby="photo-hint"
            onClick={() => input.current?.click()}
            className="h-8 rounded-full! px-3 type-label-m"
          >
            {dragging ? 'Drop to change photo' : 'Change photo'}
          </Button>
          {version && (
            <Button
              size="s"
              variant="ghost"
              testId="W-PROFILE-02.remove"
              onClick={() => void remove()}
              className="h-8 rounded-full! px-3 type-label-m"
            >
              Remove photo
            </Button>
          )}
        </div>
      )}
      {problem && (
        <p role="alert" className="max-w-56 text-center type-body-m text-danger-text">
          {problem}
        </p>
      )}
      {upload.status === 'failed' && (
        <p
          role="alert"
          className="flex max-w-56 flex-col items-center gap-1 text-center type-body-m text-danger-text"
        >
          Couldn’t upload your photo. Try again.
          <Button size="s" variant="secondary" onClick={() => void send(upload.photo)}>
            Try again
          </Button>
        </p>
      )}
      {file && (
        <PhotoCrop
          file={file}
          onClose={() => setFile(null)}
          onCropped={(photo) => {
            setFile(null);
            void send(photo);
          }}
          onUnreadable={() => {
            setFile(null);
            setProblem('Couldn’t read this image. Use a JPEG, PNG or WebP image.');
          }}
        />
      )}
    </div>
  );
}
