import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../../app/paths.dart';
import '../../app/not_found_screen.dart';
import 'coming_soon_screen.dart';
import 'film_screen.dart';
import 'home_screen.dart';
import 'person_screen.dart';
import 'search_screen.dart';

/// The Home tab root (M-HOME-01), the shell's first branch.
final GoRoute homeTab = GoRoute(
  path: Paths.home,
  builder: (context, state) => const HomeScreen(),
);

/// The Search tab root (M-SEARCH-02), the shell's second branch; `?q=` fills the query. The
/// filters sheet (M-SEARCH-01) opens over it.
final GoRoute searchTab = GoRoute(
  path: Paths.searchPattern,
  builder: (context, state) =>
      SearchScreen(query: state.uri.queryParameters['q']),
);

/// The discovery area's pushed screens: film (M-FILM-01), person (M-PERSON-01) and Coming Soon
/// (M-SOON-01). They cover the tabs.
final List<RouteBase> discoveryRoutes = [
  GoRoute(
    path: Paths.filmPattern,
    builder: (context, state) =>
        switch (int.tryParse(state.pathParameters['id'] ?? '')) {
          final id? when id > 0 => FilmScreen(key: ValueKey(id), filmId: id),
          _ => const NotFoundScreen(),
        },
  ),
  GoRoute(
    path: Paths.personPattern,
    builder: (context, state) => switch (int.tryParse(
      state.pathParameters['id'] ?? '',
    )) {
      final id? when id > 0 => PersonScreen(key: ValueKey(id), personId: id),
      _ => const NotFoundScreen(),
    },
  ),
  GoRoute(
    path: Paths.soon,
    builder: (context, state) => const ComingSoonScreen(),
  ),
];
