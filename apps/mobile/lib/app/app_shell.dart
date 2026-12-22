import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../api/generated/solaris_api.dart';
import '../core/live/live_connection.dart';
import '../core/session/session_controller.dart';
import '../design/bottom_nav.dart';
import 'app_scope.dart';

/// The unread messages of [rooms] that count in a total: muted rooms stay out (BG-CHAT-12).
int countedUnread(Iterable<MyRoomView> rooms) =>
    rooms.fold(0, (sum, room) => sum + (room.muted ? 0 : room.unread));

/// The unread counts the shell shows outside the bell: the Rooms tab's badge, the sum of
/// `unread` over `GET /api/rooms/mine`, muted rooms left out.
///
/// Given the [session] and the [chat] client it reads the count itself: when the user signs in
/// (so the badge is right at app start, before the Rooms tab is opened), a moment after a chat
/// frame arrives and every time the live connection catches up. The Rooms tab also sets
/// [rooms] from the list it loaded. Tests that do not need it leave it out.
class ShellBadges extends ChangeNotifier {
  ShellBadges({this.session, this.chat, LiveConnection? live}) {
    _stopListening = live?.listen(
      LiveListener(
        frame: (frame) {
          if (frame.type.startsWith('chat.')) _soon();
        },
        resync: _soon,
      ),
    );
    session?.addListener(_sessionChanged);
    _sessionChanged();
  }

  /// Whose rooms; the badge reads nothing while signed out.
  final SessionController? session;

  /// Where the count comes from (`GET /api/rooms/mine`).
  final ChatClient? chat;
  VoidCallback? _stopListening;
  Timer? _timer;
  bool _disposed = false;
  bool _counted = false;
  int _rooms = 0;

  /// Unread rooms and conversations, for the Rooms tab.
  int get rooms => _rooms;
  set rooms(int value) {
    final next = value < 0 ? 0 : value;
    if (next == _rooms || _disposed) return;
    _rooms = next;
    notifyListeners();
  }

  bool get _signedIn => session?.status == SessionStatus.signedIn;

  /// Reads the count again now.
  Future<void> refresh() async {
    final chat = this.chat;
    if (chat == null || !_signedIn) return;
    try {
      final mine = await chat.myRooms();
      if (_signedIn) rooms = countedUnread(mine);
    } on Object {
      // Offline or the server is down: the badge keeps what it showed; the next resync retries.
    }
  }

  void _soon() {
    _timer?.cancel();
    _timer = Timer(
      const Duration(milliseconds: 600),
      () => unawaited(refresh()),
    );
  }

  void _sessionChanged() {
    if (_signedIn) {
      // Once per sign-in; the session also notifies for other changes (its user's details).
      if (_counted) return;
      _counted = true;
      unawaited(refresh());
    } else {
      _counted = false;
      // Another user signing in on this phone starts from nothing.
      rooms = 0;
    }
  }

  @override
  void dispose() {
    _disposed = true;
    _timer?.cancel();
    _stopListening?.call();
    session?.removeListener(_sessionChanged);
    super.dispose();
  }
}

/// The four tabs around the tab roots (C-BOTTOM-NAV): Home, Search, Rooms, Profile. Each tab
/// keeps its own place; tapping the current tab goes back to its root.
///
/// System back (UI-179): on a tab other than Home it goes to Home first; on Home it leaves the
/// app. Screens pushed over the tabs are popped by back as usual (they are on the root
/// navigator). The nav hides while the keyboard is open, so forms in a tab keep their button
/// above the keyboard (UI-180).
class AppShell extends StatelessWidget {
  const AppShell({super.key, required this.shell});

  final StatefulNavigationShell shell;

  void _select(int index) =>
      shell.goBranch(index, initialLocation: index == shell.currentIndex);

  @override
  Widget build(BuildContext context) {
    final keyboard = MediaQuery.viewInsetsOf(context).bottom > 0;
    final badges = AppScope.maybeOf(context)?.badges;
    Widget nav(int rooms) => BottomNav(
      currentIndex: shell.currentIndex,
      onSelect: _select,
      roomsUnread: rooms,
    );
    return PopScope(
      canPop: shell.currentIndex == 0,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) shell.goBranch(0);
      },
      child: Scaffold(
        resizeToAvoidBottomInset: false,
        body: shell,
        bottomNavigationBar: keyboard
            ? null
            : badges == null
            ? nav(0)
            : ListenableBuilder(
                listenable: badges,
                builder: (context, _) => nav(badges.rooms),
              ),
      ),
    );
  }
}
