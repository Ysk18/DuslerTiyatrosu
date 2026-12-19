import { render, screen } from '@testing-library/react';
import { createMemoryRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { expect, test } from 'vitest';
import { appRoutes } from '../../app/router.tsx';
import { card, stubApi } from './testing.ts';

function open(path: string) {
  render(<RouterProvider router={createMemoryRouter(appRoutes, { initialEntries: [path] })} />);
}

test('W-LISTS-03: a list shows its title, owner, description and numbered films', async () => {
  stubApi({
    '/api/lists/l1?page=1': {
      id: 'l1',
      username: 'deniz',
      title: 'Rainy Sunday films',
      description: 'Calm ones.',
      films: [card(2, 'Arrival'), card(1, 'Dune')],
      page: 1,
      has_more: false,
    },
  });

  open('/lists/l1');

  expect(await screen.findByRole('heading', { name: 'Rainy Sunday films' })).toBeInTheDocument();
  expect(screen.getByRole('link', { name: 'deniz' })).toHaveAttribute('href', '/u/deniz');
  expect(screen.getByText('Calm ones.')).toBeInTheDocument();
  const items = screen.getAllByRole('listitem');
  expect(items[0]).toHaveTextContent('1');
  expect(items[0]).toHaveTextContent('Arrival');
  expect(items[1]).toHaveTextContent('Dune');
  expect(screen.getByRole('link', { name: /^Arrival/ })).toHaveAttribute('href', '/film/2');
});

test('a list that is gone or hidden is not found', async () => {
  stubApi({});

  open('/lists/nope');

  expect(await screen.findByRole('heading', { name: 'List not found' })).toBeInTheDocument();
});
