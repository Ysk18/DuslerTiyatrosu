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
let inView: ((entries: { isIntersecting: boolean }[]) => void) | null;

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
  const shelf = (posters: number) => {
    const row = document.createElement('div');
    for (let i = 0; i < posters; i += 1) row.append(document.createElement('a'));
    return row;
  };

  test('posters wait until the row is in view, then come 40 ms apart, at most 440 ms in all', () => {
    const entered = vi.fn();
    enterShelf(shelf(8), entered);
    expect(animations.map((a) => a.options.delay)).toEqual([0, 40, 80, 120, 160, 200, 200, 200]);
    expect(animations.every((a) => a.pause.mock.calls.length === 1)).toBe(true);

    inView?.([{ isIntersecting: false }]);
    expect(entered).not.toHaveBeenCalled();
    inView?.([{ isIntersecting: true }]);
    expect(entered).toHaveBeenCalledOnce();
    expect(animations.every((a) => a.play.mock.calls.length === 1)).toBe(true);
  });

  test('the clean-up leaves every poster shown', () => {
    enterShelf(shelf(2))();
    expect(animations.every((a) => a.cancel.mock.calls.length === 1)).toBe(true);
  });

  test('with reduced motion, or without IntersectionObserver, posters are simply there', () => {
    screenIs({ reducedMotion: true });
    enterShelf(shelf(3))();
    screenIs({});
    vi.stubGlobal('IntersectionObserver', undefined);
    enterShelf(shelf(3))();
    expect(animations).toHaveLength(0);
  });
});
