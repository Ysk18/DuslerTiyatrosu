import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../core/test_id.dart';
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

/// The app bar action of the top-level screens: the notification center (C-BELL, FR-12.9).
/// The unread badge comes with WBS-12.3.
class BellButton extends StatelessWidget {
  const BellButton({super.key, required this.screenId});

  /// The design ID of the screen that shows the bell.
  final String screenId;

  @override
  Widget build(BuildContext context) => TestId(
    '$screenId.bell',
    child: IconButton(
      icon: const Icon(Icons.notifications_none),
      tooltip: 'Notifications',
      onPressed: () => context.push(Routes.notifications),
    ),
  );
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
