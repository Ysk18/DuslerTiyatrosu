import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../core/session/session_controller.dart';
import '../core/widgets/placeholder_screen.dart';
import '../features/auth/suspended_screen.dart';
import '../features/auth/welcome_screen.dart';
import '../features/system/launch_screen.dart';
import '../features/system/not_found_screen.dart';
import '../features/twins/twins_screen.dart';
import 'app_shell.dart';
import 'routes.dart';
import 'screen_ids.dart';

/// Where the session sends a user who asks for [path], or `null` to let them stay.
String? redirectFor(SessionStatus status, String path) => switch (status) {
  SessionStatus.loading => path == Routes.launch ? null : Routes.launch,
  SessionStatus.suspended => path == Routes.suspended ? null : Routes.suspended,
  SessionStatus.signedOut =>
    Routes.public.contains(path) ? null : Routes.welcome,
  SessionStatus.signedIn =>
    Routes.public.contains(path) ||
            path == Routes.launch ||
            path == Routes.suspended
        ? Routes.home
        : null,
};

/// The app's routes. The router listens to [session], so signing in, out or a suspension moves
/// the user at once.
GoRouter buildRouter(SessionController session) {
  final root = GlobalKey<NavigatorState>(debugLabel: 'root');

  GoRoute tab(
    String path,
    String id,
    String title,
    String workItem, {
    List<Widget> actions = const [],
  }) => GoRoute(
    path: path,
    builder: (context, state) => PlaceholderScreen(
      id: id,
      title: title,
      workItem: workItem,
      actions: [
        ...actions,
        BellButton(screenId: id),
      ],
    ),
  );

  return GoRouter(
    navigatorKey: root,
    initialLocation: Routes.launch,
    refreshListenable: session,
    redirect: (context, state) => redirectFor(session.status, state.uri.path),
    errorBuilder: (context, state) => const NotFoundScreen(),
    routes: [
      GoRoute(
        path: Routes.launch,
        builder: (context, state) => const LaunchScreen(),
      ),
      GoRoute(
        path: Routes.welcome,
        builder: (context, state) => const WelcomeScreen(),
      ),
      GoRoute(
        path: Routes.logIn,
        builder: (context, state) => const PlaceholderScreen(
          id: ScreenIds.logIn,
          title: 'Log in',
          workItem: 'WBS-1.3',
        ),
      ),
      GoRoute(
        path: Routes.createAccount,
        builder: (context, state) => const PlaceholderScreen(
          id: ScreenIds.createAccount,
          title: 'Create account',
          workItem: 'WBS-1.3',
        ),
      ),
      GoRoute(
        path: Routes.suspended,
        builder: (context, state) => SuspendedScreen(session: session),
      ),
      GoRoute(
        path: Routes.twins,
        parentNavigatorKey: root,
        builder: (context, state) => const TwinsScreen(),
      ),
      GoRoute(
        path: Routes.notifications,
        parentNavigatorKey: root,
        builder: (context, state) => const PlaceholderScreen(
          id: ScreenIds.notifications,
          title: 'Notifications',
          workItem: 'WBS-12.3',
        ),
      ),
      StatefulShellRoute.indexedStack(
        builder: (context, state, shell) => AppShell(shell: shell),
        branches: [
          StatefulShellBranch(
            routes: [
              tab(
                Routes.home,
                ScreenIds.home,
                'Home',
                'WBS-10.3',
                // Until Home is built (WBS-10.3): its requests and twins section (M-HOME-01)
                // will lead to Film twins.
                actions: [const FilmTwinsButton()],
              ),
            ],
          ),
          StatefulShellBranch(
            routes: [tab(Routes.search, ScreenIds.search, 'Search', 'WBS-5.4')],
          ),
          StatefulShellBranch(
            routes: [tab(Routes.rooms, ScreenIds.rooms, 'Rooms', 'WBS-11.3')],
          ),
          StatefulShellBranch(
            routes: [
              tab(Routes.profile, ScreenIds.myCinema, 'My cinema', 'WBS-7.3'),
            ],
          ),
        ],
      ),
    ],
  );
}
