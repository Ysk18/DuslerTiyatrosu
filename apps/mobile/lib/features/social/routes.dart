import 'package:flutter/foundation.dart';
import 'package:go_router/go_router.dart';

import '../../app/paths.dart';
import 'notifications_screen.dart';
import 'twins_screen.dart';
import 'verified_screens.dart';

/// The social area's screens: film twins (M-TWINS-02, `?tab=requests|matches`), the
/// notification center (M-NOTIF-01) and the verified account pages (M-VERIFIED-02..04). The twin
/// detail (M-TWINS-01) and blue tick (M-VERIFIED-05, `showBlueTickSheet` in `lib/design`) sheets open over other
/// screens; the in-app banner (M-NOTIF-02) is `SocialOverlay` (`overlay.dart`).
final List<RouteBase> socialRoutes = [
  GoRoute(
    path: Paths.twinsPattern,
    builder: (context, state) => TwinsScreen(
      key: ValueKey(state.uri.toString()),
      tab: state.uri.queryParameters['tab'],
    ),
  ),
  GoRoute(
    path: Paths.notifications,
    builder: (context, state) => const NotificationsScreen(),
  ),
  GoRoute(
    path: Paths.verified,
    builder: (context, state) => const VerifiedScreen(
      key: ValueKey('verified'),
      page: VerifiedPage.entry,
    ),
  ),
  GoRoute(
    path: Paths.verifiedApply,
    builder: (context, state) => const VerifiedScreen(
      key: ValueKey('verified-apply'),
      page: VerifiedPage.apply,
    ),
  ),
  GoRoute(
    path: Paths.verifiedStatus,
    builder: (context, state) => const VerifiedScreen(
      key: ValueKey('verified-status'),
      page: VerifiedPage.status,
    ),
  ),
];
