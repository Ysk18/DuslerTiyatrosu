import { Outlet } from 'react-router';
import RequireLogin from '../../auth/RequireLogin.tsx';

/**
 * The settings section around `/settings/*` (W-ACCOUNT-01 frame: the collapsed sidebar and the
 * section navigation Account, Privacy, Blocked users, Verified account, Region). Logged in only.
 */
export default function SettingsLayout() {
  return (
    <RequireLogin>
      <Outlet />
    </RequireLogin>
  );
}
