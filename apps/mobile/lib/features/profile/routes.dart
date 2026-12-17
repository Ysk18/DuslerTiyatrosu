import 'package:go_router/go_router.dart';

import '../../app/paths.dart';
import '../../app/placeholder_screen.dart';
import '../../app/screen_ids.dart';

/// The Profile tab root: my cinema (M-PROFILE-02), the shell's fourth branch, with Settings in
/// its app bar.
final GoRoute profileTab = GoRoute(
  path: Paths.profile,
  builder: (context, state) => const PlaceholderScreen(
    id: ScreenIds.myCinema,
    tabRoot: true,
    settings: true,
  ),
);

/// The profile area's pushed screens: cinemas (M-PROFILE), lists (M-LISTS) and the diary
/// (M-DIARY). Fixed paths come before the ones with an id. The add-to-list sheet (M-LISTS-01)
/// opens over the film page.
final List<RouteBase> profileRoutes = [
  GoRoute(
    path: Paths.cinemaPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.visitedCinema,
      details: {'username': state.pathParameters['username']},
    ),
  ),
  GoRoute(
    path: Paths.listsPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.lists,
      details: {'username': state.pathParameters['username']},
    ),
  ),
  GoRoute(
    path: Paths.profilePhoto,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.profilePhoto),
  ),
  GoRoute(
    path: Paths.profileEdit,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.aboutEditor),
  ),
  GoRoute(
    path: Paths.favorites,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.favoritesPicker),
  ),
  GoRoute(
    path: Paths.newList,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.listEditor),
  ),
  GoRoute(
    path: Paths.listEditPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.listEditor,
      details: {'listId': state.pathParameters['listId']},
    ),
  ),
  GoRoute(
    path: Paths.listPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.listDetail,
      details: {'listId': state.pathParameters['listId']},
    ),
  ),
  GoRoute(
    path: Paths.logFilm,
    builder: (context, state) => const PlaceholderScreen(id: ScreenIds.logFilm),
  ),
  GoRoute(
    path: Paths.reviewPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.reviewEditor,
      details: {'film': state.pathParameters['id']},
    ),
  ),
  GoRoute(
    path: Paths.diaryEntryPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.diaryEntry,
      details: {'entryId': state.pathParameters['entryId']},
    ),
  ),
  GoRoute(
    path: Paths.diaryPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.diary,
      details: {'user': state.uri.queryParameters['user']},
    ),
  ),
  GoRoute(
    path: Paths.watchlistPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.watchlist,
      details: {'user': state.uri.queryParameters['user']},
    ),
  ),
];
