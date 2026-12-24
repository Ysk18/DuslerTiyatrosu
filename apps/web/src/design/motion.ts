/**
 * The entering motion that CSS alone cannot start: an image once it has loaded, a shelf once it
 * is in view, a page once it is opened. Everything here fails visible: an element is hidden only
 * by the code that also shows it again, and never where the browser cannot animate.
 */

/** `motion.duration.base`, `motion.reduced.base` and `motion.easing.standard` of the tokens. */
export const MOTION = {
  base: 240,
  reducedBase: 120,
  standard: 'cubic-bezier(0.2, 0, 0, 1)',
} as const;

const SHELF_RISE = 16;
const SHELF_STAGGER = 40;
/** From the sixth on, posters come together, so a long shelf is not slower than a short one. */
const SHELF_STAGGERED = 6;
/** The part of a row that is in view when its posters start. */
const SHELF_IN_VIEW = 0.2;
/** A row gets ready this many pixels before it scrolls into the window, so it does not blink. */
const SHELF_LEAD = 24;
/** Posters are never hidden longer than this (ms), however slowly the row comes into view. */
const SHELF_HOLD = 600;

const prefersReducedMotion = () =>
  typeof window.matchMedia === 'function' &&
  window.matchMedia('(prefers-reduced-motion: reduce)').matches;

const canAnimate = (element: Element) => typeof element.animate === 'function';

/** Fades an element in: a crossfade, so reduced motion only makes it shorter. */
function fadeIn(element: Element) {
  if (!canAnimate(element)) return;
  element.animate([{ opacity: 0 }, { opacity: 1 }], {
    duration: prefersReducedMotion() ? MOTION.reducedBase : MOTION.base,
    easing: MOTION.standard,
  });
}

/**
 * Give it to an `<img>` as its `ref`: the picture fades in when it has loaded, instead of
 * appearing from top to bottom. One that is already there (the browser's cache) just stays.
 */
export function fadeInImage(image: HTMLImageElement | null) {
  if (!image || image.complete || !canAnimate(image)) return;
  image.style.opacity = '0';
  const show = (event: Event) => {
    image.removeEventListener('load', show);
    image.removeEventListener('error', show);
    image.style.opacity = '';
    if (event.type === 'load') fadeIn(image);
  };
  image.addEventListener('load', show);
  image.addEventListener('error', show);
}

/** Fades in the page that has just opened (its `main`). Opacity only: sticky parts stay put. */
export function fadeInPage() {
  const page = document.querySelector('main');
  if (page) fadeIn(page);
}

/**
 * W-PROFILE-06.shelves: the posters of a row slide up and fade in, one after the other, when the
 * row comes into view. Until then they are simply shown, so whatever reads the page without
 * scrolling (a test, a screenshot of the whole page) finds them. They are hidden only from the
 * moment the row reaches the window's edge until a fifth of it is in view, at most `SHELF_HOLD`.
 * With reduced motion nothing moves. Returns the clean-up, which leaves every poster shown.
 */
export function enterShelf(row: Element, onEntered?: () => void): () => void {
  if (
    typeof IntersectionObserver === 'undefined' ||
    !canAnimate(row) ||
    prefersReducedMotion() ||
    row.children.length === 0
  ) {
    return () => {};
  }
  let animations: Animation[] = [];
  let timer: ReturnType<typeof setTimeout> | undefined;

  const play = () => {
    clearTimeout(timer);
    observer.disconnect();
    for (const animation of animations) animation.play();
    onEntered?.();
  };
  const hold = () => {
    if (animations.length > 0) return;
    animations = [...row.children].map((poster, index) => {
      const animation = poster.animate(
        [
          { opacity: 0, transform: `translateY(${SHELF_RISE}px)` },
          { opacity: 1, transform: 'none' },
        ],
        {
          duration: MOTION.base,
          delay: Math.min(index, SHELF_STAGGERED - 1) * SHELF_STAGGER,
          easing: MOTION.standard,
          // Hidden while it waits; nothing is left on the poster afterwards.
          fill: 'backwards',
        },
      );
      animation.pause();
      return animation;
    });
    timer = setTimeout(play, SHELF_HOLD);
  };

  const observer = new IntersectionObserver(
    (entries) => {
      const entry = entries.at(-1);
      if (!entry?.isIntersecting) return;
      hold();
      if (entry.intersectionRatio >= SHELF_IN_VIEW) play();
    },
    { threshold: [0, SHELF_IN_VIEW], rootMargin: `0px 0px ${SHELF_LEAD}px` },
  );
  // A row that is in the window already is held before it is painted, so it does not blink.
  const { top, bottom } = row.getBoundingClientRect();
  if (top < window.innerHeight && bottom > 0) hold();
  observer.observe(row);
  return () => {
    clearTimeout(timer);
    observer.disconnect();
    for (const animation of animations) animation.cancel();
  };
}
