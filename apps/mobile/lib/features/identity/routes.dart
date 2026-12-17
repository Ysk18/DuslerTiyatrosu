import 'package:go_router/go_router.dart';

import '../../app/paths.dart';
import '../../app/placeholder_screen.dart';
import '../../app/screen_ids.dart';

/// The identity area's screens: sign-in (M-AUTH), account (M-ACCOUNT), settings (M-SETTINGS),
/// privacy (M-PRIVACY) and the blocked users list (M-SAFETY-03). The block and report sheets
/// (M-SAFETY-01, M-SAFETY-02) are in `lib/safety/`; the Google account picker (M-AUTH-05) is the
/// system's own.
///
/// The router's `redirectFor` already sends signed-out users here and signed-in users away.
/// `/inbox` and `/settings/privacy/preview` used to require their `extra` (`CheckInbox`,
/// `PrivacyPreview`) and redirect without it: put that guard back with the screens.
final List<RouteBase> identityRoutes = [
  _placeholder(Paths.welcome, ScreenIds.welcome),
  _placeholder(Paths.createAccount, ScreenIds.createAccount),
  _placeholder(Paths.checkInbox, ScreenIds.checkInbox),
  _placeholder(Paths.logIn, ScreenIds.logIn),
  _placeholder(Paths.chooseUsername, ScreenIds.chooseUsername),
  _placeholder(Paths.forgotPassword, ScreenIds.forgotPassword),
  _placeholder(Paths.suspended, ScreenIds.suspended),
  _placeholder(Paths.settings, ScreenIds.settings),
  _placeholder(Paths.region, ScreenIds.region),
  _placeholder(Paths.account, ScreenIds.account),
  _placeholder(Paths.changeUsername, ScreenIds.changeUsername),
  _placeholder(Paths.changePassword, ScreenIds.changePassword),
  _placeholder(Paths.setPassword, ScreenIds.setPassword),
  _placeholder(Paths.privacy, ScreenIds.privacy),
  _placeholder(Paths.privacyPreview, ScreenIds.privacyPreview),
  _placeholder(Paths.blockedUsers, ScreenIds.blockedUsers),
];

GoRoute _placeholder(String path, String id) => GoRoute(
  path: path,
  builder: (context, state) => PlaceholderScreen(id: id),
);
