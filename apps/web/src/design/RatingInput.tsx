import { type KeyboardEvent, useRef } from 'react';
import { Button } from './Button.tsx';
import { cx } from './cx.ts';
import { Icon } from './Icon.tsx';

const STARS = [1, 2, 3, 4, 5];

const SIZES = { inline: 24, large: 40, quick: 20 } as const;

/**
 * C-RATING-INPUT: 0.5–5 stars. A slider read as "4.5 stars"; 1–5 keys set full stars, Shift
 * with a number the half below, arrows step by a half. Each half star is its own target: the
 * left half gives the half (`<testId>.stars-3-5`, "3.5 stars"), the right half the full star
 * (`<testId>.stars-4`); a second tap on the full star gives the half below it. The targets are
 * inside the stars they set (nothing lies over the slider). `clearable` adds Clear.
 */
export function RatingInput({
  value,
  onChange,
  size = 'inline',
  label = 'Rating',
  disabled = false,
  clearable = false,
  testId,
}: {
  value: number | null;
  onChange: (value: number | null) => void;
  size?: 'inline' | 'large' | 'quick';
  label?: string;
  disabled?: boolean;
  /** A Clear button after the stars (`<testId>.clear`), off while not rated. */
  clearable?: boolean;
  testId?: string;
}) {
  const slider = useRef<HTMLDivElement>(null);
  const glyph = SIZES[size];
  const set = (next: number) => {
    if (!disabled) onChange(Math.min(5, Math.max(0.5, next)));
  };

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const digit = /^Digit([1-5])$/.exec(event.code)?.[1] ?? /^[1-5]$/.exec(event.key)?.[0];
    if (digit) {
      event.preventDefault();
      set(Number(digit) - (event.shiftKey ? 0.5 : 0));
      return;
    }
    const steps: Record<string, number> = {
      ArrowRight: 0.5,
      ArrowUp: 0.5,
      ArrowLeft: -0.5,
      ArrowDown: -0.5,
    };
    if (event.key in steps) {
      event.preventDefault();
      set((value ?? 0) + steps[event.key]);
    } else if (event.key === 'Home') {
      event.preventDefault();
      set(0.5);
    } else if (event.key === 'End') {
      event.preventDefault();
      set(5);
    }
  }

  return (
    <div className="inline-flex shrink-0 items-center gap-2" data-testid={testId}>
      <div
        ref={slider}
        role="slider"
        tabIndex={disabled ? -1 : 0}
        aria-label={label}
        aria-valuemin={0.5}
        aria-valuemax={5}
        aria-valuenow={value ?? undefined}
        aria-valuetext={value ? `${value} stars` : 'Not rated'}
        aria-disabled={disabled || undefined}
        onKeyDown={onKeyDown}
        className="flex rounded-s text-warning-text"
      >
        {STARS.map((star) => {
          const fill = value === null ? 0 : value >= star ? 1 : value >= star - 0.5 ? 0.5 : 0;
          return (
            <span
              key={star}
              className={cx(
                'relative grid place-items-center',
                size === 'large' ? 'size-12' : 'size-11',
              )}
            >
              <Icon name="star" size={glyph} className="text-outline-strong" />
              {fill > 0 && (
                <span
                  aria-hidden="true"
                  className="absolute inset-0 grid place-items-center overflow-hidden"
                  style={fill === 0.5 ? { clipPath: 'inset(0 50% 0 0)' } : undefined}
                >
                  <Icon name="star" filled size={glyph} />
                </span>
              )}
              {/* The two halves of this star: the half on the left, the whole on the right. */}
              {[star - 0.5, star].map((stars) => (
                <button
                  key={stars}
                  type="button"
                  tabIndex={-1}
                  aria-label={`${stars} stars`}
                  data-testid={
                    testId ? `${testId}.stars-${String(stars).replace('.', '-')}` : undefined
                  }
                  disabled={disabled}
                  onClick={() => {
                    set(stars === star && value === star ? star - 0.5 : stars);
                    slider.current?.focus();
                  }}
                  className={cx(
                    'absolute inset-y-0 w-1/2 cursor-pointer',
                    stars === star ? 'right-0' : 'left-0',
                  )}
                />
              ))}
            </span>
          );
        })}
      </div>
      {clearable && (
        <Button
          variant="ghost"
          size="s"
          testId={testId ? `${testId}.clear` : undefined}
          aria-disabled={value === null || disabled || undefined}
          onClick={() => value !== null && !disabled && onChange(null)}
        >
          Clear
        </Button>
      )}
    </div>
  );
}

/** Stars to read only ("★ 4.5"), for a rating shown, not given. */
export function RatingStars({ value, size = 16 }: { value: number; size?: number }) {
  return (
    <span role="img" aria-label={`${value} stars`} className="inline-flex text-warning-text">
      {STARS.map((star) => (
        <Icon
          key={star}
          name={value >= star - 0.5 ? (value >= star ? 'star' : 'star_half') : 'star'}
          filled={value >= star - 0.5}
          size={size}
          className={value >= star - 0.5 ? undefined : 'text-outline-strong'}
        />
      ))}
    </span>
  );
}
