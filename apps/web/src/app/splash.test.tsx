import { act, render } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { signIn, signOutLocally } from '../api/session.ts';
import { Splash } from './splash.ts';

const splash = () => document.getElementById('splash');

beforeEach(() => {
  vi.useFakeTimers();
  document.body.insertAdjacentHTML('beforeend', '<div id="splash"></div>');
});
afterEach(() => {
  vi.useRealTimers();
  splash()?.remove();
  window.history.replaceState(null, '', '/');
  signOutLocally();
});

// First in the file: the session is unknown only until something answers.
test('on / the mark stays until the session is known, then goes', () => {
  render(<Splash />);
  expect(splash()).not.toHaveAttribute('data-leaving');

  act(() => signIn('token'));
  expect(splash()).toHaveAttribute('data-leaving');
  vi.runAllTimers();
  expect(splash()).toBeNull();
});

test('any other page is not held back', () => {
  window.history.replaceState(null, '', '/coming-soon');
  render(<Splash />);
  expect(splash()).toHaveAttribute('data-leaving');
});
