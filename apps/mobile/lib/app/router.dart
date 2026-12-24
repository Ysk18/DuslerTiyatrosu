import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../core/session/session_controller.dart';
import '../features/chat/routes.dart';
import '../features/discovery/routes.dart';
import '../features/identity/routes.dart';
import '../features/profile/routes.dart';
import '../features/screenings/routes.dart';
import '../features/social/routes.dart';
import 'app_shell.dart';
import 'launch_screen.dart';
import 'not_found_screen.dart';
import 'paths.dart';

/// Where the session sends the user, or `null` to stay on [path]:
///
/// - while the stored session is checked, the launch screen;
/// - a suspended account sees only the suspended screen;
/// - signed out, only the public screens: an expired session or "log out everywhere" goes to
///   Log in, anything else to Welcome;
/// - signed in, never the public screens: [returnTo] (the screen a signed-out user was sent
///   away from, UI-171) or Home (or Choose username first, for a new Google account).
String? redirectFor(
  SessionStatus status,
  String path, {
  SessionEnd? ended,
  bool choosingUsername = false,
  String? returnTo,
}) => switch (status) {
  SessionStatus.signedIn when choosingUsername =>
    path == Paths.chooseUsername ? null : Paths.chooseUsername,
  SessionStatus.signedIn when path == Paths.chooseUsername =>
    returnTo ?? Paths.home,
  SessionStatus.loading => path == Paths.launch ? null : Paths.launch,
  SessionStatus.suspended => path == Paths.suspended ? null : Paths.suspended,
  SessionStatus.signedOut =>
    Paths.public.contains(path)
        ? null
        : switch (ended) {
            SessionEnd.expired || SessionEnd.loggedOutEverywhere => Paths.logIn,
            _ => Paths.welcome,
          },
  SessionStatus.signedIn =>
    Paths.public.contains(path) ||
            path == Paths.launch ||
            path == Paths.suspended
        ? returnTo ?? Paths.home
        : null,
};

/// The screen to come back to after logging in (UI-171), when a signed-out user is sent away
/// from [location] (path and query): after the session ended (expired, logged out everywhere)
/// or for a link opened while signed out. Not after logging out on purpose or deleting the
/// account, and only the app's own member screens: no public, launch or suspended screen, no
/// Home, nothing that is not a plain path of this app.
String? returnLocation(
  SessionStatus status,
  String location, {
  SessionEnd? ended,
}) {
  if (status != SessionStatus.signedOut) return null;
  if (ended == SessionEnd.loggedOut || ended == SessionEnd.deleted) return null;
  if (!location.startsWith('/') || location.startsWith('//')) return null;
  final Uri uri;
  try {
    uri = Uri.parse(location);
  } on FormatException {
    return null;
  }
  if (uri.hasScheme || uri.hasAuthority) return null;
  final path = uri.path;
  if (Paths.public.contains(path) ||
      path == Paths.launch ||
      path == Paths.suspended ||
      path == Paths.chooseUsername ||
      path == Paths.home) {
    return null;
  }
  return location;
}

const _tabRoots = {Paths.home, Paths.searchPattern, Paths.rooms, Paths.profile};

/// The app's routes. The router listens to [session], so signing in, out or a suspension moves
/// the user at once.
///
/// Every area adds its routes in `lib/features/<area>/routes.dart`; the four tab roots
/// ([homeTab], [searchTab], [roomsTab], [profileTab]) are the shell's branches, every other
/// route is pushed over the tabs on the root navigator. An address that matches nothing shows
/// M-SYSTEM-01.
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

  // The member screen a signed-out user was sent away from, until they are in again (UI-171).
  // Memory only: a restart starts at Home. It belongs to the account whose session ended
  // ([returnFor]): somebody else who logs in on this phone starts at Home, not on that person's
  // screen. A link opened while nobody was signed in belongs to whoever logs in.
  String? returnTo;
  String? returnFor;

  late final GoRouter router;
  return router = GoRouter(
    navigatorKey: root,
    initialLocation: Paths.launch,
    refreshListenable: routing,
    redirect: (context, state) {
      final status = session.status;
      final ended = session.ended;
      if (status == SessionStatus.signedOut) {
        if (ended == SessionEnd.loggedOut || ended == SessionEnd.deleted) {
          returnTo = null;
        }
        final location = returnLocation(
          status,
          state.uri.toString(),
          ended: ended,
        );
        // Without the account of the ended session, nobody can be recognised: forget it.
        if (location != null) {
          returnFor = ended == null ? null : session.lastAccountId;
          returnTo = ended != null && returnFor == null ? null : location;
        }
      }
      if (status == SessionStatus.signedIn &&
          returnFor != null &&
          session.me?.id != returnFor) {
        returnTo = null;
      }
      final back = returnTo;
      final isTab = back != null && _tabRoots.contains(Uri.parse(back).path);
      final target = redirectFor(
        status,
        state.uri.path,
        ended: ended,
        choosingUsername: session.choosingUsername,
        returnTo: isTab ? back : null,
      );
      // Used once: the next public screen while signed in goes Home.
      if (status == SessionStatus.signedIn &&
          !session.choosingUsername &&
          target != null) {
        returnTo = null;
        // The screen goes over Home, so it has a way back.
        if (back != null && !isTab) {
          WidgetsBinding.instance.addPostFrameCallback((_) {
            if (root.currentContext != null &&
                session.status == SessionStatus.signedIn) {
              unawaited(router.push(back));
            }
          });
        }
      }
      return target;
    },
    errorBuilder: (context, state) => const NotFoundScreen(),
    routes: [
      GoRoute(
        path: Paths.launch,
        builder: (context, state) => const LaunchScreen(),
      ),
      ...identityRoutes,
      ...discoveryRoutes,
      ...profileRoutes,
      ...socialRoutes,
      ...chatRoutes,
      ...screeningsRoutes,
      StatefulShellRoute.indexedStack(
        builder: (context, state, shell) => AppShell(shell: shell),
        branches: [
          StatefulShellBranch(routes: [homeTab]),
          StatefulShellBranch(routes: [searchTab]),
          StatefulShellBranch(routes: [roomsTab]),
          StatefulShellBranch(routes: [profileTab]),
        ],
      ),
    ],
  );
}
