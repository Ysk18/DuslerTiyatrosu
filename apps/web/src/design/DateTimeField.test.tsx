import { fireEvent, render, screen, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { DateTimeField } from './DateTimeField.tsx';
import { parseDateText, parseTimeText } from './dateText.ts';

// Friday 20 November 2026, 14:00 local time.
const NOW = new Date(2026, 10, 20, 14, 0);

afterEach(() => vi.useRealTimers());

function Harness({
  initial = '2026-11-20T21:00',
  onValue,
}: {
  initial?: string;
  onValue?: (value: string) => void;
}) {
  const [value, setValue] = useState(initial);
  return (
    <DateTimeField
      label="Film starts"
      value={value}
      onChange={(next) => {
        setValue(next);
        onValue?.(next);
      }}
      min={NOW}
      max={new Date(2027, 4, 19, 23, 59)}
      testId="X.starts"
    />
  );
}

describe('parseDateText', () => {
  test.each([
    ['20 Nov', { date: '2026-11-20' }],
    ['Fri 20 Nov 2026', { date: '2026-11-20' }],
    ['3 jan', { date: '2027-01-03' }],
    ['20/11/2026', { date: '2026-11-20' }],
    ['2026-12-01', { date: '2026-12-01' }],
    ['2026-12-01T19:30', { date: '2026-12-01', time: '19:30' }],
    ['15 Jan 2027 20:00', { date: '2027-01-15', time: '20:00' }],
    ['fri', { date: '2026-11-20' }],
    ['mon', { date: '2026-11-23' }],
    ['tomorrow', { date: '2026-11-21' }],
  ])('%s', (text, expected) => {
    expect(parseDateText(text, NOW)).toEqual(expected);
  });

  test('looking back, a day without its year is the last one that has passed', () => {
    expect(parseDateText('3 Dec', NOW, { past: true })).toEqual({ date: '2025-12-03' });
    expect(parseDateText('3 Nov', NOW, { past: true })).toEqual({ date: '2026-11-03' });
    expect(parseDateText('yesterday', NOW, { past: true })).toEqual({ date: '2026-11-19' });
  });

  test('nonsense is not a date', () => {
    expect(parseDateText('soon', NOW)).toBeNull();
    expect(parseDateText('31 Feb 2027', NOW)).toBeNull();
  });
});

describe('parseTimeText', () => {
  test.each([
    ['21:00', '21:00'],
    ['9:05', '09:05'],
    ['2130', '21:30'],
    ['21', '21:00'],
    ['8 PM', '20:00'],
    ['12:15 am', '00:15'],
  ])('%s', (text, expected) => {
    expect(parseTimeText(text)).toBe(expected);
  });

  test('25:00 is not a time', () => {
    expect(parseTimeText('25:00')).toBeNull();
  });
});

describe('C-DATE-TIME-FIELD', () => {
  // The field reads "now" for a day typed without its year and for the calendar's today.
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['Date'] });
    vi.setSystemTime(NOW);
  });

  test('a date field and a 24-hour time field side by side, under one label', () => {
    render(<Harness />);
    expect(screen.getByTestId('X.starts')).toHaveValue('Fri 20 Nov 2026');
    expect(screen.getByTestId('X.starts-time')).toHaveValue('21:00');
    expect(screen.getByLabelText('Film starts')).toBe(screen.getByTestId('X.starts'));
    expect(screen.getByLabelText('Film starts, time')).toBe(screen.getByTestId('X.starts-time'));
    expect(screen.getByText(/^Your time zone: /)).toBeInTheDocument();
  });

  test('typing a date keeps the time; a typed time keeps the date', () => {
    const seen: string[] = [];
    render(<Harness onValue={(value) => seen.push(value)} />);
    fireEvent.change(screen.getByTestId('X.starts'), { target: { value: '3 Dec' } });
    expect(seen.at(-1)).toBe('2026-12-03T21:00');
    fireEvent.blur(screen.getByTestId('X.starts'));
    expect(screen.getByTestId('X.starts')).toHaveValue('Thu 3 Dec 2026');

    fireEvent.change(screen.getByTestId('X.starts-time'), { target: { value: '19:30' } });
    expect(seen.at(-1)).toBe('2026-12-03T19:30');
  });

  test('a date typed with its time sets both', () => {
    const seen: string[] = [];
    render(<Harness onValue={(value) => seen.push(value)} />);
    fireEvent.change(screen.getByTestId('X.starts'), {
      target: { value: '15 Jan 2027 20:00' },
    });
    expect(seen.at(-1)).toBe('2027-01-15T20:00');
    fireEvent.blur(screen.getByTestId('X.starts'));
    expect(screen.getByTestId('X.starts-time')).toHaveValue('20:00');
  });

  test('text that is not a date says how to write one', () => {
    render(<Harness />);
    fireEvent.change(screen.getByTestId('X.starts'), { target: { value: 'soon' } });
    fireEvent.blur(screen.getByTestId('X.starts'));
    expect(screen.getByTestId('X.starts')).toHaveAttribute('aria-invalid', 'true');
    expect(screen.getByText('Type a date like 20 Nov, or pick one.')).toBeInTheDocument();
  });

  // WPR-001: the form kept the last readable date and saved it.
  test('unreadable text empties the value, so the form cannot save the old one', () => {
    const seen: string[] = [];
    render(<Harness onValue={(value) => seen.push(value)} />);
    const date = screen.getByTestId('X.starts');
    fireEvent.change(date, { target: { value: '31/12/20xx' } });
    expect(seen.at(-1)).toBe('');
    fireEvent.blur(date);
    expect(date).toHaveValue('31/12/20xx');
    expect(screen.getByTestId('X.starts-time')).toHaveValue('21:00');

    fireEvent.change(date, { target: { value: '3 Dec' } });
    expect(seen.at(-1)).toBe('2026-12-03T21:00');
    expect(date).not.toHaveAttribute('aria-invalid');
  });

  test('an unreadable time empties the value until it can be read, whatever the date does', () => {
    const seen: string[] = [];
    render(<Harness onValue={(value) => seen.push(value)} />);
    const date = screen.getByTestId('X.starts');
    const time = screen.getByTestId('X.starts-time');
    fireEvent.change(time, { target: { value: 'late' } });
    fireEvent.blur(time);
    expect(seen.at(-1)).toBe('');
    expect(date).toHaveValue('Fri 20 Nov 2026');

    fireEvent.change(date, { target: { value: '3 Dec' } });
    fireEvent.blur(date);
    expect(seen.at(-1)).toBe('');
    expect(time).toHaveValue('late');
    expect(time).toHaveAttribute('aria-invalid', 'true');

    fireEvent.change(time, { target: { value: '19:30' } });
    expect(seen.at(-1)).toBe('2026-12-03T19:30');
  });

  test('a day picked in the calendar replaces unreadable text', () => {
    const seen: string[] = [];
    render(<Harness onValue={(value) => seen.push(value)} />);
    fireEvent.change(screen.getByTestId('X.starts'), { target: { value: 'soon' } });
    fireEvent.click(screen.getByTestId('X.starts.calendar'));
    fireEvent.click(screen.getByRole('button', { name: 'Friday 27 November 2026' }));
    expect(seen.at(-1)).toBe('2026-11-27T21:00');
    expect(screen.getByTestId('X.starts')).toHaveValue('Fri 27 Nov 2026');
  });

  test("how to write it is said before the form's own error", () => {
    render(
      <DateTimeField
        label="Starts"
        value="2026-11-20T21:00"
        onChange={() => {}}
        error="Pick a date and time."
        testId="X.starts"
      />,
    );
    fireEvent.change(screen.getByTestId('X.starts'), { target: { value: 'soon' } });
    fireEvent.blur(screen.getByTestId('X.starts'));
    expect(screen.getByTestId('X.starts-error')).toHaveTextContent('Type a date like 20 Nov');
  });

  test('the calendar starts on Monday, strikes out the days that cannot be picked', () => {
    const seen: string[] = [];
    render(<Harness onValue={(value) => seen.push(value)} />);
    fireEvent.click(screen.getByTestId('X.starts.calendar'));
    const calendar = screen.getByRole('dialog', { name: 'Choose a date' });
    expect(within(calendar).getByText('November 2026')).toBeInTheDocument();
    const heads = within(calendar)
      .getAllByRole('columnheader')
      .map((cell) => cell.getAttribute('abbr'));
    expect(heads).toEqual([
      'Monday',
      'Tuesday',
      'Wednesday',
      'Thursday',
      'Friday',
      'Saturday',
      'Sunday',
    ]);
    // 1 November 2026 is a Sunday: six empty cells before it.
    expect(
      within(calendar).getByRole('button', { name: 'Thursday 19 November 2026' }),
    ).toBeDisabled();
    const selected = within(calendar).getByRole('button', { name: 'Friday 20 November 2026' });
    expect(selected).toHaveAttribute('aria-pressed', 'true');
    expect(selected).toHaveFocus();

    fireEvent.keyDown(selected, { key: 'ArrowDown' });
    const next = within(calendar).getByRole('button', { name: 'Friday 27 November 2026' });
    expect(next).toHaveFocus();
    fireEvent.click(next);
    expect(seen.at(-1)).toBe('2026-11-27T21:00');
    expect(screen.queryByRole('dialog', { name: 'Choose a date' })).not.toBeInTheDocument();
    expect(screen.getByTestId('X.starts')).toHaveValue('Fri 27 Nov 2026');
  });

  test('the calendar moves by month and closes with Escape', () => {
    render(<Harness />);
    fireEvent.click(screen.getByTestId('X.starts.calendar'));
    const calendar = screen.getByRole('dialog', { name: 'Choose a date' });
    expect(within(calendar).getByRole('button', { name: 'Previous month' })).toBeDisabled();
    fireEvent.click(within(calendar).getByRole('button', { name: 'Next month' }));
    expect(within(calendar).getByText('December 2026')).toBeInTheDocument();
    fireEvent.keyDown(calendar, { key: 'Escape' });
    expect(screen.queryByRole('dialog', { name: 'Choose a date' })).not.toBeInTheDocument();
    expect(screen.getByTestId('X.starts.calendar')).toHaveFocus();
  });

  // RR-015: the day got the focus while the panel was still hidden (not placed yet), so the
  // browser refused it and the keys went nowhere.
  test('the selected day gets the focus once the calendar is shown', () => {
    const shown: (string | undefined)[] = [];
    const focus = HTMLElement.prototype.focus;
    const spy = vi.spyOn(HTMLElement.prototype, 'focus').mockImplementation(function (
      this: HTMLElement,
      options?: FocusOptions,
    ) {
      const panel = this.closest<HTMLElement>('[role="dialog"]');
      if (panel) shown.push(panel.style.visibility);
      focus.call(this, options);
    });
    render(<Harness />);
    fireEvent.click(screen.getByTestId('X.starts.calendar'));
    spy.mockRestore();
    expect(shown.length).toBeGreaterThan(0);
    expect(shown.every((visibility) => visibility !== 'hidden')).toBe(true);
    expect(screen.getByRole('button', { name: 'Friday 20 November 2026' })).toHaveFocus();
  });

  test('Escape on the calendar button closes the calendar', () => {
    render(<Harness />);
    const toggle = screen.getByTestId('X.starts.calendar');
    fireEvent.click(toggle);
    toggle.focus();
    fireEvent.keyDown(toggle, { key: 'Escape' });
    expect(screen.queryByRole('dialog', { name: 'Choose a date' })).not.toBeInTheDocument();
  });

  // RR-016: on a phone the date and the time stack, so "Thu 17 Dec 2026" is not cut.
  test('the date and the time stack when the field is narrow', () => {
    render(<Harness />);
    const grid = screen.getByTestId('X.starts').closest('.grid') as HTMLElement;
    expect(grid.parentElement).toHaveClass('@container');
    expect(grid).toHaveClass('grid-cols-1');
  });

  // RR-009: a date without a time (the diary's watched day), where the past is the default.
  test('a date-only field speaks YYYY-MM-DD and reads "Today · …" for today', () => {
    const seen: string[] = [];
    function DateOnly() {
      const [value, setValue] = useState('2026-11-20');
      return (
        <DateTimeField
          label="Watched"
          dateOnly
          value={value}
          onChange={(next) => {
            setValue(next);
            seen.push(next);
          }}
          max={NOW}
          timeZone={null}
          testId="X.watched"
        />
      );
    }
    render(<DateOnly />);
    expect(screen.getByTestId('X.watched')).toHaveValue('Today · Fri 20 Nov 2026');
    expect(screen.queryByTestId('X.watched-time')).toBeNull();
    fireEvent.change(screen.getByTestId('X.watched'), { target: { value: '3 Nov' } });
    expect(seen.at(-1)).toBe('2026-11-03');
  });

  test('the error replaces the hint and marks both fields', () => {
    render(
      <DateTimeField
        label="Voting closes"
        value="2026-11-20T21:00"
        onChange={() => {}}
        error="Voting must close before the film starts."
        testId="X.deadline"
      />,
    );
    expect(screen.getByTestId('X.deadline-error')).toHaveTextContent(
      'Voting must close before the film starts.',
    );
    expect(screen.getByTestId('X.deadline')).toHaveAttribute('aria-invalid', 'true');
    expect(screen.getByTestId('X.deadline-time')).toHaveAttribute('aria-invalid', 'true');
  });
});
