import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../core/session/session_controller.dart';
import '../api/generated/solaris_api.dart';
import '../core/widgets/placeholder_screen.dart';
import '../features/auth/suspended_screen.dart';
import '../features/auth/welcome_screen.dart';
import '../features/catalog/film_screen.dart';
import '../features/catalog/person_screen.dart';
import '../features/catalog/search_screen.dart';
import '../features/chat/create_room_screen.dart';
import '../features/chat/discover_screen.dart';
import '../features/chat/invites_screen.dart';
import '../features/chat/join_with_code_screen.dart';
import '../features/chat/members_screen.dart';
import '../features/chat/room_info_screen.dart';
import '../features/chat/room_screen.dart';
import '../features/chat/rooms_screen.dart';
import '../features/diary/diary_screen.dart';
import '../features/diary/log_film_screen.dart';
import '../features/diary/stats_screen.dart';
import '../features/profile/my_cinema_screen.dart';
import '../features/profile/profile_routes.dart';
import '../features/system/launch_screen.dart';
import '../features/system/not_found_screen.dart';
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
        path: Routes.notifications,
        parentNavigatorKey: root,
        builder: (context, state) => const PlaceholderScreen(
          id: ScreenIds.notifications,
          title: 'Notifications',
          workItem: 'WBS-12.3',
        ),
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
      // The chat screens above the tabs (M-CHAT-02 to M-CHAT-10); the fixed paths come before
      // the room id.
      GoRoute(
        path: Routes.discoverRooms,
        parentNavigatorKey: root,
        builder: (context, state) => const DiscoverScreen(),
      ),
      GoRoute(
        path: Routes.createRoom,
        parentNavigatorKey: root,
        builder: (context, state) => const CreateRoomScreen(),
      ),
      GoRoute(
        path: Routes.joinWithCode,
        parentNavigatorKey: root,
        builder: (context, state) => const JoinWithCodeScreen(),
      ),
      GoRoute(
        path: Routes.room,
        parentNavigatorKey: root,
        builder: (context, state) =>
            RoomScreen(id: state.pathParameters['id'] ?? ''),
      ),
      GoRoute(
        path: Routes.roomInfo,
        parentNavigatorKey: root,
        builder: (context, state) =>
            RoomInfoScreen(id: state.pathParameters['id'] ?? ''),
      ),
      GoRoute(
        path: Routes.roomMembers,
        parentNavigatorKey: root,
        builder: (context, state) =>
            MembersScreen(id: state.pathParameters['id'] ?? ''),
      ),
      GoRoute(
        path: Routes.removedUsers,
        parentNavigatorKey: root,
        builder: (context, state) =>
            RemovedUsersScreen(id: state.pathParameters['id'] ?? ''),
      ),
      GoRoute(
        path: Routes.roomInvites,
        parentNavigatorKey: root,
        builder: (context, state) =>
            InvitesScreen(id: state.pathParameters['id'] ?? ''),
      ),
      ...profileRoutes(root: root),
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
            routes: [
              GoRoute(
                path: Routes.rooms,
                builder: (context, state) => const RoomsScreen(),
              ),
            ],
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
