import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../core/test_id.dart';
import '../theme/solaris_theme.dart';
import 'app_scope.dart';
import 'routes.dart';

/// The signed-in frame: the four tabs of C-BOTTOM-NAV (Home, Search, Rooms, Profile). Each tab
/// keeps its own navigation stack.
class AppShell extends StatelessWidget {
  const AppShell({super.key, required this.shell});

  final StatefulNavigationShell shell;

  static const _tabs = [
    ('home', 'Home', Icons.home_outlined, Icons.home),
    ('search', 'Search', Icons.search, Icons.search),
    ('rooms', 'Rooms', Icons.forum_outlined, Icons.forum),
    ('profile', 'Profile', Icons.person_outline, Icons.person),
  ];

  @override
  Widget build(BuildContext context) => Scaffold(
    body: shell,
    bottomNavigationBar: TestId(
      'C-BOTTOM-NAV',
      child: NavigationBar(
        selectedIndex: shell.currentIndex,
        // Tapping the open tab again goes back to its first screen.
        onDestinationSelected: (index) =>
            shell.goBranch(index, initialLocation: index == shell.currentIndex),
        destinations: [
          for (final (id, label, icon, selected) in _tabs)
            TestId(
              'C-BOTTOM-NAV.$id',
              child: NavigationDestination(
                icon: Icon(icon),
                selectedIcon: Icon(selected),
                label: label,
              ),
            ),
        ],
      ),
    ),
  );
}

/// The app bar action of the top-level screens: the notification center (C-BELL, FR-12.9),
/// with the unread counter (M-HOME-01.bell-in-the-app-bar: "Notifications, 4 unread").
class BellButton extends StatelessWidget {
  const BellButton({super.key, required this.screenId});

  /// The design ID of the screen that shows the bell.
  final String screenId;

  @override
  Widget build(BuildContext context) {
    final center = AppScope.maybeOf(context)?.notifications;
    if (center == null) return _bell(context, 0);
    return ListenableBuilder(
      listenable: center,
      builder: (context, _) => _bell(context, center.unread ?? 0),
    );
  }

  Widget _bell(BuildContext context, int unread) {
    final palette = context.palette;
    return TestId(
      '$screenId.bell',
      child: IconButton(
        icon: Badge(
          isLabelVisible: unread > 0,
          label: Text(unread > 99 ? '99+' : '$unread'),
          backgroundColor: palette.accentFill,
          textColor: palette.accentOnFill,
          child: Icon(
            unread > 0 ? Icons.notifications : Icons.notifications_none,
          ),
        ),
        tooltip: unread > 0 ? 'Notifications, $unread unread' : 'Notifications',
        onPressed: () => context.push(Routes.notifications),
      ),
    );
  }
}

/// The settings icon next to the bell on the Profile tab (M-SETTINGS-01.profile-app-bar).
class SettingsButton extends StatelessWidget {
  const SettingsButton({super.key, required this.screenId});

  /// The design ID of the screen that shows it.
  final String screenId;

  @override
  Widget build(BuildContext context) => TestId(
    '$screenId.settings',
    child: IconButton(
      icon: const Icon(Icons.settings_outlined),
      tooltip: 'Settings',
      onPressed: () => context.push(Routes.settings),
    ),
  );
}
