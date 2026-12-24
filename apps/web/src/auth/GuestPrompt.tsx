import { useLocation } from 'react-router';
import { ButtonLink, Dialog, Icon } from '../design/index.ts';
import { loginPath, withNext } from './next.ts';

/**
 * The guest prompt (W-SYSTEM-05.guest-tries-to-log, .guest-prompt-phone): a guest who tries
 * something that needs an account (log, rate, save, join, message) is asked to log in or create
 * one, a dialog from 768 px and a bottom sheet on phones. Both come back to this page.
 * `action` finishes the title: "Log in to {log films}".
 */
export function GuestPrompt({
  action,
  icon = 'add_circle',
  onClose,
}: {
  action: string;
  icon?: string;
  onClose: () => void;
}) {
  const location = useLocation();
  const here = `${location.pathname}${location.search}`;
  return (
    <Dialog
      testId="W-SYSTEM-05.guest-prompt"
      title={`Log in to ${action}`}
      onClose={onClose}
      actionsInRow
      actions={
        <>
          <ButtonLink
            to={loginPath(here)}
            variant="secondary"
            testId="W-SYSTEM-05.guest-prompt.log-in"
            className="flex-1"
          >
            Log in
          </ButtonLink>
          <ButtonLink
            to={withNext('/register', here)}
            variant="primary"
            testId="W-SYSTEM-05.guest-prompt.create-account"
            className="flex-1"
          >
            Create account
          </ButtonLink>
        </>
      }
    >
      <Icon name={icon} filled size={40} className="-order-1 text-accent-text" />
      <p className="type-body-l text-text-secondary">
        Create a free account to log films, rate them and keep a watchlist.
      </p>
    </Dialog>
  );
}
