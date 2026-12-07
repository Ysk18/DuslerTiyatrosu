import 'package:flutter/widgets.dart';

import '../api/generated/solaris_api.dart';
import '../core/live/live_connection.dart';
import '../core/session/google_auth.dart';
import '../core/session/session_controller.dart';
import '../features/notification/notification_center.dart';

/// Gives every screen the session, the generated API client (`AppScope.of(context).api`) and
/// Google sign-in (`google`, off unless given).
class AppScope extends InheritedWidget {
  const AppScope({
    super.key,
    required this.session,
    required this.api,
    this.live,
    this.google = const NoGoogle(),
    this.notifications,
    required super.child,
  });

  final SessionController session;
  final SolarisApi api;
  final GoogleAuth google;

  /// The scope, or `null` where a screen is shown without one (router tests).
  static AppScope? maybeOf(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<AppScope>();

  /// The app's one live connection (`/ws`); screens listen through `LiveUpdates`. Tests that do
  /// not need it leave it out.
  final LiveConnection? live;

  /// The unread counter and arrivals for the bell, the banner and the notification center
  /// (WBS-12.3). Tests that do not need it leave it out.
  final NotificationCenter? notifications;

  static AppScope of(BuildContext context) {
    final scope = context.dependOnInheritedWidgetOfExactType<AppScope>();
    assert(scope != null, 'No AppScope above this widget');
    return scope!;
  }

  @override
  bool updateShouldNotify(AppScope oldWidget) =>
      session != oldWidget.session ||
      api != oldWidget.api ||
      live != oldWidget.live ||
      google != oldWidget.google ||
      notifications != oldWidget.notifications;
}
