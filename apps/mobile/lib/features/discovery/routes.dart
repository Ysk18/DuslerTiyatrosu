import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/placeholder_screen.dart';
import '../../app/screen_ids.dart';

/// The Home tab root (M-HOME-01), the shell's first branch.
final GoRoute homeTab = GoRoute(
  path: Paths.home,
  builder: (context, state) => const _HomePlaceholder(),
);

/// Until the discovery pull request brings Home: like Home, it reads the account once, which the
/// other screens then take from the session.
class _HomePlaceholder extends StatefulWidget {
  const _HomePlaceholder();

  @override
  State<_HomePlaceholder> createState() => _HomePlaceholderState();
}

class _HomePlaceholderState extends State<_HomePlaceholder> {
  bool _asked = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_asked) return;
    _asked = true;
    unawaited(_load(AppScope.of(context)));
  }

  Future<void> _load(AppScope scope) async {
    if (scope.session.me != null) return;
    try {
      scope.session.updateMe(await scope.api.auth.me());
    } on Object {
      // The screens that need the account ask again themselves.
    }
  }

  @override
  Widget build(BuildContext context) =>
      const PlaceholderScreen(id: ScreenIds.home, tabRoot: true);
}

/// The Search tab root (M-SEARCH-02), the shell's second branch; `?q=` fills the query. The
/// filters sheet (M-SEARCH-01) opens over it.
final GoRoute searchTab = GoRoute(
  path: Paths.searchPattern,
  builder: (context, state) => PlaceholderScreen(
    id: ScreenIds.search,
    tabRoot: true,
    details: {'q': state.uri.queryParameters['q']},
  ),
);

/// The discovery area's pushed screens: film (M-FILM-01), person (M-PERSON-01) and Coming Soon
/// (M-SOON-01). They cover the tabs.
final List<RouteBase> discoveryRoutes = [
  GoRoute(
    path: Paths.filmPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.film,
      details: {'id': state.pathParameters['id']},
    ),
  ),
  GoRoute(
    path: Paths.personPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.person,
      details: {'id': state.pathParameters['id']},
    ),
  ),
  GoRoute(
    path: Paths.soon,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.comingSoon),
  ),
];
