import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';
import '../../core/live/fake_socket.dart';

/// Answers `"<METHOD> <path>"` with a JSON body, a [ResponseBody], or `null` for `204`.
typedef Route = Object? Function(RequestOptions request);

/// A fake Solaris API for the twin screens: every call is recorded as `"<METHOD> <path>"`, and
/// an unknown call answers `404 not_found`.
class FakeMatchesApi {
  FakeMatchesApi(this.routes);

  final Map<String, Route> routes;
  final calls = <String>[];

  late final _adapter = FakeAdapter((request) {
    final key = '${request.method} ${request.path}';
    calls.add(key);
    final route = routes[key];
    if (route == null) return apiError(404, 'not_found', 'Not found.');
    final answer = route(request);
    if (answer is ResponseBody) return answer;
    if (answer == null) return ResponseBody.fromString('', 204);
    return json(200, answer);
  });

  SolarisApi get api {
    final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'));
    dio.httpClientAdapter = _adapter;
    return SolarisApi(dio);
  }

  /// Shows [screen] with this API, as the app does (theme, `AppScope`), and [live] when a test
  /// sends live frames.
  Future<void> pump(
    WidgetTester tester,
    Widget screen, {
    LiveConnection? live,
  }) async {
    await tester.pumpWidget(
      AppScope(
        session: SessionController(MemoryTokenStore(null)),
        api: api,
        live: live,
        child: MaterialApp(theme: SolarisTheme.dark(), home: screen),
      ),
    );
    await tester.pumpAndSettle();
  }

  /// Shows [screen] at `/` with the pages it opens (a conversation, a cinema, a film) as plain texts,
  /// so a test can see where a tap went.
  Future<void> pumpRouted(WidgetTester tester, Widget screen) async {
    final router = GoRouter(
      routes: [
        GoRoute(path: '/', builder: (_, _) => screen),
        GoRoute(
          path: '/rooms/:id',
          builder: (_, state) => Text('room ${state.pathParameters['id']}'),
        ),
        GoRoute(
          path: '/u/:username',
          builder: (_, state) =>
              Text('cinema ${state.pathParameters['username']}'),
        ),
        GoRoute(
          path: '/film/:id',
          builder: (_, state) => Text('film ${state.pathParameters['id']}'),
        ),
      ],
    );
    addTearDown(router.dispose);
    await tester.pumpWidget(
      AppScope(
        session: SessionController(MemoryTokenStore(null)),
        api: api,
        child: MaterialApp.router(
          theme: SolarisTheme.dark(),
          routerConfig: router,
        ),
      ),
    );
    await tester.pumpAndSettle();
  }
}

Map<String, Object?> user(String name, {bool verified = false}) => {
  'id': 'u-$name',
  'username': name,
  'verified': verified,
};

Map<String, Object?> film(int id, String title, [int? year]) => {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': id,
  'title': title,
  'release_year': year,
  'poster_path': null,
};

Map<String, Object?> twin(
  String name, {
  int percent = 80,
  String relation = 'none',
  List<Map<String, Object?>> favorites = const [],
}) => {
  'user': user(name),
  'match_percent': percent,
  'relation': relation,
  'shared_favorites': favorites,
  'shared_favorites_count': favorites.length,
};

Map<String, Object?> twinList(List<Map<String, Object?>> twins) => {
  'status': 'ready',
  'ratings_needed': 0,
  'twins': twins,
};

Map<String, Object?> requests({
  List<String> received = const [],
  List<String> sent = const [],
}) => {
  'received': [
    for (final name in received)
      {'user': user(name), 'sent_at': '2026-11-30T10:00:00Z'},
  ],
  'sent': [
    for (final name in sent)
      {'user': user(name), 'sent_at': '2026-11-29T10:00:00Z'},
  ],
};

Map<String, Object?> matchList(List<String> names) => {
  'matches': [
    for (final name in names)
      {'user': user(name), 'matched_at': '2026-11-28T10:00:00Z'},
  ],
};

/// The three lists of the screen, empty unless given.
Map<String, Route> lists({
  Map<String, Object?>? twins,
  Map<String, Object?>? requestLists,
  Map<String, Object?>? matches,
}) => {
  'GET /api/matches/twins': (_) => twins ?? twinList([]),
  'GET /api/matches/requests': (_) => requestLists ?? requests(),
  'GET /api/matches': (_) => matches ?? matchList([]),
};

/// A signed-in live connection whose socket the test drives; give [connection] to
/// [FakeMatchesApi.pump].
class FakeLive {
  FakeLive._(this.connection, this._sockets);

  final LiveConnection connection;
  final List<FakeSocket> _sockets;

  static Future<FakeLive> start() async {
    final session = SessionController(MemoryTokenStore());
    await session.signIn(const Tokens(accessToken: 'a', refreshToken: 'r'));
    final sockets = <FakeSocket>[];
    final live = LiveConnection(
      session: session,
      baseUrl: 'http://solaris.test',
      ticket: () async => 't',
      connect: (_) async {
        final socket = FakeSocket();
        sockets.add(socket);
        return socket;
      },
    );
    addTearDown(live.dispose);
    return FakeLive._(live, sockets);
  }

  /// Sends the frame `{type, data}` from the server.
  void say(String type, Map<String, Object?> data) =>
      _sockets.single.say(jsonEncode({'type': type, 'data': data}));

  /// Closes the screen, then lets the connection's last timers run (it lingers 1 s).
  Future<void> close(WidgetTester tester) async {
    await tester.pumpWidget(const SizedBox());
    await tester.pump(const Duration(seconds: 2));
  }
}

/// A `notification.created` frame's data for a notice of [kind] from [from].
Map<String, Object?> noticeFrame(String kind, String from) => {
  'notification': {
    'id': 'n-$kind-$from',
    'kind': kind,
    'actor': user(from),
    'target_kind': 'user',
    'target_id': 'u-$from',
    'read': false,
    'created_at': '2026-12-16T10:00:00Z',
  },
  'unread': 1,
};
