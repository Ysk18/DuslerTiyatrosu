import type { Schemas } from '@solaris/api-types';
import { useEffect, useRef, useState } from 'react';
import { api } from '../../api/client.ts';
import { ApiError } from '../../api/errors.ts';
import { CropDialog } from './CropDialog.tsx';
import { failureText, paths } from './data.ts';
import { PHOTO_TYPES, photoProblem } from './photo.ts';
import { buttonStyles } from './styles.ts';

const SIZES = {
  lg: 'h-24 w-24 text-4xl',
  md: 'h-12 w-12 text-xl',
  sm: 'h-7 w-7 text-xs',
};

/**
 * A user's profile photo (FR-07.4) in a circle, or the default image: their first letter on the
 * cinema's red. The photo follows the profile's privacy level, so it is fetched with the API
 * client (which sends the token) and shown from a blob URL, never with a bare `<img src>`.
 */
export function ProfilePhoto({
  username,
  version,
  size = 'lg',
}: {
  username: string;
  /** The lobby's `photo_version`; `null` shows the default image without asking the server. */
  version: string | null | undefined;
  size?: keyof typeof SIZES;
}) {
  const [src, setSrc] = useState<string | null>(null);

  useEffect(() => {
    if (!version) return;
    const controller = new AbortController();
    let url: string | null = null;
    api<Blob>(paths.photo(username, version), { answer: 'blob', signal: controller.signal })
      .then((image) => {
        url = URL.createObjectURL(image);
        setSrc(url);
      })
      .catch(() => {
        // Gone or hidden meanwhile: the default image stays.
      });
    return () => {
      controller.abort();
      if (url) URL.revokeObjectURL(url);
      setSrc(null);
    };
  }, [username, version]);

  const frame = `${SIZES[size]} shrink-0 rounded-full ring-2 ring-rose-900/60`;
  if (version && src) {
    return (
      <img src={src} alt={`${username}’s profile photo`} className={`${frame} object-cover`} />
    );
  }
  return (
    <span
      role="img"
      aria-label={`${username} has no profile photo`}
      className={`${frame} flex items-center justify-center bg-gradient-to-br from-rose-700 to-rose-950 font-bold text-rose-50 uppercase`}
    >
      {username.charAt(0)}
    </span>
  );
}

type Upload =
  | { status: 'idle' }
  | { status: 'uploading'; controller: AbortController }
  | { status: 'failed'; photo: Blob };

/**
 * The owner's photo in their lobby (W-PROFILE-02): the photo is a button that opens the file
 * picker, and a drop target. A chosen file is checked, cropped and compressed, then uploaded
 * while the page stays usable ("Cancel upload"). A failed upload keeps the cropped photo for
 * "Try again"; the old photo stays until the new one is saved.
 */
export function PhotoEditor({
  username,
  version,
  onChanged,
  showToast,
}: {
  username: string;
  version: string | null | undefined;
  onChanged: () => void;
  showToast: (text: string) => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  const [cropping, setCropping] = useState<File | null>(null);
  const [dragging, setDragging] = useState(false);
  const [upload, setUpload] = useState<Upload>({ status: 'idle' });
  const [removing, setRemoving] = useState(false);

  function choose(file: File | undefined) {
    if (!file) return;
    const problem = photoProblem(file);
    if (problem) {
      showToast(problem);
      return;
    }
    setCropping(file);
  }

  async function send(photo: Blob) {
    const controller = new AbortController();
    setUpload({ status: 'uploading', controller });
    try {
      await api<Schemas['PhotoSaved']>(paths.myPhoto, {
        method: 'PUT',
        file: photo,
        signal: controller.signal,
      });
      setUpload({ status: 'idle' });
      showToast('Your lobby is saved');
      onChanged();
    } catch (error) {
      if (controller.signal.aborted) {
        setUpload({ status: 'idle' });
      } else if (error instanceof ApiError && error.status < 500 && error.code !== 'network') {
        // The server refused this photo: trying it again would not help.
        setUpload({ status: 'idle' });
        showToast(failureText(error, 'Couldn’t upload your photo. Try again.'));
      } else {
        setUpload({ status: 'failed', photo });
      }
    }
  }

  async function remove() {
    setRemoving(true);
    try {
      await api(paths.myPhoto, { method: 'DELETE' });
      showToast('Photo removed');
      onChanged();
    } catch (error) {
      showToast(failureText(error, 'Couldn’t remove your photo. Try again.'));
    } finally {
      setRemoving(false);
    }
  }

  const uploading = upload.status === 'uploading';

  return (
    <div className="flex flex-col items-center gap-2">
      <button
        type="button"
        aria-label="Change your profile photo"
        aria-describedby="photo-hint"
        disabled={uploading}
        onClick={() => input.current?.click()}
        onDragOver={(event) => {
          event.preventDefault();
          setDragging(true);
        }}
        onDragLeave={() => setDragging(false)}
        onDrop={(event) => {
          event.preventDefault();
          setDragging(false);
          choose(event.dataTransfer.files[0]);
        }}
        className={`relative rounded-full focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-rose-400 ${
          dragging ? 'ring-4 ring-rose-400' : ''
        }`}
      >
        <ProfilePhoto username={username} version={version} />
        {uploading && (
          <span className="absolute inset-0 flex items-center justify-center rounded-full bg-black/60 text-xs">
            Uploading…
          </span>
        )}
      </button>
      <span id="photo-hint" className="sr-only">
        JPEG, PNG or WebP, up to 5 MB. You can also drop an image on the photo.
      </span>
      <input
        ref={input}
        type="file"
        accept={PHOTO_TYPES.join(',')}
        className="hidden"
        aria-label="Choose a profile photo"
        onChange={(event) => {
          choose(event.target.files?.[0]);
          event.target.value = '';
        }}
      />
      {uploading && (
        <button
          type="button"
          onClick={() => upload.controller.abort()}
          className={buttonStyles.quiet}
        >
          Cancel upload
        </button>
      )}
      {upload.status === 'failed' && (
        <div role="alert" className="flex flex-col items-center gap-1 text-sm text-rose-300">
          Couldn’t upload your photo.
          <button
            type="button"
            onClick={() => void send(upload.photo)}
            className={buttonStyles.secondary}
          >
            Try again
          </button>
        </div>
      )}
      {version && upload.status === 'idle' && (
        <button
          type="button"
          data-testid="W-PROFILE-02.remove"
          onClick={() => void remove()}
          disabled={removing}
          className={buttonStyles.quiet}
        >
          Remove photo
        </button>
      )}
      {cropping && (
        <CropDialog
          file={cropping}
          onCancel={() => setCropping(null)}
          onUse={(photo) => {
            setCropping(null);
            void send(photo);
          }}
        />
      )}
    </div>
  );
}
