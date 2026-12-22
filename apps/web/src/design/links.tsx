import type { ReactNode } from 'react';
import { Link, type LinkProps } from 'react-router';
import { paths } from '../app/paths.ts';

type Rest = Omit<LinkProps, 'to' | 'children' | 'id'> & {
  children: ReactNode;
  testId?: string;
  /** The link element's own `id` (`id` is the film's or person's). */
  elementId?: string;
};

/**
 * The links every film, person and user name is: a film title or poster always opens the film,
 * a person opens the person page, a name opens the cinema (the rebuild's rule: nothing that
 * names a film or a user is dead text).
 */
export function FilmLink({
  id,
  children,
  testId,
  elementId,
  ...rest
}: Rest & { id: number | string }) {
  return (
    <Link to={paths.film(id)} id={elementId} data-testid={testId} {...rest}>
      {children}
    </Link>
  );
}

export function PersonLink({
  id,
  children,
  testId,
  elementId,
  ...rest
}: Rest & { id: number | string }) {
  return (
    <Link to={paths.person(id)} id={elementId} data-testid={testId} {...rest}>
      {children}
    </Link>
  );
}

export function UserLink({
  username,
  children,
  testId,
  elementId,
  ...rest
}: Rest & { username: string }) {
  return (
    <Link to={paths.cinema(username)} id={elementId} data-testid={testId} {...rest}>
      {children}
    </Link>
  );
}
