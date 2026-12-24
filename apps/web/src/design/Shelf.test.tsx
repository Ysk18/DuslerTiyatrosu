import { fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { Shelf } from './index.ts';

describe('C-SHELF', () => {
  test('a subtitle under the title describes the shelf', () => {
    render(
      <MemoryRouter>
        <Shelf title="For you" subtitle="From the films your twins loved">
          <span>Past Lives</span>
        </Shelf>
      </MemoryRouter>,
    );

    const shelf = screen.getByRole('region', { name: 'For you' });
    expect(shelf).toHaveAccessibleDescription('From the films your twins loved');
  });

  test('without items or an empty text it is not shown', () => {
    const { container } = render(
      <MemoryRouter>
        <Shelf title="For you" subtitle="hint" />
      </MemoryRouter>,
    );
    expect(container).toBeEmptyDOMElement();
  });

  test('the row snaps its first item to the column edge, so it starts unscrolled (RR-028)', () => {
    render(
      <MemoryRouter>
        <Shelf title="For you">
          <span>Past Lives</span>
        </Shelf>
      </MemoryRouter>,
    );
    const row = screen.getByText('Past Lives').parentElement!;
    expect(row).toHaveClass('px-1');
    expect(row).toHaveClass('scroll-px-1');
  });

  test('the row has no scrollbar at any width', () => {
    render(
      <MemoryRouter>
        <Shelf title="For you">
          <span>Past Lives</span>
        </Shelf>
      </MemoryRouter>,
    );
    const row = screen.getByText('Past Lives').parentElement!;
    expect(row).toHaveClass('overflow-x-auto', '[scrollbar-width:none]');
  });

  describe('dragged with the mouse', () => {
    const open = vi.fn((event: MouseEvent) => event.preventDefault());

    function shelf() {
      vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(2000);
      vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(800);
      render(
        <MemoryRouter>
          <Shelf title="For you">
            <a href="/films/1" onClick={(event) => open(event.nativeEvent)}>
              Past Lives
            </a>
          </Shelf>
        </MemoryRouter>,
      );
      const film = screen.getByRole('link', { name: 'Past Lives' });
      const row = film.parentElement!;
      row.scrollLeft = 100;
      return { film, row };
    }
    const at = (clientX: number, pointerType = 'mouse') => ({
      clientX,
      pointerType,
      button: 0,
      buttons: 1,
    });

    afterEach(() => {
      vi.restoreAllMocks();
      open.mockClear();
    });

    test('the row follows the pointer, and letting go over a film does not open it', () => {
      const { film, row } = shelf();
      fireEvent.pointerDown(film, at(500));
      fireEvent.pointerMove(window, at(300));
      expect(row.scrollLeft).toBe(300);
      expect(row).toHaveAttribute('data-dragging');

      fireEvent.pointerUp(window, at(300));
      fireEvent.click(film, { detail: 1 });
      expect(row).not.toHaveAttribute('data-dragging');
      expect(open).not.toHaveBeenCalled();

      fireEvent.pointerMove(window, at(100));
      expect(row.scrollLeft).toBe(300);
    });

    test('a click that shakes a little still opens the film', () => {
      const { film, row } = shelf();
      fireEvent.pointerDown(film, at(500));
      fireEvent.pointerMove(window, at(497));
      fireEvent.pointerUp(window, at(497));
      fireEvent.click(film, { detail: 1 });
      expect(row.scrollLeft).toBe(100);
      expect(open).toHaveBeenCalledOnce();
    });

    test('after a drag the next click and the Enter key open a film', () => {
      const { film } = shelf();
      const drag = () => {
        fireEvent.pointerDown(film, at(500));
        fireEvent.pointerMove(window, at(300));
        fireEvent.pointerUp(window, at(300));
      };
      drag();
      fireEvent.click(film, { detail: 0 });
      expect(open).toHaveBeenCalledTimes(1);

      drag();
      fireEvent.pointerDown(film, at(300));
      fireEvent.pointerUp(window, at(300));
      fireEvent.click(film, { detail: 1 });
      expect(open).toHaveBeenCalledTimes(2);
    });

    test('a finger is left to the browser, which scrolls the row itself', () => {
      const { film, row } = shelf();
      fireEvent.pointerDown(film, at(500, 'touch'));
      fireEvent.pointerMove(window, at(300, 'touch'));
      expect(row.scrollLeft).toBe(100);
    });

    test('a button let go outside the page ends the drag', () => {
      const { film, row } = shelf();
      fireEvent.pointerDown(film, at(500));
      fireEvent.pointerMove(window, at(300));
      fireEvent.pointerMove(window, { ...at(100), buttons: 0 });
      expect(row.scrollLeft).toBe(300);
      expect(row).not.toHaveAttribute('data-dragging');
    });
  });
});
