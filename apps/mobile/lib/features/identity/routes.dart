import 'package:go_router/go_router.dart';

import '../../app/app_scope.dart';
import '../../app/paths.dart';
import 'account_screen.dart';
import 'blocked_users_screen.dart';
import 'change_password_screen.dart';
import 'change_username_screen.dart';
import 'check_inbox_screen.dart';
import 'choose_username_screen.dart';
import 'create_account_screen.dart';
import 'forgot_password_screen.dart';
import 'log_in_screen.dart';
import 'privacy_preview_screen.dart';
import 'privacy_screen.dart';
import 'region_screen.dart';
import 'set_password_screen.dart';
import 'settings_screen.dart';
import 'suspended_screen.dart';
import 'welcome_screen.dart';

/// The identity area's screens: sign-in (M-AUTH), account (M-ACCOUNT), settings (M-SETTINGS),
/// privacy (M-PRIVACY) and the blocked users list (M-SAFETY-03). The block and report sheets
/// (M-SAFETY-01, M-SAFETY-02) are in `lib/safety/`; the Google account picker (M-AUTH-05) is the
/// system's own.
///
/// The router's `redirectFor` already sends signed-out users here and signed-in users away.
/// `/inbox` and `/settings/privacy/preview` open only with their `extra` (`CheckInbox`,
/// `PrivacyPreview`); without it they go to Welcome and Privacy.
final List<RouteBase> identityRoutes = [
  GoRoute(
    path: Paths.welcome,
    builder: (context, state) =>
        WelcomeScreen(session: AppScope.of(context).session),
  ),
  GoRoute(
    path: Paths.createAccount,
    builder: (context, state) => const CreateAccountScreen(),
  ),
  GoRoute(
    path: Paths.checkInbox,
    // Only reachable with the address the link went to.
    redirect: (context, state) =>
        state.extra is CheckInbox ? null : Paths.welcome,
    builder: (context, state) =>
        CheckInboxScreen(inbox: state.extra! as CheckInbox),
  ),
  GoRoute(
    path: Paths.logIn,
    builder: (context, state) =>
        LogInScreen(session: AppScope.of(context).session),
  ),
  GoRoute(
    path: Paths.chooseUsername,
    builder: (context, state) =>
        ChooseUsernameScreen(session: AppScope.of(context).session),
  ),
  GoRoute(
    path: Paths.forgotPassword,
    builder: (context, state) => ForgotPasswordScreen(
      email: state.extra is String ? state.extra! as String : '',
    ),
  ),
  GoRoute(
    path: Paths.suspended,
    builder: (context, state) =>
        SuspendedScreen(session: AppScope.of(context).session),
  ),
  GoRoute(
    path: Paths.settings,
    builder: (context, state) => const SettingsScreen(),
  ),
  GoRoute(
    path: Paths.region,
    builder: (context, state) => const RegionScreen(),
  ),
  GoRoute(
    path: Paths.account,
    builder: (context, state) => const AccountScreen(),
  ),
  GoRoute(
    path: Paths.changeUsername,
    builder: (context, state) => const ChangeUsernameScreen(),
  ),
  GoRoute(
    path: Paths.changePassword,
    builder: (context, state) => const ChangePasswordScreen(),
  ),
  GoRoute(
    path: Paths.setPassword,
    builder: (context, state) => const SetPasswordScreen(),
  ),
  GoRoute(
    path: Paths.privacy,
    builder: (context, state) => const PrivacyScreen(),
  ),
  GoRoute(
    path: Paths.privacyPreview,
    // Only reachable from Privacy, with the settings it shows.
    redirect: (context, state) =>
        state.extra is PrivacyPreview ? null : Paths.privacy,
    builder: (context, state) =>
        PrivacyPreviewScreen(preview: state.extra! as PrivacyPreview),
  ),
  GoRoute(
    path: Paths.blockedUsers,
    builder: (context, state) => const BlockedUsersScreen(),
  ),
];
