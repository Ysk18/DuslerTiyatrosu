import { useRouteError } from 'react-router';
import { ErrorState } from '../design/index.ts';

/**
 * W-SYSTEM-02: shown when a page throws while rendering or loading. The error itself is logged
 * by React and never shown, since it may contain internal details. Try again reloads the page.
 */
export default function ErrorPage() {
  useRouteError();
  return <ErrorState variant="page" onRetry={() => window.location.reload()} />;
}
