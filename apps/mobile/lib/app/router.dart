import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../core/session/session_controller.dart';
import '../api/generated/solaris_api.dart';
import '../core/widgets/placeholder_screen.dart';
import '../features/account/account_screen.dart';
import '../features/account/change_password_screen.dart';
import '../features/account/change_username_screen.dart';
import '../features/account/region_screen.dart';
import '../features/account/set_password_screen.dart';
import '../features/account/settings_screen.dart';
import '../features/auth/check_inbox_screen.dart';
import '../features/auth/choose_username_screen.dart';
import '../features/auth/create_account_screen.dart';
import '../features/auth/forgot_password_screen.dart';
import '../features/auth/log_in_screen.dart';
import '../features/auth/suspended_screen.dart';
import '../features/screenings/screenings_routes.dart';
import '../features/auth/welcome_screen.dart';
import '../features/catalog/coming_soon_screen.dart';
import '../features/catalog/film_screen.dart';
import '../features/catalog/person_screen.dart';
import '../features/catalog/search_screen.dart';
import '../features/diary/diary_screen.dart';
import '../features/diary/log_film_screen.dart';
import '../features/diary/stats_screen.dart';
import '../features/home/home_screen.dart';
import '../features/privacy/privacy_preview_screen.dart';
import '../features/privacy/privacy_screen.dart';
import '../features/profile/my_cinema_screen.dart';
import '../features/profile/profile_routes.dart';
import '../features/safety/blocked_users_screen.dart';
import '../features/system/launch_screen.dart';
import '../features/system/not_found_screen.dart';
import '../features/twins/twins_screen.dart';
import '../features/verification/verified_screen.dart';
import 'app_shell.dart';
import 'routes.dart';
import 'screen_ids.dart';

/// Where the session sends a user who asks for [path], or `null` to let them stay. After a
/// session [ended] on the server (expired, or "log out of all devices") a signed-out user goes to
/// Log in; otherwise to Welcome. A signed-in user [choosingUsername] (first Google sign-in) stays
/// on M-AUTH-06; nobody else opens it.
String? redirectFor(
  SessionStatus status,
  String path, {
  SessionEnd? ended,
  bool choosingUsername = false,
}) => switch (status) {
  SessionStatus.signedIn when choosingUsername =>
    path == Routes.chooseUsername ? null : Routes.chooseUsername,
  SessionStatus.signedIn when path == Routes.chooseUsername => Routes.home,
  SessionStatus.loading => path == Routes.launch ? null : Routes.launch,
  SessionStatus.suspended => path == Routes.suspended ? null : Routes.suspended,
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

  // The router moves only when the login state or the reason a session ended changes. A new
  // copy of the account (`updateMe`) must not refresh it: the refresh re-reads the location
  // asynchronously and would put back a screen that was just popped.
  final routing = ValueNotifier((
    session.status,
    session.ended,
    session.choosingUsername,
  ));
  session.addListener(
    () => routing.value = (
      session.status,
      session.ended,
      session.choosingUsername,
    ),
  );

  GoRoute tab(
    String path,
    String id,
    String title,
    String workItem, {
    List<Widget> actions = const [],
    bool settings = false,
  }) => GoRoute(
    path: path,
    builder: (context, state) => PlaceholderScreen(
      id: id,
      title: title,
      workItem: workItem,
      actions: [
        ...actions,
        if (settings) SettingsButton(screenId: id),
        BellButton(screenId: id),
      ],
    ),
  );

  GoRoute above(String path, Widget Function() screen) => GoRoute(
    path: path,
    parentNavigatorKey: root,
    builder: (context, state) => screen(),
  );

  return GoRouter(
    navigatorKey: root,
    initialLocation: Routes.launch,
    refreshListenable: routing,
    redirect: (context, state) => redirectFor(
      session.status,
      state.uri.path,
      ended: session.ended,
      choosingUsername: session.choosingUsername,
    ),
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
        path: Routes.chooseUsername,
        builder: (context, state) => ChooseUsernameScreen(session: session),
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
        path: Routes.twins,
        parentNavigatorKey: root,
        // `?tab=requests` or `?tab=matches` opens that tab (match notifications, as on the web).
        builder: (context, state) => TwinsScreen(
          initialTab: TwinsTab.fromQuery(state.uri.queryParameters['tab']),
        ),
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
      above(Routes.settings, SettingsScreen.new),
      above(Routes.account, AccountScreen.new),
      above(Routes.changeUsername, ChangeUsernameScreen.new),
      above(Routes.changePassword, ChangePasswordScreen.new),
      above(Routes.setPassword, SetPasswordScreen.new),
      above(Routes.region, RegionScreen.new),
      above(Routes.privacy, PrivacyScreen.new),
      above(Routes.blockedUsers, BlockedUsersScreen.new),
      GoRoute(
        path: Routes.privacyPreview,
        parentNavigatorKey: root,
        // Only reachable from Privacy, with the settings it shows.
        redirect: (context, state) =>
            state.extra is PrivacyPreview ? null : Routes.privacy,
        builder: (context, state) =>
            PrivacyPreviewScreen(preview: state.extra! as PrivacyPreview),
      ),
      GoRoute(
        path: Routes.logFilm,
        parentNavigatorKey: root,
        builder: (context, state) => LogFilmScreen(
          film: state.extra is FilmCardDto ? state.extra! as FilmCardDto : null,
        ),
      ),
      GoRoute(
        path: Routes.diary,
        parentNavigatorKey: root,
        builder: (context, state) =>
            DiaryScreen(username: state.uri.queryParameters['user']),
      ),
      GoRoute(
        path: Routes.stats,
        parentNavigatorKey: root,
        builder: (context, state) => StatsScreen(
          username: state.uri.queryParameters['user'],
          year: int.tryParse(state.uri.queryParameters['year'] ?? ''),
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
      GoRoute(
        path: Routes.comingSoon,
        parentNavigatorKey: root,
        builder: (context, state) => const ComingSoonScreen(),
      ),
      ...profileRoutes(root: root),
      ...screeningsRoutes(root: root),
      GoRoute(
        path: Routes.verified,
        parentNavigatorKey: root,
        builder: (context, state) => const VerifiedScreen(),
      ),
      StatefulShellRoute.indexedStack(
        builder: (context, state, shell) => AppShell(shell: shell),
        branches: [
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: Routes.home,
                builder: (context, state) => const HomeScreen(),
              ),
            ],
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
              GoRoute(
                path: Routes.profile,
                builder: (context, state) => const MyCinemaScreen(),
              ),
            ],
          ),
        ],
      ),
    ],
  );
}
