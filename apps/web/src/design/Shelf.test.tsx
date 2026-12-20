import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { describe, expect, test } from 'vitest';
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
});
