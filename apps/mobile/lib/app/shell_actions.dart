import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../design/app_bar.dart';
import '../design/bell.dart';
import 'app_scope.dart';
import 'paths.dart';

/// The bell of a tab root's app bar (C-BELL), wired to the app's notification counter: it opens
/// the notification center (M-NOTIF-01). Test id `<screenId>.bell` (`M-HOME-01.bell`).
class NotificationsBell extends StatelessWidget {
  const NotificationsBell({super.key, required this.screenId});

  final String screenId;

  @override
  Widget build(BuildContext context) {
    final center = AppScope.maybeOf(context)?.notifications;
    Widget bell(int unread) => Bell(
      id: '$screenId.bell',
      unread: unread,
      onPressed: () => unawaited(context.push(Paths.notifications)),
    );
    if (center == null) return bell(0);
    return ListenableBuilder(
      listenable: center,
      builder: (context, _) => bell(center.unread ?? 0),
    );
  }
}

/// The Settings button of the Profile tab's app bar: opens the settings hub (M-SETTINGS-01).
/// Test id `<screenId>.settings`.
class SettingsAction extends StatelessWidget {
  const SettingsAction({super.key, required this.screenId});

  final String screenId;

  @override
  Widget build(BuildContext context) => AppBarAction(
    id: '$screenId.settings',
    icon: Symbols.settings_rounded,
    label: 'Settings',
    onPressed: () => unawaited(context.push(Paths.settings)),
  );
}
