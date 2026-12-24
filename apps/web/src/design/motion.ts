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
 * W-PROFILE-06.shelves: the posters of a row slide up and fade in, one after the other, once a
 * fifth of the row is in view. With reduced motion they are simply there. Returns the clean-up,
 * which leaves every poster shown.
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
  const animations = [...row.children].map((poster, index) => {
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
  const observer = new IntersectionObserver(
    (entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      observer.disconnect();
      for (const animation of animations) animation.play();
      onEntered?.();
    },
    { threshold: 0.2 },
  );
  observer.observe(row);
  return () => {
    observer.disconnect();
    for (const animation of animations) animation.cancel();
  };
}
