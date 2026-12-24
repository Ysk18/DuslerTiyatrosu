import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { screenIs } from '../test/screen.ts';
import { enterShelf, fadeInImage, fadeInPage } from './motion.ts';

// jsdom has no Web Animations and no IntersectionObserver: both are pretended here.
interface FakeAnimation {
  element: Element;
  frames: Keyframe[];
  options: KeyframeAnimationOptions;
  pause: ReturnType<typeof vi.fn>;
  play: ReturnType<typeof vi.fn>;
  cancel: ReturnType<typeof vi.fn>;
}
let animations: FakeAnimation[];
type Seen = { isIntersecting: boolean; intersectionRatio: number };
let inView: ((entries: Seen[]) => void) | null;

beforeEach(() => {
  animations = [];
  inView = null;
  Element.prototype.animate = function (this: Element, frames, options) {
    const animation = {
      element: this,
      frames: frames as Keyframe[],
      options: options as KeyframeAnimationOptions,
      pause: vi.fn(),
      play: vi.fn(),
      cancel: vi.fn(),
    };
    animations.push(animation);
    return animation as unknown as Animation;
  };
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      constructor(listener: typeof inView) {
        inView = listener;
      }
      observe() {}
      disconnect() {}
    },
  );
});
afterEach(() => {
  Reflect.deleteProperty(Element.prototype, 'animate');
  document.body.innerHTML = '';
});

describe('fadeInImage', () => {
  const picture = (complete: boolean) => {
    const image = document.createElement('img');
    Object.defineProperty(image, 'complete', { value: complete });
    return image;
  };

  test('a picture still on its way is hidden and fades in when it has loaded', () => {
    const image = picture(false);
    fadeInImage(image);
    expect(image.style.opacity).toBe('0');
    expect(animations).toHaveLength(0);

    image.dispatchEvent(new Event('load'));
    expect(image.style.opacity).toBe('');
    expect(animations.map((a) => a.element)).toEqual([image]);
  });

  test('one that fails to load is not left hidden', () => {
    const image = picture(false);
    fadeInImage(image);
    image.dispatchEvent(new Event('error'));
    expect(image.style.opacity).toBe('');
    expect(animations).toHaveLength(0);
  });

  test('one that is already there, or a browser without animations, is left alone', () => {
    const ready = picture(true);
    fadeInImage(ready);
    expect(ready.style.opacity).toBe('');

    Reflect.deleteProperty(Element.prototype, 'animate');
    const old = picture(false);
    fadeInImage(old);
    expect(old.style.opacity).toBe('');
  });
});

describe('fadeInPage', () => {
  test('crossfades the main part, shorter with reduced motion', () => {
    document.body.innerHTML = '<header></header><main></main>';
    fadeInPage();
    screenIs({ reducedMotion: true });
    fadeInPage();
    expect(animations.map((a) => a.element.tagName)).toEqual(['MAIN', 'MAIN']);
    expect(animations.map((a) => a.options.duration)).toEqual([240, 120]);
    expect(animations[1].frames).toEqual([{ opacity: 0 }, { opacity: 1 }]);
  });
});

describe('enterShelf (W-PROFILE-06.shelves)', () => {
  /** A row whose top is at `top` in a window 800 px high. */
  const shelf = (posters: number, top = 1200) => {
    const row = document.createElement('div');
    for (let i = 0; i < posters; i += 1) row.append(document.createElement('a'));
    row.getBoundingClientRect = () => new DOMRect(0, top, 600, 250);
    return row;
  };
  const played = () => animations.filter((a) => a.play.mock.calls.length > 0).length;

  beforeEach(() => {
    vi.useFakeTimers();
    vi.stubGlobal('innerHeight', 800);
  });
  afterEach(() => vi.useRealTimers());

  test('Issue 505: a row further down is shown until it comes into view', () => {
    enterShelf(shelf(4));
    inView?.([{ isIntersecting: false, intersectionRatio: 0 }]);
    vi.advanceTimersByTime(60_000);
    expect(animations).toHaveLength(0);
  });

  test('its posters then come 40 ms apart, at most 440 ms in all, once a fifth is in view', () => {
    const entered = vi.fn();
    enterShelf(shelf(8), entered);
    inView?.([{ isIntersecting: true, intersectionRatio: 0.01 }]);
    expect(animations.map((a) => a.options.delay)).toEqual([0, 40, 80, 120, 160, 200, 200, 200]);
    expect(animations.every((a) => a.pause.mock.calls.length === 1)).toBe(true);
    expect(entered).not.toHaveBeenCalled();

    inView?.([{ isIntersecting: true, intersectionRatio: 0.2 }]);
    expect(animations).toHaveLength(8);
    expect(played()).toBe(8);
    vi.advanceTimersByTime(60_000);
    expect(entered).toHaveBeenCalledOnce();
  });

  test('a row that stops at the edge of the window does not stay hidden', () => {
    const entered = vi.fn();
    enterShelf(shelf(3), entered);
    inView?.([{ isIntersecting: true, intersectionRatio: 0.05 }]);
    expect(played()).toBe(0);
    vi.advanceTimersByTime(600);
    expect(played()).toBe(3);
    expect(entered).toHaveBeenCalledOnce();
  });

  test('a row in view from the start is held at once, and shown even if nobody reports it', () => {
    enterShelf(shelf(3, 300));
    expect(animations).toHaveLength(3);
    vi.advanceTimersByTime(600);
    expect(played()).toBe(3);
  });

  test('the clean-up leaves every poster shown', () => {
    enterShelf(shelf(2, 300))();
    expect(animations.every((a) => a.cancel.mock.calls.length === 1)).toBe(true);
    vi.advanceTimersByTime(600);
    expect(played()).toBe(0);
  });

  test('with reduced motion, or without IntersectionObserver, posters are simply there', () => {
    screenIs({ reducedMotion: true });
    enterShelf(shelf(3, 300))();
    screenIs({});
    vi.stubGlobal('IntersectionObserver', undefined);
    enterShelf(shelf(3, 300))();
    expect(animations).toHaveLength(0);
  });
});
