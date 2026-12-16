import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/app_shell.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/notification/notification_banner.dart';
import 'package:solaris/features/notification/notification_center.dart';
import 'package:solaris/features/notification/notifications_screen.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';
import '../../core/live/fake_socket.dart';
import '../profile/harness.dart';

export '../profile/harness.dart' show FakeApi, byId, noContent, ok, refused;

/// The time the screens are measured from: Friday 4 December 2026, 15:00 on the phone.
final now = DateTime(2026, 12, 4, 15);

/// A user who caused a notification.
Map<String, Object?> person(String username, {bool verified = false}) => {
  'id': 'user-$username',
  'username': username,
  'verified': verified,
};

/// One notification as the API sends it.
Map<String, Object?> notice(
  String id, {
  String kind = 'match_requested',
  String? text,
  bool read = false,
  DateTime? time,
  Map<String, Object?>? actor,
  String targetId = '0193b000-0000-7000-8000-000000000001',
  String targetKind = 'user',
  int count = 1,
}) => {
  'parts': <Object?>[],
  'actor': actor,
  'count': count,
  'id': id,
  'kind': kind,
  'read': read,
  'room': null,
  'target_id': targetId,
  'target_kind': targetKind,
  'text': text ?? 'Notice $id',
  'time': (time ?? now).toUtc().toIso8601String(),
};

/// A page of `GET /api/notifications`: page 1 without more, unless said otherwise.
Map<String, Object?> page(
  List<Map<String, Object?>> items, {
  int unread = 0,
  int number = 1,
  bool hasMore = false,
}) => {
  'total': 0,
  'items': items,
  'unread': unread,
  'page': number,
  'has_more': hasMore,
};

/// The app around the notification screens: a signed-in session, a live connection over fake
/// sockets, the shared center and a fake API.
class NotificationRig {
  NotificationRig(Map<String, List<ResponseBody Function()>> routes)
    : api = FakeApi({
        'GET /api/notifications/unread': [
          ok({'unread': 0}),
        ],
        ...routes,
      });

  final FakeApi api;
  final sockets = <FakeSocket>[];
  final session = SessionController(MemoryTokenStore());
  late final SolarisApi client = SolarisApi(
    Dio(BaseOptions(baseUrl: 'http://solaris.test'))
      ..httpClientAdapter = FakeAdapter(api.answer),
  );
  late final LiveConnection live = LiveConnection(
    session: session,
    baseUrl: 'http://solaris.test',
    ticket: () async => 'ticket',
    connect: (_) async {
      final socket = FakeSocket();
      sockets.add(socket);
      return socket;
    },
  );
  late final NotificationCenter center = NotificationCenter(
    session: session,
    api: client.notification,
    live: live,
  );

  /// Sends a frame on the open socket.
  Future<void> say(WidgetTester tester, String type, Object data) async {
    sockets.last.say(jsonEncode({'type': type, 'data': data}));
    await tester.pump();
    await tester.pump();
  }

  /// Requests made, as "METHOD /path?query".
  List<String> get requests => api.requests;
}

/// Shows Home (with the bell) or [location], with the banner over every screen. `/twins` and
/// `/rooms/:id` stand in for the other areas' screens.
Future<NotificationRig> pumpNotifications(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes, {
  String location = Routes.home,
}) async {
  final rig = NotificationRig(routes);
  await rig.session.signIn(const Tokens(accessToken: 'a', refreshToken: 'r'));
  final router = GoRouter(
    initialLocation: location,
    routes: [
      GoRoute(
        path: Routes.home,
        builder: (context, state) => Scaffold(
          appBar: AppBar(
            title: const Text('Solaris'),
            actions: const [BellButton(screenId: 'M-HOME-01')],
          ),
        ),
      ),
      GoRoute(
        path: Routes.notifications,
        builder: (context, state) => NotificationsScreen(clock: () => now),
      ),
      GoRoute(
        path: '/twins',
        builder: (context, state) => const Scaffold(body: Text('Film twins')),
      ),
      GoRoute(
        path: '/rooms/:id',
        builder: (context, state) =>
            Scaffold(body: Text('Room ${state.pathParameters['id']}')),
      ),
    ],
  );
  addTearDown(router.dispose);
  await tester.pumpWidget(
    AppScope(
      session: rig.session,
      api: rig.client,
      live: rig.live,
      notifications: rig.center,
      child: MaterialApp.router(
        theme: SolarisTheme.dark(),
        routerConfig: router,
        builder: (context, child) => NotificationBanner(
          open: (path) => unawaited(router.push(path)),
          child: child!,
        ),
      ),
    ),
  );
  await tester.pump();
  await tester.pump();
  return rig;
}

/// Ends a test: closes the screens, then lets the live connection's linger and the banner's
/// timer run out, so no timer is left pending.
Future<void> finish(WidgetTester tester, NotificationRig rig) async {
  await tester.pumpWidget(const SizedBox());
  rig.center.dispose();
  await tester.pump(LiveConnection.linger);
  rig.live.dispose();
}
