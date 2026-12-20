import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { expect, test } from 'vitest';
import { paths } from '../app/paths.ts';
import { FilmLink, PersonLink, UserLink } from './links.tsx';

test('FilmLink, PersonLink and UserLink open the film, the person and the cinema', () => {
  render(
    <MemoryRouter>
      <FilmLink id={27205}>Inception</FilmLink>
      <PersonLink id={525}>Christopher Nolan</PersonLink>
      <UserLink username="deniz film">deniz</UserLink>
    </MemoryRouter>,
  );

  expect(screen.getByRole('link', { name: 'Inception' })).toHaveAttribute('href', '/film/27205');
  expect(screen.getByRole('link', { name: 'Christopher Nolan' })).toHaveAttribute(
    'href',
    '/person/525',
  );
  expect(screen.getByRole('link', { name: 'deniz' })).toHaveAttribute('href', '/u/deniz%20film');
});

test('a link can carry an element id (an option in a list box)', () => {
  render(
    <MemoryRouter>
      <FilmLink id={27205} elementId="option-film-27205">
        Inception
      </FilmLink>
      <PersonLink id={525} elementId="option-person-525">
        Christopher Nolan
      </PersonLink>
    </MemoryRouter>,
  );

  expect(screen.getByRole('link', { name: 'Inception' })).toHaveAttribute(
    'id',
    'option-film-27205',
  );
  expect(screen.getByRole('link', { name: 'Christopher Nolan' })).toHaveAttribute(
    'id',
    'option-person-525',
  );
});

test('paths keep the addresses of the current app', () => {
  expect(paths.forgotPassword()).toBe('/forgot-password');
  expect(paths.checkInbox()).toBe('/register/check-inbox');
  expect(paths.resetSent()).toBe('/forgot-password/sent');
  expect(paths.chooseUsername()).toBe('/welcome/username');
  expect(paths.newList()).toBe('/lists/new');
  expect(paths.stats('ada')).toBe('/u/ada?tab=stats');
  expect(paths.stats('ada', 2025)).toBe('/u/ada?tab=stats&year=2025');
  expect(paths.diaryEntry('ada', 'e 1')).toBe('/u/ada?tab=diary&entry=e%201');
  expect(paths.home()).toBe('/');
  expect(paths.film(1)).toBe('/film/1');
  expect(paths.person(2)).toBe('/person/2');
  expect(paths.cinema('ada')).toBe('/u/ada');
  expect(paths.diary('ada')).toBe('/u/ada?tab=diary');
  expect(paths.list('l-1')).toBe('/lists/l-1');
  expect(paths.night('n-1')).toBe('/movie-nights/n-1');
  expect(paths.event('e-1')).toBe('/film-events/e-1');
  expect(paths.room('r-1')).toBe('/rooms/r-1');
  expect(paths.chat()).toBe('/rooms');
  expect(paths.chat('c-1')).toBe('/rooms/c-1');
  expect(paths.twins()).toBe('/twins');
  expect(paths.notifications()).toBe('/notifications');
  expect(paths.search()).toBe('/search');
  expect(paths.search('past lives')).toBe('/search?q=past%20lives');
  expect(paths.soon()).toBe('/coming-soon');
  expect(paths.settings()).toBe('/settings/account');
  expect(paths.admin()).toBe('/admin');
  expect(paths.moderation()).toBe('/moderation');
});
