import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import 'cinema_screen.dart';

/// The profile screens above the tabs (T-07): anyone's cinema at `/u/:username`, opened from a
/// username anywhere in the app. [root] is the app's root navigator.
List<GoRoute> profileRoutes({GlobalKey<NavigatorState>? root}) => [
  GoRoute(
    path: '/u/:username',
    parentNavigatorKey: root,
    builder: (context, state) =>
        CinemaScreen(username: state.pathParameters['username']!),
  ),
];
