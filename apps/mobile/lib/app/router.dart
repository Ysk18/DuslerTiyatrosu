import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../core/session/session_controller.dart';
import '../core/widgets/placeholder_screen.dart';
import '../features/auth/check_inbox_screen.dart';
import '../features/auth/create_account_screen.dart';
import '../features/auth/forgot_password_screen.dart';
import '../features/auth/log_in_screen.dart';
import '../features/auth/suspended_screen.dart';
import '../features/auth/welcome_screen.dart';
import '../features/catalog/film_screen.dart';
import '../features/catalog/person_screen.dart';
import '../features/catalog/search_screen.dart';
import '../features/system/launch_screen.dart';
import '../features/system/not_found_screen.dart';
import 'app_shell.dart';
import 'routes.dart';
import 'screen_ids.dart';

/// Where the session sends a user who asks for [path], or `null` to let them stay. After a
/// session [ended] on the server (expired, or "log out of all devices") a signed-out user goes to
/// Log in; otherwise to Welcome.
String? redirectFor(SessionStatus status, String path, {SessionEnd? ended}) =>
    switch (status) {
      SessionStatus.loading => path == Routes.launch ? null : Routes.launch,
      SessionStatus.suspended =>
        path == Routes.suspended ? null : Routes.suspended,
      SessionStatus.signedOut =>
        Routes.public.contains(path)
            ? null
            : switch (ended) {
                SessionEnd.expired ||
                SessionEnd.loggedOutEverywhere => Routes.logIn,
                _ => Routes.welcome,
              },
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

  GoRoute tab(String path, String id, String title, String workItem) => GoRoute(
    path: path,
    builder: (context, state) => PlaceholderScreen(
      id: id,
      title: title,
      workItem: workItem,
      actions: [BellButton(screenId: id)],
    ),
  );

  return GoRouter(
    navigatorKey: root,
    initialLocation: Routes.launch,
    refreshListenable: session,
    redirect: (context, state) =>
        redirectFor(session.status, state.uri.path, ended: session.ended),
    errorBuilder: (context, state) => const NotFoundScreen(),
    routes: [
      GoRoute(
        path: Routes.launch,
        builder: (context, state) => const LaunchScreen(),
      ),
      GoRoute(
        path: Routes.welcome,
        builder: (context, state) => WelcomeScreen(session: session),
      ),
      GoRoute(
        path: Routes.logIn,
        builder: (context, state) => LogInScreen(session: session),
      ),
      GoRoute(
        path: Routes.forgotPassword,
        builder: (context, state) =>
            ForgotPasswordScreen(email: state.extra as String? ?? ''),
      ),
      GoRoute(
        path: Routes.createAccount,
        builder: (context, state) => const CreateAccountScreen(),
      ),
      GoRoute(
        path: Routes.checkInbox,
        // Only reachable with the address the link went to.
        redirect: (context, state) =>
            state.extra is CheckInbox ? null : Routes.welcome,
        builder: (context, state) =>
            CheckInboxScreen(inbox: state.extra! as CheckInbox),
      ),
      GoRoute(
        path: Routes.suspended,
        builder: (context, state) => SuspendedScreen(session: session),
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
      GoRoute(
        path: Routes.film,
        parentNavigatorKey: root,
        builder: (context, state) =>
            FilmScreen(id: state.pathParameters['id'] ?? ''),
      ),
      GoRoute(
        path: Routes.person,
        parentNavigatorKey: root,
        builder: (context, state) =>
            PersonScreen(id: state.pathParameters['id'] ?? ''),
      ),
      StatefulShellRoute.indexedStack(
        builder: (context, state, shell) => AppShell(shell: shell),
        branches: [
          StatefulShellBranch(
            routes: [tab(Routes.home, ScreenIds.home, 'Home', 'WBS-10.3')],
          ),
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: Routes.search,
                builder: (context, state) => const SearchScreen(),
              ),
            ],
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
