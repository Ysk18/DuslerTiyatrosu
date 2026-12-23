import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test, vi } from 'vitest';
import { empty, fakeApi, json, user } from '../../../test/api.ts';
import { photo, photoIn, photoUrls } from '../../../test/photo.ts';
import { renderApp } from '../../../test/render.tsx';
import { cinemaRoutes, lobby } from '../testData.ts';

// The crop needs a real canvas, which jsdom does not have: the picked file is the cropped photo.
vi.mock('./PhotoCrop.tsx', () => ({
  default: ({ file, onCropped }: { file: File; onCropped: (photo: Blob) => void }) => (
    <button type="button" onClick={() => onCropped(file)}>
      Use this photo
    </button>
  ),
}));

afterEach(() => vi.unstubAllGlobals());

// #431: the top bar follows my photo without a reload.
test('an uploaded photo shows in the top bar at once, and a removed one goes away', async () => {
  const calls = fakeApi({
    ...cinemaRoutes('ada'),
    'GET /api/profiles/ada': json(lobby({ id: user().id, username: 'ada' })),
    'PUT /api/profiles/me/photo': json({ photo_version: 'v2' }),
    'DELETE /api/profiles/me/photo': empty(204),
    'GET /api/profiles/ada/photo?v=v2': photo,
  });
  photoUrls();
  renderApp('/u/ada', { as: user() });

  const picker = await screen.findByLabelText('Choose a profile photo');
  const menu = screen.getByTestId('W-SYSTEM-05.user-menu');
  expect(photoIn(menu)).toBeNull();

  await userEvent.upload(picker, new File(['x'], 'me.png', { type: 'image/png' }));
  await userEvent.click(screen.getByRole('button', { name: 'Use this photo' }));

  await waitFor(() => expect(photoIn(menu)).toHaveAttribute('src', 'blob:photo'));
  expect(calls.count('GET /api/profiles/ada/photo?v=v2')).toBeGreaterThan(0);

  await userEvent.click(screen.getByTestId('W-PROFILE-05.edit-cinema'));
  await userEvent.click(screen.getByTestId('W-PROFILE-02.remove'));

  await waitFor(() => expect(photoIn(menu)).toBeNull());
  expect(menu).toHaveTextContent('A');
});
