import { act, render, screen } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signOutLocally } from '../api/session.ts';
import { screenIs } from '../test/screen.ts';
import { appRoutes } from './router.tsx';

// #397: a page opened from far down another one starts at its top.

const PATHS = [
  'one',
  'two',
  'twins',
  'twins/:id',
  'twins/:id/message',
  'admin/verification',
  'admin/verification/:id',
];

let scrollTo: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
  scrollTo = vi.spyOn(window, 'scrollTo').mockImplementation(() => {});
});
afterEach(() => {
  scrollTo.mockRestore();
  signOutLocally();
});

/** The app's real root (what surrounds every page, full-screen ones too) around plain pages. */
async function open(path: string, width = 1440) {
  screenIs({ width });
  const [root] = appRoutes;
  const router = createMemoryRouter(
    [
      {
        path: root.path,
        element: root.element,
        children: PATHS.map((page) => ({ path: page, element: <h1>{page}</h1> })),
      },
    ],
    { initialEntries: [path] },
  );
  render(<RouterProvider router={router} />);
  await screen.findByRole('heading');
  return (to: string | number) =>
    act(async () => {
      await (typeof to === 'number' ? router.navigate(to) : router.navigate(to));
    });
}

test('a new page opens at the top', async () => {
  const go = await open('/one');
  expect(scrollTo).not.toHaveBeenCalled();

  await go('/two');

  expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 0);
});

test('Back, a filter in the address and a link to a part of a page keep the place', async () => {
  const go = await open('/one');

  await go('/one?genre=18');
  expect(scrollTo).not.toHaveBeenCalled();

  await go('/two#reviews');
  expect(scrollTo).not.toHaveBeenCalled();

  await go(-1);
  expect(scrollTo).not.toHaveBeenCalled();
});

test('a detail that opens beside its list keeps the place in the list', async () => {
  const go = await open('/twins');

  await go('/twins/u-1');
  await go('/twins/u-2');
  await go('/twins');
  expect(scrollTo).not.toHaveBeenCalled();

  await go('/twins/u-1/message');
  expect(scrollTo).toHaveBeenCalledTimes(1);

  await go('/admin/verification');
  expect(scrollTo).toHaveBeenCalledTimes(2);
  await go('/admin/verification/a-1');
  expect(scrollTo).toHaveBeenCalledTimes(2);
});

test("a twin's detail that replaces the list opens at the top", async () => {
  const go = await open('/twins', 390);

  await go('/twins/u-1');

  expect(scrollTo).toHaveBeenCalledExactlyOnceWith(0, 0);
});
