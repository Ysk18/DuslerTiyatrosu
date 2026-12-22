import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { describe, expect, test } from 'vitest';
import { PosterCard } from './index.ts';

const inception = { id: 27205, title: 'Inception', year: 2010, poster_path: '/inception.jpg' };

function renderCard(props: Partial<Parameters<typeof PosterCard>[0]> = {}) {
  return render(
    <MemoryRouter>
      <PosterCard film={inception} {...props} />
    </MemoryRouter>,
  );
}

describe('C-POSTER-CARD', () => {
  test('is always a link to the film page', () => {
    renderCard();

    const link = screen.getByRole('link');
    expect(link).toHaveAttribute('href', '/film/27205');
  });

  test('is labelled with the title, year, watched and my rating', () => {
    renderCard({ watched: true, myRating: 4.5 });

    expect(
      screen.getByRole('link', { name: 'Inception, 2010, watched, rated 4.5' }),
    ).toBeInTheDocument();
  });

  test('shows the TMDB poster at a 2:3 ratio', () => {
    renderCard({ size: 'm' });

    const image = screen.getByRole('link').querySelector('img');
    expect(image).toHaveAttribute('src', 'https://image.tmdb.org/t/p/w185/inception.jpg');
    expect(image).toHaveAttribute('alt', '');
  });

  test('without a poster it shows the striped placeholder with the title', () => {
    renderCard({ film: { ...inception, poster_path: null } });

    expect(screen.getByRole('link').querySelector('img')).toBeNull();
    expect(screen.getByRole('link')).toHaveTextContent('Inception');
  });

  test('a long title without spaces does not widen the card', () => {
    renderCard({
      film: { ...inception, title: 'A'.repeat(60), poster_path: null },
      showTitle: true,
    });

    const caption = screen.getByText('A'.repeat(60), { selector: '[data-part="title"]' });
    expect(caption.className).toMatch(/truncate|line-clamp|break/);
  });
});
