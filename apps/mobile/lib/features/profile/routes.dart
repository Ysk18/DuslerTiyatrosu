import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';

import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import 'about_editor.dart';
import 'cinema_screen.dart';
import 'data.dart';
import 'diary_parts.dart';
import 'diary_screen.dart';
import 'entry_screen.dart';
import 'favorites_screen.dart';
import 'list_editor.dart';
import 'lists_screens.dart';
import 'log_film_screen.dart';
import 'parts.dart';
import 'review_editor.dart';
import 'sheet_page.dart';
import 'watchlist_screen.dart';
import 'photo.dart';

/// The Profile tab root: my cinema (M-PROFILE-02), the shell's fourth branch, with Settings in
/// its app bar.
final GoRoute profileTab = GoRoute(
  path: Paths.profile,
  builder: (context, state) => const CinemaScreen(),
);

/// The profile area's pushed screens: cinemas (M-PROFILE), lists (M-LISTS) and the diary
/// (M-DIARY). Fixed paths come before the ones with an id. The add-to-list sheet (M-LISTS-01)
/// opens over the film page.
final List<RouteBase> profileRoutes = [
  GoRoute(
    path: Paths.cinemaPattern,
    builder: (context, state) {
      final username = state.pathParameters['username']!;
      return CinemaScreen(key: ValueKey(username), username: username);
    },
  ),
  GoRoute(
    path: Paths.listsPattern,
    builder: (context, state) {
      final username = state.pathParameters['username']!;
      return ListsScreen(key: ValueKey(username), username: username);
    },
  ),
  GoRoute(
    path: Paths.profilePhoto,
    builder: (context, state) => const PhotoScreen(),
  ),
  GoRoute(
    path: Paths.profileEdit,
    builder: (context, state) => AboutEditorScreen(
      lobby: state.extra is LobbyDto ? state.extra! as LobbyDto : null,
      draft: state.extra is AboutDraft ? state.extra! as AboutDraft : null,
    ),
  ),
  GoRoute(
    path: Paths.favorites,
    builder: (context, state) => FavoritesScreen(
      films: state.extra is List<ProfileFilmCard>
          ? state.extra! as List<ProfileFilmCard>
          : null,
      draft: state.extra is FavoritesDraft
          ? state.extra! as FavoritesDraft
          : null,
    ),
  ),
  GoRoute(
    path: Paths.newList,
    builder: (context, state) => const ListEditorScreen(),
  ),
  GoRoute(
    path: Paths.listEditPattern,
    builder: (context, state) =>
        ListEditorScreen(listId: state.pathParameters['listId']),
  ),
  GoRoute(
    path: Paths.listPattern,
    builder: (context, state) {
      final listId = state.pathParameters['listId']!;
      return ListScreen(key: ValueKey(listId), listId: listId);
    },
  ),
  GoRoute(
    path: Paths.logFilm,
    pageBuilder: (context, state) => SheetPage(
      key: state.pageKey,
      name: state.name,
      child: LogFilmScreen(film: FilmRef.fromExtra(state.extra)),
    ),
  ),
  GoRoute(
    path: Paths.reviewPattern,
    builder: (context, state) {
      final filmId = int.tryParse(state.pathParameters['id'] ?? '');
      if (filmId == null) return const HiddenScreen(id: ScreenIds.reviewEditor);
      return ReviewEditorScreen(
        filmId: filmId,
        args: state.extra is EntryArgs ? state.extra! as EntryArgs : null,
        draft: state.extra is ReviewDraft ? state.extra! as ReviewDraft : null,
      );
    },
  ),
  GoRoute(
    path: Paths.diaryEntryPattern,
    builder: (context, state) => EntryScreen(
      entryId: state.pathParameters['entryId']!,
      args: state.extra is EntryArgs ? state.extra! as EntryArgs : null,
    ),
  ),
  GoRoute(
    path: Paths.diaryPattern,
    builder: (context, state) {
      final user = state.uri.queryParameters['user'];
      return DiaryScreen(
        key: ValueKey('diary-$user'),
        username: user,
        year: state.extra is int ? state.extra! as int : null,
      );
    },
  ),
  GoRoute(
    path: Paths.watchlistPattern,
    builder: (context, state) {
      final user = state.uri.queryParameters['user'];
      return WatchlistScreen(key: ValueKey('watchlist-$user'), username: user);
    },
  ),
];
