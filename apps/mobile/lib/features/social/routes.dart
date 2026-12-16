import 'package:go_router/go_router.dart';

import '../../app/paths.dart';
import '../../app/placeholder_screen.dart';
import '../../app/screen_ids.dart';

/// The social area's screens: film twins (M-TWINS-02, `?tab=requests|matches`), the
/// notification center (M-NOTIF-01) and the verified account pages (M-VERIFIED-02..04). The twin
/// detail (M-TWINS-01) and blue tick (M-VERIFIED-05) sheets open over other screens; the in-app
/// banner (M-NOTIF-02) is `SocialOverlay` (`overlay.dart`).
final List<RouteBase> socialRoutes = [
  GoRoute(
    path: Paths.twinsPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.twins,
      details: {'tab': state.uri.queryParameters['tab']},
    ),
  ),
  GoRoute(
    path: Paths.notifications,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.notifications),
  ),
  GoRoute(
    path: Paths.verified,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.verifiedIntro),
  ),
  GoRoute(
    path: Paths.verifiedApply,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.verifiedForm),
  ),
  GoRoute(
    path: Paths.verifiedStatus,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.verifiedStatus),
  ),
];
