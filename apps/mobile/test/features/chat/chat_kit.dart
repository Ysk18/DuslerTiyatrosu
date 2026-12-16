import 'dart:async';
import 'dart:convert';
import 'dart:math';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/chat/create_room_screen.dart';
import 'package:solaris/features/chat/discover_screen.dart';
import 'package:solaris/features/chat/invites_screen.dart';
import 'package:solaris/features/chat/join_with_code_screen.dart';
import 'package:solaris/features/chat/members_screen.dart';
import 'package:solaris/features/chat/room_info_screen.dart';
import 'package:solaris/features/chat/room_screen.dart';
import 'package:solaris/features/chat/rooms_screen.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';
import '../../core/live/fake_socket.dart';

Finder byId(String id) => find.byKey(ValueKey(id));

const meId = '00000000-0000-4000-8000-000000000001';
const roomId = '00000000-0000-4000-8000-0000000000aa';

Map<String, Object?> user(String id, String name, {bool verified = false}) => {
  'id': id,
  'username': name,
  'verified': verified,
};

final me = user(meId, 'ece', verified: true);
final deniz = user('00000000-0000-4000-8000-000000000002', 'deniz');
final selin = user('00000000-0000-4000-8000-000000000003', 'selin');

Map<String, Object?> meAnswer() => {
  'id': meId,
  'username': 'ece',
  'email': 'ece@example.com',
  'country': 'TR',
  'created_at': '2026-09-01T10:00:00Z',
  'google_linked': false,
  'has_password': true,
  'passkey_count': 0,
  'role': 'user',
};

Map<String, Object?> myRoom(
  String id,
  String name, {
  String kind = 'private',
  int unread = 0,
  int members = 12,
  Map<String, Object?>? other,
}) => {
  'muted': false,
  'id': id,
  'kind': kind,
  'name': kind == 'direct' ? null : name,
  'other': other,
  'members': members,
  'role': 'member',
  'unread': unread,
};

Map<String, Object?> details({
  String id = roomId,
  String kind = 'private',
  String? name = 'Slow Cinema Club',
  String role = 'member',
  int members = 12,
}) => {
  'muted': false,
  'id': id,
  'kind': kind,
  'name': kind == 'direct' ? null : name,
  'description': null,
  'members': members,
  'role': role,
};

Map<String, Object?> message(
  String id,
  Map<String, Object?>? author,
  String? body, {
  String at = '2026-12-03T17:31:00Z',
  String kind = 'text',
  Map<String, Object?>? spoiler,
  bool? spoilerMarked,
  bool? removed,
  Map<String, Object?>? card,
}) => {
  'id': id,
  'room': roomId,
  'kind': kind,
  'author': ?author,
  'body': ?body,
  'spoiler': ?spoiler,
  'spoiler_marked': ?spoilerMarked,
  'created_at': at,
  'removed': ?removed,
  'card': ?card,
};

/// A member as `GET /api/rooms/{id}/members` lists them.
Map<String, Object?> member(Map<String, Object?> user, String role) => {
  'joined_at': '2026-11-01T10:00:00Z',
  'role': role,
  'user': user,
};

/// An active invite code that ends in [days] days.
Map<String, Object?> invite(String code, {int days = 7}) => {
  'code': code,
  'room': roomId,
  'expires_at': DateTime.now()
      .toUtc()
      .add(Duration(days: days, minutes: -1))
      .toIso8601String(),
};

/// An empty `204` answer, built again for every request.
ResponseBody noContent(RequestOptions _) => json(204, {});

/// Answers by `METHOD /path` (with `?query` when there is one); a function gets the request.
/// Anything else is `404`.
Handler answers(Map<String, Object?> table) => (request) {
  final query = request.queryParameters.entries
      .map((e) => '${e.key}=${e.value}')
      .join('&');
  final path = query.isEmpty ? request.path : '${request.path}?$query';
  final key = '${request.method} $path';
  final answer = table[key];
  if (answer == null) return apiError(404, 'not_found', 'not found');
  // Also an `async` function, for an answer the test holds back.
  if (answer is FutureOr<ResponseBody> Function(RequestOptions)) {
    return answer(request);
  }
  if (answer is ResponseBody) return answer;
  return json(200, answer);
};

/// A live connection whose sockets the test drives: `sockets.last.say(frame(...))`.
class LiveRig {
  final sockets = <FakeSocket>[];
  late final LiveConnection connection;

  FakeSocket get socket => sockets.last;

  /// Sends a frame on the open socket.
  void send(String type, Map<String, Object?> data) =>
      socket.say(jsonEncode({'type': type, 'data': data}));

  LiveConnection _connect(SessionController session) =>
      connection = LiveConnection(
        session: session,
        baseUrl: 'http://api.test',
        ticket: () async => 't',
        connect: (_) async {
          final socket = FakeSocket();
          sockets.add(socket);
          return socket;
        },
        random: Random(1),
      );
}

/// The chat screens behind a router that starts at [location]. Other paths show their path.
/// With [live], the screens get a signed-in live connection on a fake socket.
Future<FakeAdapter> pumpChat(
  WidgetTester tester,
  String location,
  Handler handler, {
  LiveRig? live,
  bool settle = true,
}) async {
  final adapter = FakeAdapter(handler);
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  final router = GoRouter(
    initialLocation: location,
    routes: [
      GoRoute(path: Routes.rooms, builder: (_, _) => const RoomsScreen()),
      GoRoute(
        path: Routes.discoverRooms,
        builder: (_, _) => const DiscoverScreen(),
      ),
      GoRoute(
        path: Routes.createRoom,
        builder: (_, _) => const CreateRoomScreen(),
      ),
      GoRoute(
        path: Routes.joinWithCode,
        builder: (_, _) => const JoinWithCodeScreen(),
      ),
      GoRoute(
        path: Routes.room,
        builder: (_, state) => RoomScreen(id: state.pathParameters['id']!),
      ),
      GoRoute(
        path: Routes.roomInfo,
        builder: (_, state) => RoomInfoScreen(id: state.pathParameters['id']!),
      ),
      GoRoute(
        path: Routes.roomMembers,
        builder: (_, state) => MembersScreen(id: state.pathParameters['id']!),
      ),
      GoRoute(
        path: Routes.removedUsers,
        builder: (_, state) =>
            RemovedUsersScreen(id: state.pathParameters['id']!),
      ),
      GoRoute(
        path: Routes.roomInvites,
        builder: (_, state) => InvitesScreen(id: state.pathParameters['id']!),
      ),
      GoRoute(
        path: '/:other',
        builder: (_, state) => Text('page ${state.uri.path}'),
      ),
      // The Movie Night and Film Event screens a room opens. These catch-alls must stay last:
      // go_router takes the first match, so a route added after them is never reached.
      GoRoute(
        path: '/:a/:b',
        builder: (_, state) => Text('page ${state.uri.path}'),
      ),
      GoRoute(
        path: '/:a/:b/:c/:d',
        builder: (_, state) => Text('page ${state.uri.path}'),
      ),
    ],
  );
  addTearDown(router.dispose);
  final session = SessionController(MemoryTokenStore());
  if (live != null) {
    await session.signIn(const Tokens(accessToken: 'a', refreshToken: 'r'));
    addTearDown(live._connect(session).dispose);
  }
  await tester.pumpWidget(
    AppScope(
      session: session,
      api: SolarisApi(dio),
      live: live?.connection,
      child: MaterialApp.router(
        theme: SolarisTheme.dark(),
        routerConfig: router,
      ),
    ),
  );
  settle ? await tester.pumpAndSettle() : await tester.pump();
  return adapter;
}

/// The requests other than `GET`, as `METHOD /path`.
List<String> writes(FakeAdapter adapter) => [
  for (final r in adapter.requests)
    if (r.method != 'GET') '${r.method} ${r.path}',
];

/// The JSON body a request sent.
Map<String, Object?> bodyOf(RequestOptions request) {
  final data = request.data;
  return (data is String ? jsonDecode(data) : data) as Map<String, Object?>;
}
