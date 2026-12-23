import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, test } from 'vitest';
import { SensitiveVeil, SpoilerVeil } from './index.ts';

describe('C-SPOILER-VEIL', () => {
  test('the text is not in the page until the reader shows it', async () => {
    render(<SpoilerVeil film="Aftersun">The father never comes back.</SpoilerVeil>);

    expect(screen.queryByText('The father never comes back.')).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole('button', { name: 'Spoiler: Aftersun. Show' }));
    expect(screen.getByText('The father never comes back.')).toBeInTheDocument();
  });

  // WPR-046: the focus fell to the top of the page.
  test('the keyboard focus goes to the text it shows', async () => {
    render(<SpoilerVeil film="Aftersun">The father never comes back.</SpoilerVeil>);
    screen.getByRole('button').focus();
    await userEvent.keyboard('{Enter}');
    expect(screen.getByText('The father never comes back.')).toHaveFocus();
  });
});

describe('C-SENSITIVE-VEIL', () => {
  test('staff text is absent until revealed; X reveals it too', async () => {
    render(<SensitiveVeil reason="Blocked word">offensive words</SensitiveVeil>);

    expect(screen.queryByText('offensive words')).not.toBeInTheDocument();
    const reveal = screen.getByRole('button', { name: 'Blocked word. Reveal' });
    reveal.focus();
    await userEvent.keyboard('x');
    expect(screen.getByText('offensive words')).toBeInTheDocument();
  });

  test('the cover says it opens; the compact one in a list says hidden (WST-006)', () => {
    render(
      <>
        <SensitiveVeil reason="Harassment">one</SensitiveVeil>
        <SensitiveVeil reason="Spoiler" compact>
          two
        </SensitiveVeil>
      </>,
    );
    expect(screen.getByRole('button', { name: 'Harassment. Reveal' })).toHaveTextContent(
      'Harassment · Reveal',
    );
    expect(screen.getByRole('button', { name: 'Spoiler. Reveal' })).toHaveTextContent(
      'Spoiler · hidden',
    );
  });
});
