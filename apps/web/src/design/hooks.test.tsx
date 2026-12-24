import { render } from '@testing-library/react';
import { useLayoutEffect } from 'react';
import { expect, test, vi } from 'vitest';
import { useRetryWhenOnline } from './hooks.ts';

function Section({ failed, retry }: { failed: boolean; retry: () => void }) {
  useRetryWhenOnline(failed, retry);
  return failed ? <p>Failed</p> : null;
}

/** The connection comes back in the moment the page is drawn, before React's later effects. */
function BackOnlineAsDrawn({ failed, retry }: { failed: boolean; retry: () => void }) {
  useLayoutEffect(() => {
    if (failed) window.dispatchEvent(new Event('online'));
  }, [failed]);
  return <Section failed={failed} retry={retry} />;
}

test('a section retries even when the connection is back as its error appears (RR-036)', () => {
  const before = vi.fn();
  const now = vi.fn();
  const { rerender } = render(<BackOnlineAsDrawn failed={false} retry={before} />);
  rerender(<BackOnlineAsDrawn failed retry={now} />);
  expect(now).toHaveBeenCalledTimes(1);
  expect(before).not.toHaveBeenCalled();
});

test('a section that did not fail, or is gone, does not retry (RR-036)', () => {
  const retry = vi.fn();
  const { rerender, unmount } = render(<Section failed={false} retry={retry} />);
  window.dispatchEvent(new Event('online'));
  rerender(<Section failed retry={retry} />);
  unmount();
  window.dispatchEvent(new Event('online'));
  expect(retry).not.toHaveBeenCalled();
});
