import type { Schemas } from '@solaris/api-types';
import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../../api/session.ts';
import { appRoutes } from '../../app/router.tsx';
import { PHOTO_MAX_BYTES } from './photo.ts';
import { imageReply, me, reply, requestedPaths, stubApi } from './testing.ts';

// The canvas parts need a real browser: the crop opens a fixed-size image and "compresses" it
// into a small WebP.
const compressed = new Blob(['small-webp'], { type: 'image/webp' });
vi.mock('./photo.ts', async (original) => ({
  ...(await original<typeof import('./photo.ts')>()),
  loadImage: vi.fn(async () => ({ naturalWidth: 800, naturalHeight: 600 })),
  drawCrop: vi.fn(),
  cropToBlob: vi.fn(async () => compressed),
}));

const emptyShelf = { films: [], page: 1, has_more: false };
type Lobby = Schemas['LobbyDto'];
const withPhoto: Lobby = {
  id: '0190e6c0-0000-7000-8000-0000000000d1',
  username: 'deniz',
  favorites: [],
  photo_version: 'v1',
  verified: false,
  sections: { diary: true, reviews: true, lists: true, watchlist: true, stats: true },
};
const withoutPhoto: Lobby = {
  id: '0190e6c0-0000-7000-8000-0000000000d1',
  username: 'deniz',
  favorites: [],
  photo_version: null,
  verified: false,
  sections: { diary: true, reviews: true, lists: true, watchlist: true, stats: true },
};

beforeEach(() => {
  signIn('token');
  // jsdom has no blob URLs.
  vi.stubGlobal(
    'URL',
    Object.assign(URL, { createObjectURL: () => 'blob:photo', revokeObjectURL: vi.fn() }),
  );
});
afterEach(() => {
  signOutLocally();
  vi.unstubAllGlobals();
});

function open(path: string) {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

function file(name: string, type: string, size = 1000) {
  const chosen = new File(['x'], name, { type });
  Object.defineProperty(chosen, 'size', { value: size });
  return chosen;
}

test('FR-07.4: a visitor sees the photo, fetched with their token', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('ece'),
    '/api/profiles/deniz': withPhoto,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
    '/api/profiles/deniz/photo?v=v1': imageReply('image/webp'),
  });
  open('/u/deniz');

  const photo = await screen.findByRole('img', { name: 'deniz’s profile photo' });
  expect(photo).toHaveAttribute('src', 'blob:photo');
  // The photo follows the profile's privacy level, so the request carries the token.
  const call = fetchMock.mock.calls.find(([url]) => String(url).includes('/photo'));
  expect(new Headers(call?.[1]?.headers).get('Authorization')).toBe('Bearer token');
  // A visitor cannot change it.
  expect(
    screen.queryByRole('button', { name: 'Change your profile photo' }),
  ).not.toBeInTheDocument();
});

test('without a photo the default image shows and nothing is fetched', async () => {
  const fetchMock = stubApi({
    '/api/profiles/deniz': withoutPhoto,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
  });
  open('/u/deniz');

  expect(await screen.findByRole('img', { name: 'deniz has no profile photo' })).toHaveTextContent(
    'd',
  );
  expect(requestedPaths(fetchMock).some((path) => path.includes('/photo'))).toBe(false);
});

test('W-PROFILE-02: the owner picks, crops and uploads a compressed photo', async () => {
  let lobby = withoutPhoto;
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
    'PUT /api/profiles/me/photo': { photo_version: 'v2' },
    '/api/profiles/deniz/photo?v=v2': imageReply('image/webp'),
  });
  // The lobby changes after the upload.
  const answer = fetchMock.getMockImplementation()!;
  fetchMock.mockImplementation(async (input, init) =>
    String(input) === '/api/profiles/deniz' ? Response.json(lobby) : answer(input, init),
  );
  const user = userEvent.setup();
  open('/u/deniz');

  await screen.findByRole('button', { name: 'Change your profile photo' });
  await user.upload(screen.getByLabelText('Choose a profile photo'), file('me.png', 'image/png'));
  const dialog = await screen.findByRole('dialog', { name: 'Crop your photo' });
  expect(within(dialog).getByRole('slider', { name: 'Zoom' })).toHaveValue('1');
  lobby = { ...withoutPhoto, photo_version: 'v2' };
  await user.click(within(dialog).getByRole('button', { name: 'Use photo' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Your lobby is saved');
  expect(await screen.findByRole('img', { name: 'deniz’s profile photo' })).toBeInTheDocument();
  const put = fetchMock.mock.calls.find(([, init]) => init?.method === 'PUT');
  // NFR-16: the compressed square is sent, not the chosen file.
  expect(put?.[1]?.body).toBe(compressed);
  expect(new Headers(put?.[1]?.headers).get('Content-Type')).toBe('image/webp');
});

test('SEC-PROF-06: a replaced photo is fetched at its new version’s URL, never the old one', async () => {
  let lobby = withPhoto;
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
    '/api/profiles/deniz/photo?v=v1': imageReply('image/webp'),
    'PUT /api/profiles/me/photo': { photo_version: 'v2' },
    '/api/profiles/deniz/photo?v=v2': imageReply('image/webp'),
  });
  const answer = fetchMock.getMockImplementation()!;
  fetchMock.mockImplementation(async (input, init) =>
    String(input) === '/api/profiles/deniz' ? Response.json(lobby) : answer(input, init),
  );
  const user = userEvent.setup();
  open('/u/deniz');

  await screen.findByRole('img', { name: 'deniz’s profile photo' });
  await user.upload(screen.getByLabelText('Choose a profile photo'), file('me.png', 'image/png'));
  const dialog = await screen.findByRole('dialog', { name: 'Crop your photo' });
  lobby = { ...withPhoto, photo_version: 'v2' };
  await user.click(within(dialog).getByRole('button', { name: 'Use photo' }));

  await waitFor(() =>
    expect(requestedPaths(fetchMock)).toContain('/api/profiles/deniz/photo?v=v2'),
  );
  // The server answers `no-cache`, so the browser asks again on every view; the version in
  // the URL makes a new photo a new address, so the old one is never shown for it.
  const photoPaths = requestedPaths(fetchMock).filter((path) => path.includes('/photo?'));
  expect([...new Set(photoPaths)]).toEqual([
    '/api/profiles/deniz/photo?v=v1',
    '/api/profiles/deniz/photo?v=v2',
  ]);
  expect(photoPaths.at(-1)).toBe('/api/profiles/deniz/photo?v=v2');
});

test('a GIF or a file over 5 MB is refused before cropping, with the design’s text', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': withoutPhoto,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
  });
  const user = userEvent.setup({ applyAccept: false });
  open('/u/deniz');
  const picker = await screen.findByLabelText('Choose a profile photo');

  await user.upload(picker, file('cat.gif', 'image/gif'));
  expect(await screen.findByRole('status')).toHaveTextContent('Use a JPEG, PNG or WebP image.');

  await user.upload(picker, file('big.jpg', 'image/jpeg', PHOTO_MAX_BYTES + 1));
  await waitFor(() =>
    expect(screen.getByRole('status')).toHaveTextContent(
      'This photo is over 5 MB. Choose a smaller one.',
    ),
  );
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(requestedPaths(fetchMock)).not.toContain('PUT /api/profiles/me/photo');
});

test('a failed upload keeps the cropped photo for Try again', async () => {
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz': withoutPhoto,
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
  });
  const answer = fetchMock.getMockImplementation()!;
  let puts = 0;
  fetchMock.mockImplementation(async (input, init) => {
    if (init?.method !== 'PUT') return answer(input, init);
    puts += 1;
    return puts === 1
      ? Response.json({ error: { code: 'internal', message: 'x' } }, { status: 500 })
      : Response.json({ photo_version: 'v2' });
  });
  const user = userEvent.setup();
  open('/u/deniz');

  await user.upload(
    await screen.findByLabelText('Choose a profile photo'),
    file('me.jpg', 'image/jpeg'),
  );
  await user.click(await screen.findByRole('button', { name: 'Use photo' }));
  const alert = await screen.findByRole('alert');
  expect(alert).toHaveTextContent('Couldn’t upload your photo.');

  await user.click(within(alert).getByRole('button', { name: 'Try again' }));

  expect(await screen.findByRole('status')).toHaveTextContent('Your lobby is saved');
  const bodies = fetchMock.mock.calls
    .filter(([, init]) => init?.method === 'PUT')
    .map(([, init]) => init?.body);
  expect(bodies).toEqual([compressed, compressed]);
});

test('the owner removes the photo and gets the default image back', async () => {
  let lobby = withPhoto;
  const fetchMock = stubApi({
    '/api/auth/me': me('deniz'),
    '/api/profiles/deniz/shelves?page=1&sort=watched': emptyShelf,
    '/api/profiles/deniz/photo?v=v1': imageReply('image/png'),
    'DELETE /api/profiles/me/photo': reply(204),
  });
  const answer = fetchMock.getMockImplementation()!;
  fetchMock.mockImplementation(async (input, init) => {
    if (String(input) === '/api/profiles/deniz') return Response.json(lobby);
    if (init?.method === 'DELETE') lobby = withoutPhoto;
    return answer(input, init);
  });
  const user = userEvent.setup();
  open('/u/deniz');

  await user.click(await screen.findByTestId('W-PROFILE-02.remove'));

  expect(await screen.findByRole('status')).toHaveTextContent('Photo removed');
  expect(
    await screen.findByRole('img', { name: 'deniz has no profile photo' }),
  ).toBeInTheDocument();
});
